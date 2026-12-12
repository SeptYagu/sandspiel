import { makeSaveApi, makeCloudSync } from './cloud-sync.mjs';

// Host is a slot inside WorldMenu; game adapter stages/validates imported data.
export function mountCloudPanel(host, adapter) {
  const api = makeSaveApi();
  const sync = makeCloudSync(api, adapter);
  const create = (tag, label) => {
    const e = document.createElement(tag);
    if (label) e.textContent = label;
    return e;
  };
  const root = create('section');
  root.setAttribute('aria-label', '云存档');
  const details = create('div'), status = create('p', '正在检查登录状态…');
  status.setAttribute('role', 'status');
  root.append(create('h3','云存档'), status, details);
  host.append(root);
  let closed = false, authenticated = false, busy = false, timer, inProgress;
  // The mount-time session check is only a first guess. If the user signs in
  // before it answers (slow link, password manager), its stale "not logged in"
  // result must not replace the world list with the login form again.
  let userActed = false;
  const pending = new Set();
  const setStatus = message => { if (!closed) status.textContent = message; };
  function error(err) {
    setStatus(err?.status === 401 ? '密码不正确或登录已过期。' :
      err?.status === 429 ? '尝试次数太多，请稍等半分钟。' : '同步暂不可用，本机存档不会丢。');
  }
  async function action(task) {
    if (busy || closed) return;
    busy = true;
    userActed = true;
    try { return await task(); } catch (e) { error(e); }
    finally { busy = false; }
  }
  const button = (label, fn) => {
    const e = create('button',label);
    e.type='button';
    e.onclick = () => action(fn);
    return e;
  };
  function showLogin() {
    authenticated = false;
    details.replaceChildren();
    const form = create('form');
    const label = create('label','云存档密码');
    const password = create('input');
    password.type='password'; password.autocomplete='current-password';
    password.required=true; password.maxLength=128;
    label.append(password);
    const signIn=create('button','登录'); signIn.type='submit';
    form.onsubmit = e => {
      e.preventDefault();
      const value=password.value;password.value='';
      action(async()=>{ await api.signIn(value); if (!closed) await showWorlds(); });
    };
    form.append(label,signIn);
    details.append(form);
  }
  async function showWorlds() {
    authenticated = true;
    const { worlds } = await api.list();
    if (closed) return;
    details.replaceChildren();
    setStatus('已登录。先上传想同步的本机世界。');
    details.append(button('上传当前世界',async()=>{
      const id=adapter.currentId();
      if(!id)return setStatus('请先打开一个本机世界。');
      const r=await sync.uploadExisting(id);
      if(r.status==='conflict')return setStatus('两台设备都改了这个世界。请在下方把云端版本另存为副本。');
      if(r.status==='sign_in_required'){showLogin(); return setStatus('登录已过期。');}
      await showWorlds();setStatus('当前世界已同步。');
    }),button('刷新云端列表',showWorlds),button('退出',async()=>{
      await api.signOut();showLogin();setStatus('已退出。');
    }));
    const list = create('ul');
    for(const meta of worlds) {
      const item = create('li');
      item.append(create('span', meta.name+' · '+meta.size+'×'+meta.size+' '));
      item.append(button('继续', async()=>{
        const r=await sync.pull(meta);
        if(r.status==='conflict')return setStatus('本机版本有改动，没覆盖。你可以另存云端副本。');
        if(r.status==='refresh_list'){await showWorlds();return setStatus('云端有更新，请重新打开。');}
        await adapter.openLocal(r.id||meta.id);
      }),button('另存副本',async()=>{
        const r=await sync.pull(meta,{asCopy:true});
        if(r.status==='refresh_list'){await showWorlds();return setStatus('云端有更新，请再试一次。');}
        await adapter.openLocal(r.id);
      }));
      list.append(item);
    }
    details.append(list);
    if(!inProgress)void flush();
  }
  api.session().then(r=>{
    if(closed||userActed)return;
    if(r.authenticated)return showWorlds();
    showLogin();setStatus('登录后可同步自己的世界。');
  }).catch(e=>{
    // Offline or a broken proxy: still offer the form so the user can retry.
    error(e);
    if(!closed&&!userActed)showLogin();
  });
  async function flush() {
    if (closed||inProgress||!authenticated||navigator.onLine===false)return;
    inProgress=(async()=>{
      // The adapter can provide dirty linked worlds even after a reload.
      for(const id of await (adapter.pendingIds?.()||[]))pending.add(id);
      for(const id of [...pending]) {
        if(closed||!authenticated)break;
        const r=await sync.syncChanged(id);
        pending.delete(id);
        if(r.status==='saved')setStatus('世界已同步。');
        if(r.status==='conflict')setStatus('两台设备都改了这个世界，本机进度未覆盖。');
        if(r.status==='sign_in_required'&&!closed){showLogin();setStatus('登录已过期。');}
      }
    })().catch(error).finally(()=>{inProgress=null;});
    return inProgress;
  }
  function autosync(id) {
    const world=typeof id==='string'?id:adapter.currentId();
    if(world)pending.add(world);
    if (!authenticated || timer || closed) return;
    timer=setTimeout(()=>{timer=null;void flush();},30000);
  }
  const unsub=adapter.onLocalSave?.(autosync);
  window.addEventListener('online',flush);
  // Explicitly designed for one long-lived mount per game document.
  return () => {
    closed=true;clearTimeout(timer);unsub?.();
    window.removeEventListener('online',flush);root.remove();
  };
}
