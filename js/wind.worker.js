import { createFluidContext, startFluid } from "./fluid";
import { createDeferredWindPack } from "./deferred-wind-pack.mjs";
import { windWorkerSequence } from "./wind-worker-sequence.mjs";

let context,solver,packet,ticket,enqueue;
function probe(canvas) {
  context=createFluidContext(canvas);
  if(!context.isWebGL2)throw Error("Worker requires WebGL2");
  canvas.addEventListener("webglcontextlost",()=>self.postMessage({type:"lost"}));
  self.postMessage({type:"ready"});
}

function packSlot(gl,bytes){
  const channel=new MessageChannel();
  let nextPoll,attempts=0,busy=false;
  channel.port1.onmessage=()=>{const callback=nextPoll;nextPoll=null;callback();};
  const transfer=createDeferredWindPack(gl,bytes,{schedule(callback){
    if(attempts++<3){nextPoll=callback;channel.port2.postMessage(0);}
    else setTimeout(callback,1);
  }});
  if(!transfer)throw Error("Deferred pack buffer allocation failed");
  return {
    free:()=>!busy,
    read(...args){
      attempts=0;
      busy=true;
      return transfer(...args).finally(()=>{busy=false;});
    }
  };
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
  if(mode==="worker-deferred-read" || mode==="worker-overlap-read"){
    const overlap=mode==="worker-overlap-read";
    const slots=Array.from({length:overlap?2:1},()=>packSlot(context.gl,bytes));
    grids.deferPacket=(winds,x,y,w,h,offset,safe,fallback,finish)=>{
      const owner=ticket;
      const slot=slots.find(s=>s.free());
      if(!owner || !slot)throw Error("Wind readback without a free slot");
      owner.safe=safe;
      owner.transfer=slot.read(winds,x,y,w,h,offset,()=>{
        // The synchronous fallback is exact only if a later solve has
        // not touched this framebuffer. Stop instead of returning stale bytes.
        if(owner.overwritten)throw Error("Lost pipelined wind transfer after next solve");
        fallback();
      }).then(()=>{
        // The delayed certificate reads the returned buffer, and onRows
        // writes into the original packet, never the next one.
        packet=owner.data;
        try{finish();}
        finally{packet=null;}
      });
    };
    enqueue=windWorkerSequence({overlap,
      start:work=>handle(work.data,work),
      deliver:work=>emit(work.data,work.overlapping),
      lose(error){
        console.warn("Wind transfer interrupted",error.message);
        self.postMessage({type:"lost"});
      }
    });
  }
  solver=startFluid({context,grids,asynchronous:false,mode});
  self.postMessage({type:"ready"});
}

function emit(data,overlapped){
  if(!data.rows || context.gl.isContextLost())throw Error("Missing wind result");
  const {generation,step,buffer,y,rows,x,cols,source}=data;
  self.postMessage({type:"result",generation,step,buffer,y,rows,x,cols,source,
    ...(overlapped?{overlapped:true}:{})},[buffer]);
}

function handle(data,work=null){
  switch(data.type) {
    case "probe": probe(data.canvas);break;
    case "init": initialize(data);break;
    case "present": solver.present();break;
    case "reset": solver.reset();break;
    case "step": {
      packet=data;
      ticket=work;
      try{
        solver.setWind(data.gesture);
        solver.update(true);
      }finally{packet=ticket=null;}
      if(work?.transfer)return work.transfer;
      emit(data);
      break;
    }
  }
}

self.onmessage=({data})=>{
  if(enqueue)enqueue(data);
  else handle(data);
};
