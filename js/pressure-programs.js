// WebGL2 uses the same full-size half-float buffers and the same sequence
// of Jacobi additions. Integer addresses avoid filtered coordinates in the
// inner loop. Keep the legacy path available on drivers that cannot link it.
export function pressurePrograms(gl, Program) {
  const shaders=[];
  function compile(type,source) {
    const shader=gl.createShader(type);
    shaders.push(shader);
    gl.shaderSource(shader,source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader,gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(shader));
    return shader;
  }
  let pressure;
  try {
    const vertex=compile(gl.VERTEX_SHADER,`#version 300 es
      layout(location=0) in vec2 aPosition;
      out vec2 vUv;
      void main() {
        vUv=aPosition*0.5+0.5;
        gl_Position=vec4(aPosition,0.0,1.0);
      }`);
    const fragment=source=>compile(gl.FRAGMENT_SHADER,`#version 300 es
      precision highp float;
      precision highp int;
      precision highp sampler2D;
      out vec4 result;
      ${source}`);
    pressure=new Program(vertex,fragment(`
      uniform sampler2D uPressure;
      uniform sampler2D uDivergence;
      void main() {
        ivec2 c=ivec2(gl_FragCoord.xy);
        ivec2 last=textureSize(uPressure,0)-1;
        float L=texelFetch(uPressure,ivec2(max(c.x-1,0),c.y),0).x;
        float R=texelFetch(uPressure,ivec2(min(c.x+1,last.x),c.y),0).x;
        float B=texelFetch(uPressure,ivec2(c.x,max(c.y-1,0)),0).x;
        float T=texelFetch(uPressure,ivec2(c.x,min(c.y+1,last.y)),0).x;
        float divergence=texelFetch(uDivergence,c,0).x;
        result=vec4((L+R+B+T-divergence)*0.25,0.0,0.0,1.0);
      }`));
    const output=new Program(vertex,fragment(`
      in vec2 vUv;
      uniform sampler2D uTexture;
      uniform sampler2D uPressure;
      void main() {
        // Keep the original velocity sampling and byte conversion. The
        // support flag tests exact texels before filtering or RGBA8 rounding.
        vec2 v=texture(uTexture,vUv).rg;
        ivec2 c=ivec2(gl_FragCoord.xy);
        float p=texelFetch(uPressure,c,0).r;
        vec2 raw=texelFetch(uTexture,c,0).rg;
        bool activeCell=any(notEqual(vec3(raw,p),vec3(0.0)));
        vec3 vp=clamp(vec3(v,p),-250.0,250.0)/500.0+vec3(0.5,0.5,0.0);
        result=vec4(vp,activeCell ? 1.0 : 0.0);
      }`));
    return {pressure,output};
  } catch(error) {
    if (pressure) gl.deleteProgram(pressure.program);
    console.warn("Using full-grid wind solver",error);
    return null;
  } finally {
    for (const shader of shaders) gl.deleteShader(shader);
  }
}
