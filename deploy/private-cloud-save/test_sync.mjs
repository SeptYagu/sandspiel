import assert from 'node:assert/strict';
import { makeCloudSync, CloudSaveError } from './cloud-sync.mjs';
const records = new Map(), links = new Map();
const local = {
  readLocal: async id => records.get(id) || null,
  getLink: async id => links.get(id) || null,
  setLink: async (id,v) => links.set(id,v),
  importLocal: async (d,{asCopy,expectedLocalRevision}) => {
    assert.equal(records.get(d.id)?.localRevision ?? null,expectedLocalRevision);
    const r={...d,id:asCopy?d.id+'-copy':d.id,localRevision:1};
    records.set(r.id,r);
    return r;
  },
};
let net = true, remote = null, next = 0;
const api = {
  read: async () => remote,
  write: async (id,p) => {
    if (!net) throw new TypeError('offline simulation');
    if (p.expectedRevision !== next) throw new CloudSaveError(409,'version_conflict');
    remote={snapshot:p.snapshot,revision:++next};
    return {revision:next};
  },
};
const sync = makeCloudSync(api,local);
records.set('a',{id:'a',name:'世界一',localRevision:1,snapshot:{ticks:10}});
assert.equal((await sync.syncChanged('a')).status,'not_linked');
assert.equal((await sync.uploadExisting('a')).status,'saved');
assert.equal((await sync.syncChanged('a')).status,'unchanged');
records.get('a').localRevision=2;
records.get('a').snapshot={ticks:11};
net=false;
await assert.rejects(sync.syncChanged('a'));
assert.equal(links.get('a').localRevision,1);
net=true;
assert.equal((await sync.syncChanged('a')).status,'saved');
assert.equal(remote.snapshot.ticks,11);
records.get('a').localRevision=3;
records.get('a').snapshot={ticks:12};
remote={snapshot:{ticks:50},revision:++next};
assert.equal((await sync.syncChanged('a')).status,'conflict');
const meta={id:'a',name:'世界一',revision:next};
assert.equal((await sync.pull(meta)).status,'conflict');
assert.equal((await sync.pull(meta,{asCopy:true})).status,'copied');
assert.equal(records.get('a').snapshot.ticks,12);
assert.equal(records.get('a-copy').snapshot.ticks,50);
records.delete('a');links.delete('a');
assert.equal((await sync.pull(meta)).status,'restored');
assert.equal(records.get('a').snapshot.ticks,50);
assert.equal((await sync.syncChanged('a')).status,'unchanged');
console.log('opt-in upload, offline retry, two-version conflict copy and new-device restore: pass');
