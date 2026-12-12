// Relative to the normal one simulation tick per visible display frame.
// No wall-clock catch-up; a background tab never returns with a backlog.
export const SPEEDS=Object.freeze([0.5,1,2,5,10]);
export function normalizeSpeed(value) {
  return SPEEDS.includes(value) ? value : 1;
}
export function makeFrameStepper(initial=1) {
  let speed=normalizeSpeed(initial),fraction=0;
  return {
    get speed(){return speed;},
    set(value){speed=normalizeSpeed(value);fraction=0;return speed;},
    next(running){
      if(!running){fraction=0;return 0;}
      fraction+=speed;
      const count=Math.floor(fraction);
      fraction-=count;
      return count;
    }
  };
}
