import { getLanguage } from "./language";
import { recoveryList, savedBackup, saveBeforeRecovery } from "./worlds";
import { downloadBackup } from "./download";

export async function showRecovery(lost) {
  const zh=getLanguage()==="zh";
  const t=(en,cn)=>zh?cn:en;
  const panel=document.createElement("main");
  panel.id="graphics-recovery";
  document.getElementById("background").style.display="none";
  document.body.appendChild(panel);
  const add=(tag,text,parent=panel)=>{
    const el=document.createElement(tag);
    el.textContent=text;
    parent.appendChild(el);
    return el;
  };
  const heading=add("h2",lost?t("Graphics interrupted","图形连接中断"):t("Cannot start the sandbox","沙盒无法启动"));
  heading.id="graphics-recovery-title";
  heading.tabIndex=-1;
  panel.setAttribute("aria-labelledby",heading.id);
  document.documentElement.lang=zh?"zh-CN":"en";
  heading.focus();
  add("p",t("Check WebGL and hardware acceleration, then reload. You can download saved worlds here.","请检查浏览器的 WebGL 和硬件加速设置后重新加载。可在这里下载已保存的世界。"));
  const retry=add("button",t("Reload","重新加载"));
  retry.disabled=true;
  retry.onclick=()=>location.reload();
  if(lost){
    try {await saveBeforeRecovery();}
    catch {add("p",t("Save failed. Only older backups may be available.","最新保存失败，可能只能导出此前保存的版本。"));}
  }
  retry.disabled=false;
  add("h3",t("Saved worlds · read only","已保存的世界 · 只读"));
  try {
    const list=await recoveryList();
    if(!list.length)add("p",t("No local saves.","本机暂无存档。"));
    for(const world of list){
      const row=add("div","");
      add("span",world.name+" · "+world.size+"×"+world.size,row);
      const button=add("button",t("Export backup","导出备份"),row);
      button.onclick=async()=>{
        button.disabled=true;
        try {downloadBackup(await savedBackup(world.id));}
        catch {button.textContent=t("Export failed. Retry","导出失败，重试");}
        finally {button.disabled=false;}
      };
    }
  } catch {
    add("p",t("Cannot read saved worlds. Check browser storage permissions.","无法读取已保存的世界，请检查浏览器存储权限。"));
  }
}
