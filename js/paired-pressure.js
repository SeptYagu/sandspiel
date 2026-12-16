const directInputsSource = require("./glsl/direct-pressure-inputs.glsl");
const packedAccessor = require("./glsl/packed-pressure-sample.glsl");

// Exact 4x2 Jacobi layout on the opt-in worker. Each pass still rounds
// to RGBA16F and all 25 passes have the original operation order.
export function pairedPressure(gl,Program,blit,width,height,direct=false,resident=false) {
  if(width%2 || height%2 || gl.getParameter(gl.MAX_DRAW_BUFFERS)<4 ||
     gl.getParameter(gl.MAX_COLOR_ATTACHMENTS)<4)return null;
  const cols=width/2, w=Math.ceil(cols/2), h=height/2;
  const images=[],frames=[],programs=[],shaders=[];
  const sampler=(unit,image)=>{
    gl.activeTexture(gl.TEXTURE0+unit);
    gl.bindTexture(gl.TEXTURE_2D,image);
  };
  function texture(){
    const image=gl.createTexture();
    if(!image)throw Error("Pressure texture unavailable");
    images.push(image);
    sampler(0,image);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.texStorage2D(gl.TEXTURE_2D,1,gl.RGBA16F,w,h);
    return image;
  }
  function frame(attachments){
    const f=gl.createFramebuffer();
    if(!f)throw Error("Pressure framebuffer unavailable");
    frames.push(f);
    gl.bindFramebuffer(gl.FRAMEBUFFER,f);
    const outputs=attachments.map((image,i)=>{
      const output=gl.COLOR_ATTACHMENT0+i;
      gl.framebufferTexture2D(gl.FRAMEBUFFER,output,gl.TEXTURE_2D,image,0);
      return output;
    });
    gl.drawBuffers(outputs);
    if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)
      throw Error("Paired pressure framebuffer incomplete");
    return f;
  }
  function shader(type,source){
    const s=gl.createShader(type);
    if(!s)throw Error("Pressure shader unavailable");
    shaders.push(s);
    gl.shaderSource(s,source);
    gl.compileShader(s);
    if(!gl.getShaderParameter(s,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(s));
    return s;
  }
  try {
    const vertex=shader(gl.VERTEX_SHADER,`#version 300 es
      layout(location=0) in vec2 aPosition;
      void main(){gl_Position=vec4(aPosition,0.0,1.0);}`);
    function program(body,units,complete=false){
      const fragment=shader(gl.FRAGMENT_SHADER,complete?body:`#version 300 es
        precision highp float;
        precision highp int;
        precision highp sampler2D;
        layout(location=0) out vec4 result;
        ${body}`);
      const p=new Program(vertex,fragment);
      programs.push(p);
      p.bind();
      units.forEach((name,unit)=>gl.uniform1i(p.uniforms[name],unit));
      if(p.uniforms.uCols)gl.uniform1i(p.uniforms.uCols,cols);
      return p;
    }
    const div=[texture(),texture()];
    const a={images:[texture(),texture()]},b={images:[texture(),texture()]};
    const packFrame=frame([...a.images,...div]);
    a.frame=frame(a.images);b.frame=frame(b.images);
    const pack=direct
      ? program(directInputsSource,["uPreviousPressure","uVelocity","uBurns"],true)
      : program(`
      uniform sampler2D uScalar,uDivInput;
      uniform int uCols;
      layout(location=1) out vec4 odd;
      layout(location=2) out vec4 evenDiv;
      layout(location=3) out vec4 oddDiv;
      vec4 gatherFour(sampler2D src,ivec2 c){
        return vec4(texelFetch(src,c,0).x,
                    texelFetch(src,c+ivec2(1,0),0).x,
                    texelFetch(src,c+ivec2(0,1),0).x,
                    texelFetch(src,c+ivec2(1,1),0).x);
      }
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy)*ivec2(4,2);
        ivec2 other=c+ivec2(c.x+2<2*uCols?2:0,0);
        result=gatherFour(uScalar,c);
        odd=gatherFour(uScalar,other);
        evenDiv=gatherFour(uDivInput,c);
        oddDiv=gatherFour(uDivInput,other);
      }`,["uScalar","uDivInput"]);
    const residentPack=resident?program(directInputsSource
      .replace("uniform sampler2D uVelocity,uBurns,uPreviousPressure;",
        "uniform sampler2D uVelocity,uBurns;\n"+packedAccessor)
      .replace("texelFetch(uPreviousPressure,p,0).r","packedAt(p)"),
      ["uEvenPressure","uVelocity","uBurns","uOddPressure"],true):null;
    if(residentPack)gl.uniform2i(residentPack.uniforms.uPressureSize,width,height);
    const step=program(`
      uniform sampler2D uPressure,uOddPressure,uDivergence,uOddDivergence;
      uniform int uCols;
      layout(location=1) out vec4 odd;
      vec4 updateTile(vec4 q,vec2 l,vec2 r,vec2 b,vec2 t,vec4 divergence){
        vec4 L=vec4(l.x,q.x,l.y,q.z);
        vec4 R=vec4(q.y,r.x,q.w,r.y);
        vec4 B=vec4(b,q.xy);
        vec4 T=vec4(q.zw,t);
        return (L+R+B+T-divergence)*0.25;
      }
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy);
        int x=c.x*2, h=textureSize(uPressure,0).y;
        vec4 a=texelFetch(uPressure,c,0),b=texelFetch(uOddPressure,c,0);
        bool hasOdd=x+1<uCols;
        vec2 la=x==0?a.xz:texelFetch(uOddPressure,c-ivec2(1,0),0).yw;
        vec2 ra=hasOdd?b.xz:a.yw;
        vec2 lb=a.yw;
        vec2 rb=x+2>=uCols?b.yw:texelFetch(uPressure,c+ivec2(1,0),0).xz;
        vec2 ba=c.y==0?a.xy:texelFetch(uPressure,c-ivec2(0,1),0).zw;
        vec2 bb=c.y==0?b.xy:texelFetch(uOddPressure,c-ivec2(0,1),0).zw;
        vec2 ta=c.y==h-1?a.zw:texelFetch(uPressure,c+ivec2(0,1),0).xy;
        vec2 tb=c.y==h-1?b.zw:texelFetch(uOddPressure,c+ivec2(0,1),0).xy;
        result=updateTile(a,la,ra,ba,ta,texelFetch(uDivergence,c,0));
        // At 450 cells the final 2x2 has no neighbour in the odd plane.
        // Duplicate it strictly as a sentinel; never feed it to a real cell.
        odd=hasOdd?updateTile(b,lb,rb,bb,tb,texelFetch(uOddDivergence,c,0)):result;
      }`,["uPressure","uOddPressure","uDivergence","uOddDivergence"]);
    const unpack=program(`
      uniform sampler2D uTiles,uOddTiles;
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy), pair=c/ivec2(4,2);
        vec4 q=(c.x&2)==0?texelFetch(uTiles,pair,0):texelFetch(uOddTiles,pair,0);
        result=vec4(q[(c.x&1)+2*(c.y&1)],0.0,0.0,1.0);
      }`,["uTiles","uOddTiles"]);
    function unpackTo(images,target){
      gl.viewport(0,0,width,height);
      unpack.bind();
      sampler(0,images[0]);
      sampler(1,images[1]);
      blit(target);
    }
    function solve(pressure,divergence,iterations,velocity,burns,dissipation,prior=null,keepPacked=false){
      gl.viewport(0,0,w,h);
      const inputs=prior?residentPack:pack;
      inputs.bind();
      sampler(0,prior?prior[0]:pressure.read[0]);
      if(prior)sampler(3,prior[1]);
      if(direct){
        sampler(1,velocity[0]);
        sampler(2,burns[0]);
        gl.uniform1f(inputs.uniforms.value,dissipation);
      } else sampler(1,divergence[0]);
      blit(packFrame);
      step.bind();
      sampler(2,div[0]);
      sampler(3,div[1]);
      let read=a,write=b;
      for(let i=0;i<iterations;i++){
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D,read.images[0]);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D,read.images[1]);
        blit(write.frame);
        const tmp=read;read=write;write=tmp;
      }
      if(keepPacked){
        // Odd Jacobi count ends on B. Next step packs into A with no
        // feedback loop. The caller enables this only for that count.
        gl.viewport(0,0,width,height);
        return read.images;
      }
      // Direct pack already consumed the original read plane. The legacy
      // path swaps once during scalar preparation and once during unpack.
      unpackTo(read.images,direct?pressure.read[1]:pressure.write[1]);
      if(!direct)pressure.swap();
      return null;
    }
    solve.unpackTo=unpackTo;
    return solve;
  } catch(error) {
    for(const f of frames)gl.deleteFramebuffer(f);
    for(const image of images)gl.deleteTexture(image);
    for(const p of programs)gl.deleteProgram(p.program);
    console.warn("Using existing packed pressure",error);
    return null;
  } finally {
    for(const s of shaders)gl.deleteShader(s);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);
    gl.viewport(0,0,width,height);
  }
}
