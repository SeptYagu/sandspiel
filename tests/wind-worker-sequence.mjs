import assert from "node:assert/strict";
import {windWorkerSequence} from "../js/wind-worker-sequence.mjs";
const step=(step,safe=true,generation=1)=>({type:"step",step,safe,generation});
async function turn(){await Promise.resolve();}
function harness(overlap=true){
  const jobs=new Map(),posted=[],controls=[],errors=[];
  const push=windWorkerSequence({overlap,
    start(ticket){
      const {data}=ticket;
      if(data.type!=="step"){controls.push(data.type);return;}
      ticket.safe=data.safe;
      return new Promise((resolve,reject)=>jobs.set(data.step,{ticket,resolve,reject}));
    },
    deliver(ticket){posted.push(ticket.data.step);},
    lose(error){errors.push(error.message);}
  });
  return {jobs,posted,controls,errors,push};
}
{
  const {jobs,posted,controls,errors,push}=harness();
  push(step(1));push(step(2));push(step(3,false));push(step(4));push({type:"reset"});push(step(1,true,2));
  assert.deepEqual([...jobs.keys()],[1,2]);
  assert(jobs.get(1).ticket.overwritten&&jobs.get(2).ticket.overlapping);
  jobs.get(2).resolve();await turn();
  assert.deepEqual(posted,[],"new result overtook earlier in-flight buffer");
  assert.deepEqual(controls,[]);
  jobs.get(1).resolve();await turn();
  assert.deepEqual(posted,[1,2]);
  assert.deepEqual([...jobs.keys()],[1,2,3]);
  assert(!jobs.get(3).ticket.overlapping);
  jobs.get(3).resolve();await turn();
  assert.deepEqual([...jobs.keys()],[1,2,3,4],"a probe result cannot be bypassed");
  jobs.get(4).resolve();await turn();
  assert.deepEqual(controls,["reset"]);
  assert.equal(jobs.get(1).ticket.data.generation,2);
  assert.deepEqual(errors,[]);
}
{
  const {jobs,posted,controls,errors,push}=harness();
  push(step(1));push(step(2));push({type:"present"});
  jobs.get(2).resolve();await turn();
  jobs.get(1).reject(Error("invalidated frame"));await turn();
  assert.deepEqual(errors,["invalidated frame"]);
  assert.deepEqual(posted,[]);
  assert.deepEqual(controls,[]);
  push(step(3));assert.equal(jobs.size,2);
}
{
  const {jobs,controls,push}=harness();
  push(step(1));push({type:"present"});push(step(2));
  assert.deepEqual([...jobs.keys()],[1]);
  jobs.get(1).resolve();await turn();
  assert.deepEqual(controls,["present"]);
  assert.equal(jobs.get(2).ticket.overlapping,false);
}
{
  const {jobs,push}=harness(false);
  push(step(1));push(step(2));
  assert.equal(jobs.size,1);
  jobs.get(1).resolve();await turn();
  assert.equal(jobs.size,2);
  assert.equal(jobs.get(1).ticket.overwritten,false);
}
console.log("Broad overlap, probe/reset barriers, FIFO replies and fail-closed completion passed");
