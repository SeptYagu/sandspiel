module.exports=function proof({size,steps}){
 const proto=WebGL2RenderingContext.prototype, draw=proto.drawElements, use=proto.useProgram, read=proto.readPixels;
 const receive=self.onmessage, selected=new Set(steps), cache=new WeakMap(), counters=[], failures=[];
 let p,current=null;
 proto.useProgram=function(program){p=program;return use.call(this,program)};
 proto.drawElements=function(...args){
   const ret=draw.apply(this,args);
   if(!current || !p)return ret;
   if(!cache.has(p)){
     const uniforms=["uPressure","uDivergence"].every(k=>this.getUniformLocation(p,k)!==null);
     cache.set(p,uniforms);
   }
   if(!cache.get(p))return ret;
   const [, , w,h]=this.getParameter(this.VIEWPORT);
   if(w!==size/2 || h!==size/2)return ret;
   current.count++;
   if(current.count!==25)return ret;
   try{
     const i=this.isEnabled(this.SCISSOR_TEST)?this.getParameter(this.SCISSOR_BOX):[0,0,w,h];
     const x=Math.max(0,i[0]),y=Math.max(0,i[1]),dx=Math.min(w,i[0]+i[2])-x,dy=Math.min(h,i[1]+i[3])-y;
     if(dx<1||dy<1)throw Error("empty shader region");
     const out=new Float32Array(dx*dy*4);
     read.call(this,x,y,dx,dy,this.RGBA,this.FLOAT,out);
     if(this.getError()!==this.NO_ERROR)throw Error("pressure read invalid");
     let a=2166136261,b=49285397;
     for(const v of new Uint32Array(out.buffer)){
       a=Math.imul(a^v,16777619);
       b=Math.imul(b+v,104395301);
     }
     Object.assign(current,{x,y,dx,dy,a,b});
   }catch(err){failures.push(String(err));}
   return ret;
 };
 self.onmessage=function(e){
   if(e.data.type!=="step"||!selected.has(e.data.step))return receive.call(this,e);
   current={step:e.data.step,count:0};
   try{return receive.call(this,e);}
   finally{counters.push(current);current=null;}
 };
 self.interiorProof=()=>({counters,failures});
}
