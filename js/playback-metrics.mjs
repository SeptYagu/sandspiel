// Quarter-millisecond upper bounds, with a separate overflow count.
// Keep the same memory bound at 60 Hz and 240 Hz over a 15-minute run.
export function distribution() {
  const bins=new Uint32Array(8193);
  let count=0,slow=0,max=0;
  function percentile(p){
    if(!count)return null;
    let left=Math.ceil(count*p);
    for(let i=0;i<bins.length;i++){
      left-=bins[i];
      if(left<=0)return i/4;
    }
    return null; // outside the histogram, see maxMs
  }
  return {
    add(ms){
      if(!Number.isFinite(ms)||ms<0)return;
      const bin=Math.ceil(ms*4);
      if(bin<bins.length)bins[bin]++;
      count++;
      if(ms>50)slow++;
      max=Math.max(max,ms);
    },
    report(){
      return {count,p50Ms:percentile(.50),p95Ms:percentile(.95),p99Ms:percentile(.99),
        maxMs:count?max:null,over50Fraction:count?slow/count:null};
    }
  };
}

export function playbackMetrics(seconds, snapshot, memory) {
  const callbacks=distribution(), submissions=distribution(), input=distribution(), wind=distribution();
  const minutes=[], scenes=[snapshot("warmup")], paints=[], packets=new Map();
  let start,last,lastDraw,drawCount=0,segmentDraws=0,segment,peak={},nextMemory=0;
  function mark(now,ticks,lostMs){return {now,ticks,lostMs};}
  function rates(a,b){
    const elapsedMs=b.now-a.now;
    const ticks=(b.ticks-a.ticks)>>>0;
    return {elapsedMs,ticks,tps:ticks*1000/elapsedMs,lostMs:b.lostMs-a.lostMs};
  }
  function sampleMemory(){
    const values=memory();
    for(const [k,v] of Object.entries(values)){
      peak[k]=v==null?(peak[k]??null):Math.max(peak[k]??0,v);
    }
    return values;
  }
  const warmEnd=scenes[0].now+15000;
  return {
    paint(stamp){
      if(start && stamp>=start.now && Number.isFinite(stamp))paints.push(stamp);
    },
    packet({type,generation,step},now){
      if(!start)return;
      const key=generation+"/"+step;
      if(type==="step")packets.set(key,now);
      if(type==="result" && packets.has(key)){
        wind.add(now-packets.get(key));
        packets.delete(key);
      }
    },
    frame(now,ticks,lostMs,drawn){
      if(now<warmEnd)return {phase:"warmup",remaining:Math.ceil((warmEnd-now)/1000)};
      const point=mark(now,ticks,lostMs);
      if(!start){
        start=last=segment=point;
        if(drawn)lastDraw=now;
        scenes.push(snapshot("start"));
        sampleMemory();
        nextMemory=now+1000;
      } else {
        callbacks.add(now-last.now);
        last=point;
        if(drawn){
          drawCount++;
          if(lastDraw!==undefined)submissions.add(now-lastDraw);
          lastDraw=now;
          for(const stamp of paints)input.add(now-stamp);
          paints.length=0;
        }
      }
      const elapsed=now-start.now;
      if(scenes.length===2 && elapsed>=seconds*500)scenes.push(snapshot("middle"));
      const done=elapsed>=seconds*1000;
      if(done || elapsed>=(minutes.length+1)*60000){
        minutes.push({...rates(segment,point),memory:sampleMemory(),
          submittedFps:(drawCount-segmentDraws)*1000/(now-segment.now)});
        segmentDraws=drawCount;
        segment=point;
        nextMemory=now+1000;
      } else if(now>=nextMemory){
        sampleMemory();
        nextMemory=now+1000;
      }
      if(!done)return {phase:"sampling",remaining:Math.ceil(seconds-elapsed/1000)};
      scenes.push(snapshot("end"));
      const draws=submissions.report();
      return {phase:"ready",report:{...rates(start,point),minutes,scenes,peak,
        callbacks:callbacks.report(),submissionGaps:draws,
        submittedFps:drawCount*1000/elapsed,
        paintToSubmission:input.report(),pendingPaints:paints.length,
        workerRoundTrip:wind.report(),pendingPackets:packets.size}};
    }
  };
}
