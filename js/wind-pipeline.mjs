// World y runs along texture x. Inputs use exclusive upper bounds.
// A reused target needs both its previous footprint and the new one.
export function sourceBox(current,previous) {
  if(!current && !previous)return null;
  const a=current || previous,b=previous || current;
  const x=Math.min(a[0],b[0]), y=Math.min(a[1],b[1]);
  return [x,y,Math.max(a[2],b[2])-x,Math.max(a[3],b[3])-y];
}

// Use 32-bit copies for thin strips without allocating a view per row.
// Keep native bulk copies for broad sources and short runs.
export function copySources(target,source,width,box,narrow) {
  const [x,y,cols,rows]=box;
  const start=y*width+(narrow?x:0);
  const end=narrow ? start+(rows-1)*width+cols : (y+rows)*width;
  if(narrow && rows>=4 && cols<=width/8 && !(target.byteOffset%4) && (!source || !(source.byteOffset%4))){
    const out=new Uint32Array(target.buffer,target.byteOffset,target.byteLength/4);
    const input=source && new Uint32Array(source.buffer,source.byteOffset,source.byteLength/4);
    for(let left=start;left<end;left+=width){
      const right=left+cols;
      if(input){
        for(let i=left;i<right;i++)out[i]=input[i];
      } else out.fill(0,left,right);
    }
  } else if(source)target.set(source.subarray(4*start,4*end),4*start);
  else target.fill(0,4*start,4*end);
}

// The worker reads only the R8 rectangle and its original row stride.
export function copyWindSpeciesBand(target,source,width,box,maxSpan=Infinity) {
  if(!box){
    if(maxSpan===Infinity)return 0;
    target.set(source);
    return source.length;
  }
  const [x,y,cols,rows]=box;
  const start=y*width+x, end=start+(rows-1)*width+cols;
  if(end-start>maxSpan || (start===0 && end===source.length)){
    target.set(source);
    return source.length;
  }
  target.set(source.subarray(start,end),start);
  return end-start;
}

// Only the worker waits for readPixels. CPU step k+1 uses the wind from
// solve k-1, exactly as in the WebGL2 pixel pack buffer path. Results that
// arrive early wait here, never in WASM. No world memory leaves this thread.
export function windPipeline(grids, send, wake, narrow=true) {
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
    // Copy the bounds before a lazy WASM allocation can detach them.
    const bounds=source && Array.from(source);
    let cellBox;
    if(grids.packSpecies)cellBox=grids.packSpecies(cells,issued===0);
    else cells.set(grids.cells());
    // Each of the two packets owns a different previous burn footprint.
    // Replace the union of its old and new bounds with current WASM data.
    if(bounds || prior) {
      copySources(burns,bounds && grids.burns(),grids.width,sourceBox(bounds,prior),narrow);
    }
    send({type:"step",generation:epoch,step:++issued,buffer,
      source:bounds,cellBox,gesture},[buffer]);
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
