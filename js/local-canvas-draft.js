(() => {
  "use strict";
  const key="yagu-sand-canvas-v1";
  let installed=false,edited=false,dirty=false;
  const show=(label)=>{
    let e=document.getElementById("yagu-sand-save");
    if(!e){e=document.createElement("output");e.id="yagu-sand-save";e.role="status";
      e.style.cssText="position:fixed;z-index:5000;left:10px;bottom:10px;padding:4px 7px;border-radius:4px;background:#20282a;color:white;font:12px system-ui;pointer-events:none";
      document.body.appendChild(e);
    }
    e.textContent=label;
  };
  window.uzSandDraft=bridge=>{
    if(installed||location.pathname!=="/")return;installed=true;
    const skip=()=>!!location.hash.replace(/^#/,"");
    function save(force=false){
      if(!edited||skip()||(!dirty&&!force))return;
      try{
        const pixels=bridge.view();
        if(pixels.length>1850000)throw Error("large");
        let bytes="";
        for(let pos=0;pos<pixels.length;pos+=24000)bytes+=String.fromCharCode(...pixels.subarray(pos,pos+24000));
        sessionStorage.setItem(key,JSON.stringify({cols:bridge.width(),rows:bridge.height(),cells:btoa(bytes)}));
        dirty=false;show("\u753b\u5e03\u5df2\u4fdd\u5b58");
      }catch{show("\u5f53\u524d\u6d4f\u89c8\u5668\u65e0\u6cd5\u4fdd\u5b58\u753b\u5e03")}
    }
    let saved;
    if(!skip())try{saved=JSON.parse(sessionStorage.getItem(key)||"null")}catch{}
    if(saved&&typeof saved.cells==="string"&&saved.cells.length<2500000) {
      window.stopboot=true;
      let tries=0;
      const restore=()=>{
        if(skip()||edited)return;
        try{
          const bin=atob(saved.cells),dest=bridge.view(),w=bridge.width(),h=bridge.height();
          if(w!==saved.cols||h!==saved.rows||bin.length!==dest.length||!dest.length)throw Error("not-ready:"+w+"x"+h);
          for(let i=0;i<bin.length;i++)dest[i]=bin.charCodeAt(i);
          edited=true;
          try{bridge.checkpoint()}catch{}
          bridge.pause();
          show("\u5df2\u6062\u590d\u4e0a\u6b21\u753b\u5e03");
        }catch(e){if(++tries<30)setTimeout(restore,80);else console.warn("Sandspiel draft restore:",e)}
      };
      setTimeout(restore,30);
    }
    document.addEventListener("pointerdown",e=>{if(e.target instanceof HTMLCanvasElement&&!skip()){edited=true;dirty=true}},{capture:true});
    document.addEventListener("pointerup",()=>{if(dirty)setTimeout(()=>save(),80)},{capture:true});
    document.addEventListener("click",e=>{if(edited&&e.target.closest("button"))dirty=true},{capture:true});
    setInterval(()=>{if(!document.hidden)save(edited&&!window.paused)},5000);
    addEventListener("pagehide",()=>save(true));
    document.addEventListener("visibilitychange",()=>{if(document.hidden)save(true)});
  };
})();
