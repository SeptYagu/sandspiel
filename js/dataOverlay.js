import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import { Species } from "../crate/pkg/sandtable";

// Same order as the native grass seed gate. These are discrete markers,
// not a ranked gradient or a prediction of the next germination draw.
export const seedLocationKinds=Object.freeze([
 {en:"Ready to try",zh:"可尝试",color:"#49dc72",rgb:[73,220,114]},
 {en:"No seed bed",zh:"无种床",color:"#d8dde5",rgb:[216,221,229]},
 {en:"Dry bed",zh:"种床缺水",color:"#ffd243",rgb:[255,210,67]},
 {en:"No bed nutrients",zh:"种床缺养分",color:"#ed9d52",rgb:[237,157,82]},
 {en:"Temperature",zh:"温度不宜",color:"#58c6ff",rgb:[88,198,255]},
 {en:"Too much cover",zh:"覆盖过厚",color:"#c8a4fb",rgb:[200,164,251]},
 {en:"Fire or lava",zh:"附近有火或熔岩",color:"#f74859",rgb:[247,72,89]},
 {en:"Age expired",zh:"已到寿命",color:"#7685a9",rgb:[118,133,169]},
]);
export const seedLocationLayer="grassSeedLocations";
// All values use the simulation's units. Missing values are masked, not zero.
export const metrics=[
 {id:"temperature",en:"Temperature",zh:"温度",color:"#e64a29",rgb:[230,74,41],unit:"°C",lo:-100,hi:1400,step:5},
 {id:"light",en:"Light",zh:"光照",color:"#c89900",rgb:[200,153,0],unit:"%",lo:0,hi:100,step:20},
 {id:"soilWater",en:"Soil moisture",zh:"土壤含水",color:"#167bd4",rgb:[22,123,212],unit:"/6",lo:0,hi:6,step:1,mask:"soil",reg:"b"},
 {id:"fertility",en:"Soil fertility",zh:"土壤肥力",color:"#a76d24",rgb:[167,109,36],unit:"/15",lo:0,hi:15,step:3,mask:"soil",reg:"a"},
 {id:"plantEnergy",en:"Plant vitality",zh:"植物活力",color:"#258e38",rgb:[37,142,56],unit:"/100",lo:0,hi:100,step:20,mask:"plant",reg:"a"},
 {id:"plantWater",en:"Plant water",zh:"植物水分",color:"#0a9f9c",rgb:[10,159,156],unit:"/6",lo:0,hi:6,step:1,mask:"plant",reg:"w"},
 {id:"plantNutrients",en:"Plant nutrients",zh:"植物养分",color:"#7c9c14",rgb:[124,156,20],unit:"/14",lo:0,hi:14,step:2,mask:"plant",reg:"n"},
 {id:"animalEnergy",en:"Animal energy",zh:"动物能量",color:"#9a42c5",rgb:[154,66,197],unit:"/100",lo:0,hi:100,step:20,mask:"animal",reg:"a"},
 {id:"animalWater",en:"Animal water",zh:"动物水分",color:"#3254cc",rgb:[50,84,204],unit:"/6",lo:0,hi:6,step:1,mask:"animal",reg:"w"},
 {id:"animalNutrients",en:"Animal nutrients",zh:"动物养分",color:"#c24283",rgb:[194,66,131],unit:"/14",lo:0,hi:14,step:2,mask:"animal",reg:"n"},
 // Air humidity is a block field in the simulation; solid cells are masked so
 // ground is never painted as if it were dry air.
 {id:"humidity",en:"Humidity",zh:"相对湿度",color:"#2f7fbf",rgb:[47,127,191],unit:"%",lo:0,hi:100,step:20,mask:"air"},
 {id:seedLocationLayer,en:"Grass seed locations",zh:"草籽位置",color:"#49a36b",seedLocations:true}
];
export const metricById=id=>metrics.find(m=>m.id===id);
function matches(m,s) {
  if(!m.mask)return true;
  if(m.mask==="soil")return s===Species.Soil;
  if(m.mask==="plant")return s===Species.Plant||s===Species.TreeRoot||s===Species.TreeStem||s===Species.TreeLeaf;
  if(m.mask==="air")return s===Species.Empty||s===Species.Gas||s===Species.Steam||s===Species.Cloud;
  return s===Species.Mite||s===Species.Predator;
}
function readField(u,m,field) {
  const w=u.width(),h=u.height();
  // Calls that allocate in WASM precede creation of memory views. A memory
  // growth during the call would otherwise detach a freshly acquired view.
  const humid=m.id==="humidity"?u.weather_field():null;
  const lightField=m.id==="light"?u.light_field():null;
  const cells=new Uint8Array(wasm.memory.buffer,u.cells(),w*h*4);
  const heat=m.id==="temperature"?new Int16Array(wasm.memory.buffer,u.temperatures(),w*h):null;
  let min=Infinity,max=-Infinity,count=0;
  for(let x=0;x<w;x++){
    for(let y=0;y<h;y++){
      const i=x*h+y,k=i*4,s=cells[k];
      let v=NaN;
      if(heat)v=heat[i];
      else if(humid)v=matches(m,s)?humid[i]:NaN;
      else if(lightField)v=lightField[i];
      else if(matches(m,s)){
        const a=cells[k+1],b=cells[k+2];
        v=m.reg==="a"?a:m.reg==="b"?b:m.reg==="w"?b&15:b>>4;
      }
      field[y*w+x]=v;
      if(Number.isFinite(v)){count++;min=Math.min(min,v);max=Math.max(max,v);}
    }
  }
  return {min:count?min:null,max:count?max:null,count};
}
function niceStep(m,range){
  if(m.id!=="temperature")return m.step;
  return [5,10,20,50,100,200,500].find(n=>range/n<=12)||500;
}
// Marching squares on cell centers. A square with a missing value is
// excluded. Saddle connectivity is decided by its mean.
function crossing(points,n,level,p,q,px,py,qx,qy){
  if((p<level)===(q<level))return n;
  const t=(level-p)/(q-p);
  points[n]=px+(qx-px)*t;
  points[n+1]=py+(qy-py)*t;
  return n+2;
}
function segment(item,points,p,q,x,y,w,h){
  const px=points[p],py=points[p+1],qx=points[q],qy=points[q+1];
  item.path.moveTo(px,py);item.path.lineTo(qx,qy);
  if(!item.point&&x>18&&x<w-18&&y>12&&y<h-12)item.point=[(px+qx)/2,(py+qy)/2];
}
function traceSquare(item,points,x,y,a,b,c,d,level,w,h){
  // Reuse eight coordinates in edge order, rather than making arrays and
  // closures for each square and each level during the full-grid scan.
  let n=crossing(points,0,level,a,b,x,y,x+1,y);
  n=crossing(points,n,level,b,c,x+1,y,x+1,y+1);
  n=crossing(points,n,level,c,d,x+1,y+1,x,y+1);
  n=crossing(points,n,level,d,a,x,y+1,x,y);
  if(n===4){segment(item,points,0,2,x,y,w,h);return 1;}
  if(n===8){
    if(((a+b+c+d)/4>=level)===(a>=level)){
      segment(item,points,0,2,x,y,w,h);segment(item,points,4,6,x,y,w,h);
    } else {
      segment(item,points,0,6,x,y,w,h);segment(item,points,2,4,x,y,w,h);
    }
    return 2;
  }
  return 0;
}
export function createDataOverlay(u,sand){
  const canvas=document.createElement("canvas");
  canvas.id="data-overlay";canvas.setAttribute("aria-hidden","true");
  canvas.style.display="none";sand.parentElement.appendChild(canvas);
  const w=u.width(),h=u.height(),scale=2;
  let resources=null;
  function allocate() {
    canvas.width=w*scale;canvas.height=h*scale;
    const ctx=canvas.getContext("2d");
    const scratch=document.createElement("canvas");scratch.width=w;scratch.height=h;
    const sc=scratch.getContext("2d"),pixels=sc.createImageData(w,h);
    return {ctx,scratch,sc,pixels,field:new Float32Array(w*h),points:new Float64Array(8)};
  }
  // Resize the displayed layer without re-scanning the simulation grid.
  const fit = () => {
    const rect = (sand.closest?.("#world-view") || sand).getBoundingClientRect();
    canvas.style.width = rect.width + "px";
    canvas.style.height = rect.height + "px";
  };
  function watchResize() {
    if (typeof ResizeObserver !== "undefined") {
      const observer = new ResizeObserver(fit);
      observer.observe(sand);
    } else {
      window.addEventListener("resize",fit);
    }
  }

  let active="",last=-Infinity,previousSummary="",lastRevision=-1;
  return (id,now,revision,onSummary,paused=false)=>{
    const m=metricById(id);
    if(!m){if(active){canvas.style.display="none";canvas.dataset.metric="";active="";previousSummary="";}return;}
    if(m.seedLocations&&!paused) {
      // No running scans, no retained stale layer, not even at high speed.
      if(active!==id || lastRevision!==-1) {
        active=id;lastRevision=-1;previousSummary="";
        canvas.style.display="none";canvas.dataset.metric="";
        onSummary({id,waitingForPause:true});
      }
      return;
    }
    if(m.seedLocations && active===id && lastRevision!==-1 && revision!==lastRevision && now-last<250){
      // During a paused edit never show a stale seed position. Retain the
      // existing layer cadence but hide the old markers until the next scan.
      if(canvas.style.display!=="none"){
        canvas.style.display="none";canvas.dataset.metric="";
        previousSummary="";onSummary({id,pending:true});
      }
      return;
    }
    if(active!==id||(revision!==lastRevision && now-last>=250)||(m.seedLocations&&lastRevision===-1)){
      // Keep the normal sandbox path free of 2D analysis backing stores.
      // Allocate once on the first real selection, then reuse across metrics.
      if(!resources){resources=allocate();watchResize();}
      const {ctx,scratch,sc,pixels,field,points}=resources;
      if(active!==id){
        previousSummary="";
        fit();
        canvas.style.display="block";
      }
      last=now;active=id;lastRevision=revision;
      if(m.seedLocations){
        const counts=Array(8).fill(0);
        const ticks=u.simulation_ticks();
        try{
          const locations=u.grass_seed_condition_map();
          if(!(locations instanceof Uint8Array)||locations.length!==w*h)throw Error("seed map size");
          const data=pixels.data;data.fill(0);
          for(let x=0;x<w;x++)for(let y=0;y<h;y++){
            const c=locations[x*h+y];
            if(c===0)continue;
            const kind=seedLocationKinds[c-1];
            if(!kind)throw Error("seed map category");
            const k=(y*w+x)*4;
            data[k]=kind.rgb[0];data[k+1]=kind.rgb[1];data[k+2]=kind.rgb[2];data[k+3]=255;
            counts[c-1]++;
          }
          ctx.setTransform(scale,0,0,scale,0,0);ctx.clearRect(0,0,w,h);
          sc.putImageData(pixels,0,0);ctx.imageSmoothingEnabled=false;ctx.drawImage(scratch,0,0);
          const count=counts.reduce((a,b)=>a+b,0);
          canvas.style.display="block";canvas.dataset.metric=id;canvas.dataset.valid=String(count);
          canvas.dataset.min="";canvas.dataset.max="";canvas.dataset.segments="0";
          const report={id,ticks,count,counts};
          const json=JSON.stringify(report);
          if(json!==previousSummary){previousSummary=json;onSummary(report);}
        }catch{
          canvas.style.display="none";canvas.dataset.metric="";
          previousSummary="";onSummary({id,unavailable:true});
        }
        return;
      }
      const summary=readField(u,m,field);
      const step=niceStep(m,summary.max-summary.min);
      const paths=new Map(),boundary=new Path2D();
      let segments=0;
      const data=pixels.data,span=Math.max(1,m.id==="temperature"?summary.max-summary.min:m.hi-m.lo);
      const low=m.id==="temperature"?summary.min:m.lo;
      const hasContours=summary.count>0&&summary.min!==summary.max;
      const offset=m.id==="temperature"||m.id==="light"?0:.5;
      for(let y=0;y<h;y++)for(let x=0;x<w;x++){
        const i=y*w+x,v=field[i],p=i*4;
        if(!Number.isFinite(v)){data[p+3]=0;continue;}
        data[p]=m.rgb[0];data[p+1]=m.rgb[1];data[p+2]=m.rgb[2];
        data[p+3]=Math.round(15+60*Math.max(0,Math.min(1,(v-low)/span)));
        if(m.mask){
          if(x===0||!Number.isFinite(field[i-1])){boundary.moveTo(x,y);boundary.lineTo(x,y+1);}
          if(x===w-1||!Number.isFinite(field[i+1])){boundary.moveTo(x+1,y);boundary.lineTo(x+1,y+1);}
          if(y===0||!Number.isFinite(field[i-w])){boundary.moveTo(x,y);boundary.lineTo(x+1,y);}
          if(y===h-1||!Number.isFinite(field[i+w])){boundary.moveTo(x,y+1);boundary.lineTo(x+1,y+1);}
        }
        if(!hasContours||x===w-1||y===h-1)continue;
        const b=field[i+1],c=field[i+w+1],d=field[i+w];
        if(!Number.isFinite(b+c+d))continue;
        const min=Math.min(v,b,c,d),max=Math.max(v,b,c,d);
        if(min===max)continue;
        for(let k=Math.floor((min+offset)/step)+1;k<=Math.floor((max+offset)/step);k++){
          const level=k*step-offset;
          if(!paths.has(k))paths.set(k,{path:new Path2D(),point:null});
          segments+=traceSquare(paths.get(k),points,x+.5,y+.5,v,b,c,d,level,w,h);
        }
      }
      ctx.setTransform(scale,0,0,scale,0,0);ctx.clearRect(0,0,w,h);
      sc.putImageData(pixels,0,0);ctx.imageSmoothingEnabled=false;ctx.drawImage(scratch,0,0);
      ctx.strokeStyle=m.color;ctx.lineWidth=.8;
      if(m.mask){ctx.globalAlpha=.75;ctx.stroke(boundary);ctx.globalAlpha=1;}
      const labels=[];
      for(const [k,item] of paths){
        ctx.stroke(item.path);
        if(item.point&&labels.length<9){
          const [x,y]=item.point;
          if(labels.every(p=>Math.hypot(x-p.x,y-p.y)>28))labels.push({x,y,text:String(k*step)});
        }
      }
      ctx.font="12px system-ui,sans-serif";ctx.textAlign="center";ctx.textBaseline="middle";
      ctx.lineWidth=2.5;ctx.strokeStyle="rgba(255,255,255,.9)";ctx.fillStyle=m.color;
      for(const l of labels){ctx.strokeText(l.text,l.x,l.y);ctx.fillText(l.text,l.x,l.y);}
      const report={id,...summary,step,segments};
      canvas.dataset.metric=id;canvas.dataset.valid=String(summary.count);
      canvas.dataset.min=String(summary.min);canvas.dataset.max=String(summary.max);
      canvas.dataset.segments=String(segments);
      const json=JSON.stringify(report);
      if(json!==previousSummary){previousSummary=json;onSummary(report);}
    }
  };
}
