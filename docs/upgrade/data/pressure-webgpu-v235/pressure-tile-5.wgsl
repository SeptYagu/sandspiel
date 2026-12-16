// Isolated pressure-kernel experiment, never loaded by the game.
// One owner per packed u32 word. Each dispatch completes five Jacobi
// passes. Barriers publish all words before any lane reads the next pass.
struct Layout { width: u32, height: u32, words: u32, unused: u32 }
@group(0) @binding(0) var<uniform> grid: Layout;
@group(0) @binding(1) var<storage,read> srcPressure: array<u32>;
@group(0) @binding(2) var<storage,read> srcDivergence: array<u32>;
@group(0) @binding(3) var<storage,read_write> destPressure: array<u32>;

const CORE: u32 = 16u;
const STEP_COUNT: u32 = 5u;
// Six x halo cells make the core independently word-aligned.
const HALO_X: i32 = 6;
const HALO_Y: i32 = 5;
const WIDTH: u32 = 28u;
const HEIGHT: u32 = 26u;
const WORDS: u32 = WIDTH / 2u;
const N: u32 = WORDS * HEIGHT;
var<workgroup> p0: array<u32, N>;
var<workgroup> p1: array<u32, N>;
var<workgroup> div: array<u32, N>;

fn local_half(pos: vec2<i32>, old_p0: bool) -> f32 {
  let i = u32(pos.y) * WORDS + u32(pos.x) / 2u;
  var word: u32;
  // Do not eagerly read the buffer being written by this pass.
  if (old_p0) { word = p0[i]; }
  else { word = p1[i]; }
  return unpack2x16float(word)[u32(pos.x) & 1u];
}

fn compute_lane(old_p0: bool, pos: vec2<i32>, origin: vec2<i32>, k: i32, dv: f32, interior: bool) -> f32 {
  if (pos.x < k || pos.x >= i32(WIDTH)-k || pos.y < k || pos.y >= i32(HEIGHT)-k) { return 0.0; }
  if (interior) {
    let l = local_half(pos+vec2<i32>(-1,0),old_p0);
    let r = local_half(pos+vec2<i32>(1,0),old_p0);
    let b = local_half(pos+vec2<i32>(0,-1),old_p0);
    let t = local_half(pos+vec2<i32>(0,1),old_p0);
    return ((((l+r)+b)+t)-dv)*0.25;
  }
  let limit = vec2<i32>(i32(grid.width)-1, i32(grid.height)-1);
  let low = vec2<i32>(0);
  let physical = clamp(origin + pos, low, limit);
  let l = local_half(clamp(physical+vec2<i32>(-1,0),low,limit)-origin,old_p0);
  let r = local_half(clamp(physical+vec2<i32>(1,0),low,limit)-origin,old_p0);
  let b = local_half(clamp(physical+vec2<i32>(0,-1),low,limit)-origin,old_p0);
  let t = local_half(clamp(physical+vec2<i32>(0,1),low,limit)-origin,old_p0);
  return ((((l+r)+b)+t)-dv)*0.25;
}

@compute @workgroup_size(64)
fn solve(@builtin(local_invocation_index) tid: u32, @builtin(workgroup_id) group: vec3<u32>) {
  let start = vec2<i32>(group.xy * CORE);
  let origin = start - vec2<i32>(HALO_X, HALO_Y);
  let limit = vec2<i32>(i32(grid.width)-1, i32(grid.height)-1);
  let interior = all(origin >= vec2<i32>(0)) &&
      all(origin+vec2<i32>(i32(WIDTH)-1,i32(HEIGHT)-1) <= limit);
  if (interior) {
    // The halo origin is even in X. Full interior words can be copied
    // without reading the same packed pair twice or converting precision.
    let base = u32(origin.y)*grid.words + u32(origin.x)/2u;
    for (var i=tid; i<N; i+=64u) {
      let j=base+(i/WORDS)*grid.words+i%WORDS;
      p0[i]=srcPressure[j];
      div[i]=srcDivergence[j];
    }
  } else {
  for (var i=tid; i<N; i+=64u) {
    let q=vec2<i32>(i32((i%WORDS)*2u),i32(i/WORDS));
    let a=vec2<u32>(clamp(origin+q,vec2<i32>(0),limit));
    let b=vec2<u32>(clamp(origin+q+vec2<i32>(1,0),vec2<i32>(0),limit));
    let ia=a.y*grid.words+a.x/2u;
    let ib=b.y*grid.words+b.x/2u;
    let xa=a.x&1u;
    let xb=b.x&1u;
    p0[i]=pack2x16float(vec2<f32>(unpack2x16float(srcPressure[ia])[xa],unpack2x16float(srcPressure[ib])[xb]));
    div[i]=pack2x16float(vec2<f32>(unpack2x16float(srcDivergence[ia])[xa],unpack2x16float(srcDivergence[ib])[xb]));
  }
  }
  workgroupBarrier();
  for (var k=1u; k<=STEP_COUNT; k+=1u) {
    let old_p0=(k&1u)==1u;
    for(var i=tid; i<N; i+=64u) {
      let pos=vec2<i32>(i32((i%WORDS)*2u),i32(i/WORDS));
      let dv=unpack2x16float(div[i]);
      let output=pack2x16float(vec2<f32>(
        compute_lane(old_p0,pos,origin,i32(k),dv.x,interior),
        compute_lane(old_p0,pos+vec2<i32>(1,0),origin,i32(k),dv.y,interior)));
      if(old_p0) { p1[i]=output; }
      else { p0[i]=output; }
    }
    workgroupBarrier();
  }
  for (var i=tid; i<CORE*CORE/2u; i+=64u) {
    let local_x=(i%(CORE/2u))*2u;
    let local_y=i/(CORE/2u);
    let xy=vec2<u32>(start)+vec2<u32>(local_x,local_y);
    if(xy.x<grid.width && xy.y<grid.height) {
      let word=p1[(local_y+u32(HALO_Y))*WORDS+(local_x+u32(HALO_X))/2u];
      // Zero the irrelevant upper lane on odd grid width.
      destPressure[xy.y*grid.words+xy.x/2u]=select(word&0xffffu,word,xy.x+1u<grid.width);
    }
  }
}
