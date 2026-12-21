import { origin, hit, transform, pinch } from "./camera.mjs";
import { sizeMap } from "./components/ui";

// A single owner handles navigation, inspection, wind and edits. Touch IDs
// stay stable across reordering. Only the first real stroke takes an undo.
export function installInput(canvas, universe, fluid, changed, checkpoint, firstPaint) {
  const viewport = canvas.parentElement;
  const width = universe.width(), height = universe.height();
  const points = new Map();
  const ui = window.UI;
  let view = origin, mode = "idle", start, base, prev, brush;
  let hold, repeat, lastHeat = -Infinity, saved = false;
  let lineStart, guide, guideSegment, guideDot;

  function local(e) {
    const box = viewport.getBoundingClientRect();
    return {x:(e.clientX-box.left)/box.width, y:(e.clientY-box.top)/box.height};
  }
  const cell = p => hit(view,p,width,height);
  const pair = () => Array.from(points.values()).slice(0,2);
  function grid(p) {
    const hitCell=cell(p);
    if (!hitCell) return null;
    const x=Math.floor(hitCell.x), y=Math.floor(hitCell.y);
    return x>=0&&x<width&&y>=0&&y<height ? {x,y} : null;
  }
  function hideGuide(){if(guide)guide.setAttribute("hidden","");}
  function showGuide(end) {
    if(!lineStart||!end){hideGuide();return;}
    if(!guide){
      const ns="http://www.w3.org/2000/svg";
      guide=document.createElementNS(ns,"svg");
      guide.setAttribute("class","straight-stroke-preview");
      guide.setAttribute("aria-hidden","true");
      guide.setAttribute("viewBox","0 0 "+width+" "+height);
      guide.setAttribute("preserveAspectRatio","none");
      guideSegment=document.createElementNS(ns,"line");
      guideDot=document.createElementNS(ns,"circle");
      guide.append(guideSegment,guideDot);
      viewport.append(guide);
    }
    const x1=(lineStart.x+.5)*view.z+view.x*width;
    const y1=(lineStart.y+.5)*view.z+view.y*height;
    const attrs=(node,a)=>{for(const [key,v] of Object.entries(a))node.setAttribute(key,String(v));};
    attrs(guideSegment,{x1,y1,x2:(end.x+.5)*view.z+view.x*width,
      y2:(end.y+.5)*view.z+view.y*height,"stroke-width":brush.size*view.z});
    attrs(guideDot,{cx:x1,cy:y1,r:brush.size*view.z/2});
    const zero=lineStart.x===end.x&&lineStart.y===end.y;
    guideDot.style.display=zero?"":"none";
    guideSegment.style.display=zero?"none":"";
    guide.removeAttribute("hidden");
  }
  function commitLine(end) {
    if(!lineStart||!end||!ui.state.lineMode||!ui.lineMouseQuery?.matches||ui.state.panMode||ui.state.inspectMode||
       ui.state.worldMenuOpen||brush.id<0)return;
    const args=[lineStart.x,lineStart.y,end.x,end.y,brush.size,brush.id];
    if(!universe.can_paint_straight(...args))return;
    firstPaint?.(brush.stamp);
    checkpoint();
    if(universe.paint_straight(...args)>0)changed();
  }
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
    lineStart=null;hideGuide();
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
  function cancelLine(){if(mode==="line")cancel();}
  ui.camera = {zoom, cancel, cancelLine};
  document.addEventListener("keydown",e=>{
    if(e.key==="Escape"&&mode==="line"){e.preventDefault();cancelLine();}
  });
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
  function begin() {
    if (mode!=="pending" || points.size!==1) return;
    clearTimeout(hold);
    prev=cell(start);
    if (brush.id===-1) { mode="wind"; return; }
    mode="paint";
    dab(prev);
    repeat=setInterval(()=>dab(prev),100);
  }
  function down(id,e,touch,stamp=e.timeStamp,mouse=false) {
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
    brush={stamp,id:ui.state.selectedElement,size:sizeMap[ui.state.size]};
    // Keep touch, pen and the non-PointerEvent fallback on their
    // original freehand/navigation paths, even on a hybrid device.
    if(mouse&&ui.lineMouseQuery?.matches&&ui.state.lineMode&&brush.id>=0){
      lineStart=grid(p);
      mode=lineStart?"line":"wait";
      if(lineStart)showGuide(lineStart);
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
    if (mode === "line") { showGuide(grid(p)); return; }
    if (mode==="pending" && Math.hypot(p.x-start.x,p.y-start.y)*viewport.clientWidth>=4) begin();
    const next=cell(p);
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
    if (!aborted && mode==="line" && points.size===1)commitLine(grid(local(e)));
    if (!aborted && mode==="inspect") ui.probeSpot(cell(local(e)),true);
    points.delete(id);
    if (!third) stop();
  }
  if ("PointerEvent" in window) {
    canvas.addEventListener("pointerdown", e=>{
      if (e.button!==0) return;
      e.preventDefault();
      if (canvas.setPointerCapture) canvas.setPointerCapture(e.pointerId);
      down(e.pointerId,e,e.pointerType==="touch",e.timeStamp,e.pointerType==="mouse");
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
