import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import {createFluidContext, startFluid as solve} from "./fluid";
import {windPipeline,copyWindSpeciesBand} from "./wind-pipeline.mjs";

const params=new URLSearchParams(location.search);
const mode=params.get("wind");
const bandPreview=params.get("speciesBand")==="1";
const ios=/^(iPad|iPhone|iPod)( Simulator)?$/.test(navigator.platform) ||
  (navigator.userAgent.includes("Mac") && "ontouchend" in document);
const layer=()=>document.getElementById("fluid-canvas");

// Check GPU support before opening a world or migrating any drafts. Only
// replace the visible canvas after both the driver and solver are ready.
export async function prepareFluid() {
  const workerMode=!mode || ["worker","worker-packed-clamp","worker-scalar","worker-full","worker-rows","worker-split","worker-separate","worker-rgba","worker-unpaired","worker-aligned","worker-staggered","worker-wide-burns","worker-wide-cells","worker-triangle","worker-repeat-uniforms","worker-linear"].includes(mode);
  if(workerMode && !ios && window.Worker &&
     window.WebGL2RenderingContext && layer().transferControlToOffscreen) {
    let worker;
    try {
      const canvas=layer().cloneNode(false);
      const target=canvas.transferControlToOffscreen();
      worker=new Worker(new URL("./wind.worker.js",import.meta.url));
      await handshake(worker,{type:"probe",canvas:target},[target]);
      return {worker,canvas};
    } catch(error) {
      worker?.terminate();
      console.warn("Falling back to main-thread wind",error);
    }
  }
  return createFluidContext(layer());
}

function handshake(worker,data,transfer=[]) {
  return new Promise((resolve,reject)=>{
    const fail=()=>{clearTimeout(timer);reject(Error("Wind worker unavailable"));};
    const timer=setTimeout(fail,6000);
    worker.onerror=event=>{event.preventDefault();fail();};
    worker.onmessageerror=fail;
    worker.onmessage=event=>{
      if(event.data.type!=="ready")return fail();
      clearTimeout(timer);
      resolve();
    };
    worker.postMessage(data,transfer);
  });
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

export async function connectFluid(universe,context,wake,lost) {
  if(!context.worker)return startFluid({universe,context});
  const {worker,canvas}=context;
  try {
    const grids=views(universe);
    if(mode!=="worker-wide-cells"){
      grids.packSpecies=(target,first)=>{
        // Packing can grow WASM memory. Acquire both views only afterwards.
        const ptr=universe.pack_wind_species();
        const rect=universe.wind_species_rect();
        const buffer=wasm.memory.buffer;
        const source=new Uint8Array(buffer,ptr,grids.width*grids.height);
        const box=first ? [0,0,grids.width,grids.height] : rect ? Array.from(new Uint32Array(buffer,rect,4)) : null;
        if(bandPreview && grids.width===450 && grids.height===450)copyWindSpeciesBand(target,source,grids.width,box,source.length>>>2);
        else target.set(source);
        return box;
      };
    }
    const pipe=windPipeline(grids,(data,transfer=[])=>{
      if(data.type==="step")pipe.onPacket?.(data);
      worker.postMessage(data,transfer);
    },wake,mode!=="worker-wide-burns");
    await handshake(worker,{type:"init",width:grids.width,height:grids.height,mode});
    const fail=()=>{
      worker.terminate();
      lost();
    };
    worker.onerror=event=>{event.preventDefault();fail();};
    worker.onmessageerror=fail;
    worker.onmessage=({data})=>{
      if(data.type!=="result")return fail();
      pipe.onPacket?.(data);
      try {pipe.receive(data);} catch(error) {console.error(error);fail();}
    };
    canvas.dataset.wind="worker";
    layer().replaceWith(canvas);
    pipe.eventDriven=true;
    return withBrush(pipe);
  } catch(error) {
    worker.terminate();
    console.warn("Falling back to main-thread wind",error);
    return startFluid({universe});
  }
}
