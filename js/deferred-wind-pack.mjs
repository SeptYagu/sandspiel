// Experimental worker-only transfer. The caller holds the solver/FBO until
// the Promise settles, so a missing/failed fence can re-read the same frame.
export function createDeferredWindPack(gl,byteCount,{
  schedule=callback=>setTimeout(callback,0),now=()=>performance.now()
}={}){
  const target=gl.PIXEL_PACK_BUFFER,buffer=gl.createBuffer();
  if(!buffer)return null;
  gl.bindBuffer(target,buffer);
  try{gl.bufferData(target,byteCount,gl.STREAM_READ);}
  finally{gl.bindBuffer(target,null);}
  const marker=Uint8Array.of(127);
  let busy=false;
  return function capture(winds,x,y,w,h,offset,fallback){
    if(busy)throw Error("Wind pack already in use");
    const length=4*w*h;
    if(length<4 || length>byteCount || offset<0 || offset+length>winds.length)
      throw Error("Invalid deferred wind packet size");
    const sentinels=[3,3+4*Math.floor(w*h/2),length-1];
    let fence=null;
    busy=true;
    return new Promise((resolve,reject)=>{
      function finish(copy){
        try{
          if(fence)gl.deleteSync(fence);
          if(gl.isContextLost())throw Error("Lost deferred wind readback");
          if(copy){
            for(const pos of sentinels)winds[offset+pos]=127;
            gl.bindBuffer(target,buffer);
            try{gl.getBufferSubData(target,0,winds,offset,length);}
            finally{gl.bindBuffer(target,null);}
            if(sentinels.some(pos=>winds[offset+pos]===127))fallback();
          }else fallback();
          resolve();
        }catch(error){reject(error);}
        finally{busy=false;}
      }
      try {
        gl.bindBuffer(target,buffer);
        try{
          // The solver overwrites alpha with 0 or 255. A missed DMA must not
          // appear to be a good result from the last use of the shared PBO.
          for(const pos of sentinels)gl.bufferSubData(target,pos,marker);
          gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,0);
          fence=gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE,0);
        }finally{gl.bindBuffer(target,null);}
        if(!fence){finish(false);return;}
        gl.flush();
        const deadline=now()+250;
        function poll(){
          try{
            if(gl.isContextLost()){finish(false);return;}
            const status=gl.clientWaitSync(fence,0,0);
            if(status===gl.ALREADY_SIGNALED || status===gl.CONDITION_SATISFIED)finish(true);
            else if(status!==gl.TIMEOUT_EXPIRED || now()>=deadline)finish(false);
            else schedule(poll);
          }catch(error){
            gl.deleteSync(fence);
            busy=false;
            reject(error);
          }
        }
        schedule(poll);
      }catch(error){
        if(fence)gl.deleteSync(fence);
        busy=false;
        reject(error);
      }
    });
  };
}
