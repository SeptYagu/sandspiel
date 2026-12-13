import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import {createFluidContext, startFluid as solve} from "./fluid";
import {windPipeline} from "./wind-pipeline.mjs";

const mode=new URLSearchParams(location.search).get("wind");
const ios=/^(iPad|iPhone|iPod)( Simulator)?$/.test(navigator.platform) ||
  (navigator.userAgent.includes("Mac") && "ontouchend" in document);
const layer=()=>document.getElementById("fluid-canvas");

export function prepareFluid() {
  if(mode==="worker" && !ios && window.Worker && layer().transferControlToOffscreen)return null;
  return createFluidContext(layer());
}

function views(u) {
  const width=u.width(), height=u.height(), bytes=width*height*4;
  const view=ptr=>new Uint8Array(wasm.memory.buffer,ptr,bytes);
  return {
    width,height,
    cells:()=>view(u.cells()), burns:()=>view(u.burns()), winds:()=>view(u.winds()),
    source(){
      const ptr=u.fluid_source_bounds();
      return ptr ? new Uint32Array(wasm.memory.buffer,ptr,4) : null;
    },
    calm:()=>u.confirm_calm_wind()
  };
}

function withBrush(fluid) {
  const set=fluid.setWind;
  fluid.setWind=g=>set(g && {...g,size:window.UI.state.size});
  return fluid;
}

export function startFluid({universe,context=createFluidContext(layer())}) {
  return withBrush(solve({context,grids:views(universe),mode,
    asynchronous:context.isWebGL2 && !ios}));
}

// Transfer a detached canvas. A failed worker initialization cannot leave
// the visible canvas unusable for the conventional WebGL fallback.
export async function connectFluid(universe,context,wake,lost) {
  if(context)return startFluid({universe,context});
  let worker, timer, connected=false;
  try {
    const grids=views(universe);
    const canvas=layer().cloneNode(false);
    canvas.width=grids.width;
    canvas.height=grids.height;
    const target=canvas.transferControlToOffscreen();
    worker=new Worker(new URL("./wind.worker.js",import.meta.url));
    const pipe=windPipeline(grids,(data,transfer=[])=>worker.postMessage(data,transfer),wake);
    await new Promise((resolve,reject)=>{
      const fail=()=>{
        if(!connected)reject(Error("Wind worker unavailable"));
        else {
          worker.terminate();
          lost();
        }
      };
      timer=setTimeout(fail,6000);
      worker.onerror=event=>{event.preventDefault();fail();};
      worker.onmessageerror=fail;
      worker.onmessage=({data})=>{
        if(data.type==="ready")resolve();
        else if(data.type==="result") {
          try {pipe.receive(data);} catch(error) {console.error(error);fail();}
        } else fail();
      };
      worker.postMessage({type:"init",canvas:target},[target]);
    });
    canvas.dataset.wind="worker";
    layer().replaceWith(canvas);
    connected=true;
    pipe.eventDriven=true;
    return withBrush(pipe);
  } catch(error) {
    worker?.terminate();
    console.warn("Falling back to main-thread wind",error);
    return startFluid({universe});
  } finally {
    clearTimeout(timer);
  }
}
