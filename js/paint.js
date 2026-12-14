import { origin, hit, transform, pinch } from "./camera.mjs";
import { sizeMap } from "./components/ui";
import { shapeCells } from "./stroke-shape.mjs";

// A single owner handles navigation, inspection, wind and edits. Touch IDs
// stay stable across reordering. Only the first real stroke takes an undo.
export function installInput(canvas, universe, fluid, changed, checkpoint, firstPaint) {
  const viewport = canvas.parentElement;
  const width = universe.width(), height = universe.height();
  const points = new Map();
  const ui = window.UI;
  const svgNs="http://www.w3.org/2000/svg";
  const overlay=document.createElementNS(svgNs,"svg");
  const outline=document.createElementNS(svgNs,"path");
  overlay.classList.add("stroke-preview");
  overlay.setAttribute("viewBox","0 0 1 1");
  overlay.setAttribute("aria-hidden","true");
  outline.setAttribute("vector-effect","non-scaling-stroke");
  overlay.append(outline);
  viewport.append(overlay);
  const clearOutline=()=>outline.removeAttribute("d");
  let view = origin, mode = "idle", start, base, prev, brush;
  let hold, repeat, lastHeat = -Infinity, saved = false;

  function local(e) {
    const box = viewport.getBoundingClientRect();
    return {x:(e.clientX-box.left)/box.width, y:(e.clientY-box.top)/box.height};
  }
  const cell = p => hit(view,p,width,height);
  const pair = () => Array.from(points.values()).slice(0,2);
  function show(next) {
    const zoomed = view.z !== next.z;
    view = next;
    viewport.style.setProperty("--camera", "translate("+view.x*100+"%,"+view.y*100+"%) scale("+view.z+")");
    if (zoomed) ui.setState({zoom:view.z});
  }
  function stop() {
    clearInterval(repeat);
    clearTimeout(hold);
    prev = null;
    clearOutline();
    if (mode === "wind") fluid.setWind(null);
    mode = points.size ? "wait" : "idle";
  }
  function cancel() {
    const ids = Array.from(points.keys());
    points.clear();
    stop();
    for (const id of ids) if (canvas.hasPointerCapture?.(id)) canvas.releasePointerCapture(id);
  }
  function zoom(factor, anchor) {
    if (points.size) return;
    show(factor ? transform(view,view.z*factor,anchor) : origin);
  }
  ui.camera = {zoom, cancel};
  canvas.addEventListener("wheel", e => {
    if (!ui.state.panMode || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    const unit = e.deltaMode===1 ? 16 : e.deltaMode===2 ? viewport.clientHeight : 1;
    zoom(Math.exp(-e.deltaY*unit/500),local(e));
  },{passive:false});
  canvas.addEventListener("keydown", e => {
    if (!ui.state.panMode || e.ctrlKey || e.metaKey || e.altKey || points.size) return;
    const directions = {ArrowLeft:[.1,0],ArrowRight:[-.1,0],ArrowUp:[0,.1],ArrowDown:[0,-.1]};
    if (Object.prototype.hasOwnProperty.call(directions,e.key)) {
      const [x,y] = directions[e.key];
      show(transform(view,view.z,{x:0,y:0},{x,y}));
    } else if (["+","=","-","0","Home"].includes(e.key)) {
      zoom(e.key==="-" ? .5 : e.key==="Home"||e.key==="0" ? 0 : 2);
    } else return;
    e.preventDefault();
  });

  function dab(p) {
    if (!p || mode!=="paint" || ui.state.panMode || ui.state.inspectMode) return;
    const {id,size}=brush;
    const thermal = id===-2 || id===-3;
    if (thermal && performance.now()-lastHeat<90) return;
    if (!saved) { firstPaint?.(brush.stamp); checkpoint(); saved=true; }
    const x=Math.floor(p.x), y=Math.floor(p.y);
    if (thermal) {
      lastHeat=performance.now();
      universe.heat_brush(x,y,size,id===-2?5:-5);
    } else universe.paint(x,y,size,id);
    changed();
  }
  function shapeOutline(a,b){
    if(!a || !b){clearOutline();return;}
    const x=p=>(Math.floor(p.x)+.5)*view.z/width+view.x;
    const y=p=>(Math.floor(p.y)+.5)*view.z/height+view.y;
    const l=x(a), t=y(a), r=x(b), d=y(b);
    const path=brush.shape==="rectangle"
      ? `M ${l} ${t} H ${r} V ${d} H ${l} Z`
      : `M ${l} ${t} L ${r} ${d}`;
    outline.setAttribute("d",path);
  }
  function commitShape(end){
    if(ui.state.panMode || ui.state.inspectMode || ui.state.worldMenuOpen)return;
    const plan=shapeCells(brush.shape,cell(start),end,width,height);
    // Do not clear a redo branch if every shape cell is already occupied
    // (or already empty for the eraser). Use the existing painting rules.
    const empty=0;
    const edits=plan.filter(([x,y])=>(universe.species_at(x,y)===empty)!==(brush.id===empty));
    if(!edits.length)return;
    firstPaint?.(brush.stamp); checkpoint();
    for(const [x,y] of edits)universe.paint(x,y,1,brush.id);
    changed();
  }
  function begin() {
    if (mode!=="pending" || points.size!==1) return;
    clearTimeout(hold);
    prev=cell(start);
    if (brush.id===-1) { mode="wind"; return; }
    mode="paint";
    dab(prev);
    repeat=setInterval(()=>dab(prev),100);
  }
  function down(id,e,touch,stamp=e.timeStamp) {
    if (points.has(id) || ui.state.worldMenuOpen) return;
    const p=local(e);
    points.set(id,p);
    if (points.size>2 || mode==="wait") return;
    if (points.size===2) {
      stop();
      mode="pinch"; start=pair(); base=view;
      return;
    }
    start=p; base=view;
    if (ui.state.panMode) { mode="pan"; return; }
    if (ui.state.inspectMode) { mode="inspect"; return; }
    brush={stamp,id:ui.state.selectedElement,size:sizeMap[ui.state.size],shape:ui.state.strokeShape};
    if(brush.id>=0 && ["line","rectangle"].includes(brush.shape)){
      mode="shape";
      const at=cell(start);
      shapeOutline(at,at);
      return;
    }
    mode="pending"; saved=false; lastHeat=-Infinity;
    if (touch) hold=setTimeout(begin,70);
    else begin();
  }
  function move(id,e) {
    const p=local(e);
    if (!points.has(id)) {
      if (!points.size && !ui.state.panMode && !ui.state.inspectMode && e.pointerType!=="touch") ui.probeSpot(cell(p));
      return;
    }
    points.set(id,p);
    if (mode==="pinch") {
      const current=pair();
      if (Math.hypot(start[0].x-start[1].x,start[0].y-start[1].y)<1e-6) start=current;
      show(pinch(base,start,current));
      return;
    }
    if (mode==="pan") { show(transform(base,base.z,start,p)); return; }
    if (mode==="pending" && Math.hypot(p.x-start.x,p.y-start.y)*viewport.clientWidth>=4) begin();
    const next=cell(p);
    if(mode==="shape"){shapeOutline(cell(start),next);return;}
    if (mode==="wind" && prev && next && !window.paused) {
      fluid.setWind({x:next.x,y:next.y,dx:10*(next.x-prev.x),dy:10*(next.y-prev.y)});
    } else if (mode==="paint" && next) {
      if (prev && brush.id>=0) {
        const dx=next.x-prev.x, dy=next.y-prev.y;
        const steps=Math.ceil(Math.hypot(dx,dy)/Math.max(.5,brush.size/5));
        for (let i=1;i<steps;i++) dab({x:prev.x+dx*i/steps,y:prev.y+dy*i/steps});
      }
      dab(next);
    }
    prev=next;
  }
  function up(id,e,aborted) {
    if (!points.has(id)) return;
    const third = Array.from(points.keys()).indexOf(id)>1;
    if (!aborted && mode==="pending") begin();
    if (!aborted && mode==="shape" && !third)commitShape(cell(local(e)));
    if (!aborted && mode==="inspect") ui.probeSpot(cell(local(e)),true);
    points.delete(id);
    if (!third) stop();
  }
  if ("PointerEvent" in window) {
    canvas.addEventListener("pointerdown", e=>{
      if (e.button!==0) return;
      e.preventDefault();
      if (canvas.setPointerCapture) canvas.setPointerCapture(e.pointerId);
      down(e.pointerId,e,e.pointerType==="touch");
    });
    canvas.addEventListener("pointermove", e=>move(e.pointerId,e));
    canvas.addEventListener("pointerup", e=>up(e.pointerId,e,false));
    for (const type of ["pointercancel","lostpointercapture"]) {
      canvas.addEventListener(type, e=>up(e.pointerId,e,true));
    }
  } else {
    // Do not register parallel touch/mouse listeners on Pointer Events devices.
    canvas.addEventListener("mousedown",e=>{if(e.button===0)down("mouse",e,false);});
    canvas.addEventListener("mousemove",e=>move("mouse",e));
    window.addEventListener("mouseup",e=>up("mouse",e,false));
    canvas.addEventListener("mouseleave",()=>{ if (points.has("mouse")) cancel(); });
    for (const type of ["touchstart","touchmove","touchend","touchcancel"]) {
      canvas.addEventListener(type,e=>{
        if (e.cancelable) e.preventDefault();
        for (const t of Array.from(e.changedTouches)) {
          if (type==="touchstart") down(t.identifier,t,true,e.timeStamp);
          else if (type==="touchmove") move(t.identifier,t);
          else up(t.identifier,t,type==="touchcancel");
        }
      },{passive:false});
    }
  }
  canvas.addEventListener("mouseleave",()=>{prev=null;ui.clearSpot();});
  for (const type of ["blur","resize","orientationchange","pagehide"]) window.addEventListener(type,cancel);
  document.addEventListener("visibilitychange",cancel);
}
