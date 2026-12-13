let baseVertex = require("./glsl/baseVertex.glsl");
let clearShaderString = require("./glsl/clear.glsl");
let displayShaderString = require("./glsl/display.glsl");
let splatShaderString = require("./glsl/splat.glsl");
let advectionManualFilteringShaderString = require("./glsl/advectionManualFilter.glsl");
let advectionShaderString = require("./glsl/advection.glsl");
let divergenceShaderString = require("./glsl/divergence.glsl");
let curlShaderString = require("./glsl/curl.glsl");
let vorticityShaderString = require("./glsl/vorticity.glsl");
let pressureShaderString = require("./glsl/pressure.glsl");
let gradientSubtractShaderString = require("./glsl/gradientSubtract.glsl");
let velocityOutShaderString = require("./glsl/velocityOut.glsl");

function compileShaders(gl,compactSmoke=false) {
  function compileShader(type, source) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);

    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
      throw gl.getShaderInfoLog(shader);

    return shader;
  }

  const baseVertexShader = compileShader(gl.VERTEX_SHADER, baseVertex);
  const clearShader = compileShader(gl.FRAGMENT_SHADER, clearShaderString);
  const displayShader = compileShader(gl.FRAGMENT_SHADER,
    (compactSmoke ? "#define COMPACT_SMOKE\n" : "") + displayShaderString);
  const splatShader = compileShader(gl.FRAGMENT_SHADER, splatShaderString);
  const advectionManualFilteringShader = compileShader(
    gl.FRAGMENT_SHADER,
    advectionManualFilteringShaderString
  );
  const advectionShader = compileShader(
    gl.FRAGMENT_SHADER,
    advectionShaderString
  );
  const divergenceShader = compileShader(
    gl.FRAGMENT_SHADER,
    divergenceShaderString
  );
  const curlShader = compileShader(gl.FRAGMENT_SHADER, curlShaderString);
  const vorticityShader = compileShader(
    gl.FRAGMENT_SHADER,
    vorticityShaderString
  );
  const pressureShader = compileShader(
    gl.FRAGMENT_SHADER,
    pressureShaderString
  );
  const gradientSubtractShader = compileShader(
    gl.FRAGMENT_SHADER,
    gradientSubtractShaderString
  );
  const velocityOutShader = compileShader(
    gl.FRAGMENT_SHADER,
    velocityOutShaderString
  );

  return {
    baseVertexShader,
    clearShader,
    displayShader,
    splatShader,
    advectionManualFilteringShader,
    advectionShader,
    divergenceShader,
    curlShader,
    vorticityShader,
    pressureShader,
    gradientSubtractShader,
    velocityOutShader
  };
}

export { compileShaders };

// Use exactly the legacy gradient math and varying coordinates. Convert
// just the WebGL1 interface to GLSL ES 3, leaving the fallback untouched.
export function windProjection(gl,Program,velocity,output){
  const shaders=[],targets=new Map();
  function compile(type,body){
    const shader=gl.createShader(type);
    shaders.push(shader);
    gl.shaderSource(shader,"#version 300 es\n"+body);
    gl.compileShader(shader);
    if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(shader));
    return shader;
  }
  try{
    // Both ping-pong orientations must work, including after a brush splat.
    for(const [texture] of [velocity.read,velocity.write]){
      const fbo=gl.createFramebuffer();
      if(!fbo)throw Error("No projection target");
      targets.set(texture,fbo);
      gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,output[0],0);
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT1,gl.TEXTURE_2D,texture,0);
      gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
      if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)
        throw Error("Mixed wind outputs unavailable");
    }
    const vertex=compile(gl.VERTEX_SHADER,baseVertex
      .replace(/\battribute\b/g,"layout(location=0) in").replace(/\bvarying\b/g,"out"));
    const gradient=gradientSubtractShaderString
      .replace(/\bvarying\b/g,"in").replace(/\btexture2D\b/g,"texture")
      .replace(/\bgl_FragColor\b/g,"nextVelocity").replace(/\bmain\b/g,"projectVelocity");
    const fragment=compile(gl.FRAGMENT_SHADER,`
      layout(location=0) out highp vec4 windBytes;
      layout(location=1) out highp vec4 nextVelocity;
      uniform bool uProbe;
      uniform highp sampler2D uRawVelocity;
      uniform highp sampler2D uRawPressure;
      ${gradient}
      void main(){
        // The worker reads attachment zero. Its bytes always describe
        // the field before projection, even when the next state is zero.
        if(uProbe){
          highp ivec2 c=ivec2(gl_FragCoord.xy);
          vec2 v=texture(uRawVelocity,vUv).rg;
          float p=texelFetch(uRawPressure,c,0).r;
          vec2 raw=texelFetch(uRawVelocity,c,0).rg;
          bool live=any(notEqual(vec3(raw,p),vec3(0.0)));
          vec3 vp=clamp(vec3(v,p),-250.0,250.0)/500.0+vec3(0.5,0.5,0.0);
          windBytes=vec4(vp,live ? 1.0 : 0.0);
        }else{
          vec3 vp=vec3(texture(uVelocity,vUv).rg,texture(uPressure,vUv).r);
          vp=max(vp,vec3(-250.0));
          vp=min(vp,vec3(250.0));
          windBytes=vec4(vp/500.0+vec3(0.5,0.5,0.0),0.0);
        }
        projectVelocity();
      }`);
    const program=new Program(vertex,fragment);
    program.bind();
    gl.uniform1i(program.uniforms.uRawPressure,1);
    gl.uniform1i(program.uniforms.uRawVelocity,2);
    return {program,targets};
  }catch(error){
    for(const fbo of targets.values())gl.deleteFramebuffer(fbo);
    console.warn("Using separate wind output and projection",error);
    return null;
  }finally{
    for(const shader of shaders)gl.deleteShader(shader);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);
  }
}
