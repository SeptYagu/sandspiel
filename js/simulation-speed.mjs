export const SPEEDS=Object.freeze([0.5,1,2,5,10]);
export const BASE_TPS=60;
export function normalizeSpeed(value) {
  return SPEEDS.includes(value) ? value : 1;
}

// Only completed steps advance the world. Budget overruns leave a small
// credit for the next frame. Excess real time is reported, never simulated
// by jumping the clock or changing the physics timestep.
export function makeFrameStepper(initial=1) {
  let speed=normalizeSpeed(initial);
  let last=null, credit=0, started=null, completed=0, measured=null, lostMs=0;
  function reset() {
    last=started=measured=null;
    credit=completed=lostMs=0;
  }
  return {
    get speed(){return speed;},
    get rate(){return measured;},
    get behind(){return credit+1e-7>=1;},
    get lostMs(){return lostMs;},
    reset,
    set(value){speed=normalizeSpeed(value);reset();return speed;},
    next(running,now){
      if (!running || !Number.isFinite(now)) {reset();return 0;}
      if (last===null || now<last) {
        reset();
        last=started=now;
        return 0;
      }
      const stepsPerMs=BASE_TPS*speed/1000;
      const limit=Math.max(4,4*speed);
      credit+=(now-last)*stepsPerMs;
      last=now;
      if(credit>limit) {
        lostMs+=(credit-limit)/stepsPerMs;
        credit=limit;
      }
      if(now-started>=1000){
        measured=completed*1000/(now-started);
        started=now;
        completed=0;
      }
      // At 30 Hz the fastest setting needs twenty steps per frame.
      return Math.min(Math.max(4,2*speed),Math.floor(credit+1e-7));
    },
    consume(){
      credit=Math.max(0,credit-1);
      completed++;
    }
  };
}

// A display frame grants a bounded batch. Wait for the actual GPU
// result between steps and keep unspent credit in the simulation clock.
export function makePlaybackBatch(stepper,{
  running,ready,tick,now=()=>performance.now(),
  schedule=setTimeout,cancelTimer=clearTimeout,eventDriven=false,excludeWorkerWait=true
}){
  let pending=0, retry, deadline, speed, waiting=false;
  let waitStart,expires;
  function cancel(){
    cancelTimer(retry);
    retry=undefined;
    pending=0;
    waiting=false;
  }
  function advance(){
    retry=undefined;
    if(!running() || speed!==stepper.speed){
      pending=0;
      return;
    }
    // A late timer must not start another step after the frame's budget.
    const fast=speed>=5;
    while(pending>0 && now()<deadline){
      if(!ready(fast)){
        if(eventDriven){
          // Measure only intervals in which control returned to the event
          // loop. Synchronous tick, snapshot and send time stay charged.
          waiting=true;
          waitStart=now();
          return;
        }
        // Several immediate retries can run before a single GPU result
        // arrives, then the browser delays the next timer by several ms.
        const delay=fast ? 1 : 0;
        if(now()+delay<deadline)retry=schedule(advance,delay);
        return;
      }
      pending--;
      stepper.consume();
      tick();
      if(!running())return;
    }
  }
  function start(){
    cancel();
    speed=stepper.speed;
    const startTime=now();
    pending=stepper.next(running(),startTime);
    deadline=startTime+14;
    // No reply may revive a grant older than one 30 Hz frame. The next
    // animation callback always cancels it first, even on faster displays.
    expires=startTime+1000/30;
    if(pending)advance();
    return speed;
  }
  // A worker reply only spends the outstanding grant, never a new batch.
  function wake(){
    if(!waiting)return;
    waiting=false;
    if(excludeWorkerWait && speed>=5){
      deadline=Math.min(expires,deadline+Math.max(0,now()-waitStart));
    }
    advance();
  }
  return {start,cancel,wake};
}

// Merge only intermediate images while a fast batch still owes whole
// simulation steps. Carry fractional display time across refresh rates.
export function makePresentationClock(){
  const spacing=1000/30;
  let due=null;
  return function present(now, speed, behind, urgent){
    if(urgent || speed<5 || !behind || !Number.isFinite(now)){
      due=null;
      return true;
    }
    if(due===null || now>=due+spacing || due-now>spacing+0.5)due=now;
    if(now+0.5<due)return false;
    due+=spacing;
    return true;
  };
}

// A callback waiting for the next GPU result may present no new image.
// Count actual submissions over elapsed time, including those idle gaps.
export function makeDisplayRate(){
  let start=null, count=0;
  function reset(){start=null;count=0;}
  return {
    reset,
    record(now,drew){
      if(start===null || now<start){
        start=now;
        count=0;
        return null;
      }
      if(drew)count++;
      if(now-start<500)return null;
      const rate=Math.round(count*1000/(now-start));
      count=0;
      start=now;
      return rate;
    }
  };
}
