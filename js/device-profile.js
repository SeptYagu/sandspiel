import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import {playbackMetrics} from "./playback-metrics.mjs";

export function installProfile(seconds,u,fluid,stepper){
  const ui=window.UI;
  let run,report,meta,shown,observer;
  let tasks;
  function collect(entries){
    for(const e of entries){
      if(e.startTime<tasks.start)continue;
      tasks.count++;
      tasks.totalMs+=e.duration;
      tasks.maxMs=Math.max(tasks.maxMs,e.duration);
    }
  }
  function memory(){
    return {wasmBytes:wasm.memory.buffer.byteLength,undoBytes:u.undo_history_bytes(),
      undoDepth:u.undo_depth(),jsHeapBytes:performance.memory?.usedJSHeapSize??null};
  }
  function snapshot(phase){
    return {phase,now:performance.now(),ticks:u.simulation_ticks(),
      counts:Array.from(u.ecology_stats()),zoom:ui.state.zoom,layer:ui.state.dataLayer??null,
      viewport:[innerWidth,innerHeight],dpr:devicePixelRatio,memory:memory()};
  }
  function show(phase,remaining=seconds){
    if(shown?.phase===phase && shown.remaining===remaining)return;
    shown={phase,remaining,click};
    ui.setState({deviceProfile:shown});
  }
  function stop(){
    observer?.disconnect();
    observer=null;
    tasks=null;
    run=null;
    fluid.onPacket=null;
  }
  function cancel(){
    if(!run)return;
    stop();
    show("cancelled");
  }
  function click(){
    if(run)return cancel();
    if(report){
      const a=document.createElement("a");
      const url=URL.createObjectURL(new Blob([JSON.stringify(report,null,2)],{type:"application/json"}));
      a.href=url;
      a.download="sandspiel-"+u.width()+"-"+meta.speed+"x-"+seconds+"s.json";
      a.click();
      setTimeout(()=>URL.revokeObjectURL(url),30000);
      report=null;
      show("idle");
      return;
    }
    if(document.hidden || window.paused)return;
    const {buildCommit,buildVersion}=document.getElementById("ui").dataset;
    meta={buildCommit,buildVersion,seconds,speed:stepper.speed,size:u.width(),
      wind:fluid.eventDriven?"worker":"main",userAgent:navigator.userAgent};
    run=playbackMetrics(seconds,snapshot,memory);
    fluid.onPacket=data=>run.packet(data,performance.now());
    show("warmup",15);
  }
  show("idle");
  return {
    cancel,
    paint(stamp){run?.paint(stamp);},
    frame(drawn){
      if(!run)return;
      if(document.hidden || window.paused || stepper.speed!==meta.speed)return cancel();
      const result=run.frame(performance.now(),u.simulation_ticks(),stepper.lostMs,drawn);
      if(result.phase==="sampling" && !tasks && window.PerformanceObserver?.supportedEntryTypes?.includes("longtask")){
        tasks={start:performance.now(),count:0,totalMs:0,maxMs:0};
        observer=new PerformanceObserver(list=>collect(list.getEntries()));
        observer.observe({entryTypes:["longtask"]});
      }
      if(result.report){
        if(observer)collect(observer.takeRecords());
        report={...meta,...result.report,longTasks:tasks??null};
        stop();
      }
      show(result.phase,result.remaining);
    }
  };
}
