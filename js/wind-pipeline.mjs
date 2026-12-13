// Only the worker waits for readPixels. CPU step k+1 uses the wind from
// solve k-1, exactly as in the WebGL2 pixel pack buffer path. Results that
// arrive early wait here, never in WASM. No world memory leaves this thread.
export function windPipeline(grids, send, wake) {
  const bytes=grids.width*grids.height*4;
  const stride=grids.width*4;
  const pool=Array.from({length:2},()=>({buffer:new ArrayBuffer(2*bytes)}));
  let epoch=0, issued=0, applied=0;
  let held=null, gesture=null, active=false, calm=false, dirty=false;

  function apply(packet) {
    // WASM can grow while the worker runs or while a result is held.
    const {buffer,y=0,rows=grids.height}=packet;
    if(!Number.isInteger(y) || !Number.isInteger(rows) || y<0 || rows<1 || y+rows>grids.height)
      throw Error("Invalid wind rows");
    const out=grids.winds();
    const {x,cols}=packet;
    if(cols===undefined && x===undefined){
      out.set(new Uint8Array(buffer,y*stride,rows*stride),y*stride);
    } else {
      if(!Number.isInteger(x) || !Number.isInteger(cols) || x<0 || cols<1 || x+cols>grids.width)
        throw Error("Invalid wind columns");
      // Apply only the valid pixels. Outside the union of old and new
      // support the last delivered bytes remain correct, even on shrink.
      for(let row=0;row<rows;row++){
        out.set(new Uint8Array(buffer,4*row*cols,4*cols),(y+row)*stride+4*x);
      }
    }
    pool.push(packet);
    applied++;
  }

  function receive(packet) {
    const {generation,step,buffer}=packet;
    if(generation!==epoch) {
      pool.push(packet);
    } else {
      if(step!==applied+1 || step>issued || held || buffer.byteLength!==2*bytes)
        throw Error("Unexpected wind result");
      if(step===issued)held=packet;
      else apply(packet);
    }
    wake();
  }

  function ready(fast=false) {
    // When not pipelining, wait for k before admitting k+1. Manual
    // clicks therefore cannot build up an unbounded queue of work.
    if(held)return true;
    if(!pool.length)return false;
    return issued===applied || (fast && active && issued===applied+1);
  }

  function update() {
    const source=grids.source();
    if(source || gesture)active=true;
    if(held) {
      apply(held);
      held=null;
      if(!active) {
        grids.calm();
        calm=true;
      }
    }
    if(!active && calm)return;
    if(!pool.length || issued-applied>=2)throw Error("Wind queue full");
    const {buffer,source:prior}=pool.pop();
    const cells=new Uint8Array(buffer,0,bytes);
    const burns=new Uint8Array(buffer,bytes);
    cells.set(grids.cells());
    // Each of the two packets owns a different previous burn footprint.
    // Replace the union of its old and new rows with current WASM data.
    if(source || prior) {
      const top=Math.min(source?.[1]??grids.height,prior?.[1]??grids.height);
      const end=Math.max(source?.[3]??0,prior?.[3]??0);
      if(source)burns.set(grids.burns().subarray(top*stride,end*stride),top*stride);
      else burns.fill(0,top*stride,end*stride);
    }
    send({type:"step",generation:epoch,step:++issued,buffer,
      source:source && Array.from(source),gesture},[buffer]);
    gesture=null;
    dirty=true;
  }

  function reset() {
    epoch++;
    if(held)pool.push(held);
    held=gesture=null;
    active=calm=dirty=false;
    issued=applied=0;
    send({type:"reset"});
  }
  function present() {
    if(!dirty)return;
    dirty=false;
    send({type:"present"});
  }
  return {ready,update,receive,reset,present,setWind(value){gesture=value;}};
}
