import assert from "node:assert/strict";
import {origin,frame,transform,hit,pinch} from "../js/camera.mjs";

const center={x:.5,y:.5};
for (const n of [300,450]) for (const zoom of [1,2,4,8]) {
  for (const x of [0,.15,.5,.99999]) for (const y of [0,.42,.5,.99999]) {
    const p={x,y}, view=transform(origin,zoom,p);
    const cell=hit(view,p,n,n);
    assert(Math.abs(cell.x-x*n)<1e-8 && Math.abs(cell.y-y*n)<1e-8);
    assert.deepEqual(transform(view,1),origin);
  }
}
assert.equal(hit(origin,{x:1,y:.5},450,450),null);
assert.equal(hit(origin,{x:-.1,y:.5},450,450),null);
assert.deepEqual(frame(19,-100,300),{x:-7,y:0,z:8});
assert.deepEqual(transform(origin,1,center,{x:.75,y:.3}),origin);
const world=pinch(origin,[{x:.25,y:.5},{x:.75,y:.5}],[{x:.125,y:.25},{x:1.125,y:.25}]);
assert.deepEqual(world,{x:-.375,y:-.75,z:2});
assert.deepEqual(hit(world,{x:.625,y:.25},450,450),{x:225,y:225});
console.log("Camera anchors, clamping, panning, pinch and out-of-frame hits passed");
