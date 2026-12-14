import { createFluidContext, startFluid } from "./fluid";
import { createDeferredWindPack } from "./deferred-wind-pack.mjs";

let context,solver,packet,transfer=null;
let asynchronousRead=false,running=false;
const queue=[];

function probe(canvas) {
  context=createFluidContext(canvas);
  if(!context.isWebGL2)throw Error("Worker requires WebGL2");
  canvas.addEventListener("webglcontextlost",()=>self.postMessage({type:"lost"}));
  self.postMessage({type:"ready"});
}

function initialize({width,height,mode}) {
  if(context.gl.isContextLost())throw Error("Worker lost WebGL2");
  const bytes=width*height*4;
  // Reuse the input grid for output only after texSubImage2D has consumed
  // it. Gradient subtraction reads the texture, never the input array.
  const cells=()=>new Uint8Array(packet.buffer,0,bytes);
  const grids={
    width,height,cells,winds:cells,
    speciesBox:mode==="worker-wide-cells" ? null : ()=>packet.cellBox,
    burns:()=>new Uint8Array(packet.buffer,bytes),
    source:()=>packet.source,
    onRows(y,rows,x,cols){Object.assign(packet,{y,rows,x,cols});},
    calm(){}
  };
  if(mode==="worker-deferred-read"){
    const channel=new MessageChannel();
    let nextPoll,attempts=0;
    channel.port1.onmessage=()=>{const callback=nextPoll;nextPoll=null;callback();};
    const capture=createDeferredWindPack(context.gl,bytes,{schedule(callback){
      if(attempts++<3){nextPoll=callback;channel.port2.postMessage(0);}
      else setTimeout(callback,1);
    }});
    if(!capture)throw Error("Deferred pack buffer allocation failed");
    asynchronousRead=true;
    grids.deferPacket=(winds,x,y,w,h,offset,fallback,finish)=>{
      attempts=0;
      transfer=capture(winds,x,y,w,h,offset,fallback).then(finish);
    };
  }
  solver=startFluid({context,grids,asynchronous:false,mode});
  self.postMessage({type:"ready"});
}

function emit(data){
  packet=null;
  // A lost context or a skipped solve must never return input cells
  // as wind. Only a completed readback sets the packet's row count.
  if(!data.rows || context.gl.isContextLost())throw Error("Missing wind result");
  const {generation,step,buffer,y,rows,x,cols,source}=data;
  self.postMessage({type:"result",generation,step,buffer,y,rows,x,cols,source},[buffer]);
}

function handle(data){
  switch(data.type) {
    case "probe": probe(data.canvas);break;
    case "init": initialize(data);break;
    case "present": solver.present();break;
    case "reset": solver.reset();break;
    case "step": {
      packet=data;
      solver.setWind(data.gesture);
      solver.update(true);
      if(transfer){
        const done=transfer;
        transfer=null;
        return done.then(()=>emit(data));
      }
      emit(data);
      break;
    }
  }
}

async function drain(data){
  running=true;
  try{
    while(data){
      const pending=handle(data);
      if(pending)await pending;
      data=queue.shift();
    }
  }catch(error){
    queue.length=0;
    packet=null;
    self.postMessage({type:"lost"});
  }finally{running=false;}
}

self.onmessage=({data})=>{
  if(!asynchronousRead){handle(data);return;}
  // Keep framebuffer and source state pinned to the packet until delivery.
  // Further solves, resets and presents are processed in arrival order.
  if(running)queue.push(data);
  else void drain(data);
};
