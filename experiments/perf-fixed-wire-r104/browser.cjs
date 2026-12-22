"use strict";

// These functions are serialized into a fresh, isolated browser. They never
// serve changed application JS, substitute a renderer, or request extra GPU
// readbacks. The mandatory wire trace is deliberately unfit for timing.
function init({speed, workerURL}) {
  window.stopboot = true;
  localStorage.setItem("sandspiel-simulation-speed", String(speed));
  localStorage.setItem("sandspiel-language", "en");
  const trace = window.__admission = {
    enabled:false, errors:[], submitted:0, replied:0, applied:0,
    initial:null, pulses:[], final:null, pending:0, memory:null, resets:0,
  };
  const guard = (ok, why) => { if (!ok) throw Error(why); };
  function safe(fn) {
    try { fn(); } catch (error) {
      trace.errors.push(String(error.message || error));
      if (window.UI) UI.pause();
    }
  }
  function encode(bytes) {
    if (bytes.toBase64) return bytes.toBase64();
    let binary = "";
    for (let i=0;i<bytes.length;i+=16384) binary += String.fromCharCode(...bytes.subarray(i,i+16384));
    return btoa(binary);
  }
  const ship = (channel, row) => {
    guard(trace.pending < 48, "raw exporter backpressure; no accepted partial trace");
    trace.pending++;
    window.__admissionShip(channel, row).then(
      () => trace.pending--,
      error => { trace.pending--; safe(() => { throw error; }); }
    );
  };
  // Webpack v267 instantiates the exact archived Wasm using these two async
  // methods. Never call Universe.winds(): it has real engine side effects.
  for (const method of ["instantiateStreaming","instantiate"]) {
    const original = WebAssembly[method];
    if (typeof original !== "function") continue;
    WebAssembly[method] = function (...args) {
      return original.apply(this,args).then(result => {
        const memory = (result.instance ?? result)?.exports?.memory;
        if (memory instanceof WebAssembly.Memory) {
          if (trace.memory && trace.memory !== memory) trace.errors.push("ambiguous Wasm memory");
          else trace.memory = memory;
        }
        return result;
      });
    };
  }
  const rectangleBytes = (bytes, n, box) => {
    if (!box) return "";
    const [x,y,x2,y2] = box, stride=(x2-x)*4;
    const out = new Uint8Array(stride*(y2-y));
    for(let row=y;row<y2;row++) out.set(bytes.subarray(4*(row*n+x),4*(row*n+x2)),stride*(row-y));
    return encode(out);
  };
  const packets = new WeakMap();
  const originalSet = Uint8Array.prototype.set;
  const nativeWorker = window.Worker;
  window.Worker = class extends nativeWorker {
    constructor(url,...args) {
      super(url,...args);
      this.admission = String(url)===workerURL;
      if (!this.admission) return;
      this.addEventListener("message", ({data:d}) => {
        if (!trace.enabled || d.type!=="result") return;
        safe(() => {
          const n=u.width(), count=n*n, x=d.x??0, y=d.y, w=d.cols??n, h=d.rows;
          guard(d.generation===trace.generation && d.step===trace.replied+1 && d.step<=trace.submitted,
            "unexpected/replayed worker reply");
          guard(Number.isInteger(x)&&Number.isInteger(y)&&Number.isInteger(w)&&Number.isInteger(h)&&
            x>=0&&y>=0&&w>0&&h>0&&x+w<=n&&y+h<=n&&Number.isInteger(d.x)===Number.isInteger(d.cols),
            "invalid worker rectangle");
          guard(d.buffer.byteLength===8*count,"invalid reply buffer");
          const offset=d.cols===undefined ? 4*n*y : 0;
          const bytes=new Uint8Array(d.buffer,offset,4*w*h);
          packets.set(d.buffer,{generation:d.generation,step:d.step,x,y,w,h,offset,pieces:0});
          trace.replied++;
          ship("reply",{step:d.step,generation:d.generation,rect:[x,y,w,h],wire:d.cols===undefined?"rows":"crop",raw:encode(bytes)});
        });
      });
    }
    postMessage(d,...args) {
      if(trace.enabled && this.admission && d.type==="reset") safe(() => { throw Error("unexpected epoch reset during trace"); });
      if(trace.enabled && this.admission && d.type==="step") safe(() => {
        const n=u.width(), count=n*n;
        guard(d.step===trace.submitted+1 && d.step===u.simulation_ticks(),"CPU/solver issuance gap");
        if (!trace.submitted) trace.generation=d.generation;
        guard(d.generation===trace.generation && Number.isSafeInteger(d.generation),"unexpected epoch");
        guard(d.buffer.byteLength===8*count && d.cellBox!==undefined,"unexpected worker input layout");
        guard(d.gesture==null,"unexpected gesture");
        const boxOk = b => !b || (b.length===4&&b.every(Number.isSafeInteger)&&
          b[0]>=0&&b[1]>=0&&b[0]<b[2]&&b[1]<b[3]&&b[2]<=n&&b[3]<=n);
        guard(boxOk(d.cellBox)&&boxOk(d.source),"invalid source/input rectangle");
        trace.submitted++;
        ship("issue",{step:d.step,generation:d.generation,source:d.source??null,cellBox:d.cellBox??null,
          species:encode(new Uint8Array(d.buffer,0,count)),
          burns:rectangleBytes(new Uint8Array(d.buffer,4*count,4*count),n,d.source)});
      });
      if (this.admission && d.type==="reset") trace.resets++;
      return super.postMessage(d,...args);
    }
  };
  Uint8Array.prototype.set = function(source,...args) {
    const result=originalSet.call(this,source,...args);
    if(trace.enabled && ArrayBuffer.isView(source)){
      const rec=packets.get(source.buffer);
      if(rec) safe(() => {
        const n=u.width(), rows=source.length===4*rec.w*rec.h && rec.w===n;
        const expected=rows?4*n*rec.y:4*((rec.y+rec.pieces)*n+rec.x);
        const expectedInput=rows?rec.offset:4*rec.pieces*rec.w;
        guard(this.buffer===trace.memory.buffer && this.length===4*n*n && args[0]===expected &&
          source.byteOffset===expectedInput && source.byteLength===(rows?4*n*rec.h:4*rec.w),
          "decoded worker bytes did not reach the expected real WASM destination");
        rec.pieces++;
        if(rows || rec.pieces===rec.h){
          packets.delete(source.buffer);
          guard(rec.step===trace.applied+1 && u.simulation_ticks()===rec.step+1,
            "effective field applied at wrong CPU boundary");
          trace.applied++;
          ship("apply",{step:rec.step,generation:rec.generation,at:u.simulation_ticks(),
            rect:[rec.x,rec.y,rec.w,rec.h],field:encode(this)});
        }
      });
    }
    return result;
  };
  trace.state = () => {
    guard(!document.hidden && trace.memory,"hidden tab or no Wasm memory");
    const n=u.width(), buffer=trace.memory.buffer;
    const raw=(p,bytes)=>encode(new Uint8Array(buffer,p,n*n*bytes));
    // Capture fixed buffers BEFORE later wasm-bindgen vector calls can grow memory.
    const cells=raw(u.cells(),4), heat=raw(u.temperatures(),2), births=raw(u.birth_stamps(),2), burns=raw(u.burns(),4);
    return {step:u.simulation_ticks(),wind:trace.applied,cells,heat,births,burns,
      rng:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint()),
      bank:Array.from(u.shared_bed_checkpoint()),stats:Array.from(u.ecology_stats()),
      miteBirth:Array.from(u.animal_birth_observation()),animalDeath:Array.from(u.animal_death_observation()),
      grassBirth:Array.from(u.grass_seed_birth_observation()),germination:Array.from(u.grass_germination_observation())};
  };
  trace.consume=(u,limit) => {
    if(trace.errors.length) throw Error(trace.errors.join("; "));
    const n=u.width(), S=window.species;
    guard(window.paused && !document.hidden && trace.memory,"unsafe initial replay state");
    const fixtureState=()=>{
      const stats=Array.from(u.ecology_stats());
      return {tick:u.simulation_ticks(),totals:stats.slice(25,27),animals:[stats[S.Mite],stats[S.Predator]],
        undo:u.undo_depth(),redo:u.redo_depth()};
    };
    u.reset();u.restore_simulation_ticks(0);u.restore_simulation_random_state(16,0,0);
    u.flush_undos();u.push_undo();
    const before=u.undo_depth(), key=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
    document.dispatchEvent(key);
    guard(before===1 && key.defaultPrevented && u.undo_depth()===0 && u.redo_depth()===1 && trace.resets>0,
      "application undo did not also reset actual wind pipeline");
    u.flush_undos();
    for(let x=10;x<100;x+=5)u.paint(x,90,6,S.Water);
    u.paint(140,80,3,S.Seed);u.paint(150,120,4,S.Sand);
    // Synthetic authoring, not a user save. Match the real R102 ABI and
    // leave the original brush/solver path to advance all physical cells.
    const write=(x,y,s,a,b)=>{
      const view=new Uint8Array(trace.memory.buffer,u.cells(),4*n*n);
      const i=x*n+y;
      guard(view[i*4]===S.Empty,"authored animals overlaid the wind fixture");
      view.set([s,a,b,0],4*i);
      if(s===S.Mite||s===S.Predator||s===S.Fungus)
        new Uint16Array(trace.memory.buffer,u.birth_stamps(),n*n)[i]=1;
    };
    const actor=(x,y,id)=>{
      write(x,y,id,94,0x24);write(x+1,y,S.Fungus,52,0x24);write(x,y+1,S.Soil,4,4);
    };
    for(let k=0;k<16;k++){
      const x=27+11*k,y=142+(21*k)%(n-164);
      actor(x,y,k%5?S.Mite:S.Predator);
      if(k%5===0)actor(x+3,y,S.Mite);
    }
    trace.initial=fixtureState();
    ship("state",trace.state());
    const tick=u.tick;
    u.tick=function(...args){
      safe(()=>{
        const t=u.simulation_ticks();
        if(t%120===0){
          const y=Math.floor(n*.65), sites=[];
          for(const x of [18,n-18]){
            const disk=(z,r,id)=>{
              let count=0;
              for(let dx=-r;dx<=r;dx++)for(let dy=-r;dy<=r;dy++)
                if(dx*dx+dy*dy<=r*r && u.species_at(x+dx,z+dy)===id)count++;
              return count;
            };
            u.paint(x,y,6,S.Fire);u.paint(x,y+7,4,S.Gas);
            sites.push([disk(y,3,S.Fire),disk(y+7,2,S.Gas)]);
          }
          trace.pulses.push({t,sites,material:fixtureState()});
          guard(sites.every(([fire,gas])=>fire>0&&gas>0),"fixture fire/gas absent");
        }
      });
      const result=tick.apply(this,args);
      safe(()=>{
        ship("state",trace.state());
        if(u.simulation_ticks()===limit){
          UI.pause();u.tick=tick;trace.final=fixtureState();
        }
      });
      return result;
    };
    trace.enabled=true;
    UI.play();
  };
}

// Active-source + exact read format receipt. The wrapper does not call any
// extra readPixels or change a binding, parameters, draw or state. Worker
// program is classified only after a real native draw succeeded.
function installGpu({r32=false}={}) {
  const p=WebGL2RenderingContext.prototype, draw=p.drawElements, read=p.readPixels;
  const programs=new WeakMap(), source={}, counts={}, calls=[], renderers=[], contexts=new Set(), errors=[], integer=[];
  const guard=(ok,why)=>{if(!ok)throw Error(why);};
  const safe=fn=>{try{fn();}catch(e){const m=String(e.message||e);if(!errors.includes(m))errors.push(m);}};
  function renderer(gl) {
    if(!contexts.has(gl)){
      contexts.add(gl);
      const info=gl.getExtension("WEBGL_debug_renderer_info");
      renderers.push(info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : null);
    }
  }
  p.drawElements=function(...args) {
    const result=draw.apply(this,args);
    safe(()=>{
      renderer(this);
      guard(!this.isContextLost(),"context lost");
      const program=this.getParameter(this.CURRENT_PROGRAM);
      guard(program,"missing draw program");
      let label=programs.get(program);
      if(label===undefined){
        const frag=this.getAttachedShaders(program).filter(s=>this.getShaderParameter(s,this.SHADER_TYPE)===this.FRAGMENT_SHADER);
        guard(frag.length===1,"unexpected fragment attachment count");
        const src=this.getShaderSource(frag[0]), s=src.replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,"").replace(/\s+/g,"");
        const pressure=s.includes("uniformsampler2DuPressure;")&&s.includes("uniformsampler2DuDivergence;");
        const shifted=s.includes("uniformsampler2DuBlock;")&&s.includes("uniformsampler2DuDivergence;");
        label=pressure ? s.includes("ivec2packedClampLo=max(c-1,ivec2(0));")?"clamp":
          s.includes("vec2l=c.x==0?q.xz:texelFetch(")?"legacy":"other-pressure" : shifted?"shifted":"other";
        if(label!=="other") (source[label]??=[]).push(src);
        programs.set(program,label);
      }
      counts[label]=(counts[label]??0)+1;
    });
    return result;
  };
  p.readPixels=function(...args) {
    const result=read.apply(this,args);
    safe(()=>{
      const [x,y,w,h,format,type,dest,offset=0]=args, gl=this;
      const target=gl.READ_FRAMEBUFFER, a=gl.COLOR_ATTACHMENT0;
      guard(gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) && gl.getParameter(gl.READ_BUFFER)===a,
        "readback is not native solver attachment 0");
      const fmt=(k)=>gl.getFramebufferAttachmentParameter(target,a,k);
      if(r32 && format===gl.RED_INTEGER && type===gl.UNSIGNED_INT){
        guard(integer.length<32,"integer diagnostic limit 32");
        guard(gl.checkFramebufferStatus(target)===gl.FRAMEBUFFER_COMPLETE && dest instanceof Uint32Array &&
          fmt(gl.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE)===gl.UNSIGNED_INT &&
          fmt(gl.FRAMEBUFFER_ATTACHMENT_RED_SIZE)===32 &&
          [gl.FRAMEBUFFER_ATTACHMENT_GREEN_SIZE,gl.FRAMEBUFFER_ATTACHMENT_BLUE_SIZE,
            gl.FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE].every(k=>fmt(k)===0) &&
          [gl.PACK_ROW_LENGTH,gl.PACK_SKIP_ROWS,gl.PACK_SKIP_PIXELS].every(k=>gl.getParameter(k)===0) &&
          gl.getParameter(gl.PACK_ALIGNMENT)===4 && offset+w*h<=dest.length,
          "ambiguous/non-R32UI integer diagnostic read");
        const data=new Uint8Array(dest.buffer,dest.byteOffset+offset*4,w*h*4);
        let raw="";for(let i=0;i<data.length;i+=16384)raw+=String.fromCharCode(...data.subarray(i,i+16384));
        integer.push({format:"R32UI/RED_INTEGER/UNSIGNED_INT",rect:[x,y,w,h],offset,rgbaReadsBefore:calls.length,raw:btoa(raw)});
        return;
      }
      guard(format===gl.RGBA && type===gl.UNSIGNED_BYTE && dest instanceof Uint8Array &&
        fmt(gl.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE)===gl.UNSIGNED_NORMALIZED &&
        [gl.FRAMEBUFFER_ATTACHMENT_RED_SIZE,gl.FRAMEBUFFER_ATTACHMENT_GREEN_SIZE,
          gl.FRAMEBUFFER_ATTACHMENT_BLUE_SIZE,gl.FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE].every(k=>fmt(k)===8),
        "canonical readback is not RGBA8/RGBA/UNSIGNED_BYTE");
      calls.push([x,y,w,h,offset]);
    });
    return result;
  };
  self.__admissionGPU=()=>{
    p.drawElements=draw;p.readPixels=read;
    return {source,counts,calls,renderers,errors,integer:r32?integer:null};
  };
}
module.exports={init,installGpu};
