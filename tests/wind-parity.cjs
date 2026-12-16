const assert=require("node:assert/strict");

// Compare the actual WebGL2 solver against the unclipped WebGL1-compatible
// programs on the same GPU. These counters are injected by the test only.
async function trial(browser,url,size,reference,scene,serial=false,threaded=false,missRead=false){
  const scalar=threaded==="worker-scalar";
  const fullOnly=threaded==="worker-full";
  const rowsOnly=threaded==="worker-rows";
  const page=await browser.newPage({locale:"en-US",viewport:{width:1280,height:800}});
  try {
    const errors=[];
    const retries=[];
    page.on("console",m=>{if(m.text().startsWith("Retrying wind readback"))retries.push(m.text());});
    page.on("pageerror",e=>errors.push(e.message));
    page.on("console",m=>{if(m.text().includes("Using full-grid wind solver"))errors.push(m.text());});
    await page.addInitScript(()=>{
      localStorage.setItem("sandspiel-language","en");
      localStorage.setItem("sandspiel-simulation-speed","10");
      const proto=WebGL2RenderingContext.prototype;
      const pressure=new WeakSet(), advection=new WeakSet();
      const uniform=proto.getUniformLocation;
      proto.getUniformLocation=function(program,name){
        if(name==="uDivergence")pressure.add(program);
        if(name==="uSource")advection.add(program);
        return uniform.call(this,program,name);
      };
      const check=proto.clientWaitSync;
      proto.clientWaitSync=function(...args){
        const status=check.apply(this,args);
        if(this.canvas.id==="fluid-canvas" && window.metrics){
          metrics.polls++;
          if(status===this.ALREADY_SIGNALED || status===this.CONDITION_SATISFIED)metrics.signals++;
        }
        return status;
      };
      const read=proto.readPixels;
      window.readDensity=(gl,n)=>{
        if(!metrics.density)throw Error("missing density buffer");
        const framebuffer=gl.getParameter(gl.READ_FRAMEBUFFER_BINDING);
        const pack=gl.getParameter(gl.PIXEL_PACK_BUFFER_BINDING);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,metrics.density);
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER,null);
        const data=new Float32Array(n*n*4);
        read.call(gl,0,0,n,n,gl.RGBA,gl.FLOAT,data);
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER,pack);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,framebuffer);
        return new Uint8Array(data.buffer);
      };
      function wrap(name,record){
        const fn=proto[name];
        proto[name]=function(...args){
          const result=fn.apply(this,args);
          if (this.canvas.id==="fluid-canvas" && window.metrics) record(...args);
          return result;
        };
      }
      wrap("useProgram",program=>{
        metrics.pressure=pressure.has(program);
        metrics.advection=advection.has(program);
      });
      wrap("bindFramebuffer",(target,fbo)=>{
        if(target===0x8d40 && metrics.advection)metrics.density=fbo;
      });
      wrap("texSubImage2D",(_target,_level,_x,_y,w,h)=>{
        metrics.uploaded+=w*h;
        metrics.uploads++;
        if(metrics.issued>metrics.wait.length && !metrics.synchronous)metrics.overlap.add(metrics.issued);
      });
      wrap("scissor",(x,y,w,h)=>{metrics.clip=w*h;});
      wrap("disable",cap=>{if(cap===0x0c11)metrics.clip=0;});
      wrap("drawElements",()=>{
        if(metrics.pressure){
          metrics.pressureDraws++;
          if(metrics.clip){
            metrics.clipped++;
            metrics.pixels+=metrics.clip;
          }
        } else if(metrics.clip)metrics.otherClips++;
      });
      wrap("readPixels",(_x,_y,w,h,_format,_type,out)=>{
        metrics.issued++;
        metrics.pixelsRead+=w*h;
        if(ArrayBuffer.isView(out)){
          metrics.synchronous++;
          metrics.last=out;
        }
        metrics.sent=performance.now();
        metrics.submitted=false;
      });
      wrap("flush",()=>{
        if(metrics.submitted)throw Error("duplicate submit for one transfer");
        metrics.submitted=true;
        metrics.flushes++;
      });
      wrap("getBufferSubData",(_target,_offset,dest,_start,count)=>{
        metrics.copied+=count ?? dest.length;
        metrics.wait.push(performance.now()-metrics.sent);
        metrics.last=dest;
      });
    });
    if(threaded)await page.addInitScript(()=>{
      const copy=Uint8Array.prototype.set;
      Uint8Array.prototype.set=function(src,...args){
        const result=copy.call(this,src,...args);
        const m=window.metrics;
        if(m && this.length===m.bytes && src?.buffer?.byteLength===2*m.bytes &&
            this.buffer.byteLength>2*m.bytes && (m.last===this || this.byteOffset===u.winds())) {
          m.last=this;
        }
        return result;
      };
      const Original=window.Worker;
      window.Worker=class extends Original{
        constructor(...args){
          super(...args);
          this.addEventListener("message",({data})=>{
            if(data.type==="result" && window.metrics && data.generation===window.metrics.epoch)
              {
                window.metrics.issued++;
                window.metrics.readRows+=data.rows??u.height();
              }
          });
        }
        postMessage(msg,...rest){
          if(msg.type==="step" && window.metrics){
            window.metrics.epoch=msg.generation;
            if(window.metrics.brush && msg.step===8)
              msg.gesture={x:120,y:135,dx:7,dy:-3,size:6};
          }
          super.postMessage(msg,...rest);
        }
      };
    });
    const mode=threaded ? (threaded===true ? "" : threaded)
      : reference ? "reference" : serial ? "serial" : "main";
    await page.goto(url+"?size="+size+(mode?"&wind="+mode:""));
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
    const worker=threaded && page.workers()[0];
    if(threaded){
      assert(worker && await page.locator("#fluid-canvas").getAttribute("data-wind")==="worker",
        "worker path was not exercised");
      await page.evaluate(()=>UI.pause());
      await worker.evaluate(inject=>{
        const p=WebGL2RenderingContext.prototype;
        const use=p.useProgram, bind=p.bindFramebuffer, draw=p.drawElements;
        const programs=new Map();
        let active;
        self.probe={triangles:0,staggered:0,twoWide:0,directPacks:0,residentPacks:0,residentOutputs:0,unpacks:0,layouts:[],smokePairs:0,inputPairs:0,draws:0,packed:0,clips:0,packs:0,dual:0,projections:0,combined:0};
        probe.writes=0;
        // The worker presents once per rendered frame, not per simulation
        // step. Account for the display program separately in paired trials.
        probe.writesByProgram=new Map();
        probe.presents=0;
        for(const method of ["uniform1i","uniform1f","uniform2f"]){
          const original=p[method];
          p[method]=function(...args){
            probe.writes++;
            const writes=probe.writesByProgram;
            writes.set(active,(writes.get(active)||0)+1);
            return original.apply(this,args);
          };
        }
        const upload=p.texSubImage2D;
        probe.cellBytes=probe.burnPixels=probe.burnUploads=0;
        p.texSubImage2D=function(...args){
          const [, , , ,w,h,format, ,data]=args;
          if(data?.byteOffset===0){
            probe.cellBytes+=w*h*(format===this.RED?1:4);
            if(format===this.RED && !probe.speciesTexture)
              probe.speciesTexture=this.getParameter(this.TEXTURE_BINDING_2D);
          }
          if(data?.byteOffset===this.drawingBufferWidth*this.drawingBufferHeight*4){
            probe.burnPixels+=w*h;
            probe.burnUploads++;
            if(!probe.burnTexture)probe.burnTexture=this.getParameter(this.TEXTURE_BINDING_2D);
          }
          return upload.apply(this,args);
        };
        const scissor=p.scissor, enable=p.enable, disable=p.disable;
        p.scissor=function(x,y,w,h){
          probe.rect=[x,y,w,h];
          return scissor.call(this,x,y,w,h);
        };
        p.enable=function(cap){
          if(cap===this.SCISSOR_TEST)probe.clipped=true;
          return enable.call(this,cap);
        };
        p.disable=function(cap){
          if(cap===this.SCISSOR_TEST)probe.clipped=false;
          return disable.call(this,cap);
        };
        const read=p.readPixels;
        probe.pixels=0;
        probe.retries=0;
        let pending=null;
        p.readPixels=function(x,y,w,h,format,type,...rest){
          if(inject && type===this.UNSIGNED_BYTE){
            const args=[x,y,w,h,rest[0],rest[1],probe.current,probe.draws,probe.projections];
            if(pending){
              if(args.some((v,i)=>v!==pending[i]))throw Error("wind retry changed source or target");
              pending=null;
              probe.retries++;
            }else if(probe.retries===0 || (probe.retries===1 && w<this.drawingBufferWidth)){
              pending=args;
              return;
            }
          }
          if(type===this.UNSIGNED_BYTE)probe.pixels+=w*h;
          return read.call(this,x,y,w,h,format,type,...rest);
        };
        const viewport=p.viewport;
        p.viewport=function(x,y,w,h){
          probe.width=w;
          return viewport.call(this,x,y,w,h);
        };
        p.useProgram=function(program){
          if(program && !programs.has(program) && this.getUniformLocation(program,"uSource")){
            const shaders=this.getAttachedShaders(program);
            if(!shaders.some(s=>this.getShaderSource(s).includes("bilerp")))
              throw Error("expected explicit bilinear advection");
            probe.manual=true;
          }
          if(!programs.has(program))programs.set(program,{
            paired:this.getFragDataLocation(program,"pairedResult")===1,
            advect:!!this.getUniformLocation(program,"uSource"),
            projection:!!this.getUniformLocation(program,"uCells"),
            residentOutput:!!this.getUniformLocation(program,"uProbe") &&
              !!this.getUniformLocation(program,"uEvenPressure"),
            combined:!!this.getUniformLocation(program,"uProbe"),
            direct:(!!this.getUniformLocation(program,"uPreviousPressure") ||
                     !!this.getUniformLocation(program,"uEvenPressure"))
              && this.getFragDataLocation(program,"oddDiv")===3,
            residentPack:!!this.getUniformLocation(program,"uEvenPressure") &&
              this.getFragDataLocation(program,"oddDiv")===3,
            pack:!!this.getUniformLocation(program,"uScalar"),
            dual:!!this.getUniformLocation(program,"uDivInput"),
            unpack:!!this.getUniformLocation(program,"uTiles"),
            staggered:!!this.getUniformLocation(program,"uBlock"),
            twoWide:!!this.getUniformLocation(program,"uOddPressure"),
            pressure:!!this.getUniformLocation(program,"uDivergence")
          });
          active=programs.get(program);
          return use.call(this,program);
        };
        p.bindFramebuffer=function(target,fbo){
          if(target===this.FRAMEBUFFER)probe.current=fbo;
          if(active?.advect && target===this.FRAMEBUFFER){
            probe.gl=this;
            probe.density=fbo;
          }
          return bind.call(this,target,fbo);
        };
        p.drawElements=function(...args){
          if(probe.current===null){
            probe.display=this.getParameter(this.CURRENT_PROGRAM);
            probe.displayKey=active;
            probe.presents++;
          }
          if(active?.projection){
            if(!probe.projections){
              const unit=this.getParameter(this.ACTIVE_TEXTURE);
              for(let i=0;i<4;i++){
                this.activeTexture(this.TEXTURE0+i);
                for(const key of [this.TEXTURE_MIN_FILTER,this.TEXTURE_MAG_FILTER]){
                  if(this.getTexParameter(this.TEXTURE_2D,key)!==this.NEAREST)
                    throw Error("filtered projection input "+i);
                }
              }
              this.activeTexture(unit);
            }
            probe.projections++;
            probe.lastResident=active.residentOutput;
            if(active.residentOutput)probe.residentOutputs++;
            probe.layouts.push(probe.lastPressureClip?"C":"F");
            probe.finalVelocity=probe.current;
            if(active.combined)probe.combined++;
          }
          if(active?.paired){
            if(active.advect)probe.smokePairs++;
            else probe.inputPairs++;
          }
          if(active?.direct){
            if(probe.clipped)throw Error("direct pack should never be clipped");
            probe.directPacks++;
            if(active.residentPack)probe.residentPacks++;
          }
          if(active?.pack||active?.direct)probe.packs++;
          if(active?.dual||active?.direct)probe.dual++;
          if(args[1]===3)probe.triangles++;
          if(active?.pressure){
            probe.draws++;
            if(active.staggered)probe.staggered++;
            probe.lastTwoWide=active.twoWide;
            probe.lastPressureClip=probe.clipped;
            if(active.twoWide){
              if(probe.clipped || probe.width!==Math.ceil(this.drawingBufferWidth/4))
                throw Error("Paired pressure unexpectedly clipped or wrong layout");
              probe.twoWide++;
            }
            probe.tiled=active.twoWide || probe.width*2===this.drawingBufferWidth ||
              (active.staggered && (probe.width-1)*2===this.drawingBufferWidth);
            if(probe.tiled)probe.packed++;
            if(probe.tiled && probe.clipped)probe.clips++;
            probe.pressure=probe.current;
          } else if(active?.unpack){
            probe.output=probe.current;
            probe.box=probe.clipped?probe.rect:null;
            probe.unpacks++;
          }
          return draw.apply(this,args);
        };
      },missRead);
    }
    const result=await page.evaluate(async ([scene,threaded])=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      // The fixture pushes an engine checkpoint without a toolbar edit.
      const beforeUndo=u.undo_depth();
      const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
      document.dispatchEvent(undoKey);
      if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
      const n=u.width(), count=n*n, s=window.species;
      const offset=["corner","transition"].includes(scene)?2:Math.floor(n/2);
      u.paint(offset,offset,7,s.Fire);
      u.paint(offset+3,offset+6,6,s.Gas);
      u.paint(offset+7,offset+6,5,s.Water);
      for(let y=offset-2;y<offset+10;y++)u.paint(offset+14,y,1,s.Wall);
      if(scene==="broad"){
        u.paint(2,n-2,7,s.Fire);
        u.paint(n-2,2,7,s.Fire);
      }
      const m=window.metrics={
        brush:scene==="brush"||scene==="transition",readRows:0,bytes:count*4,clip:0,clipped:0,pixels:0,issued:0,wait:[],last:null,
        pressureDraws:0,otherClips:0,uploaded:0,uploads:0,flushes:0,
        copied:0,pixelsRead:0,synchronous:0,overlap:new Set(),polls:0,signals:0
      };
      const gl=!threaded && document.querySelector("#fluid-canvas").getContext("webgl2");
      if(scene==="recover" && new URLSearchParams(location.search).get("wind")==="main"){
        const check=gl.clientWaitSync.bind(gl);
        gl.clientWaitSync=(...args)=>m.issued>=4 ? gl.WAIT_FAILED : check(...args);
      }
      if(scene==="delayed" && !threaded){
        // Force both the playback poll and the post-CPU poll to miss.
        // Never signal early: the real fence must still report success.
        const check=gl.clientWaitSync.bind(gl);
        const candidate=new URLSearchParams(location.search).get("wind")==="main";
        let last=-1,misses=0;
        gl.clientWaitSync=(...args)=>{
          if(last!==m.issued){last=m.issued;misses=2;}
          if((candidate && m.hold) || misses-- > 0)return gl.TIMEOUT_EXPIRED;
          return check(...args);
        };
      }
      function hash(bytes){
        let h=2166136261;
        for(let i=0;i<bytes.length;i++)h=Math.imul(h^bytes[i],16777619);
        return h>>>0;
      }
      const samples=[];
      let active=0;
      const steps=scene==="broad"?10:["recover","delayed"].includes(scene)?12:24;
      const tick=u.tick.bind(u);
      function sample(){
        if(m.last){
          const winds=m.last;
          if(winds.byteLength!==count*4)throw Error("lost readback view");
          for(let i=3;i<winds.length;i+=4) {
            if(winds[i])throw Error("support flag leaked into wind bytes");
            if(winds[i-1]>0 || Math.abs(winds[i-3]-128)>3 || Math.abs(winds[i-2]-128)>3)active++;
          }
          const grid=(ptr,stride)=>hash(new Uint8Array(winds.buffer,ptr,count*stride));
          samples.push([u.simulation_ticks(),hash(winds),grid(u.cells(),4),grid(u.temperatures(),2),
            grid(u.birth_stamps(),2),grid(u.burns(),4),...u.simulation_random_state()]);
          m.last=null;
        }
      }
      u.tick=()=>{
        sample();
        if(scene==="corner" && u.simulation_ticks()===12)u.paint(n-3,n-4,6,s.Fire);
        tick();
        if(scene==="delayed" && u.simulation_ticks()===6){
          m.hold=true;
          queueMicrotask(()=>{
            // Edit between tasks, after both textures for step six were
            // uploaded but before its delayed pressure solve can finish.
            u.paint(offset,offset,4,s.Empty);
            u.paint(offset,offset,4,s.Wall);
            m.hold=false;
          });
        }
        if(u.simulation_ticks()===steps)UI.pause();
      };
      const start=performance.now();
      UI.play();
      // Pause may occur between advection and the final projection.
      while(!window.paused || m.issued<steps){
        await new Promise(requestAnimationFrame);
        if(performance.now()-start>30000)throw Error("stalled GPU replay");
      }
      const elapsed=Math.round(performance.now()-start);
      u.tick=tick;
      sample();
      if(threaded)return {
        state:{samples,stats:[...u.ecology_stats()],weather:[...u.weather_checkpoint()],ticks:u.simulation_ticks()},
        active,steps,issued:m.issued,elapsed,readRows:m.readRows,
        expectedIds:Array.from({length:n},(_,x)=>String.fromCharCode(
          ...Array.from({length:n},(_,y)=>u.species_at(x,y)))).join("")
      };
      const density=hash(window.readDensity(gl,n));
      if(gl.getParameter(gl.PACK_ROW_LENGTH)!==0)throw Error("leaked readback stride");
      if(gl.getParameter(gl.UNPACK_ROW_LENGTH)!==0)throw Error("leaked upload stride");
      if(gl.getError()!==gl.NO_ERROR || gl.isEnabled(gl.SCISSOR_TEST))throw Error("GL error or scissor leak");
      m.wait.sort((a,b)=>a-b);
      return {
        state:{samples,density,stats:[...u.ecology_stats()],weather:[...u.weather_checkpoint()],ticks:u.simulation_ticks()},
        active,steps,issued:m.issued,elapsed,clipped:m.clipped,
        pressureDraws:m.pressureDraws,otherClips:m.otherClips,uploads:m.uploads,flushes:m.flushes,
        synchronous:m.synchronous,overlap:m.overlap.size,
        polls:m.polls,signals:m.signals,copies:m.wait.length,
        readSaved:Math.round(100*(1-m.pixelsRead/(m.issued*count))),
        copySaved:Math.round(100*(1-m.copied/(m.wait.length*count*4))),
        uploadSaved:Math.round(100*(1-m.uploaded/(m.uploads*count))),
        saved:Math.round((m.clipped-m.pixels/count)*100/(25*steps)),
        delivery:[0.5,0.95,1].map(q=>Math.round(m.wait[Math.ceil(m.wait.length*q)-1])),
      };
    },[scene,threaded]);
    if(threaded){
      const density=await worker.evaluate(n=>{
        const {gl,density,draws}=probe;
        if(!probe.manual)throw Error("did not observe manual advection");
        const framebuffer=gl.getParameter(gl.READ_FRAMEBUFFER_BINDING);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,density);
        const data=new Float32Array(n*n*4);
        gl.readPixels(0,0,n,n,gl.RGBA,gl.FLOAT,data);
        const attachment=key=>gl.getFramebufferAttachmentParameter(gl.READ_FRAMEBUFFER,gl.COLOR_ATTACHMENT0,key);
        const compact=attachment(gl.FRAMEBUFFER_ATTACHMENT_BLUE_SIZE)===0;
        if(attachment(gl.FRAMEBUFFER_ATTACHMENT_RED_SIZE)!==16 ||
           attachment(gl.FRAMEBUFFER_ATTACHMENT_GREEN_SIZE)!==16)throw Error("smoke precision");
        const texture=attachment(gl.FRAMEBUFFER_ATTACHMENT_OBJECT_NAME);
        let tinted=false;
        for(let i=0;i<data.length;i+=4){
          if(compact){
            data[i+2]=data[i+1];
            data[i+1]=data[i];
          }
          if(data[i]!==data[i+1])throw Error("nonredundant smoke channel");
          if(data[i]!==data[i+2])tinted=true;
        }
        // Compare the last completed Jacobi field before RGBA8 quantization.
        // Read outside the timed interval. Scalar pressure is in R, packed
        // tiles are (bottom-left, bottom-right, top-left, top-right).
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,probe.pressure);
        const w=probe.lastTwoWide?Math.ceil(n/4):probe.tiled?n/2:n;
        const h=probe.tiled?n/2:n;
        const raw=new Float32Array(w*h*4);
        gl.readPixels(0,0,w,h,gl.RGBA,gl.FLOAT,raw);
        let odd;
        if(probe.lastTwoWide){
          odd=new Float32Array(raw.length);
          gl.readBuffer(gl.COLOR_ATTACHMENT1);
          gl.readPixels(0,0,w,h,gl.RGBA,gl.FLOAT,odd);
          gl.readBuffer(gl.COLOR_ATTACHMENT0);
        }
        const field=new Float32Array(n*n);
        for(let y=0;y<n;y++)for(let x=0;x<n;x++){
          const column=probe.lastTwoWide?x>>2:x>>1;
          const i=probe.tiled ? 4*((y>>1)*w+column)+2*(y&1)+(x&1) : 4*(y*n+x);
          field[y*n+x]=odd&&(x&2)?odd[i]:raw[i];
        }
        if(probe.tiled&&!probe.lastResident){
          // The scratch tiles outside a local solve can hold any value.
          // Verify every written lane, then compare the complete output
          // (including untouched pixels) with the scalar worker below.
          gl.bindFramebuffer(gl.READ_FRAMEBUFFER,probe.output);
          const dataForOutput=new Float32Array(n*n*4);
          gl.readPixels(0,0,n,n,gl.RGBA,gl.FLOAT,dataForOutput);
          const [x0,y0,width,height]=probe.box || [0,0,n,n];
          for(let y=0;y<n;y++)for(let x=0;x<n;x++){
            const i=y*n+x, value=dataForOutput[4*i];
            if(x>=x0 && x<x0+width && y>=y0 && y<y0+height &&
                !Object.is(value,field[i]))throw Error("pressure unpack mismatch "+[x,y]);
            field[i]=value;
          }
        }
        let pressure=2166136261;
        for(const byte of new Uint8Array(field.buffer))pressure=Math.imul(pressure^byte,16777619);
        // Compare the projected half-float velocity as well as the
        // unprojected bytes already checked at each CPU step.
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,probe.finalVelocity);
        if(probe.combined)gl.readBuffer(gl.COLOR_ATTACHMENT1);
        const flow=new Float32Array(n*n*4);
        gl.readPixels(0,0,n,n,gl.RGBA,gl.FLOAT,flow);
        if(probe.combined)gl.readBuffer(gl.COLOR_ATTACHMENT0);
        let velocity=2166136261;
        for(const byte of new Uint8Array(flow.buffer))velocity=Math.imul(velocity^byte,16777619);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,framebuffer);
        let hash=2166136261;
        for(const byte of new Uint8Array(data.buffer))hash=Math.imul(hash^byte,16777619);
        // Replay the actual display program on the final density texture
        // after timing. Reading immediately avoids a discarded back buffer.
        if(!probe.display)throw Error("no worker display program");
        const displayWrites=probe.writesByProgram.get(probe.displayKey);
        if(displayWrites!==probe.presents)
          throw Error("display uniform/draw mismatch "+displayWrites+"/"+probe.presents);
        const pixels=probe.pixels;
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        gl.viewport(0,0,n,n);
        gl.disable(gl.SCISSOR_TEST);
        gl.useProgram(probe.display);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D,texture);
        gl.drawElements(gl.TRIANGLES,6,gl.UNSIGNED_SHORT,0);
        const rgba=new Uint8Array(n*n*4);
        gl.readPixels(0,0,n,n,gl.RGBA,gl.UNSIGNED_BYTE,rgba);
        let image=2166136261;
        for(const byte of rgba)image=Math.imul(image^byte,16777619);
        // Read the actual texture once after timing, including pixels
        // outside the last upload where stale injection could survive.
        const burnFbo=gl.createFramebuffer();
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,burnFbo);
        gl.framebufferTexture2D(gl.READ_FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,probe.burnTexture,0);
        gl.readPixels(0,0,n,n,gl.RGBA,gl.UNSIGNED_BYTE,rgba);
        let burnHash=2166136261;
        for(const byte of rgba)burnHash=Math.imul(burnHash^byte,16777619);
        let ids=null;
        if(probe.speciesTexture){
          gl.framebufferTexture2D(gl.READ_FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,probe.speciesTexture,0);
          gl.readPixels(0,0,n,n,gl.RGBA,gl.UNSIGNED_BYTE,rgba);
          ids=Array.from({length:n},(_,x)=>String.fromCharCode(
            ...Array.from({length:n},(_,y)=>rgba[4*(x*n+y)]))).join("");
        }
        if(gl.getParameter(gl.UNPACK_ROW_LENGTH)!==0)throw Error("worker upload stride leaked");
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER,framebuffer);
        gl.deleteFramebuffer(burnFbo);
        return {ids,retries:probe.retries,writes:probe.writes,displayWrites,triangles:probe.triangles,cellBytes:probe.cellBytes,burnHash,burnPixels:probe.burnPixels,burnUploads:probe.burnUploads,
          staggered:probe.staggered,twoWide:probe.twoWide,directPacks:probe.directPacks,residentPacks:probe.residentPacks,
          residentOutputs:probe.residentOutputs,unpacks:probe.unpacks,layouts:probe.layouts,smokePairs:probe.smokePairs,inputPairs:probe.inputPairs,
          compact,tinted,image:image>>>0,velocity:velocity>>>0,projections:probe.projections,combined:probe.combined,
          hash:hash>>>0,pressure:pressure>>>0,packed:probe.packed,packs:probe.packs,dual:probe.dual,pixels,clips:probe.clips,draws,error:gl.getError()};
      },size);
      assert.equal(density.error,0);
      assert.equal(density.retries,missRead?2:0);
      if(missRead)assert.equal(retries.length,2);
      result.cellBytes=density.cellBytes;
      if(threaded==="worker-wide-cells")assert.equal(density.ids,null);
      else {
        assert.equal(density.ids?.length,size*size);
        if(density.ids!==result.expectedIds){
          let i=0;
          while(i<density.ids.length && density.ids[i]===result.expectedIds[i])i++;
          throw Error("worker species mismatch at "+i);
        }
      }
      delete result.expectedIds;
      assert.equal(density.compact,threaded!=="worker-rgba");
      if(scene==="brush"||scene==="transition")assert(density.tinted,"missing colored wind stroke");
      result.image=density.image;
      assert(density.burnUploads>0);
      result.burnHash=density.burnHash;
      result.burnPixels=density.burnPixels;
      result.burnUploads=density.burnUploads;
      const unpaired=threaded==="worker-unpaired";
      assert.equal(density.inputPairs,unpaired?0:result.steps-density.directPacks,"pressure input pair count");
      result.directPacks=density.directPacks;
      result.residentPacks=density.residentPacks;
      result.residentOutputs=density.residentOutputs;
      result.unpacks=density.unpacks;
      result.layouts=density.layouts.join("");
      if(unpaired)assert.equal(density.smokePairs,0);
      else if(scene==="broad")assert.equal(density.smokePairs,result.steps);
      else if(scene==="brush"||scene==="transition")assert(density.smokePairs>0 && density.smokePairs<result.steps);
      result.savedPasses=density.smokePairs+density.inputPairs;
      assert.equal(density.draws,25*result.steps);
      assert.equal(density.projections,result.steps);
      assert.equal(density.combined,threaded==="worker-separate"?0:result.steps);
      result.velocity=density.velocity;
      result.pressure=density.pressure;
      result.readPixels=density.pixels;
      if(rowsOnly || scene==="broad")assert.equal(result.readPixels,result.readRows*size);
      else assert(result.readPixels<result.readRows*size,"worker never read a narrow rectangle");
      result.writes=density.writes-density.displayWrites;
      result.displayWrites=density.displayWrites;
      result.packedSteps=density.packed/25;
      assert(Number.isInteger(result.packedSteps));
      const split=threaded==="worker-split";
      assert.equal(density.triangles,threaded==="worker-triangle"?27*result.packedSteps:0,
        "only pack, 25 pressure passes and unpack may use one triangle");
      assert.equal(density.packs,result.packedSteps*(split?2:1));
      assert.equal(density.dual,split?0:result.packedSteps);
      result.packDraws=density.packs;
      result.packedClips=density.clips/25;
      assert(Number.isInteger(result.packedClips));
      result.staggered=density.staggered;
      result.twoWide=density.twoWide/25;
      const pairExperiment=["worker-paired-pressure","worker-direct-pressure","worker-resident-pressure"].includes(threaded);
      assert.equal(density.twoWide,pairExperiment?25*(result.steps-result.packedClips):0,
        "paired pressure did not run for every full solve");
      assert.equal(density.directPacks,["worker-direct-pressure","worker-resident-pressure"].includes(threaded)?result.twoWide:0,
        "direct MRT pack did not replace exactly one scalar preparation and gather per full solve");
      assert.equal(density.staggered,threaded!=="worker-staggered"?0:
        24*(result.packedSteps-result.packedClips),"unexpected staggered iteration count");
      if(scalar)assert.equal(result.packedSteps,0);
      else {
        assert(result.packedSteps>0,"packed solve not exercised");
        if(scene==="broad")assert.equal(result.packedSteps,result.steps);
        else if(fullOnly)assert(result.packedSteps<result.steps,"missing switch back to scalar clips");
        else {
          assert.equal(result.packedSteps,result.steps);
          assert(result.packedClips>0 && result.packedClips<result.steps);
        }
      }
      result.state.density=density.hash;
      assert.equal(result.state.samples.length,result.steps-1);
      assert.equal(result.issued,result.steps);
      assert(result.active>0);
      if(scene!=="broad")assert(result.readRows<size*result.steps,"worker never read a partial field");
      assert.deepEqual(errors,[]);
      return result;
    }
    assert.deepEqual(errors,[]);
    assert.equal(result.issued,result.steps);
    assert.equal(result.pressureDraws,25*result.steps);
    assert(result.flushes<=result.issued);
    assert.equal(result.signals,result.copies,"each completed transfer needs exactly one signal");
    assert(result.uploads>=result.steps);
    if(scene==="recover" && !reference){
      assert.equal(result.synchronous,result.steps-4,"failed fence must recover the previous result");
    } else {
      assert.equal(result.synchronous,0);
    }
    if(reference || scene==="broad"){
      assert.equal(result.readSaved,0);
      assert.equal(result.copySaved,0);
      assert.equal(result.uploadSaved,0);
      assert.equal(result.otherClips,0);
    } else {
      assert(result.uploadSaved>=10,"expected partial texture uploads");
      if(scene!=="recover"){
        assert(result.readSaved>=10,"expected partial GPU readback");
        assert(result.copySaved>=10,"expected partial transfer to WASM");
      }
      assert(result.otherClips>0,"expected partial velocity work");
    }
    assert.equal(result.state.samples.length,result.steps-1);
    assert(result.active>0,"no active wind feedback");
    if(reference || serial)assert.equal(result.overlap,0);
    if(scene==="delayed" && !reference){
      assert.equal(result.overlap,result.steps-1);
      const rolledBack=await page.evaluate(async ()=>{
        const gl=document.querySelector("#fluid-canvas").getContext("webgl2");
        const wait=gl.clientWaitSync;
        const initial=u.simulation_ticks(),before=metrics.issued;
        gl.clientWaitSync=()=>gl.TIMEOUT_EXPIRED;
        u.push_undo();
        UI.play();
        for(let i=0;i<6;i++)await new Promise(requestAnimationFrame);
        UI.pause();
        const advanced=u.simulation_ticks()-initial;
        // The fixture pushes an engine checkpoint without a toolbar edit.
        const beforeUndo=u.undo_depth();
        const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
        document.dispatchEvent(undoKey);
        if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
        gl.clientWaitSync=wait;
        for(let i=0;i<3;i++)await new Promise(requestAnimationFrame);
        return [advanced,u.simulation_ticks()-initial,metrics.issued-before];
      });
      assert.deepEqual(rolledBack,[1,0,0],"did not limit or discard a pending step");
      console.log("WIND_DELAY one step in flight, edit preserved, pause drained and undo discarded pending solve");
    }
    if(scene==="center"&&!reference&&!serial){
      const after=await page.evaluate(async ()=>{
        const button=document.querySelector("#ecology-dock .ecology-step");
        const start=u.simulation_ticks(), before=metrics.issued;
        for(let i=0;i<5;i++)button.click();
        const at=performance.now();
        while(u.simulation_ticks()<start+5){
          if(performance.now()-at>10000)throw Error("stalled manual steps");
          await new Promise(requestAnimationFrame);
        }
        const delivered=metrics.issued-before;
        u.push_undo();
        for(let i=0;i<5;i++)button.click();
        // The fixture pushes an engine checkpoint without a toolbar edit.
        const beforeUndo=u.undo_depth();
        const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
        document.dispatchEvent(undoKey);
        if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
        await new Promise(resolve=>setTimeout(resolve,350));
        return [delivered,u.simulation_ticks()-start,window.paused];
      });
      assert.deepEqual(after,[5,5,true],"manual clicks lost wind feedback or leaked through undo");
      console.log("WIND_STEP five clicks, five transfers; undo cancelled the next batch");
    }
    return result;
  } finally {await page.close();}
}

async function checkPairs(browser,url,size,scene,paired){
  const base=await trial(browser,url,size,false,scene,false,"worker-unpaired");
  assert.deepEqual(base.state,paired.state,"paired wind passes changed simulation");
  for(const key of ["pressure","velocity","image","readPixels"])
    assert.equal(base[key],paired[key],"paired wind mismatch "+key);
  console.log("WIND_PAIRS",size,scene,"separate/paired ms",base.elapsed,paired.elapsed,
    "draws saved",paired.savedPasses,"steps",paired.steps);
}

function checkSmoke(size,scene,rgba,compact){
  assert.deepEqual(compact.state,rgba.state,"smoke or world changed");
  assert.equal(compact.velocity,rgba.velocity);
  assert.equal(compact.pressure,rgba.pressure);
  assert.equal(compact.image,rgba.image,"display pixels changed");
  console.log("SMOKE_RG",size,scene,"RGBA/RG ms",rgba.elapsed,compact.elapsed,
    "density",compact.state.density,"image",compact.image);
}

module.exports=async (browser,url,{pairedOnly=false,directOnly=false,residentOnly=false}={})=>{
  if(residentOnly){
    for(const [size,scene] of [[300,"corner"],[450,"center"],[300,"transition"],[450,"transition"],[300,"broad"],[450,"broad"]]){
      const a=await trial(browser,url,size,false,scene,false,"worker-direct-pressure");
      const b=await trial(browser,url,size,false,scene,false,"worker-resident-pressure");
      assert.deepEqual(b.state,a.state,"resident pressure changed wind, smoke or world "+size+" "+scene);
      for(const field of ["pressure","velocity","image","burnHash","readPixels","packedClips","layouts"])
        assert.equal(b[field],a[field],"resident pressure differed on "+field);
      const beforeClip=(b.layouts.match(/FC/g)||[]).length;
      const consecutiveFull=[...b.layouts].filter((v,i)=>i>0&&v==="F"&&b.layouts[i-1]==="F").length;
      assert.equal(b.residentOutputs,b.twoWide);
      assert.equal(b.residentPacks,consecutiveFull);
      assert.equal(a.unpacks-b.unpacks,b.residentOutputs-beforeClip);
      if(scene==="transition")assert.match(b.layouts,/F+C+F+/,"need full → clip → full");
      if(scene==="broad")assert.equal(b.residentOutputs,b.steps);
      console.log("WIND_PRESSURE_RESIDENT",JSON.stringify({size,scene,steps:b.steps,layouts:b.layouts,
        residentOutputs:b.residentOutputs,residentPacks:b.residentPacks,
        clipMaterializations:beforeClip,unpackDrawsRemoved:a.unpacks-b.unpacks,
        pressure:b.pressure,velocity:b.velocity}));
    }
    return;
  }
  if(directOnly){
    for(const [size,scene] of [[300,"corner"],[450,"center"],[300,"transition"],[450,"transition"],[300,"broad"],[450,"broad"]]){
      const pair=await trial(browser,url,size,false,scene,false,"worker-paired-pressure");
      const direct=await trial(browser,url,size,false,scene,false,"worker-direct-pressure");
      assert.deepEqual(direct.state,pair.state,"direct pressure changed wind, smoke or world "+size+" "+scene);
      for(const field of ["pressure","velocity","image","burnHash","readPixels","packedClips","layouts"])
        assert.equal(direct[field],pair[field],"direct pressure differed on "+field);
      assert(direct.directPacks>0);
      if(scene==="broad")assert.equal(direct.directPacks,direct.steps);
      else {
        assert(direct.directPacks<direct.steps,"missing clip fallback");
        if(scene==="transition")assert.match(direct.layouts,/F+C+F+/,"need full → clip → full, including brush");
      }
      console.log("WIND_PRESSURE_DIRECT",JSON.stringify({size,scene,steps:direct.steps,
        direct:direct.directPacks,clipFallback:direct.packedClips,layouts:direct.layouts,
        preparationDrawsRemoved:pair.savedPasses-direct.savedPasses,
        pressure:direct.pressure,velocity:direct.velocity}));
    }
    return;
  }
  if(pairedOnly){
    for(const [size,scene] of [[300,"corner"],[300,"broad"],[450,"center"],[450,"broad"]]){
      const base=await trial(browser,url,size,false,scene,false,true);
      const pair=await trial(browser,url,size,false,scene,false,"worker-paired-pressure");
      assert.deepEqual(base.state,pair.state,"paired pressure changed wind, smoke or world "+size+" "+scene);
      for(const field of ["pressure","velocity","image","burnHash","readPixels","packedClips"])
        assert.equal(pair[field],base[field],"paired pressure differed on "+field);
      assert(pair.twoWide>0);
      if(scene==="broad")assert.equal(pair.twoWide,pair.steps);
      else assert(pair.twoWide<pair.steps,"missing baseline clip fallback");
      console.log("WIND_PRESSURE_PAIR",JSON.stringify({size,scene,steps:pair.steps,paired:pair.twoWide,
        clipFallback:pair.packedClips,wallMs:[base.elapsed,pair.elapsed],pressure:pair.pressure,velocity:pair.velocity}));
    }
    return;
  }
  const brush=await trial(browser,url,300,false,"brush",false,true);
  await checkPairs(browser,url,300,"brush",brush);
  checkSmoke(300,"brush",await trial(browser,url,300,false,"brush",false,"worker-rgba"),brush);
  for(const [size,scene] of [[300,"corner"],[450,"center"],[450,"broad"],[300,"recover"],[300,"delayed"]]){
    const original=await trial(browser,url,size,true,scene);
    const local=await trial(browser,url,size,false,scene);
    if(scene==="center"){
      const serial=await trial(browser,url,size,false,scene,true);
      assert.deepEqual(local.state,serial.state,"overlap changed wind or world snapshots");
      console.log("WIND_SCHEDULE",size,"serial/overlapped ms",serial.elapsed,local.elapsed,
        "overlapped steps",local.overlap,"of",local.steps,"uploaded pixels saved %",serial.uploadSaved,local.uploadSaved);
    }
    if(scene!=="recover"){
      const concurrent=await trial(browser,url,size,false,scene,false,true);
      assert.deepEqual(concurrent.state,original.state,"worker divergence "+size+" "+scene);
      if(scene==="center"){
        const retry=await trial(browser,url,size,false,scene,false,true,true);
        assert.deepEqual(retry.state,concurrent.state,"missed read changed world or smoke");
        for(const key of ["velocity","pressure","image","burnHash","readPixels","packedSteps"])
          assert.equal(retry[key],concurrent[key],"missed read changed "+key);
        console.log("WIND_RETRY",size,scene,"two dropped reads recovered before reporting a step");
      }
      const repeat=await trial(browser,url,size,false,scene,false,"worker-repeat-uniforms");
      assert.deepEqual(repeat.state,concurrent.state,"uniform reuse changed world or smoke");
      for(const key of ["velocity","pressure","image","burnHash","packedClips","packedSteps"])
        assert.equal(repeat[key],concurrent[key],"uniform reuse changed "+key);
      assert.equal(repeat.steps,concurrent.steps);
      assert(repeat.writes-concurrent.writes>=15*(concurrent.steps-1),
        "solver uniform count "+scene+" "+repeat.writes+"/"+concurrent.writes);
      console.log("WIND_UNIFORMS",size,scene,"repeat/once solver writes",repeat.writes,concurrent.writes,
        "display writes",repeat.displayWrites,concurrent.displayWrites,
        "ms",repeat.elapsed,concurrent.elapsed);
      const triangle=await trial(browser,url,size,false,scene,false,"worker-triangle");
      assert.deepEqual(triangle.state,concurrent.state,"triangle changed world or smoke");
      for(const key of ["velocity","pressure","image","burnHash","packedClips","packedSteps"])
        assert.equal(triangle[key],concurrent[key],"triangle changed "+key);
      console.log("WIND_TRIANGLE",size,scene,"quad/triangle ms",concurrent.elapsed,triangle.elapsed);
      const rgbaCells=await trial(browser,url,size,false,scene,false,"worker-wide-cells");
      assert.deepEqual(rgbaCells.state,concurrent.state,"species input changed world or smoke");
      for(const key of ["velocity","pressure","image","burnHash"])
        assert.equal(rgbaCells[key],concurrent[key],"species input changed "+key);
      assert(concurrent.cellBytes>0 && concurrent.cellBytes<rgbaCells.cellBytes);
      console.log("WIND_CELLS",size,scene,"RGBA/R8 bytes",rgbaCells.cellBytes,concurrent.cellBytes,
        "ms",rgbaCells.elapsed,concurrent.elapsed);
      const wide=await trial(browser,url,size,false,scene,false,"worker-wide-burns");
      assert.deepEqual(wide.state,concurrent.state,"source bounds changed world or smoke");
      for(const key of ["velocity","pressure","image","burnHash","burnUploads"])
        assert.equal(wide[key],concurrent[key],"source bounds changed "+key);
      // Opposite corners can require every pixel of the source texture.
      assert(concurrent.burnPixels<=wide.burnPixels);
      if(scene!=="broad")assert(concurrent.burnPixels<wide.burnPixels,"no reduction in source uploads");
      console.log("WIND_BURNS",size,scene,"wide/narrow pixels",wide.burnPixels,concurrent.burnPixels,
        "ms",wide.elapsed,concurrent.elapsed,"uploads",concurrent.burnUploads);
      const shifted=await trial(browser,url,size,false,scene,false,"worker-staggered");
      assert.deepEqual(shifted.state,concurrent.state,"shifted tiles changed world or smoke");
      for(const key of ["velocity","pressure","image","readPixels"])
        assert.equal(shifted[key],concurrent[key],"shifted tiles changed "+key);
      if(scene==="broad")assert.equal(shifted.staggered,24*shifted.steps);
      console.log("WIND_STAGGER",size,scene,"aligned/staggered ms",concurrent.elapsed,shifted.elapsed,
        "four-tile passes",shifted.staggered,"of",25*shifted.steps);
      const scalar=await trial(browser,url,size,false,scene,false,"worker-scalar");
      assert.deepEqual(scalar.state,original.state,"scalar worker divergence "+size+" "+scene);
      assert.equal(concurrent.pressure,scalar.pressure,"pressure divergence "+size+" "+scene);
      if(scene!=="broad"){
        const before=await trial(browser,url,size,false,scene,false,"worker-full");
        assert.deepEqual(before.state,original.state,"full-only worker divergence");
        assert.equal(before.pressure,scalar.pressure);
        assert.equal(before.packedSteps+concurrent.packedClips,concurrent.steps);
        console.log("CLIPPED_PRESSURE",size,scene,"full-only/local worker ms",
          before.elapsed,concurrent.elapsed,"clipped steps",concurrent.packedClips,"of",concurrent.steps);
      }
      if(!["broad","delayed"].includes(scene)){
        const rows=await trial(browser,url,size,false,scene,false,"worker-rows");
        assert.deepEqual(rows.state,concurrent.state,"rectangle readback changed world");
        assert.equal(rows.pressure,concurrent.pressure);
        assert.equal(rows.readRows,concurrent.readRows);
        console.log("WIND_RECT",size,scene,"rows/rectangle pixels",rows.readPixels,concurrent.readPixels,
          "worker ms",rows.elapsed,concurrent.elapsed);
      }
      if(scene==="broad" || scene==="center"){
        const split=await trial(browser,url,size,false,scene,false,"worker-split");
        assert.deepEqual(split.state,concurrent.state,"dual output changed world");
        assert.equal(split.pressure,concurrent.pressure);
        assert.equal(split.readPixels,concurrent.readPixels);
        console.log("WIND_DUAL",size,scene,"split/dual pack draws",split.packDraws,concurrent.packDraws,
          "worker ms",split.elapsed,concurrent.elapsed);
      }
      const rgba=await trial(browser,url,size,false,scene,false,"worker-rgba");
      checkSmoke(size,scene,rgba,concurrent);
      await checkPairs(browser,url,size,scene,concurrent);
      const separate=await trial(browser,url,size,false,scene,false,"worker-separate");
      assert.deepEqual(separate.state,concurrent.state,"combined wind output changed world");
      assert.equal(separate.pressure,concurrent.pressure);
      assert.equal(separate.velocity,concurrent.velocity,"projected velocity diverged");
      assert.equal(separate.readPixels,concurrent.readPixels);
      console.log("WIND_PROJECTION",size,scene,"separate/combined ms",separate.elapsed,concurrent.elapsed,
        "matched projected velocity",concurrent.velocity,"steps",concurrent.steps);
      console.log("PACKED_PRESSURE",size,scene,"scalar/packed worker ms",scalar.elapsed,concurrent.elapsed,
        "tiled steps",concurrent.packedSteps,"of",concurrent.steps,"pressure hash",concurrent.pressure);
      console.log("WIND_WORKER",size,scene,"main/worker ms",local.elapsed,concurrent.elapsed,
        "matched",concurrent.state.samples.length,"wind and world checkpoints plus final smoke",
        "rows read",concurrent.readRows,"of",size*concurrent.steps);
    }
    assert.equal(original.clipped,0);
    assert.equal(local.clipped%25,0);
    assert.equal(local.uploads,original.uploads);
    if(scene==="broad")assert.equal(local.clipped,0);
    if(scene!=="broad")assert(local.saved>=20,"expected bounded pressure work "+JSON.stringify(local));
    assert.deepEqual(local.state,original.state,"wind or world divergence "+size+" "+scene);
    console.log("WIND_PARITY",size,scene,local.steps,"steps, identical wind and world snapshots;",
      "ms",original.elapsed,local.elapsed,"pressure pixel savings %",local.saved,
      "upload savings %",local.uploadSaved,"other clipped draws",local.otherClips,
      "read/copy savings %",local.readSaved,local.copySaved,"recovered synchronous reads",local.synchronous,
      "overlap",local.overlap,"polls",local.polls,"signals",local.signals,"early submits",original.flushes,local.flushes,"delivery ms p50/p95/max",original.delivery,local.delivery);
  }
};
