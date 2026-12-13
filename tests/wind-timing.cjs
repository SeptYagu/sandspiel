const assert=require("node:assert/strict");

// Injected in the test worker only. No diagnostic reads on throughput runs.
function instrumentWorker(){
  const proto=WebGL2RenderingContext.prototype;
  const message=self.onmessage, post=self.postMessage;
  const use=proto.useProgram, draw=proto.drawElements, read=proto.readPixels;
  const programs=new WeakMap(), pixel=new Float32Array(4);
  const clock=()=>performance.timeOrigin+performance.now();
  let current, program, clipped=false;
  for(const name of ["enable","disable"]){
    const change=proto[name];
    proto[name]=function(cap){
      if(cap===this.SCISSOR_TEST)clipped=name==="enable";
      return change.call(this,cap);
    };
  }
  self.onmessage=function(event){
    const msg=event.data;
    if(msg.type!=="step")return message.call(this,event);
    if(msg.step===1)self.timeline=[];
    current={step:msg.step,epoch:msg.generation,begin:clock(),passes:0,reads:0};
    try{return message.call(this,event);}
    finally{current=null;}
  };
  self.postMessage=function(data,...args){
    if(current && data.type==="result"){
      current.end=clock();
      self.timeline.push(current);
    }
    return post.call(this,data,...args);
  };
  proto.useProgram=function(p){
    if(p && !programs.has(p)){
      const has=name=>this.getUniformLocation(p,name)!==null;
      programs.set(p,{pack:has("uScalar"),solve:has("uDivergence"),unpack:has("uTiles")});
    }
    program=programs.get(p);
    if(current && program?.pack && self.measurePressure && current.startPressure===undefined){
      // Drain prior advection, curl and clear. Repeat an idle read to
      // record the synchronization floor separately. No subtraction.
      const drain=()=>read.call(this,0,0,1,1,this.RGBA,this.FLOAT,pixel);
      drain();
      const at=clock();
      drain();
      current.startPressure=clock();
      current.idle=current.startPressure-at;
    }
    return use.call(this,p);
  };
  proto.drawElements=function(...args){
    if(current && program?.solve){
      if(current.passes++===0)current.local=clipped;
    }
    const result=draw.apply(this,args);
    if(current && self.measurePressure && program?.unpack){
      read.call(this,0,0,1,1,this.RGBA,this.FLOAT,pixel);
      current.pressure=clock()-current.startPressure;
      current.error=this.getError();
    }
    return result;
  };
  proto.readPixels=function(...args){
    if(!current)return read.apply(this,args);
    current.reads++;
    current.before=clock();
    const result=read.apply(this,args);
    current.after=clock();
    return result;
  };
}

function summarize(size,label,events,records,probe){
  const n=probe?256:600;
  assert.equal(events.length,n);
  assert.equal(records.length,n);
  const samples=records.map((r,i)=>{
    const [epoch,start,end]=events[i];
    assert.equal(r.epoch,epoch);
    assert.equal(r.step,i+1);
    assert.equal(r.passes,25);
    assert.equal(r.reads,1);
    assert(r.begin<=r.before && r.before<=r.after && r.after<=r.end);
    // The two performance origins are independently rounded. Report
    // the signed difference, including sub-millisecond clock noise.
    const phases={outbound:r.begin-start,submit:r.before-r.begin,read:r.after-r.before,
      tail:r.end-r.after,inbound:end-r.end,worker:r.end-r.begin,total:end-start};
    assert(phases.outbound>=-1 && phases.inbound>=-1);
    if(probe){
      assert.equal(r.error,0);
      assert(r.pressure>=0 && r.idle>=0 && r.startPressure>=r.begin);
      phases.pressure=r.pressure;
      phases.idle=r.idle;
    }else assert.equal(r.pressure,undefined);
    return phases;
  });
  function report(part,first,last){
    const rows=samples.slice(first,last);
    const output={steps:rows.length,local:records.slice(first,last).filter(r=>r.local).length};
    for(const key of Object.keys(rows[0])){
      const values=rows.map(r=>r[key]).sort((a,b)=>a-b);
      const avg=values.reduce((a,b)=>a+b,0)/rows.length;
      output[key]=[avg,...[0.5,0.95].map(q=>values[Math.ceil(q*rows.length)-1])].map(x=>+x.toFixed(3));
    }
    console.log("WIND_PHASES",size,label,part,JSON.stringify(output));
  }
  if(probe){
    report("diagnostic-early",0,120);
    report("diagnostic-late",120,n);
  }else{
    report("early",0,120);
    report("steady",120,n);
  }
}

module.exports={instrumentWorker,summarize};
