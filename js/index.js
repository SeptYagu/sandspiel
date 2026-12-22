import { community, selfHosted } from "./hosting";
import { boot } from "./boot";
import { hasClassicDraft, installDraft } from "./draft";
import { startCloudSync } from "./cloud-save";
import { prepareWorld, attachWorld, markWorldChanged } from "./worlds";
import { sampleEcology, rewindObservation, clearObservation, observationHistory, restoreObservationRows, DAY_TICKS, validTicks } from "./ecology";
import { createDataOverlay } from "./dataOverlay";
import { makeFrameStepper, makePlaybackBatch, makePresentationClock } from "./simulation-speed.mjs";

const SPEED_KEY="sandspiel-simulation-speed";
function storedSpeed(){try{return Number(localStorage.getItem(SPEED_KEY)||"1");}catch{return 1;}}
const frameStepper=makeFrameStepper(storedSpeed());
function getSimulationSpeed(){return frameStepper.speed;}
export function simulationRate(){return frameStepper.rate;}
let cancelBatch=()=>{};
let manualSteps=0;
let profiler;
let oneDayTarget=null;

function endOneDay(result){
  if(oneDayTarget===null)return false;
  const target=oneDayTarget;
  const tick=universe.simulation_ticks();
  oneDayTarget=null;
  window.UI?.setState({oneDayTarget:null,oneDayResult:{result,tick,target}});
  return true;
}

export function startOneDay(){
  const ui=window.UI;
  if(!ui || !universe || isBench || recovering || document.hidden || !window.paused ||
      ui.state.worldMenuOpen || ui.state.submissionMenuOpen || oneDayTarget!==null)return false;
  const tick=universe.simulation_ticks(), target=tick+DAY_TICKS;
  if(!validTicks(tick)||!validTicks(target)){
    ui.setState({oneDayResult:{result:"range"}});
    return false;
  }
  oneDayTarget=target;
  ui.setState({oneDayTarget:target,oneDayResult:null});
  ui.play();
  return true;
}

export function cancelOneDay(){
  if(!endOneDay("cancelled"))return false;
  window.UI?.pause();
  return true;
}

export function resetPlaybackClock(preserveOneDay=false){
  if(!preserveOneDay && !endOneDay("cancelled") && window.UI?.state.oneDayResult)
    window.UI.setState({oneDayResult:null});
  profiler?.cancel();
  manualSteps=0;
  cancelBatch();
  frameStepper.reset();
  fps.reset();
}
document.addEventListener("visibilitychange",()=>resetPlaybackClock(true));
function setSimulationSpeed(value){
  profiler?.cancel();
  cancelBatch();
  fps.reset();
  const speed=frameStepper.set(value);
  try{localStorage.setItem(SPEED_KEY,String(speed));}catch{}
  return speed;
}

if (!selfHosted) {
  const { Sentry, Integrations, WasmIntegration }=community;
  Sentry.init({
    dsn: "https://4bf8c3ab764f40569d573fc4021efe40@o40136.ingest.sentry.io/1331284",

    // Alternatively, use `process.env.npm_package_version` for a dynamic release version
    // if your build tool supports it.
    integrations: [new Integrations.BrowserTracing(), new WasmIntegration()],

    // Set tracesSampleRate to 1.0 to capture 100%
    // of transactions for performance monitoring.
    // We recommend adjusting this value in production
    tracesSampleRate: 0.01,
  });
}

import { Universe } from "../crate/pkg";

import { startWebGL } from "./render";
import { fps } from "./fps";
import { installInput } from "./paint";
import { mountApp } from "./app";
import { prepareFluid, connectFluid } from "./fluid-client";
import { showRecovery } from "./recovery";
import {} from "./layout";

const isBench = window.location.pathname === "/bench";
if (window.safari) {
  history.pushState(null, null, location.href);
  window.onpopstate = function (event) {
    history.go(1);
  };
}

function mobileAndTabletcheck() {
  var check = false;
  (function (a) {
    if (
      /(android|bb\d+|meego).+mobile|avantgo|bada\/|blackberry|blazer|compal|elaine|fennec|hiptop|iemobile|ip(hone|od)|iris|kindle|lge |maemo|midp|mmp|mobile.+firefox|netfront|opera m(ob|in)i|palm( os)?|phone|p(ixi|re)\/|plucker|pocket|psp|series(4|6)0|symbian|treo|up\.(browser|link)|vodafone|wap|windows ce|xda|xiino|android|ipad|playbook|silk/i.test(
        a
      ) ||
      /1207|6310|6590|3gso|4thp|50[1-6]i|770s|802s|a wa|abac|ac(er|oo|s\-)|ai(ko|rn)|al(av|ca|co)|amoi|an(ex|ny|yw)|aptu|ar(ch|go)|as(te|us)|attw|au(di|\-m|r |s )|avan|be(ck|ll|nq)|bi(lb|rd)|bl(ac|az)|br(e|v)w|bumb|bw\-(n|u)|c55\/|capi|ccwa|cdm\-|cell|chtm|cldc|cmd\-|co(mp|nd)|craw|da(it|ll|ng)|dbte|dc\-s|devi|dica|dmob|do(c|p)o|ds(12|\-d)|el(49|ai)|em(l2|ul)|er(ic|k0)|esl8|ez([4-7]0|os|wa|ze)|fetc|fly(\-|_)|g1 u|g560|gene|gf\-5|g\-mo|go(\.w|od)|gr(ad|un)|haie|hcit|hd\-(m|p|t)|hei\-|hi(pt|ta)|hp( i|ip)|hs\-c|ht(c(\-| |_|a|g|p|s|t)|tp)|hu(aw|tc)|i\-(20|go|ma)|i230|iac( |\-|\/)|ibro|idea|ig01|ikom|im1k|inno|ipaq|iris|ja(t|v)a|jbro|jemu|jigs|kddi|keji|kgt( |\/)|klon|kpt |kwc\-|kyo(c|k)|le(no|xi)|lg( g|\/(k|l|u)|50|54|\-[a-w])|libw|lynx|m1\-w|m3ga|m50\/|ma(te|ui|xo)|mc(01|21|ca)|m\-cr|me(rc|ri)|mi(o8|oa|ts)|mmef|mo(01|02|bi|de|do|t(\-| |o|v)|zz)|mt(50|p1|v )|mwbp|mywa|n10[0-2]|n20[2-3]|n30(0|2)|n50(0|2|5)|n7(0(0|1)|10)|ne((c|m)\-|on|tf|wf|wg|wt)|nok(6|i)|nzph|o2im|op(ti|wv)|oran|owg1|p800|pan(a|d|t)|pdxg|pg(13|\-([1-8]|c))|phil|pire|pl(ay|uc)|pn\-2|po(ck|rt|se)|prox|psio|pt\-g|qa\-a|qc(07|12|21|32|60|\-[2-7]|i\-)|qtek|r380|r600|raks|rim9|ro(ve|zo)|s55\/|sa(ge|ma|mm|ms|ny|va)|sc(01|h\-|oo|p\-)|sdk\/|se(c(\-|0|1)|47|mc|nd|ri)|sgh\-|shar|sie(\-|m)|sk\-0|sl(45|id)|sm(al|ar|b3|it|t5)|so(ft|ny)|sp(01|h\-|v\-|v )|sy(01|mb)|t2(18|50)|t6(00|10|18)|ta(gt|lk)|tcl\-|tdg\-|tel(i|m)|tim\-|t\-mo|to(pl|sh)|ts(70|m\-|m3|m5)|tx\-9|up(\.b|g1|si)|utst|v400|v750|veri|vi(rg|te)|vk(40|5[0-3]|\-v)|vm40|voda|vulc|vx(52|53|60|61|70|80|81|83|85|98)|w3c(\-| )|webc|whit|wi(g |nc|nw)|wmlb|wonu|x700|yas\-|your|zeto|zte\-/i.test(
        a.substr(0, 4)
      )
    )
      check = true;
  })(navigator.userAgent || navigator.vendor || window.opera);
  return check;
}

if (mobileAndTabletcheck()) {
  window.onbeforeunload = function () {
    return true;
  };
}

if (!selfHosted && "serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    navigator.serviceWorker
      .register("/service-worker.js")
      .then((registration) => {
        console.log("SW registered: ", registration);
        fetch("index.html"); // refresh cache (?)
      })
      .catch((registrationError) => {
        console.log("SW registration failed: ", registrationError);
      });
  });
}

let universe, width, height, fluid, drawSand;
let dataRevision = 0;
let waterEditEpoch = 0;
export const getWaterEditEpoch = () => waterEditEpoch;
export const getObservationRevision = () => dataRevision;
let edited = true;
function markDataChanged() {
  waterEditEpoch++;
  edited = true;
  recordChange();
}
function recordChange() {
  dataRevision++;
  markWorldChanged();
}
const canvas = document.getElementById("sand-canvas");

let recovering=false;
function recoverGraphics(lost) {
  if(recovering)return;
  recovering=true;
  window.stopboot=true;
  resetPlaybackClock();
  window.UI?.pause();
  window.UI?.camera?.cancel();
  window.paused=true;
  cancelAnimationFrame(window.animationId);
  showRecovery(lost);
}
async function initialize() {
  const context=isBench ? null : await prepareFluid();
  let batch;
  if(!isBench) {
    for(const layer of [canvas,document.getElementById("fluid-canvas")]){
      layer.addEventListener("webglcontextlost",e=>{
        e.preventDefault();
        recoverGraphics(true);
      });
    }
  }
  const requestedSize = Number(new URLSearchParams(window.location.search).get("size"));
  const legacyRoute = isBench || Boolean(window.location.hash) || window.location.pathname !== "/";
  const prepared = legacyRoute ? null : await prepareWorld(requestedSize);
  if(recovering)return;
  const n = prepared?.size || (requestedSize === 300 || requestedSize === 450 ? requestedSize : (legacyRoute || hasClassicDraft() ? 300 : 450));
  universe = isBench && window.u ? window.u : Universe.new(n, n);
  const memoryGiB=Number(navigator.deviceMemory)||0;
  universe.set_undo_budget_mib(memoryGiB>=8 ? 64 : memoryGiB>=4 ? 32 : 16);
  width = universe.width();
  height = universe.height();
  canvas.height = height * Math.ceil(window.devicePixelRatio);
  canvas.width = width * Math.ceil(window.devicePixelRatio);

  if (!isBench) {
    fluid = await connectFluid(universe,context,()=>batch?.wake(),()=>recoverGraphics(true));
    if(recovering)return;
    drawSand = startWebGL({ canvas, universe });
  } else {
    fluid = window.f;
    drawSand = window.r;
  }
  window.u = universe;
  const restored = !isBench && (prepared ? attachWorld(universe, prepared) : installDraft(universe));
  if (prepared && !isBench) startCloudSync();
  // Mount after the saved world is loaded so the controls reflect its state.
  mountApp();
  if (!isBench) {
    const seconds=Number(new URLSearchParams(location.search).get("profile"));
    if(seconds===60 || seconds===900){
      import("./device-profile").then(({installProfile})=>{
        profiler=installProfile(seconds,universe,fluid,frameStepper);
      }).catch(error=>console.warn("Device profile unavailable",error));
    }
    installInput(canvas,universe,fluid,markDataChanged,checkpoint,stamp=>profiler?.paint(stamp));
  }
  document.getElementById("world-stage").addEventListener("touchmove", e => {
    if (e.cancelable) e.preventDefault();
  });
  const drawData = !isBench ? createDataOverlay(universe, canvas) : null;
  let drawnRevision = -1;
  let displayedLayer;
  const shouldPresent=makePresentationClock();
  batch=makePlaybackBatch(frameStepper,{
    eventDriven:fluid.eventDriven,
    excludeWorkerWait:new URLSearchParams(location.search).get("batch")!=="wall",
    running:()=>!window.paused && !document.hidden,
    ready:fast=>fluid.ready(fast),
    tick:advanceSimulation,
  });
  cancelBatch=batch.cancel;
  const renderLoop = (time=performance.now()) => {
    const batchSpeed=batch.start();
    if (manualSteps) runManualStep();
    const layer=window.UI?.state.dataLayer;
    const urgent=edited || window.paused || isBench || layer!==displayedLayer || window.UI?.spotPending;
    const dirty=drawnRevision!==dataRevision || isBench;
    const defer=dirty && !shouldPresent(time,batchSpeed,frameStepper.behind,urgent);
    if(!window.paused && !document.hidden)fps.render(time,dirty && !defer);
    if(defer){
      profiler?.frame(false);
      window.animationId=requestAnimationFrame(renderLoop);
      return;
    }
    edited=false;
    displayedLayer=layer;
    fluid.present();
    if (window.UI?.spotPoint && !window.UI.state.panMode &&
        (window.UI.spotRevision !== dataRevision || window.UI.spotPending) &&
        performance.now()-window.UI.spotStamp>=250) {
      window.UI.spotRevision=dataRevision;
      window.UI.spotStamp=performance.now();
      window.UI.reportSpot();
    }
    if (dirty) {
      drawSand();
      drawnRevision = dataRevision;
    }
    if(drawData && window.UI) drawData(window.UI.state.dataLayer, performance.now(), dataRevision, report => window.UI.setState({dataSummary: report}), window.paused);
    profiler?.frame(dirty);
    window.animationId = requestAnimationFrame(renderLoop);
  };
  renderLoop();
  if (!isBench && !restored) boot(width, height, markDataChanged);
}
initialize().catch(error => {
  console.error("Game initialization failed", error);
  recoverGraphics(false);
});

// Rapid clicks on a paused world must respect the same GPU dependency as
// playback. Consume at most one waiting click per render and never carry a
// request across reset, undo, resume, visibility change or context loss.
function stepSimulation() {
  if(!window.paused || document.hidden || recovering)return;
  manualSteps++;
  runManualStep();
}

function runManualStep() {
  if (!fluid.ready()) return;
  manualSteps--;
  advanceSimulation();
}

function advanceSimulation() {
  universe.tick();
  recordChange();
  fluid.update(true);
  if(!isBench)sampleEcology(universe);
  if(oneDayTarget!==null){
    const tick=universe.simulation_ticks();
    if(tick>=oneDayTarget){
      endOneDay(tick===oneDayTarget?"reached":"cancelled");
      // Last simulation step and its ordinary wind update already happened.
      window.UI?.pause();
    }
  }
}

function reset() {
  resetPlaybackClock();
  universe.reset();
  fluid.reset();
  // Imports may update cells synchronously after this reset.
  markDataChanged();
}

// Graph checkpoints are bounded by the same 50 IDs as the shared edit
// history. Keep up to 240 eight-integer rows in compact arrays.
const graphHistory=new Map();
function rememberGraph(id,rows) {
  if(id)graphHistory.set(id,Uint32Array.from(rows.flat()));
}
export function syncEditHistory() {
  for(const key of graphHistory.keys()){
    if(!universe.has_edit_checkpoint(key))graphHistory.delete(key);
  }
  const ui=window.UI,undoReady=universe.undo_depth()>0,redoReady=universe.redo_depth()>0;
  if(ui && (!!ui.state.undoReady!==undoReady || !!ui.state.redoReady!==redoReady))ui.setState({undoReady,redoReady});
}
function checkpoint() {
  const id=universe.push_undo();
  // Rewinding the clock cannot recover samples compacted after this edit.
  // Save them for ordinary strokes as well as for clearing the whole canvas.
  if(id)rememberGraph(id,observationHistory());
  syncEditHistory();
  return id;
}
function clearCanvas() {
  window.UI?.camera?.cancelLine?.();
  if (!universe) return;
  checkpoint();
  reset();
  clearObservation(universe);
}

function moveEditHistory(forward) {
  window.UI?.camera?.cancelLine?.();
  if(!universe || !(forward?universe.redo_depth():universe.undo_depth()))return false;
  const before=observationHistory();
  const id=forward?universe.redo_edit_checkpoint():universe.undo_edit_checkpoint();
  if(!id)return false;
  rememberGraph(forward?universe.top_undo_checkpoint():universe.top_redo_checkpoint(),before);
  resetPlaybackClock();
  // The engine owns the restored tick, thermal phase and random state.
  // GPU fluid history was never a part of the edit checkpoint.
  fluid.reset();
  const saved=graphHistory.get(id);
  if(saved){
    const rows=[];
    for(let i=0;i<saved.length;i+=8)rows.push(Array.from(saved.subarray(i,i+8)));
    restoreObservationRows(universe,rows);
    sampleEcology(universe,true);
  }else rewindObservation(universe);
  graphHistory.delete(id);
  syncEditHistory();
  markDataChanged();
  return true;
}
function undo(){return moveEditHistory(false);}
function redo(){return moveEditHistory(true);}

document.addEventListener("keydown", function (event) {
  // The world manager is modal: do not change the canvas behind it.
  // Returning leaves the input field’s native Undo/Redo behavior alone.
  if (window.UI?.state.worldMenuOpen || event.isComposing) return;
  if (event.defaultPrevented || !(event.ctrlKey || event.metaKey) || event.altKey) return;
  if (event.target?.isContentEditable ||
      event.target?.closest?.("input, textarea, select, [contenteditable]:not([contenteditable=false])")) return;
  const key=event.key.toLowerCase();
  if ((key==="z" && event.shiftKey) || (key==="y" && !event.shiftKey)) {
    if (redo())event.preventDefault();
  } else if (key==="z" && undo()) event.preventDefault();
});

document.addEventListener("paste", function (event) {
  if (event.defaultPrevented || event.target?.isContentEditable ||
      event.target?.closest?.("input,textarea,select,[role=textbox],[role=dialog]") ||
      !window.UI || window.UI.state.worldMenuOpen || location.hash || location.pathname !== "/") return;
  const text = event.clipboardData?.getData("text/plain");
  if (text && /<svg[\s>]/i.test(text)) {
    event.preventDefault();
    window.UI.loadSVG(text);
  }
});

if (!selfHosted && window.adsbygoogle) window.adsbygoogle.push({});
export { canvas, width, height, universe, reset, clearCanvas, undo, redo, stepSimulation, markDataChanged, getSimulationSpeed, setSimulationSpeed };
