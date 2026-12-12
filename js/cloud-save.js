import { mountCloudPanel } from "../deploy/private-cloud-save/cloud-panel.mjs";
import { makeSaveApi, makeCloudSync } from "../deploy/private-cloud-save/cloud-sync.mjs";
import { cloudAdapter, setCloudCheckpointSupport } from "./worlds";

// One queue for the document, including manual transfers. Only explicitly
// linked worlds can schedule writes. The menu is just a view of this queue.
const api = makeSaveApi();
const sync = makeCloudSync(api, cloudAdapter);
let timer, running, started, requested;
const listeners = new Set();
function report(result) {
  for (const fn of listeners) fn(result);
}
async function session() {
  const state=await api.session();
  if (typeof state?.authenticated !== "boolean") throw Error("No save service");
  setCloudCheckpointSupport(state.checkpoint);
  return state;
}
export async function cloudAvailable() {
  try { return await session(); }
  catch { return null; }
}

function schedule(id) {
  if (timer || !cloudAdapter.getLink(id)) return;
  timer=setTimeout(() => { timer=null; flush(); },30000);
}
function flush() {
  if (navigator.onLine===false) return;
  if (running) { requested=true; return running; }
  running=(async()=>{
    const ids=await cloudAdapter.pendingIds();
    if (!ids.length || !(await session()).authenticated) return;
    for (const id of ids) {
      try {
        const result=await sync.syncChanged(id);
        report(result);
        if (result.status==="sign_in_required") break;
      } catch (error) { report({error}); }
    }
  })().catch(error=>report({error})).finally(()=>{
    running=null;
    if (requested) { requested=false; flush(); }
  });
  return running;
}
export function startCloudSync() {
  if (started) return;
  started=true;
  cloudAdapter.onLocalSave(schedule);
  window.addEventListener("online",flush);
  flush();
}
export function mountCloud(host, language, state) {
  const subscribe=fn=>{listeners.add(fn);return ()=>listeners.delete(fn);};
  return mountCloudPanel(host,cloudAdapter,{api,sync,language,state,subscribe,flush});
}
