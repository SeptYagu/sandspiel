// Camera offsets are fractions of the untransformed square, independent of
// device pixel ratio and layout. Resizing keeps the same world center.
export const origin = {x:0, y:0, z:1};
const center = {x:.5,y:.5};
const clamp = (n,lo,hi) => Math.min(hi,Math.max(lo,n));

export function frame(z,x,y) {
  z=clamp(z,1,8);
  return {x:clamp(x,1-z,0),y:clamp(y,1-z,0),z};
}
export function inverse(view, point) {
  return {x:(point.x-view.x)/view.z,y:(point.y-view.y)/view.z};
}
export function transform(view, z, from=center, to=from) {
  const anchor=inverse(view,from);
  z=clamp(z,1,8);
  return frame(z,to.x-anchor.x*z,to.y-anchor.y*z);
}
export function hit(view, p, width, height) {
  if (p.x<0 || p.y<0 || p.x>=1 || p.y>=1) return null;
  const g=inverse(view,p);
  return {x:g.x*width,y:g.y*height};
}
export function pinch(view, start, end) {
  const distance = ([a,b]) => Math.hypot(a.x-b.x,a.y-b.y);
  const mid = ([a,b]) => ({x:(a.x+b.x)/2,y:(a.y+b.y)/2});
  const d=distance(start);
  if (d<1e-6 || distance(end)<1e-6) return view;
  return transform(view,view.z*distance(end)/d,mid(start),mid(end));
}
