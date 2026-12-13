// Installed in an isolated test worker. Read the actual projection inputs
// after wind output has already been copied, before their next use.
module.exports=function fieldProbe({size:n,period,limit,linear}){
  const proto=WebGL2RenderingContext.prototype;
  const read=proto.readPixels;
  const rgba=new Uint8Array(n*n*4),fire=new Uint32Array(rgba.buffer);
  const floats=new Float32Array(rgba.length),bits=new Uint32Array(floats.buffer);
  let fbo,step;
  const samples=self.fieldSamples=[];
  self.addEventListener("message",({data})=>{
    if(data.type==="reset"){step=0;samples.length=0;}
    if(data.type==="step" && step!==undefined && step!==data.step)
      throw Error("missing projection readback at "+data.step);
  });
  function hash(a,start=0,stride=1){
    let h=0;
    for(let i=start;i<a.length;i+=stride){
      // Half floats read back as float32 have many trailing zero bits.
      // Fold the high word down before mixing the floating-point samples.
      const v=a[i];
      h=Math.imul(h^v^(a===bits?v>>>16:0),16777619);
    }
    return h;
  }
  proto.readPixels=function(...args){
    const result=read.apply(this,args);
    if(step===undefined || args[5]!==this.UNSIGNED_BYTE)return result;
    const k=++step;
    if(k!==1 && k!==limit && k%period)return result;
    const gl=this,target=gl.READ_FRAMEBUFFER,attachment=gl.COLOR_ATTACHMENT0;
    const framebuffer=gl.getParameter(gl.READ_FRAMEBUFFER_BINDING);
    const unit=gl.getParameter(gl.ACTIVE_TEXTURE);
    const program=gl.getParameter(gl.CURRENT_PROGRAM);
    if(!gl.getUniformLocation(program,"uProbe"))throw Error("combined projection required");
    const slot=gl.getParameter(gl.READ_BUFFER);
    fbo??=gl.createFramebuffer();
    function plane(i,out,type){
      gl.activeTexture(gl.TEXTURE0+i);
      const texture=gl.getParameter(gl.TEXTURE_BINDING_2D);
      for(const filter of [gl.TEXTURE_MIN_FILTER,gl.TEXTURE_MAG_FILTER]){
        const expected=linear && i!==1?gl.LINEAR:gl.NEAREST;
        if(gl.getTexParameter(gl.TEXTURE_2D,filter)!==expected)throw Error("wrong filter on unit "+i);
      }
      gl.framebufferTexture2D(target,attachment,gl.TEXTURE_2D,texture,0);
      if(gl.checkFramebufferStatus(target)!==gl.FRAMEBUFFER_COMPLETE)throw Error("bad field "+i);
      read.call(gl,0,0,n,n,gl.RGBA,type,out);
    }
    try{
      gl.readBuffer(gl.COLOR_ATTACHMENT1);
      read.call(gl,0,0,n,n,gl.RGBA,gl.FLOAT,floats);
      const projected=hash(bits);
      gl.bindFramebuffer(target,fbo);
      plane(0,rgba,gl.UNSIGNED_BYTE);
      const burns=hash(fire);
      plane(3,rgba,gl.UNSIGNED_BYTE);
      const ids=hash(rgba,0,4);
      plane(2,floats,gl.FLOAT);
      const velocity=hash(bits);
      plane(1,floats,gl.FLOAT);
      const pressure=hash(bits,0,4);
      if(gl.getError()!==gl.NO_ERROR)throw Error("cannot inspect projection fields");
      samples.push({k,burns,ids,velocity,pressure,projected});
    }finally{
      gl.bindFramebuffer(target,framebuffer);
      gl.readBuffer(slot);
      gl.activeTexture(unit);
    }
    return result;
  };
};
