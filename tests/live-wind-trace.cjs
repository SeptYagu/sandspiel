// Runs inside the test page before the application creates its worker.
module.exports=function traceWind(){
  window.Worker=class extends Worker{
    constructor(...args){
      super(...args);
      this.addEventListener("message",({data:d})=>{
        const t=window.trace;
        if(!t || d.type!=="result" || d.generation!==t.generation)return;
        if(t.elapsed)t.elapsed.push(performance.now()-t.sent[d.step-1]);
        const n=u.width(),x=d.x??0,y=d.y??0,w=d.cols??n,h=d.rows??n;
        const wind=new Uint32Array(d.buffer,d.cols===undefined?4*n*y:0,w*h);
        let hash=0;
        for(let i=0;i<wind.length;i++)hash=Math.imul(hash^wind[i],16777619);
        t.wind.push([d.step,x,y,w,h,hash].join(","));
      });
    }
    postMessage(msg,...rest){
      const t=window.trace;
      if(t?.presentation && msg.type==="present"){
        t.presents++;
        if(t.presentation==="hidden")return;
      }
      if(t && msg.type==="step"){
        t.generation=msg.generation;
        if(t.input){
          const count=u.width()*u.height();
          const burns=new Uint32Array(msg.buffer,4*count,count);
          const cells=new Uint8Array(msg.buffer,0,4*count);
          let fire=0,ids=0;
          if(msg.cellBox===undefined){
            for(let i=0;i<count;i++)ids=Math.imul(ids^cells[4*i],16777619);
          } else {
            for(let i=0;i<count;i++)ids=Math.imul(ids^cells[i],16777619);
          }
          for(let i=0;i<count;i++)fire=Math.imul(fire^burns[i],16777619);
          t.input.push([msg.step,ids,fire,msg.source].join(","));
        }
        if(t.sent)t.sent.push(performance.now());
      }
      super.postMessage(msg,...rest);
    }
  };
};
