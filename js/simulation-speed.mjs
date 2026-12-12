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
