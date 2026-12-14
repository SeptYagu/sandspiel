// Each RGBA16F texel holds four independent pressures at (0,0), (1,0),
// (0,1), (1,1). Jacobi still rounds each cell to half after every pass.
// Local inputs have 25 cells of padding for 25 one-cell Jacobi steps.
// Rounding out to a whole tile therefore only adds zero-valued outputs.
export function packedPressure(gl,Program,allocate,blit,width,height,combine=true,stagger=false,triangle=false,doubleStep=false) {
  if(width%2 || height%2)return null;
  const shaders=[],programs=[],targets=[];
  const w=width/2,h=height/2;
  let pair=null;
  function compile(type,source){
    const shader=gl.createShader(type);
    shaders.push(shader);
    gl.shaderSource(shader,source);
    gl.compileShader(shader);
    if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(shader));
    return shader;
  }
  function target(pad=0){
    const surface=allocate(0,w+pad,h+pad,gl.RGBA16F,gl.RGBA,gl.HALF_FLOAT,gl.NEAREST);
    targets.push(surface);
    if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)
      throw Error("Packed pressure target unavailable");
    return surface;
  }
  try {
    // Only packed passes use integer gl_FragCoord without interpolants.
    // The shared element buffer starts with indices 0,1,2. Cover the
    // viewport once, avoiding helper fragments along the quad diagonal.
    const draw=triangle ? target=>blit(target,3) : blit;
    const vertex=compile(gl.VERTEX_SHADER,triangle ? `#version 300 es
      void main(){
        vec2 p=gl_VertexID==0 ? vec2(-1.,-1.) :
               gl_VertexID==1 ? vec2(-1.,3.) : vec2(3.,-1.);
        gl_Position=vec4(p,0.,1.);
      }` : `#version 300 es
      layout(location=0) in vec2 aPosition;
      void main(){gl_Position=vec4(aPosition,0.0,1.0);}`);
    function program(body){
      const fragment=compile(gl.FRAGMENT_SHADER,`#version 300 es
        precision highp float;
        precision highp int;
        precision highp sampler2D;
        layout(location=0) out vec4 result;
        ${body}`);
      const p=new Program(vertex,fragment);
      programs.push(p);
      return p;
    }
    const gather=`
      vec4 gatherFour(sampler2D src,ivec2 c){
        return vec4(texelFetch(src,c,0).x,
                    texelFetch(src,c+ivec2(1,0),0).x,
                    texelFetch(src,c+ivec2(0,1),0).x,
                    texelFetch(src,c+ivec2(1,1),0).x);
      }`;
    const a=target(),b=target(stagger?1:0),d=target();
    // Keep the two single-attachment targets for the Jacobi loop.
    // The extra framebuffer shares their storage only during packing.
    let pack;
    if(combine){
      try {
        pair=gl.createFramebuffer();
        if(!pair)throw Error("Missing dual output framebuffer");
        gl.bindFramebuffer(gl.FRAMEBUFFER,pair);
        gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,a[0],0);
        gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT1,gl.TEXTURE_2D,d[0],0);
        gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
        if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)
          throw Error("Dual output framebuffer unavailable");
        pack=program(`
          uniform sampler2D uScalar;
          uniform sampler2D uDivInput;
          layout(location=1) out vec4 packedDiv;
          ${gather}
          void main(){
            ivec2 c=ivec2(gl_FragCoord.xy)*2;
            result=gatherFour(uScalar,c);
            packedDiv=gatherFour(uDivInput,c);
          }`);
      } catch(error) {
        if(pair)gl.deleteFramebuffer(pair);
        pair=null;
        console.warn("Packing pressure inputs separately",error);
      }
    }
    if(!pair)pack=program(`
      uniform sampler2D uScalar;
      ${gather}
      void main(){
        result=gatherFour(uScalar,ivec2(gl_FragCoord.xy)*2);
      }`);
    const step=program(`
      uniform sampler2D uPressure;
      uniform sampler2D uDivergence;
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy);
        ivec2 last=textureSize(uDivergence,0)-1;
        vec4 q=texelFetch(uPressure,c,0);
        // Clamp to the nearest cell, not the opposite side of the same tile.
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
    // Experimental full-grid path: compute two Jacobi iterations in
    // one draw. Recalculate the one-cell halo rather than reading a
    // second render target. Explicitly round the intermediate values to
    // half precision, exactly as the ordinary RGBA16F passes do.
    const two=doubleStep ? program(`
      uniform sampler2D uDivergence;
      uniform sampler2D uTwoPressure;
      float cell(sampler2D src,ivec2 p){
        vec4 tile=texelFetch(src,p/2,0);
        return tile[(p.x&1)+2*(p.y&1)];
      }
      float pass1(ivec2 p,ivec2 last){
        p=clamp(p,ivec2(0),last);
        float l=cell(uTwoPressure,max(p-ivec2(1,0),ivec2(0)));
        float r=cell(uTwoPressure,min(p+ivec2(1,0),last));
        float b=cell(uTwoPressure,max(p-ivec2(0,1),ivec2(0)));
        float t=cell(uTwoPressure,min(p+ivec2(0,1),last));
        return (l+r+b+t-cell(uDivergence,p))*0.25;
      }
      vec2 round16(vec2 x){
        return unpackHalf2x16(packHalf2x16(x));
      }
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy);
        ivec2 p=2*c;
        ivec2 last=2*textureSize(uDivergence,0)-1;
        const ivec2 X=ivec2(1,0),Y=ivec2(0,1);
        vec2 lo=round16(vec2(pass1(p,last),pass1(p+X,last)));
        vec2 hi=round16(vec2(pass1(p+Y,last),pass1(p+X+Y,last)));
        vec2 l=p.x==0 ? vec2(lo.x,hi.x) :
          round16(vec2(pass1(p-X,last),pass1(p-X+Y,last)));
        vec2 r=p.x+1==last.x ? vec2(lo.y,hi.y) :
          round16(vec2(pass1(p+2*X,last),pass1(p+2*X+Y,last)));
        vec2 b=p.y==0 ? lo :
          round16(vec2(pass1(p-Y,last),pass1(p+X-Y,last)));
        vec2 t=p.y+1==last.y ? hi :
          round16(vec2(pass1(p+2*Y,last),pass1(p+X+2*Y,last)));
        vec4 L=vec4(l.x,lo.x,l.y,hi.x);
        vec4 R=vec4(lo.y,r.x,hi.y,r.y);
        vec4 B=vec4(b,lo);
        vec4 T=vec4(hi,t);
        result=(L+R+B+T-texelFetch(uDivergence,c,0))*0.25;
      }`) : null;
    if(two){
      two.bind();
      gl.uniform1i(two.uniforms.uDivergence,0);
      gl.uniform1i(two.uniforms.uTwoPressure,1);
    }
    // On a full grid, shift the tile origin by (-1,-1) on odd passes.
    // Each output stencil then spans four input tiles instead of five.
    // Keep every intermediate write in RGBA16F and keep L+R+B+T order.
    let offsetDiv,shift,align,prepare;
    if(stagger){
      offsetDiv=target(1);
      prepare=program(`
        uniform sampler2D uOriginalDiv;
        void main(){
          ivec2 c=ivec2(gl_FragCoord.xy)*2-1;
          ivec2 hi=textureSize(uOriginalDiv,0)-1;
          ivec2 lo=max(c,ivec2(0)), end=min(c+1,hi);
          result=vec4(texelFetch(uOriginalDiv,lo,0).r,
                      texelFetch(uOriginalDiv,ivec2(end.x,lo.y),0).r,
                      texelFetch(uOriginalDiv,ivec2(lo.x,end.y),0).r,
                      texelFetch(uOriginalDiv,end,0).r);
        }`);
      prepare.bind();
      gl.uniform1i(prepare.uniforms.uOriginalDiv,1);
      function stencil(offset){
        const p=program(`
          uniform sampler2D uDivergence;
          uniform sampler2D uBlock;
          void main(){
            ivec2 c=ivec2(gl_FragCoord.xy);
            ${offset ? `
              ivec2 size=textureSize(uBlock,0);
              ivec2 lo=max(c-1,ivec2(0)), hi=min(c,size-1);
            ` : "ivec2 lo=c, hi=c+1;"}
            vec4 a=texelFetch(uBlock,lo,0);
            vec4 b=texelFetch(uBlock,ivec2(hi.x,lo.y),0);
            vec4 d=texelFetch(uBlock,ivec2(lo.x,hi.y),0);
            vec4 e=texelFetch(uBlock,hi,0);
            vec4 L=vec4(a.zw,d.xy);
            vec4 R=vec4(b.zw,e.xy);
            vec4 B=vec4(a.y,b.x,a.w,b.z);
            vec4 T=vec4(d.y,e.x,d.w,e.z);
            ${offset ? `
              // At physical edges, the missing neighbour is the cell itself.
              if(c.x==0)L.yw=vec2(b.z,e.x);
              if(c.x==size.x)R.xz=vec2(a.w,d.y);
              if(c.y==0)B.zw=vec2(d.y,e.x);
              if(c.y==size.y)T.xy=vec2(a.w,b.z);
            ` : ""}
            result=(L+R+B+T-texelFetch(uDivergence,c,0))*0.25;
            ${offset ? `
              // Duplicate the updated boundary for the next aligned pass.
              if(c.x==0)result.xz=result.yw;
              if(c.x==size.x)result.yw=result.xz;
              if(c.y==0)result.xy=result.zw;
              if(c.y==size.y)result.zw=result.xy;
            ` : ""}
          }`);
        p.bind();
        gl.uniform1i(p.uniforms.uDivergence,offset?2:0);
        gl.uniform1i(p.uniforms.uBlock,1);
        return p;
      }
      shift=stencil(true);
      align=stencil(false);
    }
    const unpack=program(`
      uniform sampler2D uTiles;
      void main(){
        ivec2 c=ivec2(gl_FragCoord.xy);
        vec4 q=texelFetch(uTiles,c/2,0);
        result=vec4(q[(c.x&1)+2*(c.y&1)],0.0,0.0,1.0);
      }`);
    // All samplers retain fixed texture units for this program's life.
    pack.bind();
    gl.uniform1i(pack.uniforms.uScalar,0);
    if(pair)gl.uniform1i(pack.uniforms.uDivInput,1);
    step.bind();
    gl.uniform1i(step.uniforms.uDivergence,0);
    gl.uniform1i(step.uniforms.uPressure,1);
    unpack.bind();
    gl.uniform1i(unpack.uniforms.uTiles,1);
    return function solve(pressure,divergence,iterations,clip){
      if(clip){
        const [x,y,dx,dy]=clip;
        const left=x>>1, bottom=y>>1;
        const right=(x+dx+1)>>1, top=(y+dy+1)>>1;
        // The temporary textures also serve unrelated and full solves.
        // Clear both ping-pong targets through a one-tile guard ring so
        // a neighbour fetch can never sample a stale pressure. WebGL
        // clips the clear to the FBO. Real world edges still self-clamp.
        gl.enable(gl.SCISSOR_TEST);
        gl.scissor(left-1,bottom-1,right-left+2,top-bottom+2);
        gl.bindFramebuffer(gl.FRAMEBUFFER,a[1]);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.bindFramebuffer(gl.FRAMEBUFFER,b[1]);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.scissor(left,bottom,right-left,top-bottom);
      }
      gl.viewport(0,0,w,h);
      gl.activeTexture(gl.TEXTURE0);
      pack.bind();
      gl.bindTexture(gl.TEXTURE_2D,pressure.read[0]);
      if(pair)gl.activeTexture(gl.TEXTURE1);
      else draw(a[1]);
      gl.bindTexture(gl.TEXTURE_2D,divergence[0]);
      draw(pair || d[1]);

      const pairs=stagger && !clip ? Math.floor(iterations/2) : 0;
      if(pairs){
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D,divergence[0]);
        gl.viewport(0,0,w+1,h+1);
        prepare.bind();
        draw(offsetDiv[1]);
        gl.activeTexture(gl.TEXTURE2);
        gl.bindTexture(gl.TEXTURE_2D,offsetDiv[0]);
      }
      if(pair || pairs)gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D,d[0]);
      gl.activeTexture(gl.TEXTURE1);
      for(let i=0;i<pairs;i++){
        gl.viewport(0,0,w+1,h+1);
        shift.bind();
        gl.bindTexture(gl.TEXTURE_2D,a[0]);
        draw(b[1]);
        gl.viewport(0,0,w,h);
        align.bind();
        gl.bindTexture(gl.TEXTURE_2D,b[0]);
        draw(a[1]);
      }
      let read=a,write=b;
      let i=2*pairs;
      if(two && !clip){
        two.bind();
        for(;i+1<iterations;i+=2){
          gl.bindTexture(gl.TEXTURE_2D,read[0]);
          draw(write[1]);
          const tmp=read;read=write;write=tmp;
        }
      }
      step.bind();
      for(;i<iterations;i++){
        gl.bindTexture(gl.TEXTURE_2D,read[0]);
        draw(write[1]);
        const tmp=read;read=write;write=tmp;
      }

      gl.viewport(0,0,width,height);
      // Only write the exact scalar footprint. The caller restores
      // the larger velocity work area (or disables the scissor).
      if(clip)gl.scissor(clip[0],clip[1],clip[2],clip[3]);
      unpack.bind();
      gl.bindTexture(gl.TEXTURE_2D,read[0]);
      draw(pressure.write[1]);
      pressure.swap();
    };
  } catch(error) {
    if(pair)gl.deleteFramebuffer(pair);
    for(const [texture,fbo] of targets){
      gl.deleteFramebuffer(fbo);
      gl.deleteTexture(texture);
    }
    for(const p of programs)gl.deleteProgram(p.program);
    if(doubleStep){
      console.warn("Using single-step pressure",error);
      return packedPressure(gl,Program,allocate,blit,width,height,combine,stagger,triangle);
    }
    if(triangle){
      console.warn("Using pressure quads",error);
      return packedPressure(gl,Program,allocate,blit,width,height,combine,stagger,false);
    }
    if(stagger){
      console.warn("Using aligned pressure tiles",error);
      return packedPressure(gl,Program,allocate,blit,width,height,combine,false);
    }
    console.warn("Using scalar pressure",error);
    return null;
  } finally {
    for(const shader of shaders)gl.deleteShader(shader);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);
    gl.viewport(0,0,width,height);
  }
}
