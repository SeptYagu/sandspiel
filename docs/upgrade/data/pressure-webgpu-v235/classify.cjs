"use strict";
const fs=require('node:fs'), z=require('node:zlib'), pth=require('node:path');
const {chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
const mode=process.argv[2], dir=__dirname;
const rows=JSON.parse(z.gunzipSync(fs.readFileSync(pth.join(dir,'checks.json.gz'))));
const src=fs.readFileSync(pth.join(dir,'baseline.wgsl'),'utf8');
const rne=`
fn asHalf(v:f32)->u32 {
  let a=bitcast<u32>(v);
  let sign=(a>>16u)&0x8000u;
  let e=(a>>23u)&255u;
  let m=a&0x7fffffu;
  if(e>=143u){return sign|0x7c00u;}
  if(e<102u){return sign;}
  if(e<113u){
    let s=126u-e;
    let mant=m|0x800000u;
    let q=mant>>s;
    let rest=mant&((1u<<s)-1u);
    let mid=1u<<(s-1u);
    return sign|(q+u32(rest>mid||(rest==mid&&(q&1u)!=0u)));
  }
  let q=((e-112u)<<10u)|(m>>13u);
  let rest=m&8191u;
  return sign|(q+u32(rest>4096u||(rest==4096u&&(q&1u)!=0u)));
}
fn rawPair(v:vec2<f32>)->u32 {return asHalf(v.x)|(asHalf(v.y)<<16u);}
fn rawInit(word:u32,index:u32)->u32 {return (word>>(index*16u))&65535u;}
`;
const staged=src.replace(/pack2x16float\(vec2<f32>\(unpack2x16float\((\w+)\[ia\]\)\[xa\],unpack2x16float\(\1\[ib\]\)\[xb\]\)\)/g,
  'rawInit($1[ia],xa)|(rawInit($1[ib],xb)<<16u)').replace('let output=pack2x16float(', 'let output=rawPair(');
if(staged===src||staged.includes('unpack2x16float(src'))throw Error('source transformation');
const short=s=>s.replace('const STEP_COUNT: u32 = 5u;','const STEP_COUNT: u32 = 1u;');
const sh=[short(src),short(rne+staged),src,rne+staged];
(async()=>{
 const cloud=mode==='cloud';
 if(!cloud&&!/^\d+,\d+$/.test(mode||''))throw Error('adapter selection required');
 const runtime=cloud?require(process.env.DOT_CHROMIUM_RUNTIME):null;
 const b=await chromium.launch(cloud?{headless:true,executablePath:await runtime.executablePath(),args:[...runtime.args,'--enable-unsafe-webgpu','--use-webgpu-adapter=swiftshader']}:{channel:'msedge',headless:true,args:['--use-angle=d3d11','--use-adapter-luid='+mode]});
 try{
  const p=await b.newPage();const origin='http://localhost:43434/';
  await p.route('**/*',r=>r.request().url()===origin?r.fulfill({body:'<title>Pressure comparison</title>',contentType:'text/html'}):r.abort());await p.goto(origin);
  const ret=await p.evaluate(async({sh,rows,cloud,mode})=>{
   const ad=await navigator.gpu?.requestAdapter({forceFallbackAdapter:cloud,powerPreference:mode==='0,68403'?'high-performance':'low-power'});
   if(!ad)throw Error('no WebGPU adapter');
   const {vendor,architecture,isFallbackAdapter}=ad.info;
   if(!cloud&&(isFallbackAdapter!==false||!(mode==='0,68403'?/nvidia/i:/intel/i).test(vendor)))throw Error('wrong adapter '+vendor+' '+isFallbackAdapter);
   const dev=await ad.requestDevice();
   const make=(size,usage)=>dev.createBuffer({size,usage});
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
   function glReference(row,init,diverge){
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
    const d=tex(pack(diverge)),state=[tex(pack(init)),tex(null)],fb=gl.createFramebuffer(),a=new Float32Array(w*h),r=new Map();
    gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.viewport(0,0,rw,rh);gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,d);
    for(let j=1;j<=25;j++){
     gl.activeTexture(gl.TEXTURE1);gl.bindTexture(gl.TEXTURE_2D,state[(j-1)%2]);
     gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,state[j%2],0);
     if(j===1&&gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)throw Error('invalid WebGL2 framebuffer');
     gl.drawArrays(gl.TRIANGLES,0,3);
     if(j!==1&&j!==5&&j!==25)continue;
     gl.readPixels(0,0,rw,rh,gl.RGBA,gl.FLOAT,a);
     if(gl.getError()!==gl.NO_ERROR)throw Error('WebGL2 readback failed');
     const u=new Uint16Array(w*h);
     for(let y=0;y<rh;y++)for(let x=0;x<rw;x++)for(let k=0;k<4;k++)u[x*2+(k&1)+(y*2+(k>>1))*w]=half(a[(x+y*rw)*4+k]);
     r.set(j,u);
    }
    const e=gl.getExtension('WEBGL_debug_renderer_info');r.renderer=e&&gl.getParameter(e.UNMASKED_RENDERER_WEBGL);
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return r;
   }
   const logs=[];
   for(const row of rows){
    const {w,h}=row,s=w+(w%2),a=dec(row.pressure),d=dec(row.divergence);
    const phase={};let old=a;
    for(let j=1;j<=25;j++){
     const n=new Uint16Array(a.length);
     for(let y=0;y<h;y++)for(let x=0;x<w;x++){
      const i=y*s+x,l=halfVal[old[y*s+Math.max(x-1,0)]],r=halfVal[old[y*s+Math.min(x+1,w-1)]],b=halfVal[old[Math.max(y-1,0)*s+x]],t=halfVal[old[Math.min(y+1,h-1)*s+x]];
      n[i]=half(f(f(f(f(f(l+r)+b)+t)-halfVal[d[i]])*.25));
     }
     old=n;
     if(j===1||j===5||j===25) phase[j]=old;
     if(j%5===0&&(await hash(old))!==row.expected[j/5-1])throw Error('host oracle error '+w+' '+j);
    }
    const glSteps=glReference(row,a,d);
    if(!cloud&&glSteps.size&&!(mode==="0,68403"?/nvidia/i:/intel/i).test(glSteps.renderer||""))throw Error("wrong GL adapter "+glSteps.renderer);
    const storage=GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC|GPUBufferUsage.COPY_DST;
    const ab=make(a.byteLength,storage), bb=make(a.byteLength,storage), db=make(a.byteLength,storage), gb=make(16,GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST), rb=make(a.byteLength,GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ);
    dev.queue.writeBuffer(db,0,d);dev.queue.writeBuffer(gb,0,new Uint32Array([w,h,s/2,0]));
    for(let arm=0;arm<sh.length;arm++){
     const mod=dev.createShaderModule({code:sh[arm]});
     const errs=(await mod.getCompilationInfo()).messages.filter(x=>x.type==='error');
     if(errs.length)throw Error(errs.map(x=>x.message).join(';'));
     const pp=await dev.createComputePipelineAsync({layout:'auto',compute:{module:mod,entryPoint:'solve'}});
     const groups=[[ab,bb],[bb,ab]].map(([inn,out])=>dev.createBindGroup({layout:pp.getBindGroupLayout(0),entries:[gb,inn,db,out].map((buffer,binding)=>({binding,resource:{buffer}}))}));
     dev.queue.writeBuffer(ab,0,a);
     for(let k=0;k<(arm<2?1:5);k++){
      const enc=dev.createCommandEncoder(),pass=enc.beginComputePass();
      pass.setPipeline(pp);pass.setBindGroup(0,groups[k%2]);pass.dispatchWorkgroups(Math.ceil(w/16),Math.ceil(h/16));pass.end();
      if(k===0||k===4)enc.copyBufferToBuffer(k%2?ab:bb,0,rb,0,a.byteLength);
      dev.queue.submit([enc.finish()]);
      if(k!==0&&k!==4)continue;
      await rb.mapAsync(GPUMapMode.READ);
      const got=new Uint16Array(rb.getMappedRange());
      const step=arm<2?1:(k+1)*5,want=phase[step];
      const n={different:0,signedZero:0,unit:0,under:0,over:0,edge:0,seams:0}, examples=[];
      for(let i=0;i<got.length;i++)if(got[i]!==want[i]){
       const x=i%s,y=Math.floor(i/s), a=got[i],b=want[i];
       n.different++;if((a&32767)===0&&(b&32767)===0)n.signedZero++;
       if(Math.abs(a-b)===1)n.unit++;
       if(Math.abs(halfVal[a])<Math.abs(halfVal[b]))n.under++;
       if(Math.abs(halfVal[a])>Math.abs(halfVal[b]))n.over++;
       if(x===0||y===0||x===w-1||y===h-1)n.edge++;
       if(x%16<=0||y%16<=0||x%16===15||y%16===15)n.seams++;
       if(examples.length<8)examples.push([x,y,a.toString(16),b.toString(16)]);
      }
      const gl=glSteps.get(step);
      let vsGL=0,hostVsGL=0;
      if(gl)for(let i=0;i<gl.length;i++){vsGL+=Number(got[i]!==gl[i]);hostVsGL+=Number(want[i]!==gl[i]);}
      logs.push({w,h,arm,step,...n,examples,vsGL:gl?vsGL:null,hostVsGL:gl?hostVsGL:null,renderer:glSteps.renderer,sha:await hash(got)});
      rb.unmap();
     }
    }
    for(const x of [ab,bb,db,gb,rb])x.destroy();
   }
   dev.destroy();return {vendor,architecture,isFallbackAdapter,logs};
  },{sh,rows,cloud,mode});
  console.log(JSON.stringify({version:b.version(),...ret}));
 }finally{await b.close()}
})().catch(e=>{console.error(e.message);process.exitCode=1});
