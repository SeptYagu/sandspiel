'use strict';
const {chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
(async()=>{
 const b=await chromium.launch({channel:'msedge',headless:true,args:['--use-angle=d3d11','--use-adapter-luid=0,73049']});
 try{
  const p=await b.newPage(),origin='http://localhost:43434/';
  await p.route('**/*',r=>r.request().url()===origin?r.fulfill({body:'<title>Readback diagnostic</title>',contentType:'text/html'}):r.abort());
  await p.goto(origin);
  const out=await p.evaluate(async()=>{
   const gl=document.createElement('canvas').getContext('webgl2');
   const ex=gl?.getExtension('WEBGL_debug_renderer_info');
   const gpu=ex&&gl.getParameter(ex.UNMASKED_RENDERER_WEBGL);
   if(!/Intel.*UHD Graphics 630/i.test(gpu||''))throw Error('wrong adapter '+gpu);
   gl.disable(gl.DITHER);
   const pr=gl.createProgram(), shader=(kind,source)=>{
    const s=gl.createShader(kind);gl.shaderSource(s,source);gl.compileShader(s);
    if(!gl.getShaderParameter(s,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(s));
    gl.attachShader(pr,s);gl.deleteShader(s);
   };
   shader(gl.VERTEX_SHADER,`#version 300 es
    void main(){const vec2 v[3]=vec2[3](vec2(-1.,-1.),vec2(3.,-1.),vec2(-1.,3.));gl_Position=vec4(v[gl_VertexID],0.,1.);}`);
   shader(gl.FRAGMENT_SHADER,`#version 300 es
    precision highp float;precision highp int;
    uniform uint seed; out vec4 outWind;
    void main(){
     uvec2 xy=uvec2(gl_FragCoord.xy);uint a=(xy.x*12582917u+xy.y*1165853u)^seed;
     uint d=((a^(a>>13u))*2654435761u);
     outWind=vec4(float(d&255u),float((d>>8u)&255u),float((d>>16u)&255u),float((d>>24u)&1u)*255.)/255.;
    }`);
   gl.linkProgram(pr);if(!gl.getProgramParameter(pr,gl.LINK_STATUS))throw Error(gl.getProgramInfoLog(pr));
   gl.useProgram(pr);const loc=gl.getUniformLocation(pr,'seed'), results=[];
   const q=(t,f)=>{const a=t.slice().sort((x,y)=>x-y);return a[Math.ceil(a.length*f)-1];};
   for(const [name,n,x,y,w,h] of [['300 full',300,0,0,300,300],['450 full',450,0,0,450,450],['450 clipped',450,127,113,181,197]]){
    const fb=gl.createFramebuffer(),t=gl.createTexture(),pb=gl.createBuffer(),pix=gl.PIXEL_PACK_BUFFER;
    gl.bindTexture(gl.TEXTURE_2D,t);gl.texStorage2D(gl.TEXTURE_2D,1,gl.RGBA8,n,n);
    gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,t,0);
    if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)throw Error('bad framebuffer');
    gl.viewport(0,0,n,n);gl.enable(gl.SCISSOR_TEST);gl.scissor(x,y,w,h);
    const bytes=w*h*4,dst=[new Uint8Array(bytes),new Uint8Array(bytes)];
    gl.bindBuffer(pix,pb);gl.bufferData(pix,bytes,gl.STREAM_READ);gl.bindBuffer(pix,null);
    function one(k,seed){
     const start=performance.now();
     gl.uniform1ui(loc,seed);gl.drawArrays(gl.TRIANGLES,0,3);
     if(k){gl.bindBuffer(pix,pb);gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,0);gl.getBufferSubData(pix,0,dst[k]);gl.bindBuffer(pix,null);}
     else gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,dst[k]);
     const ms=performance.now()-start;
     if(gl.getError()!==gl.NO_ERROR||gl.isContextLost())throw Error(name+' readback GL error '+k);
     return ms;
    }
    const raw=[];
    for(let j=-6;j<30;j++){
      const order=(j&1)?[1,0]:[0,1], v=[];
      for(const k of order)v[k]=one(k,((j+7)*0x19a324f)>>>0);
      const xx=(Math.abs(j)*23)%w,yy=(Math.abs(j)*31)%h,off=(yy*w+xx)*4;
      const seed=((j+7)*0x19a324f)>>>0;
      const a=(Math.imul(x+xx,12582917)+Math.imul(y+yy,1165853))^seed;
      const d=Math.imul(a^(a>>>13),2654435761)>>>0;
      const expected=[d&255,(d>>>8)&255,(d>>>16)&255,((d>>>24)&1)*255];
      if(expected.some((val,index)=>dst[0][off+index]!==val)||dst[0].some((val,index)=>dst[1][index]!==val))throw Error(name+' transfers not exact '+j);
      if(j>=0)raw.push(v);
    }
    const values=[0,1].map(k=>raw.map(x=>x[k]));
    results.push({name,bytes,tests:raw.length,p50:values.map(a=>q(a,.5)),p95:values.map(a=>q(a,.95)),difference_median:q(raw.map(([a,b])=>b-a),.5),raw_ms:raw});
    gl.deleteBuffer(pb);gl.deleteTexture(t);gl.deleteFramebuffer(fb);
   }
   gl.deleteProgram(pr);
   return {gpu,results};
  });
  console.log(JSON.stringify({version:b.version(),units:'submission plus immediately blocking readback milliseconds; synthetic output',...out}));
 }finally{await b.close()}
})().catch(e=>{console.error(e.message);process.exitCode=1});
