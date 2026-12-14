// The solver produces RGBA8 wind bytes in the currently bound framebuffer.
// Keep at most one outstanding GPU transfer, without blocking the normal path.
export function createWindReadback(gl, width, height, asynchronous, deliver, bindOutput, onRows, rowsOnly=false, deferPacket=null) {
  const pack = gl.PIXEL_PACK_BUFFER;
  let buffer = asynchronous ? gl.createBuffer() : null;
  let fence = null;
  let flushed = false;
  let readyForCopy = false;
  let pending = null;
  let region = null;
  let seeded = false;
  let delayed = false;
  const keepLag = !!buffer && !!bindOutput;
  if (buffer) {
    gl.bindBuffer(pack, buffer);
    gl.bufferData(pack, width * height * 4, gl.STREAM_READ);
  }

  const read = destination =>
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, destination);

  // The first capture always initializes the entire PBO. Subsequent
  // boxes include both the old and current support, so untouched gaps
  // retain the GPU's actual neutral bytes, including driver rounding.
  function capture(box) {
    region = seeded && box ? box : null;
    if (!region) {
      read(0);
      return;
    }
    const [x,y,w,h] = region;
    gl.pixelStorei(gl.PACK_ROW_LENGTH,width);
    try {
      gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,4*(y*width+x));
    } finally {
      gl.pixelStorei(gl.PACK_ROW_LENGTH,0);
    }
  }

  const useSynchronousRead = () => {
    if (fence) gl.deleteSync(fence);
    fence = null;
    gl.bindBuffer(pack, null);
    gl.deleteBuffer(buffer);
    buffer = null;
    region = null;
  };

  // Playback calls take after the CPU step, just before the next solve.
  // This preserves the original lag while making the last complete
  // velocity/pressure support available for this step's work bounds.
  function take(winds) {
    if ((!fence && !delayed) || gl.isContextLost()) return false;
    // A signalled fence stays signalled. A successful playback poll
    // already covered this transfer, including the staged fast path.
    if (fence && !readyForCopy) {
      const status = gl.clientWaitSync(fence, 0, 0);
      if (status === gl.TIMEOUT_EXPIRED) return false;
      if (status !== gl.ALREADY_SIGNALED && status !== gl.CONDITION_SATISFIED) {
        useSynchronousRead();
        if (!keepLag) {
          pending = null;
          return false;
        }
        delayed = true;
      }
    }
    if (delayed) {
      // On a failed fence the old output is still intact until the next
      // solve. Read it here, preserving the existing one-transfer lag.
      bindOutput();
      read(winds);
      delayed = false;
    } else {
      if (region) {
        const [x,y,w,h] = region;
        const offset = 4*(y*width+x);
        // A single contiguous transfer includes any already-neutral
        // padding between rows. Address the current WASM view after growth.
        gl.getBufferSubData(pack,offset,winds,offset,4*((h-1)*width+w));
      } else {
        gl.getBufferSubData(pack,0,winds);
      }
      gl.deleteSync(fence);
      fence = null;
      readyForCopy = false;
      seeded = true;
    }
    if (deliver) deliver(winds, pending, region);
    region = null;
    pending = null;
    return true;
  }
  // Worker input and output share storage. WebGL can leave the destination
  // untouched on error. The output shaders only write 0/255 to alpha, so a
  // marker at each end and in the middle detects a missed read without a
  // second GPU synchronization on successful steps.
  function readPacket(winds,x,y,w,h,offset=0) {
    const first=offset+3, middle=first+4*Math.floor(w*h/2), last=offset+4*w*h-1;
    for(let attempt=0;attempt<2;attempt++){
      winds[first]=winds[middle]=winds[last]=127;
      if(offset)gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,winds,offset);
      else gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,winds);
      if(gl.isContextLost())break;
      if(winds[first]!==127 && winds[middle]!==127 && winds[last]!==127)return;
      // Retry before any projection, swap or display can change the FBO.
      if(!attempt)console.warn("Retrying wind readback",x,y,w,h);
    }
    throw Error("Wind readback failed before packet delivery");
  }
  const transfer = (winds, source, box) => {
    if (gl.isContextLost()) return false;
    const copied=take(winds);
    if (fence) return false;
    if (buffer) {
      capture(box);
      fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      if (fence) {
        flushed = false;
        pending = source;
        return copied;
      }
      useSynchronousRead();
    }
    if (gl.isContextLost()) return false;
    if (keepLag) {
      pending = source;
      delayed = true;
      return copied;
    }
    if(deferPacket && onRows){
      const compact=box && !rowsOnly && box[2]<width;
      const y=box ? box[1] : 0;
      const rows=box ? box[3] : height;
      const x=compact ? box[0] : 0;
      const cols=compact ? box[2] : width;
      const offset=compact ? 0 : 4*y*width;
      // Full non-probe solves produce no pressure-domain certificate for
      // the following step. Only these packets can allow safe overlap.
      deferPacket(winds,x,y,cols,rows,offset,!!source && !source.probe && !box,()=>{
        // The worker has not permitted another solve or present.
        bindOutput();
        readPacket(winds,x,y,cols,rows,offset);
      },()=>{
        if(compact)onRows(y,rows,x,cols);
        else onRows(y,rows);
        if(deliver)deliver(winds,source,box,!!compact);
      });
      return true;
    }
    // The worker has uploaded the cells. Reuse the start of that packet
    // for tightly packed pixels, leaving the burn buffer untouched.
    if(onRows && box && !rowsOnly && box[2]<width) {
      const [x,y,w,h]=box;
      readPacket(winds,x,y,w,h);
      onRows(y,h,x,w);
      if(deliver)deliver(winds,source,box,true);
    } else if(onRows && box) {
      const y=box[1], rows=box[3];
      readPacket(winds,0,y,width,rows,4*y*width);
      onRows(y,rows);
      if(deliver)deliver(winds,source,box);
    } else {
      if(onRows){
        readPacket(winds,0,0,width,height);
        onRows(0,height);
      } else read(winds);
      if (deliver) deliver(winds, source);
    }
    return true;
  };
  transfer.take=take;
  transfer.pending=()=>!!fence || delayed;
  // Ignore the old transfer after a reset. Later transfers use the same
  // buffer in GL command order, without a blocking wait or a stale copy.
  transfer.ready = () => {
    if (!fence || gl.isContextLost()) return true;
    const status = gl.clientWaitSync(fence, 0, 0);
    readyForCopy = status === gl.ALREADY_SIGNALED || status === gl.CONDITION_SATISFIED;
    if (status !== gl.TIMEOUT_EXPIRED) {
      if (keepLag && status === gl.WAIT_FAILED) {
        useSynchronousRead();
        delayed = true;
      }
      return true;
    }
    // A second step can be due before the browser's end-of-frame submit.
    // Send outstanding commands once. Never wait here or flush every poll.
    if (!flushed) {
      gl.flush();
      flushed = true;
    }
    return false;
  };
  transfer.discard = () => {
    if (fence) gl.deleteSync(fence);
    fence = null;
    pending = region = null;
    seeded = delayed = readyForCopy = false;
  };
  return transfer;
}
