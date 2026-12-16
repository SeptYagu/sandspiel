"use strict";
const fs=require('node:fs'), z=require('node:zlib'), pth=require('node:path');
const {chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
const dir=__dirname;
const rows=JSON.parse(z.gunzipSync(fs.readFileSync(pth.join(dir,'checks.json.gz'))));
(async()=>{
 const b=await chromium.launch({channel:'msedge',headless:true,args:['--use-angle=d3d11','--use-adapter-luid=0,73049']});
 try{
  const p=await b.newPage(),origin='http://localhost:43434/';
  await p.route('**/*',r=>r.request().url()===origin?r.fulfill({body:'<title>WebGL pressure timing</title>',contentType:'text/html'}):r.abort());await p.goto(origin);
  const ret=await p.evaluate(async rows=>{
   const dec=s=>new Uint16Array(Uint8Array.from(atob(s),x=>x.charCodeAt(0)).buffer);
   const hash=async a=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',a))).map(x=>x.toString(16).padStart(2,'0')).join('');
   const halfVal=Array.from({length:65536},(_,i)=>{const m=i&1023,e=(i>>10)&31;const k=e?2**(e-15)*(1+m/1024):2**-24*m;return i&0x8000?-k:k;});
   const get=new DataView(new ArrayBuffer(4)), f=Math.fround;
   function half(x){
    get.setFloat32(0,x,true);
    const u=get.getUint32(0,true), sign=(u>>>16)&32768,e=(u>>>23)&255,m=u&0x7fffff;
    if(e>=143)return sign|31744;if(e<102)return sign;
    const s=e<113?126-e:13,n=e<113?m|0x800000:m,q=(e<113?0:(e-112)<<10)+(n>>>s),rem=n&((1<<s)-1),mid=1<<(s-1);
    return sign|(q+Number(rem>mid||(rem===mid&&(q&1)!==0)));
   }
   async function glReference(row,init,diverge){
    const {w,h}=row;if(w%2||h%2)return new Map();
    const gl=document.createElement('canvas').getContext('webgl2');
    if(!gl||!gl.getExtension('EXT_color_buffer_float'))throw Error('missing WebGL2 RGBA16F support');
    const rw=w/2,rh=h/2;const pr=gl.createProgram();
    const add=(type,code)=>{const s=gl.createShader(type);gl.shaderSource(s,code);gl.compileShader(s);if(!gl.getShaderParameter(s,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(s));gl.attachShader(pr,s);gl.deleteShader(s);};
    add(gl.VERTEX_SHADER,`#version 300 es
    void main(){ const vec2 p[3]=vec2[3](vec2(-1.,-1.),vec2(3.,-1.),vec2(-1.,3.)); gl_Position=vec4(p[gl_VertexID],0.,1.); }`);
    add(gl.FRAGMENT_SHADER,`#version 300 es
    precision highp float; precision highp int;
    uniform highp sampler2D uDivergence;
    uniform highp sampler2D uPressure;
    out vec4 result;
    void main(){
      ivec2 c=ivec2(gl_FragCoord.xy),last=textureSize(uPressure,0)-1;
      vec4 q=texelFetch(uPressure,c,0);
      vec2 l=c.x==0 ? q.xz : texelFetch(uPressure,c-ivec2(1,0),0).yw;
      vec2 r=c.x==last.x ? q.yw : texelFetch(uPressure,c+ivec2(1,0),0).xz;
      vec2 b=c.y==0 ? q.xy : texelFetch(uPressure,c-ivec2(0,1),0).zw;
      vec2 t=c.y==last.y ? q.zw : texelFetch(uPressure,c+ivec2(0,1),0).xy;
      vec4 L=vec4(l.x,q.x,l.y,q.z);
      vec4 R=vec4(q.y,r.x,q.w,r.y);
      vec4 B=vec4(b,q.xy);
      vec4 T=vec4(q.zw,t);
      vec4 divergence=texelFetch(uDivergence,c,0);
      result=(L+R+B+T-divergence)*0.25;
    }`);
    gl.linkProgram(pr);if(!gl.getProgramParameter(pr,gl.LINK_STATUS))throw Error(gl.getProgramInfoLog(pr));
    gl.useProgram(pr);gl.uniform1i(gl.getUniformLocation(pr,'uDivergence'),0);gl.uniform1i(gl.getUniformLocation(pr,'uPressure'),1);
    const pack=val=>{const b=new Uint16Array(val.length);for(let y=0;y<rh;y++)for(let x=0;x<rw;x++)for(let k=0;k<4;k++)b[(x+y*rw)*4+k]=val[x*2+(k&1)+(y*2+(k>>1))*w];return b;};
    const tex=b=>{const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA16F,rw,rh,0,gl.RGBA,gl.HALF_FLOAT,b);return t;};
    const d=tex(pack(diverge)), initial=tex(pack(init)), state=[tex(null),tex(null)];
    const fbs=state.map(t=>{
      const fb=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,fb);
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,t,0);
      if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)throw Error('incomplete RGBA16F target');
      return fb;
    });
    const timer=gl.getExtension('EXT_disjoint_timer_query_webgl2');
    const dbg=gl.getExtension('WEBGL_debug_renderer_info');
    const renderer=dbg&&gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL);
    if(!/Intel.*UHD Graphics 630/i.test(renderer||''))throw Error('wrong WebGL adapter '+renderer);
    if(!timer)throw Error('EXT_disjoint_timer_query_webgl2 unavailable');
    gl.disable(gl.DITHER);gl.viewport(0,0,rw,rh);
    gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,d);
    gl.activeTexture(gl.TEXTURE1);
    function draw() {
      let input=initial;
      for(let k=0;k<25;k++){
        gl.bindFramebuffer(gl.FRAMEBUFFER,fbs[k&1]);
        gl.bindTexture(gl.TEXTURE_2D,input);
        gl.drawArrays(gl.TRIANGLES,0,3);
        input=state[k&1];
      }
    }
    async function verify(phase){
      gl.bindFramebuffer(gl.FRAMEBUFFER,fbs[0]);
      const a=new Float32Array(w*h);gl.readPixels(0,0,rw,rh,gl.RGBA,gl.FLOAT,a);
      if(gl.getError()!==gl.NO_ERROR)throw Error('WebGL2 readback failed');
      const u=new Uint16Array(w*h);
      for(let y=0;y<rh;y++)for(let x=0;x<rw;x++)for(let k=0;k<4;k++)u[x*2+(k&1)+(y*2+(k>>1))*w]=half(a[(x+y*rw)*4+k]);
      const actual=await hash(u);
      if(actual!==row.expected[0])throw Error(phase+' exact WebGL oracle failed '+w+': '+actual);
      return actual;
    }
    draw();
    const pre=await verify('pre');
    async function one() {
      const query=gl.createQuery();
      try{
        if(gl.getParameter(timer.GPU_DISJOINT_EXT))throw Error('disjoint before sample');
        gl.beginQuery(timer.TIME_ELAPSED_EXT,query);draw();gl.endQuery(timer.TIME_ELAPSED_EXT);
        gl.flush();
        const end=performance.now()+2500;
        while(!gl.getQueryParameter(query,gl.QUERY_RESULT_AVAILABLE)){
          if(gl.isContextLost()||performance.now()>end)throw Error('query unavailable');
          await new Promise(r=>setTimeout(r,1));
        }
        if(gl.getParameter(timer.GPU_DISJOINT_EXT)||gl.getError()!==gl.NO_ERROR)throw Error('disjoint/error in sample');
        const ms=gl.getQueryParameter(query,gl.QUERY_RESULT)/1e6;
        if(!Number.isFinite(ms)||ms<=0)throw Error('invalid elapsed duration');
        return ms;
      }finally{gl.deleteQuery(query);}
    }
    for(let j=0;j<3;j++)await one();
    const raw=[];
    for(let j=0;j<15;j++)raw.push(await one());
    const post=await verify('post');
    const sorted=raw.slice().sort((a,b)=>a-b);
    for(const f of fbs)gl.deleteFramebuffer(f);
    for(const t of [initial,d,...state])gl.deleteTexture(t);
    gl.deleteProgram(pr);
    return {w,h,renderer,pre,post,raw_ms:raw,p50_ms:sorted[Math.ceil(.5*raw.length)-1],p95_ms:sorted[Math.ceil(.95*raw.length)-1],checks:raw.length};
   }
   const out=[];
   if(rows.length!==2||rows.some(r=>r.w!==r.h||![300,450].includes(r.w)||r.expected.length!==1))throw Error('unexpected matched fixture');
   for(const r of rows)out.push(await glReference(r,dec(r.pressure),dec(r.divergence)));
   return out;
  },rows);
  console.log(JSON.stringify({version:b.version(),isolated:'25 packed WebGL RGBA16F draws only',cases:ret}));
 }finally{await b.close();}
})().catch(e=>{console.error(e.message);process.exitCode=1});
