import assert from "node:assert/strict";
import {distribution,playbackMetrics} from "../js/playback-metrics.mjs";

const d=distribution();
assert.equal(d.report().p95Ms,null);
for(let i=1;i<=100;i++)d.add(i);
assert.deepEqual(d.report(),{count:100,p50Ms:50,p95Ms:95,p99Ms:99,maxMs:100,over50Fraction:.5});
const tail=distribution();
tail.add(3000);
assert.equal(tail.report().p99Ms,null);
assert.equal(tail.report().maxMs,3000);

for(const duration of [60,900]){
  let now=0;
  const run=playbackMetrics(duration,phase=>({phase,now}),()=>({bytes:now,heap:null}));
  assert.equal(run.frame(14999,5,50,true).phase,"warmup");
  now=15000;
  run.frame(now,15,55,false);
  run.paint(14999);
  run.paint(15010);
  run.packet({type:"step",step:1,generation:2},15000);
  run.packet({type:"result",step:1,generation:1},15030);
  run.packet({type:"result",step:1,generation:2},15041);
  let result;
  for(let i=1;i<=duration*50;i++){
    now+=20;
    result=run.frame(now,15+i*6,55+i,i%2===0);
  }
  const r=result.report;
  assert.equal(r.minutes.length,duration/60);
  assert.equal(r.minutes.reduce((n,m)=>n+m.ticks,0),r.ticks);
  assert.equal(r.tps,300);
  assert.equal(r.lostMs,duration*50);
  assert.equal(r.submittedFps,25);
  assert.equal(r.minutes.at(-1).submittedFps,25);
  assert.equal(r.callbacks.p95Ms,20);
  assert.equal(r.submissionGaps.p95Ms,40);
  assert.equal(r.paintToSubmission.count,1);
  assert.equal(r.paintToSubmission.maxMs,30);
  assert.equal(r.workerRoundTrip.p95Ms,41);
  assert.equal(r.scenes[2].now,15000+duration*500);
  assert.deepEqual(r.peak,{bytes:now,heap:null});
}
console.log("Playback metrics passed for 60 and 900 seconds");
