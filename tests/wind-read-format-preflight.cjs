'use strict';
const assert=require('node:assert/strict');
const {chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
async function main(){
 const browser=await chromium.launch({headless:true,args:['--enable-unsafe-swiftshader','--use-gl=angle','--use-angle=swiftshader']});
 try{
  const page=await browser.newPage();await page.route('**/*',r=>r.abort());
  const data=await page.evaluate(()=>{
   const out=[];
   for(const [w,h] of [[300,300],[450,450]]){
    const gl=Object.assign(document.createElement('canvas'),{width:w,height:h}).getContext('webgl2');
    if(!gl)throw Error('no WebGL2');
    const name=gl.getExtension('WEBGL_debug_renderer_info');
    const renderer=gl.getParameter(name?.UNMASKED_RENDERER_WEBGL??gl.RENDERER);
    const little=new Uint8Array(new Uint32Array([0x7a563412]).buffer)[0]===0x12;
    if(!little){out.push({w,h,renderer,little,eligible:false});continue;}
    const vs='#version 300 es\nvoid main(){ vec2 p=gl_VertexID==0?vec2(-1.,-1.):gl_VertexID==1?vec2(3.,-1.):vec2(-1.,3.);gl_Position=vec4(p,0.,1.); }';
    function shader(kind,src){const p=gl.createShader(kind);gl.shaderSource(p,src);gl.compileShader(p);if(!gl.getShaderParameter(p,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(p));return p;}
    const program=gl.createProgram();
    gl.attachShader(program,shader(gl.VERTEX_SHADER,vs));
    gl.attachShader(program,shader(gl.FRAGMENT_SHADER,'#version 300 es\n'+
      'precision highp float;precision highp int;\n'+
      'layout(location=0) out vec4 oldWind;layout(location=1) out highp uint word;\n'+
      'uniform int uWidth;uniform int uPath;\n'+
      'float halfValue(uint x){uint h=x&65535u;if((h&31744u)==31744u)h^=1024u;return unpackHalf2x16(h).x;}\n'+
      'void main(){uvec2 p=uvec2(gl_FragCoord.xy);uint i=p.y*uint(uWidth)+p.x;\n'+
      'vec3 v=vec3(halfValue(i),halfValue(i*313u+109u),halfValue(i*241u+701u));\n'+
      'if(uPath==1){float a=float(int(i%257u)-128);v=vec3(a*500.0/255.0,(a+0.5)*500.0/255.0,a*500.0/255.0);}\n'+
      'vec3 vp=clamp(v,-250.0,250.0)/500.0+vec3(0.5,0.5,0.0);\n'+
      'vec4 f=vec4(vp,(i&1u)==0u?0.0:1.0);oldWind=f;\n'+
      'uvec4 b=uvec4(roundEven(clamp(f,0.0,1.0)*255.0));word=b.x|(b.y<<8u)|(b.z<<16u)|(b.w<<24u);}\n'));
    gl.linkProgram(program);if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    gl.uniform1i(gl.getUniformLocation(program,'uWidth'),w);
    function texture(internal){const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texStorage2D(gl.TEXTURE_2D,1,internal,w,h);return t;}
    const frame=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture(gl.RGBA8),0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT1,gl.TEXTURE_2D,texture(gl.R32UI),0);
    const fb=gl.checkFramebufferStatus(gl.FRAMEBUFFER);
    if(fb!==gl.FRAMEBUFFER_COMPLETE){out.push({w,h,renderer,little,eligible:false,fb});continue;}
    gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
    gl.viewport(0,0,w,h);
    const path=gl.getUniformLocation(program,'uPath');
    gl.readBuffer(gl.COLOR_ATTACHMENT1);
    const implementation=[gl.getParameter(gl.IMPLEMENTATION_COLOR_READ_FORMAT),gl.getParameter(gl.IMPLEMENTATION_COLOR_READ_TYPE)];
    const cases=[];
    for(const fixture of [0,1]){
     gl.uniform1i(path,fixture);gl.drawArrays(gl.TRIANGLES,0,3);
     const ge=gl.getError();if(ge)throw Error('draw '+ge);
     // Production has both whole-grid and tightly packed cropped transfers.
     for(const [x,y,cols,rows] of [[0,0,w,h],[17,11,181,197],[w-33,h-47,33,47]]){
      const old=new Uint8Array(cols*rows*4), words=new Uint32Array(cols*rows);
      old.fill(127);words.fill(0x7f7f7f7f);
      gl.readBuffer(gl.COLOR_ATTACHMENT0);gl.readPixels(x,y,cols,rows,gl.RGBA,gl.UNSIGNED_BYTE,old);
      if(gl.getError()||old[3]===127||old[old.length-1]===127)throw Error('reference transfer');
      gl.readBuffer(gl.COLOR_ATTACHMENT1);gl.readPixels(x,y,cols,rows,gl.RED_INTEGER,gl.UNSIGNED_INT,words);
      const error=gl.getError();
      if(error){cases.push({fixture,x,y,cols,rows,error});continue;}
      const actual=new Uint8Array(words.buffer);
      let differences=0, largest=0,example=null;
      for(let i=0;i<old.length;i++)if(old[i]!==actual[i]){
        differences++;largest=Math.max(largest,Math.abs(old[i]-actual[i]));
        if(!example)example={i,old:old[i],new:actual[i]};
      }
      if(actual[3]===127||actual[actual.length-1]===127)throw Error('integer transfer untouched');
      cases.push({fixture,x,y,cols,rows,pixels:cols*rows,differences,largest,example});
     }
    }
    out.push({w,h,renderer,little,fb,implementation,cases,eligible:cases.every(c=>!c.error&&!c.differences)});
    gl.getExtension('WEBGL_lose_context')?.loseContext();
   }
   return out;
  });
  assert.equal(data.length,2);
  for(const d of data){if(d.cases)assert.equal(d.cases.length,6);console.log(JSON.stringify(d));}
 }finally{await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
