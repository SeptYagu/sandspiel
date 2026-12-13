import { selfHosted } from "./hosting";
import { makeDisplayRate } from "./simulation-speed.mjs";

const label=document.getElementById("fps");
const timing=makeDisplayRate();
let shown=null;
let samples=600;

const fps={
  reset:timing.reset,
  render(time,drew){
    const rate=timing.record(time,drew);
    if(rate!==null && shown!==rate){
      shown=rate;
      label.textContent="FPS:"+rate;
    }
    if(selfHosted || !drew || samples===0)return;
    samples--;
    if(samples!==0)return;
    const value=shown ?? 0;
    window.dataLayer=window.dataLayer || [];
    function gtag(){window.dataLayer.push(arguments);}
    gtag("event","fps",{value});
    for(const threshold of [50,40,30,20]){
      if(value<threshold)gtag("event","fps-L"+threshold,{value});
    }
  }
};

export { fps };
