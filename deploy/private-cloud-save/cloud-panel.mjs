import { makeSaveApi, makeCloudSync } from './cloud-sync.mjs';

// Host is a slot inside WorldMenu; game adapter stages/validates imported data.
export function mountCloudPanel(host, adapter, options={}) {
  const api = options.api || makeSaveApi();
  const sync = options.sync || makeCloudSync(api, adapter);
  const t = (en,zh) => options.language==='en' ? en : zh;
  const create = (tag, label) => {
    const e = document.createElement(tag);
    if (label) e.textContent = label;
    return e;
  };
  const root = create('section');
  root.setAttribute('aria-label', t('Cloud saves','云存档'));
  const details = create('div'), status = create('p', t('Checking sign-in…','正在检查登录状态…'));
  status.setAttribute('role', 'status');
  root.append(create('h3',t('Cloud saves','云存档')), status, details);
  host.append(root);
  let closed = false, authenticated = false, busy = false;
  // The mount-time session check is only a first guess. If the user signs in
  // before it answers (slow link, password manager), its stale "not logged in"
  // result must not replace the world list with the login form again.
  let userActed = false;
  const setStatus = message => { if (!closed) status.textContent = message; };
  function error(err) {
    setStatus(err?.code === 'shared_bed_local_only' ? t('Cloud sync cannot preserve seeds sharing a bed. Export a local backup instead.','云同步暂不支持共床草籽，请导出本机备份。') :
      err?.code === 'grass_seed_births_local_only' ? t('Local grass seed records kept. Save the cloud version as a copy.','已保留本机草本结籽记录，请把云端版本另存为副本。') :
      err?.code === 'ecology_observation_local_only' ? t('Local ecology records kept. Save the cloud version as a copy.','已保留本机生态记录，请把云端版本另存为副本。') :
      err?.status === 401 ? t('Incorrect password or sign-in expired.','密码不正确或登录已过期。') :
      err?.status === 429 ? t('Too many attempts. Try again in 30 seconds.','尝试次数太多，请稍等半分钟。') : t('Sync is unavailable. Your local save is safe.','同步暂不可用，本机存档不会丢。'));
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
    const label = create('label',t('Cloud password','云存档密码'));
    const password = create('input');
    password.type='password'; password.autocomplete='current-password';
    password.required=true; password.maxLength=128;
    label.append(password);
    const signIn=create('button',t('Sign in','登录')); signIn.type='submit';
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
    setStatus(t('Signed in. Upload a local world to enable automatic sync.','已登录。先上传想同步的本机世界。'));
    details.append(button(t('Upload current world','上传当前世界'),async()=>{
      const id=adapter.currentId();
      if(!id)return setStatus(t('Open a local world first.','请先打开一个本机世界。'));
      const r=await sync.uploadExisting(id);
      if(r.status==='conflict')return setStatus(t('Both devices changed this world. Save the cloud version as a copy below.','两台设备都改了这个世界。请在下方把云端版本另存为副本。'));
      if(r.status==='sign_in_required'){showLogin(); return setStatus(t('Sign-in expired.','登录已过期。'));}
      await showWorlds();setStatus(t('Current world synced.','当前世界已同步。'));
    }),button(t('Refresh list','刷新云端列表'),showWorlds),button(t('Sign out','退出'),async()=>{
      await api.signOut();showLogin();setStatus(t('Signed out.','已退出。'));
    }));
    const list = create('ul');
    for(const meta of worlds) {
      const item = create('li');
      item.append(create('span', meta.name+' · '+meta.size+'×'+meta.size+' '));
      item.append(button(t('Open','继续'), async()=>{
        const r=await sync.pull(meta);
        if(r.status==='conflict')return setStatus(t('Local changes kept. Save the cloud version as a copy.','本机版本有改动，没覆盖。你可以另存云端副本。'));
        if(r.status==='refresh_list'){await showWorlds();return setStatus(t('The cloud version changed. Open it again.','云端有更新，请重新打开。'));}
        await adapter.openLocal(r.id||meta.id);
      }),button(t('Save a copy','另存副本'),async()=>{
        const r=await sync.pull(meta,{asCopy:true});
        if(r.status==='refresh_list'){await showWorlds();return setStatus(t('The cloud version changed. Try again.','云端有更新，请再试一次。'));}
        await adapter.openLocal(r.id);
      }));
      list.append(item);
    }
    details.append(list);
    options.flush?.();
  }
  Promise.resolve(options.state || api.session()).then(r=>{
    if(closed||userActed)return;
    if(r.authenticated)return showWorlds();
    showLogin();setStatus(t('Sign in to sync your worlds.','登录后可同步自己的世界。'));
  }).catch(e=>{
    // Offline or a broken proxy: still offer the form so the user can retry.
    error(e);
    if(!closed&&!userActed)showLogin();
  });
  const unsubscribe=options.subscribe?.(result=>{
    if (closed || !authenticated) return;
    if (result.error) return error(result.error);
    if (result.status==='saved') setStatus(t('World synced.','世界已同步。'));
    if (result.status==='conflict') setStatus(t('Both devices changed this world. Local progress kept.','两台设备都改了这个世界，本机进度未覆盖。'));
    if (result.status==='sign_in_required') {showLogin();setStatus(t('Sign-in expired.','登录已过期。'));}
  });
  return () => {
    closed=true;
    unsubscribe?.();
    root.remove();
  };
}
