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
const packedPressureSample = require("./glsl/packed-pressure-sample.glsl");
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

// Share the existing textures. A failed program or either incomplete
// orientation disables this pair without affecting the other passes.
function pairedTargets(gl,Program,swap,output,source,swapFirst=false){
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
    for(const [texture] of [swap.read,swap.write]){
      const fbo=gl.createFramebuffer();
      if(!fbo)throw Error("No paired target");
      targets.set(texture,fbo);
      gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,swapFirst?texture:output[0],0);
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT1,gl.TEXTURE_2D,swapFirst?output[0]:texture,0);
      gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
      if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)
        throw Error("Mixed wind outputs unavailable");
    }
    const vertex=compile(gl.VERTEX_SHADER,baseVertex
      .replace(/\battribute\b/g,"layout(location=0) in").replace(/\bvarying\b/g,"out"));
    const fragment=compile(gl.FRAGMENT_SHADER,source);
    return {program:new Program(vertex,fragment),targets};
  }catch(error){
    for(const fbo of targets.values())gl.deleteFramebuffer(fbo);
    console.warn("Using separate wind passes",error);
    return null;
  }finally{
    for(const shader of shaders)gl.deleteShader(shader);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);
  }
}

// Use the same expressions and interpolated coordinates as the individual
// programs. Only remove declarations shared between both fragment stages.
function pairedSource(first,second){
  const stage=(src,name)=>src.replace(/\bvarying\b/g,"in").replace(/\btexture2D\b/g,"texture")
    .replace(/\bgl_FragColor\b/g,name+"Result").replace(/\bmain\b/g,name+"Pass");
  const extra=second.replace(/varying\s+vec2\s+vUv\s*;/g,"")
    .replace(/uniform\s+sampler2D\s+uVelocity\s*;/g,"");
  return `
    layout(location=0) out highp vec4 firstResult;
    layout(location=1) out highp vec4 pairedResult;
    ${stage(first,"first")}
    ${stage(extra,"paired")}
    void main(){firstPass();pairedPass();}`;
}

export function smokeCurl(gl,Program,density,curl,linear){
  const smoke=linear?advectionShaderString:advectionManualFilteringShaderString;
  return pairedTargets(gl,Program,density,curl,pairedSource(smoke,curlShaderString),true);
}

export function pressureInputs(gl,Program,pressure,divergence){
  return pairedTargets(gl,Program,pressure,divergence,
    pairedSource(divergenceShaderString,clearShaderString));
}

export function windProjection(gl,Program,velocity,output,size=null){
    let gradient=gradientSubtractShaderString
      .replace(/\bvarying\b/g,"in").replace(/\btexture2D\b/g,"texture")
      .replace(/\bgl_FragColor\b/g,"nextVelocity").replace(/\bmain\b/g,"projectVelocity");
    if(size){
      gradient=gradient.replace("uniform sampler2D uPressure;",packedPressureSample);
      for(const [name,offset] of [["L","-1,0"],["R","1,0"],["T","0,1"],["B","0,-1"]]){
        gradient=gradient.replace(`texture(uPressure, boundary(v${name})).x`,
          `packedAt(ivec2(gl_FragCoord.xy)+ivec2(${offset}))`);
      }
    }
    const center=size?"packedAt(ivec2(gl_FragCoord.xy))":"texture(uPressure,vUv).r";
    const pair=pairedTargets(gl,Program,velocity,output,`
      layout(location=0) out highp vec4 windBytes;
      layout(location=1) out highp vec4 nextVelocity;
      uniform bool uProbe;
      uniform highp sampler2D uRawVelocity;
      ${size?"":"uniform highp sampler2D uRawPressure;"}
      ${gradient}
      void main(){
        // The worker reads attachment zero. Its bytes always describe
        // the field before projection, even when the next state is zero.
        if(uProbe){
          highp ivec2 c=ivec2(gl_FragCoord.xy);
          vec2 v=texture(uRawVelocity,vUv).rg;
          float p=${size?"packedAt(c)":"texelFetch(uRawPressure,c,0).r"};
          vec2 raw=texelFetch(uRawVelocity,c,0).rg;
          bool live=any(notEqual(vec3(raw,p),vec3(0.0)));
          vec3 vp=clamp(vec3(v,p),-250.0,250.0)/500.0+vec3(0.5,0.5,0.0);
          windBytes=vec4(vp,live ? 1.0 : 0.0);
        }else{
          vec3 vp=vec3(texture(uVelocity,vUv).rg,${center});
          vp=max(vp,vec3(-250.0));
          vp=min(vp,vec3(250.0));
          windBytes=vec4(vp/500.0+vec3(0.5,0.5,0.0),0.0);
        }
        projectVelocity();
      }`);
    if(!pair)return null;
    const {program}=pair;
    program.bind();
    if(size){
      gl.uniform1i(program.uniforms.uEvenPressure,1);
      gl.uniform1i(program.uniforms.uOddPressure,4);
      gl.uniform2i(program.uniforms.uPressureSize,...size);
    }else gl.uniform1i(program.uniforms.uRawPressure,1);
    gl.uniform1i(program.uniforms.uRawVelocity,2);
    return pair;
}
