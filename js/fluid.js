// MIT License

// Copyright (c) 2017 Pavel Dobryakov

// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:

// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.

// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
"use strict";
import { compileShaders, windProjection, smokeCurl, pressureInputs } from "./fluidShaders";
import { createWindReadback } from "./windReadback";
import { pressurePrograms } from "./pressure-programs";
import { packedPressure } from "./packed-pressure";
import { pairedPressure } from "./paired-pressure";
import { sourceBox } from "./wind-pipeline.mjs";
import { pressureDomain } from "./pressure-domain.mjs";

let fluidColor = [1, 1, 0.8];
export function createFluidContext(canvas) {
  const params = {
    alpha: false,
    depth: false,
    stencil: false,
    antialias: false,
    preserveDrawingBuffer: false,
  };

  let gl = canvas.getContext("webgl2", params);
  const isWebGL2 = !!gl;
  if (!isWebGL2)
    gl =
      canvas.getContext("webgl", params) ||
      canvas.getContext("experimental-webgl", params);

  if (!gl) throw Error('WebGL unavailable');
  let halfFloat;
  let supportLinearFiltering;
  if (isWebGL2) {
    halfFloat = gl.getExtension("EXT_color_buffer_float");
    supportLinearFiltering = gl.getExtension("OES_texture_float_linear");
  } else {
    halfFloat = gl.getExtension("OES_texture_half_float");
    supportLinearFiltering = gl.getExtension("OES_texture_half_float_linear");
  }

  if (!isWebGL2 && !halfFloat) throw Error('WebGL half-float textures unavailable');
  gl.clearColor(0.0, 0.0, 0.0, 0.0);

  const halfFloatTexType = isWebGL2
    ? gl.HALF_FLOAT
    : halfFloat.HALF_FLOAT_OES;
  let formatRGBA;
  let formatRG;
  let formatR;

  if (isWebGL2) {
    formatRGBA = getSupportedFormat(
      gl,
      gl.RGBA16F,
      gl.RGBA,
      halfFloatTexType
    );
    formatRG = getSupportedFormat(gl, gl.RG16F, gl.RG, halfFloatTexType);
    formatR = getSupportedFormat(gl, gl.R16F, gl.RED, halfFloatTexType);
  } else {
    formatRGBA = getSupportedFormat(gl, gl.RGBA, gl.RGBA, halfFloatTexType);
    formatRG = getSupportedFormat(gl, gl.RGBA, gl.RGBA, halfFloatTexType);
    formatR = getSupportedFormat(gl, gl.RGBA, gl.RGBA, halfFloatTexType);
  }

  if (!formatRGBA || !formatRG || !formatR) throw Error('Unsupported WebGL texture format');
  return {
    gl, isWebGL2,
    ext: {
      formatRGBA,
      formatRG,
      formatR,
      halfFloatTexType,
      supportLinearFiltering,
    },
  };
}

function getSupportedFormat(gl, internalFormat, format, type) {
  if (!supportRenderTextureFormat(gl, internalFormat, format, type)) {
    switch (internalFormat) {
      case gl.R16F:
        return getSupportedFormat(gl, gl.RG16F, gl.RG, type);
      case gl.RG16F:
        return getSupportedFormat(gl, gl.RGBA16F, gl.RGBA, type);
      default:
        return null;
    }
  }

  return {
    internalFormat,
    format,
  };
}

function supportRenderTextureFormat(gl, internalFormat, format, type) {
  let texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texImage2D(
    gl.TEXTURE_2D,
    0,
    internalFormat,
    4,
    4,
    0,
    format,
    type,
    null
  );

  let fbo = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(
    gl.FRAMEBUFFER,
    gl.COLOR_ATTACHMENT0,
    gl.TEXTURE_2D,
    texture,
    0
  );

  const status = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);
  gl.deleteFramebuffer(fbo);
  gl.deleteTexture(texture);
  return status===gl.FRAMEBUFFER_COMPLETE;
}

function startFluid({ grids, context, asynchronous, mode }) {
  const {width,height}=grids;
  const canvas=context.gl.canvas;
  canvas.width = width;
  canvas.height = height;
  let config = {
    TEXTURE_DOWNSAMPLE: 0,
    DENSITY_DISSIPATION: 0.98,
    VELOCITY_DISSIPATION: 0.99,
    PRESSURE_DISSIPATION: 0.8,
    PRESSURE_ITERATIONS: 25,
    CURL: 15,
    SPLAT_RADIUS: 0.005,
  };

  let windGesture = null;

  const { gl, ext, isWebGL2 } = context;
  // Keep the interpolation math identical across playback rates. The
  // manual advection shader fetches four texel centres and blends them
  // in grid coordinates. Do not filter the individual taps again.
  const linear=mode==="worker-linear" && grids.onRows && ext.supportLinearFiltering;
  const filter=linear ? gl.LINEAR : gl.NEAREST;
  // Burns add the same scalar to every channel, and the brush has R=G.
  // Keep R and B at full resolution and precision. Alpha is never sampled
  // by the display or feedback. Leave the main thread as the reference.
  const compactSmoke=!!grids.onRows && isWebGL2 && mode!=="worker-rgba" &&
    ext.formatRG.internalFormat===gl.RG16F && fluidColor[0]===fluidColor[1];
  let {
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
    velocityOutShader,
  } = compileShaders(gl,compactSmoke);

  class GLProgram {
    constructor(vertexShader, fragmentShader) {
      this.uniforms = {};
      this.program = gl.createProgram();

      gl.attachShader(this.program, vertexShader);
      gl.attachShader(this.program, fragmentShader);
      gl.linkProgram(this.program);

      if (!gl.getProgramParameter(this.program, gl.LINK_STATUS)) {
        const info=gl.getProgramInfoLog(this.program);
        gl.deleteProgram(this.program);
        throw Error(info);
      }

      const uniformCount = gl.getProgramParameter(
        this.program,
        gl.ACTIVE_UNIFORMS
      );
      for (let i = 0; i < uniformCount; i++) {
        const uniformName = gl.getActiveUniform(this.program, i).name;
        this.uniforms[uniformName] = gl.getUniformLocation(
          this.program,
          uniformName
        );
      }
    }

    // Uniforms belong to the linked program. Reset/undo clears texture
    // contents without relinking. Context recovery creates new programs.
    needsSetup() {
      if(this.configured)return false;
      this.configured=mode!=="worker-repeat-uniforms";
      return true;
    }

    bind() {
      gl.useProgram(this.program);
    }
  }

  let texWidth;
  let texHeight;
  let density;
  let velocity;
  let velocityOut;
  let burns;
  let cells;
  let divergence;
  let curl;
  let pressure;
  initFramebuffers();

  const clearProgram = new GLProgram(baseVertexShader, clearShader);
  const displayProgram = new GLProgram(baseVertexShader, displayShader);
  // Reference switch for same-browser differential replays.
  const local = isWebGL2 && texWidth===width && texHeight===height && mode!=="reference"
    ? pressurePrograms(gl,GLProgram) : null;
  const domain = local && pressureDomain(texWidth,texHeight,config.PRESSURE_ITERATIONS);
  const fullVelocityOutProgram = new GLProgram(baseVertexShader, velocityOutShader);
  const splatProgram = new GLProgram(baseVertexShader, splatShader);
  const advectionProgram = new GLProgram(
    baseVertexShader,
    linear
      ? advectionShader
      : advectionManualFilteringShader
  );
  const divergenceProgram = new GLProgram(baseVertexShader, divergenceShader);
  const curlProgram = new GLProgram(baseVertexShader, curlShader);
  const vorticityProgram = new GLProgram(baseVertexShader, vorticityShader);
  const fullPressureProgram = new GLProgram(baseVertexShader, pressureShader);
  const gradientSubtractProgram = new GLProgram(
    baseVertexShader,
    gradientSubtractShader
  );

  function initFramebuffers() {
    texWidth = gl.drawingBufferWidth >> config.TEXTURE_DOWNSAMPLE;
    texHeight = gl.drawingBufferHeight >> config.TEXTURE_DOWNSAMPLE;

    const texType = ext.halfFloatTexType;
    const smoke = compactSmoke ? ext.formatRG : ext.formatRGBA;
    const rg = ext.formatRG;
    const r = ext.formatR;

    velocity = createDoubleFBO(
      0,
      texWidth,
      texHeight,
      rg.internalFormat,
      rg.format,
      texType,
      filter
    );
    density = createDoubleFBO(
      2,
      texWidth,
      texHeight,
      smoke.internalFormat,
      smoke.format,
      texType,
      filter
    );
    divergence = createFBO(
      4,
      texWidth,
      texHeight,
      r.internalFormat,
      r.format,
      texType,
      gl.NEAREST
    );
    curl = createFBO(
      5,
      texWidth,
      texHeight,
      r.internalFormat,
      r.format,
      texType,
      gl.NEAREST
    );
    pressure = createDoubleFBO(
      6,
      texWidth,
      texHeight,
      r.internalFormat,
      r.format,
      texType,
      gl.NEAREST
    );
    // Projection reads only the red channel. Worker R8 rows can have an
    // odd number of bytes or a stride of 450, so do not pad them to four.
    if(grids.speciesBox)gl.pixelStorei(gl.UNPACK_ALIGNMENT,1);
    // Allocate once here, then update their contents without redefining storage.
    burns = createFBO(
      8,
      width,
      height,
      gl.RGBA,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      filter
    );
    cells = createFBO(
      10,
      width,
      height,
      grids.speciesBox ? gl.R8 : gl.RGBA,
      grids.speciesBox ? gl.RED : gl.RGBA,
      gl.UNSIGNED_BYTE,
      filter
    );
    velocityOut = createFBO(
      9,
      texWidth,
      texHeight,
      gl.RGBA,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      filter
    );
  }

  function createFBO(texId, w, h, internalFormat, format, type, param) {
    gl.activeTexture(gl.TEXTURE0 + texId);
    let texture = gl.createTexture();

    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, param);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, param);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      internalFormat,
      w,
      h,
      0,
      format,
      type,
      null
    );

    let fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(
      gl.FRAMEBUFFER,
      gl.COLOR_ATTACHMENT0,
      gl.TEXTURE_2D,
      texture,
      0
    );
    gl.viewport(0, 0, w, h);
    gl.clear(gl.COLOR_BUFFER_BIT);

    return [texture, fbo, texId];
  }

  function createDoubleFBO(texId, w, h, internalFormat, format, type, param) {
    let fbo1 = createFBO(texId, w, h, internalFormat, format, type, param);
    let fbo2 = createFBO(texId + 1, w, h, internalFormat, format, type, param);

    return {
      get read() {
        return fbo1;
      },
      get write() {
        return fbo2;
      },
      swap() {
        let temp = fbo1;
        fbo1 = fbo2;
        fbo2 = temp;
      },
    };
  }

  const blit = (() => {
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, -1, 1, 1, 1, 1, -1]),
      gl.STATIC_DRAW
    );
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(
      gl.ELEMENT_ARRAY_BUFFER,
      new Uint16Array([0, 1, 2, 0, 2, 3]),
      gl.STATIC_DRAW
    );

    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.enableVertexAttribArray(0);

    return (destination, count=6) => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, destination);
      gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, 0);
    };
  })();

  let needsDisplay = false;
  let uploadedSources = null;
  const cropBurns=isWebGL2 && grids.onRows && mode!=="worker-wide-burns";


  let winds;

  // A freshly cleared solver stays exactly at rest until a source is
  // injected. Let the GPU encode still air once (including async readback)
  // so weather sees precisely the same bytes as with continuous solving.
  let active = false;
  let calmReady = false;
  let staged = null;
  const partial = !!local && ext.formatRG.internalFormat===gl.RG16F;
  // Enable only on the WebGL2 worker. Keep the full-size scalar solver
  // for compatibility and same-device comparisons.
  const packed=local && grids.onRows && mode!=="worker-scalar" &&
    ext.formatR.internalFormat===gl.R16F &&
    packedPressure(gl,GLProgram,createFBO,blit,texWidth,texHeight,mode!=="worker-split",mode==="worker-staggered",
      mode==="worker-triangle");
  const resident=mode==="worker-resident-pressure" && config.PRESSURE_ITERATIONS%2===1;
  const direct=partial && !asynchronous && (resident || mode==="worker-direct-pressure");
  const paired=packed && (direct || mode==="worker-paired-pressure")
    ? pairedPressure(gl,GLProgram,blit,texWidth,texHeight,direct,resident) : null;
  const projection=partial && grids.onRows && !asynchronous && mode!=="worker-separate"
    ? windProjection(gl,GLProgram,velocity,velocityOut) : null;
  const residentProjection=resident && paired && projection
    ? windProjection(gl,GLProgram,velocity,velocityOut,[texWidth,texHeight]) : null;
  let residentPressure=null;
  const pairPasses=partial && grids.onRows && !asynchronous && mode!=="worker-unpaired";
  const smokePair=pairPasses && smokeCurl(gl,GLProgram,density,curl,linear);
  const pressurePair=pairPasses && pressureInputs(gl,GLProgram,pressure,divergence);
  const overlap = asynchronous && partial && mode!=="serial";
  function reset() {
    readWind.discard();
    staged = null;
    residentPressure=null;
    if (domain) domain.reset();
    active = calmReady = false;
    uploadedSources = null;
    windGesture = null;
    // The write targets are overwritten in full before use. Clear burns
    // too, since advection can sample the previous injection texture.
    for (const target of [density.read, velocity.read, pressure.read, burns]) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, target[1]);
      gl.clear(gl.COLOR_BUFFER_BIT);
    }
    needsDisplay = true;
    present();
  }

  const readWind = createWindReadback(gl,width,height,asynchronous,
    domain && domain.receive,()=>gl.bindFramebuffer(gl.FRAMEBUFFER,velocityOut[1]),grids.onRows,mode==="worker-rows");

  function limitTo(box) {
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(box[0],box[1],box[2],box[3]);
  }

  function upload(texture,data,box) {
    gl.bindTexture(gl.TEXTURE_2D,texture);
    if (box) {
      const [x,y,w,h]=box;
      gl.texSubImage2D(gl.TEXTURE_2D,0,x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,data,4*(y*width+x));
    } else {
      gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,width,height,gl.RGBA,gl.UNSIGNED_BYTE,data);
    }
  }

  // With asynchronous readback, CPU step k+1 consumes the result of GPU
  // step k-1. It can therefore run while k is finishing. Never start k+2
  // until k has been delivered and k+1 has issued its own readback.
  function finishStaged() {
    if (!staged) return true;
    if (!readWind.ready()) return false;
    winds=grids.winds();
    if (!readWind.take(winds)) return false;
    const { source, gesture } = staged;
    staged = null;
    solve(domain.begin(source,gesture), true);
    return true;
  }

  function ready(fast=false) {
    if (!finishStaged()) return false;
    return readWind.ready() || (fast && overlap && active);
  }

  const dt = 1 / 60;
  function update(deferDisplay = false) {
    // Never infer rest from a quiet frame: advection can still be carrying
    // smoke or pressure from an earlier stroke. Reset/undo proves rest.
    const source=grids.source();
    const sources=!!source;
    if (!active) {
      if (windGesture || sources) active = true;
      else if (calmReady) return;
    }
    winds=grids.winds();
    const received=readWind.take(winds);
    const gesture=!!windGesture;
    const waiting=deferDisplay && overlap && active && readWind.pending();
    const area=!waiting && domain && domain.begin(source,gesture);
    const work=partial && (waiting ? domain.preview(source,gesture) : area.work);

    gl.viewport(0, 0, texWidth, texHeight);
    if (work) limitTo(work);

    // ADVECTION
    // velocityRead ->
    // velocityWrite
    advectionProgram.bind();

    var texUnit = 0;
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, velocity.read[0]);
    gl.uniform1i(advectionProgram.uniforms.uVelocity, texUnit++);

    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, velocity.read[0]);
    gl.uniform1i(advectionProgram.uniforms.uSource, texUnit++);

    gl.uniform2f(
      advectionProgram.uniforms.texelSize,
      1.0 / texWidth,
      1.0 / texHeight
    );
    // gl.uniform1i(advectionProgram.uniforms.uVelocity, velocity.read[2]);
    // gl.uniform1i(advectionProgram.uniforms.uSource, velocity.read[2]);
    gl.uniform1f(advectionProgram.uniforms.dt, dt);
    gl.uniform1f(
      advectionProgram.uniforms.dissipation,
      config.VELOCITY_DISSIPATION
    );
    blit(velocity.write[1]);
    velocity.swap();

    if (work) gl.disable(gl.SCISSOR_TEST);
    // Worker packets own immutable bounds. The GPU saw the previous step,
    // not necessarily the previous contents of this particular CPU buffer.
    const burnBox=cropBurns ? sourceBox(source,uploadedSources) : work;
    // A changed obstacle must reach the texture even outside this solve's
    // active area. A later wind can hit it without any further cell edit.
    const cellBox=grids.speciesBox ? grids.speciesBox() : work;
    if(cellBox || burnBox)gl.pixelStorei(gl.UNPACK_ROW_LENGTH,width);
    if (sources || uploadedSources) {
      upload(burns[0],grids.burns(),burnBox);
      uploadedSources = cropBurns ? source : sources;
    }
    if(grids.speciesBox){
      if(cellBox){
        const [x,y,w,h]=cellBox;
        gl.bindTexture(gl.TEXTURE_2D,cells[0]);
        gl.texSubImage2D(gl.TEXTURE_2D,0,x,y,w,h,gl.RED,gl.UNSIGNED_BYTE,grids.cells(),y*width+x);
      }
    } else upload(cells[0],grids.cells(),work);
    if(cellBox || burnBox)gl.pixelStorei(gl.UNPACK_ROW_LENGTH,0);

    // ADVECTION
    // burns
    // velocityRead
    // densityRead ->
    // densityWrite
    // A brush changes velocity after smoke advection. A local solve also
    // uses a different scissor for curl. Only pair identical footprints.
    const withCurl=!!smokePair && !gesture && !work;
    const smokeProgram=withCurl ? smokePair.program : advectionProgram;
    if(withCurl){
      smokeProgram.bind();
      gl.uniform2f(smokeProgram.uniforms.texelSize,1/texWidth,1/texHeight);
      gl.uniform1f(smokeProgram.uniforms.dt,dt);
    }

    var texUnit = 0;
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, burns[0]);
    gl.uniform1i(smokeProgram.uniforms.uWind, texUnit++);
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, velocity.read[0]);
    gl.uniform1i(smokeProgram.uniforms.uVelocity, texUnit++);
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, density.read[0]);
    gl.uniform1i(smokeProgram.uniforms.uSource, texUnit++);
    gl.uniform1f(smokeProgram.uniforms.dissipation,config.DENSITY_DISSIPATION);
    blit(withCurl ? smokePair.targets.get(density.write[0]) : density.write[1]);
    density.swap();

    // Splat
    // velocityRead -> velocityWrite
    // densityRead -> velocityWrite
    if (windGesture) {
      const { x, y, dx, dy, size } = windGesture;
      splat(x, y, dx, dy, fluidColor, size);
      windGesture = null;
    }

    // At this point both input textures and the brush have been consumed
    // or uploaded. Later edits cannot affect a deferred pressure solve.
    if (waiting) {
      staged = { source:source && source.slice(), gesture };
    } else {
      solve(area,received,withCurl);
    }
    needsDisplay = true;
    if (!deferDisplay) present();
  }

  function solve(area,received,withCurl=false) {
    const clip=area && area.scissor;
    const velocityOutProgram=area && area.probe ? local.output : fullVelocityOutProgram;
    const work=partial && area.work;
    const keepResident=!!residentProjection && !clip && !work;
    gl.viewport(0,0,texWidth,texHeight);
    if(residentPressure && !keepResident){
      // Materialize the entire previous plane before a clipped overwrite.
      gl.disable(gl.SCISSOR_TEST);
      paired.unpackTo(residentPressure,pressure.read[1]);
      residentPressure=null;
    }
    if (work) limitTo(work);

    if(!withCurl){
      curlProgram.bind();
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D,velocity.read[0]);
      if(curlProgram.needsSetup()){
        gl.uniform1i(curlProgram.uniforms.uVelocity,0);
        gl.uniform2f(curlProgram.uniforms.texelSize,1/texWidth,1/texHeight);
      }
      blit(curl[1]);
    }

    // VORTICITY
    // velocityRead
    // curl ->
    // velocityWrite

    vorticityProgram.bind();
    if(vorticityProgram.needsSetup()){
      gl.uniform1i(vorticityProgram.uniforms.uVelocity,0);
      gl.uniform1i(vorticityProgram.uniforms.uCurl,1);
      gl.uniform2f(vorticityProgram.uniforms.texelSize,1/texWidth,1/texHeight);
      gl.uniform1f(vorticityProgram.uniforms.curl,config.CURL);
      gl.uniform1f(vorticityProgram.uniforms.dt,dt);
    }
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D,velocity.read[0]);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D,curl[0]);
    blit(velocity.write[1]);
    velocity.swap();

    if(direct && paired && !clip && !work){
      // Both half-float inputs are written directly to the paired layout.
      // A clipped step still uses the unchanged scalar preparation path.
      residentPressure=paired(pressure,divergence,config.PRESSURE_ITERATIONS,
        velocity.read,burns,config.PRESSURE_DISSIPATION,residentPressure,keepResident);
    } else {
      // Divergence and decayed pressure read independent textures over
      // the same work area. Keep both R16F writes before Jacobi packing.
      const div=pressurePair ? pressurePair.program : divergenceProgram;
      div.bind();
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D,velocity.read[0]);
      const setupDiv=div.needsSetup();
      if(setupDiv){
        gl.uniform1i(div.uniforms.uVelocity,0);
        gl.uniform2f(div.uniforms.texelSize,1/texWidth,1/texHeight);
      }
      if(!pressurePair){
        blit(divergence[1]);
        clearProgram.bind();
      }
      const clear=pressurePair ? div : clearProgram;
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D,burns[0]);
      if(pressurePair ? setupDiv : clear.needsSetup()){
        gl.uniform1i(clear.uniforms.uWind,1);
        gl.uniform1i(clear.uniforms.uTexture,2);
        gl.uniform1f(clear.uniforms.value,config.PRESSURE_DISSIPATION);
      }
      gl.activeTexture(gl.TEXTURE2);
      gl.bindTexture(gl.TEXTURE_2D,pressure.read[0]);
      blit(pressurePair ? pressurePair.targets.get(pressure.write[0]) : pressure.write[1]);
      pressure.swap();

      // The unpacked result replaces exactly the same plane as 25 swaps.
      if(paired && !direct && !clip){
        paired(pressure,divergence,config.PRESSURE_ITERATIONS);
      } else if (packed && (!clip || mode!=="worker-full")) {
        packed(pressure,divergence,config.PRESSURE_ITERATIONS,clip);
      } else {
        const program=clip ? local.pressure : fullPressureProgram;
        program.bind();
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, divergence[0]);
        gl.uniform1i(program.uniforms.uDivergence,0);
        if (!clip) gl.uniform2f(program.uniforms.texelSize,1/texWidth,1/texHeight);
        const pressureTexId=pressure.read[2];
        gl.uniform1i(program.uniforms.uPressure,pressureTexId);
        gl.activeTexture(gl.TEXTURE0+pressureTexId);
        if (clip) limitTo(clip);
        for (let i=0;i<config.PRESSURE_ITERATIONS;i++) {
          gl.bindTexture(gl.TEXTURE_2D,pressure.read[0]);
          blit(pressure.write[1]);
          pressure.swap();
        }
      }
    }

    // Repaint the old footprint too. Outside the union the prior
    // framebuffer already contains the driver's exact neutral encoding.
    if (work) limitTo(work);
    else if (clip) gl.disable(gl.SCISSOR_TEST);

    if(!projection){
      velocityOutProgram.bind();
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D,velocity.read[0]);
      if(velocityOutProgram.needsSetup()){
        gl.uniform1i(velocityOutProgram.uniforms.uTexture,0);
        gl.uniform1i(velocityOutProgram.uniforms.uPressure,1);
      }
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D,pressure.read[0]);
      blit(velocityOut[1]);
      deliverWind(area,work,received);
    }

    const selectedProjection=residentPressure?residentProjection:projection;
    const gradient=selectedProjection ? selectedProjection.program : gradientSubtractProgram;
    gradient.bind();
    if(projection)gl.uniform1i(gradient.uniforms.uProbe,area.probe?1:0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D,burns[0]);
    if(gradient.needsSetup()){
      gl.uniform1i(gradient.uniforms.uWind,0);
      if(!residentPressure)gl.uniform1i(gradient.uniforms.uPressure,1);
      gl.uniform1i(gradient.uniforms.uVelocity,2);
      gl.uniform1i(gradient.uniforms.uCells,3);
      gl.uniform2f(gradient.uniforms.texelSize,1/texWidth,1/texHeight);
    }
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D,residentPressure?residentPressure[0]:pressure.read[0]);
    if(residentPressure){
      gl.activeTexture(gl.TEXTURE4);
      gl.bindTexture(gl.TEXTURE_2D,residentPressure[1]);
    }
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D,velocity.read[0]);
    gl.activeTexture(gl.TEXTURE3);
    gl.bindTexture(gl.TEXTURE_2D,cells[0]);
    blit(selectedProjection ? selectedProjection.targets.get(velocity.write[0]) : velocity.write[1]);
    if(projection)deliverWind(area,work,received);
    velocity.swap();
    if (work) gl.disable(gl.SCISSOR_TEST);
  }

  function deliverWind(area,work,received){
    if ((readWind(winds,area,work) || received) && !active) {
      grids.calm();
      calmReady = true;
      readWind.discard();
    }
  }

  function present() {
    // A pause can cancel the playback batch after advection. Complete
    // its wind feedback even if no new simulation step is requested.
    finishStaged();
    if (!needsDisplay) return;
    needsDisplay = false;
    gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);

    // DISPLAY
    // density ->
    // null/renderbuffer?
    displayProgram.bind();

    var texUnit = 0;
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, density.read[0]);
    gl.uniform1i(displayProgram.uniforms.uTexture, texUnit++);

    // gl.uniform1i(displayProgram.uniforms.uTexture, density.read[2]);

    blit(null);
  }

  function splat(x, y, dx, dy, color, size) {
    splatProgram.bind();

    var texUnit = 0;
    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, velocity.read[0]);
    gl.uniform1i(splatProgram.uniforms.uTarget, texUnit++);

    // gl.uniform1i(splatProgram.uniforms.uTarget, velocity.read[2]);
    gl.uniform1f(
      splatProgram.uniforms.aspectRatio,
      canvas.width / canvas.height
    );
    gl.uniform2f(
      splatProgram.uniforms.point,
      y / canvas.height,
      x / canvas.width
    );
    gl.uniform3f(splatProgram.uniforms.color, dy, dx, 1.0);
    gl.uniform1f(
      splatProgram.uniforms.radius,
      (size + 1) / 600
    );
    blit(velocity.write[1]);
    velocity.swap();

    gl.activeTexture(gl.TEXTURE0 + texUnit);
    gl.bindTexture(gl.TEXTURE_2D, density.read[0]);
    gl.uniform1i(splatProgram.uniforms.uTarget, texUnit++);

    // gl.uniform1i(splatProgram.uniforms.uTarget, density.read[2]);
    gl.uniform3f(splatProgram.uniforms.color, color[0], compactSmoke ? color[2] : color[1], color[2]);
    blit(density.write[1]);
    density.swap();
  }

  function setWind(gesture) { windGesture = gesture; }
  return { update, reset, setWind, present, ready };
}

export { startFluid };
