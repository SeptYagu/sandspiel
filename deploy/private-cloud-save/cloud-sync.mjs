/** Same-origin private save client. The game adapter owns its IndexedDB schema. */
export class CloudSaveError extends Error {
  constructor(status, code) {
    super(code || 'cloud_save_unavailable');
    this.status = status;
  }
}

export function makeSaveApi(fetcher = globalThis.fetch.bind(globalThis)) {
  const call = async (path, method = 'GET', payload) => {
    const r = await fetcher('/save-api/' + path, {
      method, credentials: 'same-origin', cache: 'no-store', redirect: 'error',
      ...(payload === undefined ? {} : {
        headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload),
      }),
    });
    if (r.status === 204) return undefined;
    if (path==='session' && method==='GET' &&
        (r.status!==200 || !r.headers.get('content-type')?.includes('application/json'))) {
      throw new CloudSaveError(r.status);
    }
    const json = await r.json();
    if (!r.ok) throw new CloudSaveError(r.status, json.error);
    return json;
  };
  return {
    session: () => call('session'),
    signIn: password => call('session', 'POST', { password }),
    signOut: () => call('session', 'DELETE'),
    list: () => call('worlds'),
    read: id => call('worlds/' + encodeURIComponent(id)),
    write: (id, payload) => call('worlds/' + encodeURIComponent(id), 'PUT', payload),
  };
}

/*
Adapter:
  readLocal(id) -> {id, name, localRevision, snapshot}
  getLink(id) -> {cloudRevision, localRevision} | null
  setLink(id, versions) -> persists metadata, not snapshot
  importLocal(remote, {asCopy, expectedLocalRevision}) -> local record
Import must atomically reject if local revision changed; current visible world
must be resumed via the game's normal save + open flow, not hot overwritten.
*/
export function makeCloudSync(api, local) {
  const locks = new Map();
  function run(id, task) {
    const prior = locks.get(id) || Promise.resolve();
    const req = prior.catch(() => {}).then(task).finally(() => { if (locks.get(id) === req) locks.delete(id); });
    locks.set(id, req);
    return req;
  }
  async function push(id, optIn) {
    return run(id, async () => {
      if (!optIn && !(await local.getLink(id))) return {status:'not_linked'};
      const data = await local.readLocal(id,{committedOnly:!optIn});
      if (!data) throw new CloudSaveError(404, 'local_world_not_found');
      const link = await local.getLink(id);
      if (!link && !optIn) return { status: 'not_linked' };
      if (link && link.localRevision === data.localRevision) return { status: 'unchanged' };
      try {
        const { revision } = await api.write(id, {
          name: data.name, snapshot: data.snapshot, expectedRevision: link?.cloudRevision ?? 0,
        });
        // Edits that occurred during upload remain dirty (record uploaded revision only).
        await local.setLink(id, { cloudRevision: revision, localRevision: data.localRevision });
        return { status: 'saved', revision };
      } catch (e) {
        if (e.status === 409) return { status: 'conflict' };
        if (e.status === 401) return { status: 'sign_in_required' };
        throw e; // browser save stays intact; retry on the next reconnect or user request
      }
    });
  }
  async function pull(meta, { asCopy = false } = {}) {
    return run(meta.id, async () => {
      // A new independent copy never replaces or uploads the matching
      // local world. It does not require that world to be cloud-compatible.
      const before = asCopy ? null : await local.readLocal(meta.id);
      const link = asCopy ? null : await local.getLink(meta.id);
      if (!asCopy && before && (!link || before.localRevision !== link.localRevision)) {
        return { status: 'conflict' };
      }
      const remote = await api.read(meta.id);
      if (remote.revision !== meta.revision) return { status: 'refresh_list' };
      if (!asCopy && before && link.cloudRevision === remote.revision) return { status: 'unchanged' };
      const installed = await local.importLocal({
        id: meta.id, name: remote.name ?? meta.name, snapshot: remote.snapshot,
      }, { asCopy, expectedLocalRevision: before?.localRevision ?? null });
      if (!asCopy) await local.setLink(installed.id, {
        cloudRevision: remote.revision, localRevision: installed.localRevision,
      });
      return { status: asCopy ? 'copied' : 'restored', id: installed.id };
    });
  }
  return { uploadExisting: id => push(id, true), syncChanged: id => push(id, false), pull };
}
