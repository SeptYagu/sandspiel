// Only the worker waits for readPixels. CPU step k+1 uses the wind from
// solve k-1, exactly as in the WebGL2 pixel pack buffer path. Results that
// arrive early wait here, never in WASM. No world memory leaves this thread.
export function windPipeline(grids, send, wake) {
  const bytes=grids.width*grids.height*4;
  const pool=[new ArrayBuffer(2*bytes),new ArrayBuffer(2*bytes)];
  let epoch=0, issued=0, applied=0;
  let held=null, gesture=null, active=false, calm=false, dirty=false;

  function apply(buffer) {
    // WASM can grow while the worker runs or while a result is held.
    grids.winds().set(new Uint8Array(buffer,0,bytes));
    pool.push(buffer);
    applied++;
  }

  function receive({generation,step,buffer}) {
    if(generation!==epoch) {
      pool.push(buffer);
    } else {
      if(step!==applied+1 || step>issued || held || buffer.byteLength!==2*bytes)
        throw Error("Unexpected wind result");
      if(step===issued)held=buffer;
      else apply(buffer);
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
    const buffer=pool.pop();
    const cells=new Uint8Array(buffer,0,bytes);
    const burns=new Uint8Array(buffer,bytes);
    cells.set(grids.cells());
    // A dense upload can follow a partial solve. Keep all unmodified
    // burn bytes zero even when the worker reuses a different packet.
    if(source)burns.set(grids.burns());
    else burns.fill(0);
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
