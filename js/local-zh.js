
(() => {
  "use strict";
  const dict = {"Upload": "\u4e0a\u4f20", "Reset": "\u91cd\u7f6e", "Info": "\u73a9\u6cd5\u8bf4\u660e", "Wind": "\u98ce", "Empty": "\u6a61\u76ae\u64e6", "Wall": "\u5899", "Sand": "\u6c99", "Water": "\u6c34", "Stone": "\u77f3\u5934", "Ice": "\u51b0", "Gas": "\u6c14\u4f53", "Cloner": "\u590d\u5236\u5668", "Mite": "\u87a8\u866b", "Wood": "\u6728\u5934", "Plant": "\u690d\u7269", "Fungus": "\u771f\u83cc", "Seed": "\u79cd\u5b50", "Fire": "\u706b", "Lava": "\u5ca9\u6d46", "Acid": "\u9178\u6db2", "Dust": "\u7c89\u5c18", "Oil": "\u6cb9", "Rocket": "\u706b\u7bad", "Title": "\u6807\u9898", "Submit": "\u63d0\u4ea4", "Download on the App Store": "\u5728 App Store \u4e0b\u8f7d", "See also:": "\u53e6\u89c1\uff1a", "Element Information:": "\u5143\u7d20\u8bf4\u660e\uff1a", "Indestructible.": "\u65e0\u6cd5\u7834\u574f\u3002", "Sinks in water.": "\u4f1a\u6c89\u5165\u6c34\u5e95\u3002", "Puts out fire.": "\u53ef\u4ee5\u706d\u706b\u3002", "Forms arches, turns into sand under pressure.": "\u4f1a\u5f62\u6210\u62f1\uff1b\u53d7\u538b\u540e\u4f1a\u53d8\u6210\u6c99\u3002", "Freezes Water, slippery!": "\u80fd\u51bb\u4f4f\u6c34\uff0c\u8868\u9762\u5f88\u6ed1\uff01", "Highly Flammable!": "\u6781\u6613\u71c3\u70e7\uff01", "Copies the first element it touches.": "\u590d\u5236\u5b83\u6700\u5148\u78b0\u5230\u7684\u5143\u7d20\u3002", "Eats wood and plant, but loves dust! Slides on ice..": "\u4f1a\u5403\u6728\u5934\u548c\u690d\u7269\uff0c\u6700\u7231\u7c89\u5c18\uff0c\u4e5f\u4f1a\u5728\u51b0\u4e0a\u6ed1\u884c\u3002", "Sturdy, but biodegradable.": "\u7ed3\u5b9e\uff0c\u4f46\u4f1a\u88ab\u751f\u7269\u5206\u89e3\u3002", "Thrives in wet enviroments.": "\u5728\u6f6e\u6e7f\u73af\u5883\u4e2d\u8301\u58ee\u751f\u957f\u3002", "Spreads over everything.": "\u4f1a\u5411\u5468\u56f4\u8513\u5ef6\u3002", "Grows on sand, plant, and fungus.": "\u53ef\u5728\u6c99\u3001\u690d\u7269\u548c\u771f\u83cc\u4e0a\u751f\u957f\u3002", "Hot!": "\u70eb\uff01", "Flammable and heavy.": "\u53c8\u91cd\u53c8\u6613\u71c3\u3002", "Corrodes other elements.": "\u4f1a\u8150\u8680\u5176\u4ed6\u5143\u7d20\u3002", "Pretty, but dangerously explosive.": "\u597d\u770b\uff0c\u4f46\u5bb9\u6613\u7206\u70b8\u3002", "Produces smoke when set on fire.": "\u70b9\u71c3\u540e\u4f1a\u5192\u70df\u3002", "Explodes into copies of the first element it touches.": "\u63a5\u89e6\u5230\u7b2c\u4e00\u4e2a\u5143\u7d20\u540e\uff0c\u4f1a\u7206\u5f00\u5e76\u590d\u5236\u8be5\u5143\u7d20\u3002", "Erases.": "\u64e6\u9664\u753b\u5e03\u4e0a\u7684\u5143\u7d20\u3002", "Random splats": "\u968f\u673a\u6cfc\u6d12", "Loading Submissions...": "\u6b63\u5728\u52a0\u8f7d\u4f5c\u54c1\u2026", "Browse new": "\u6d4f\u89c8\u65b0\u4f5c\u54c1", "New": "\u6700\u65b0", "Day": "\u4e00\u5929", "Week": "\u4e00\u5468", "Month": "\u4e00\u6708", "Year": "\u4e00\u5e74", "Search": "\u641c\u7d22", "Sign in": "\u767b\u5f55", "Sign in to post!": "\u767b\u5f55\u540e\u624d\u80fd\u53d1\u5e03\uff01", "Sign-in to post!": "\u767b\u5f55\u540e\u624d\u80fd\u53d1\u5e03\uff01", "Sign-in to post and to vote!": "\u767b\u5f55\u540e\u624d\u80fd\u53d1\u5e03\u548c\u6295\u7968\uff01", "Sign-out": "\u9000\u51fa\u767b\u5f55", "Sign out?": "\u9000\u51fa\u767b\u5f55\uff1f", "Are you sure you want to reset?": "\u786e\u5b9a\u6e05\u7a7a\u753b\u5e03\u5417\uff1f", "Pause": "\u6682\u505c", "Play": "\u64ad\u653e", "Undo": "\u64a4\u9500", "Redo": "\u91cd\u505a", "Zoom in": "\u653e\u5927", "Zoom out": "\u7f29\u5c0f", "Close": "\u5173\u95ed", "Save": "\u4fdd\u5b58", "Open": "\u6253\u5f00", "Created by": "\u4f5c\u8005\uff1a", "Running": "\u6b63\u5728\u8fd0\u884c"}, app = "sand";
  const attrs = ["title", "aria-label", "placeholder", "alt"];
  const excluded = "script,style,pre,code,textarea,noscript,[contenteditable='true']";
  const translate = s => {
    const core=s.trim().replace(/\s+/g," ");
    if (Object.hasOwn(dict,core)) return s.replace(s.trim(),dict[core]);
    const leads=app==="image" ? ["Original Image (","Source decoding error:","Preprocessing error:","Processing error:"] : app==="shape" ? ["Downloading Bundle"] : [];
    for (const lead of leads) if (core.startsWith(lead)) {
      const repl=lead==="Original Image (" ? "\u539f\u56fe (" : lead==="Downloading Bundle" ? "\u6b63\u5728\u52a0\u8f7d\u6e38\u620f" : dict[lead];
      return s.replace(lead,repl);
    }
    return s;
  };
  const apply=node=>{
    if(node.nodeType===Node.TEXT_NODE){
      const p=node.parentElement;
      if(!p || p.closest(excluded) || !node.data.trim())return;
      const next=translate(node.data);
      if(next!==node.data){
        if(p.tagName==="OPTION"&&!p.hasAttribute("value"))p.setAttribute("value",p.value);
        node.data=next;
      }
    } else if(node.nodeType===Node.ELEMENT_NODE) {
      if(node.closest(excluded))return;
      for(const key of attrs) {
        const v=node.getAttribute(key);
        if(v && translate(v)!==v)node.setAttribute(key,translate(v));
      }
    }
  };
  const scan=(node)=>{
    if(!node.isConnected)return;
    apply(node);
    if(node.nodeType!==Node.ELEMENT_NODE)return;
    const walker=document.createTreeWalker(node,NodeFilter.SHOW_ELEMENT|NodeFilter.SHOW_TEXT);
    while(walker.nextNode())apply(walker.currentNode);
  };
  let frame=0, pending=new Set();
  const observer=new MutationObserver(rows=>{
    for(const r of rows){
      if(r.type==="childList")for(const n of r.addedNodes)pending.add(n);
      else pending.add(r.target);
    }
    if(!frame)frame=requestAnimationFrame(()=>{
      frame=0; const nodes=pending; pending=new Set();
      for(const n of nodes)scan(n);
    });
  });
  const start=()=>{
    scan(document.body);
    observer.observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:attrs});
  };
  if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",start,{once:true});
  else start();
})();
