import { createFluidContext, startFluid } from "./fluid";

let context,solver,packet;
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
  solver=startFluid({context,grids,asynchronous:false,mode});
  self.postMessage({type:"ready"});
}

self.onmessage=({data})=>{
  switch(data.type) {
    case "probe": probe(data.canvas);break;
    case "init": initialize(data);break;
    case "present": solver.present();break;
    case "reset": solver.reset();break;
    case "step": {
      packet=data;
      solver.setWind(data.gesture);
      solver.update(true);
      packet=null;
      // A lost context or a skipped solve must never return input cells
      // as wind. Only a completed readback sets the packet's row count.
      if(!data.rows || context.gl.isContextLost())throw Error("Missing wind result");
      const {generation,step,buffer,y,rows,x,cols,source}=data;
      self.postMessage({type:"result",generation,step,buffer,y,rows,x,cols,source},[buffer]);
      break;
    }
  }
};
