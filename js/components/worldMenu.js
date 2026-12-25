import React from "react";
import { savedBackup, worlds } from "../worlds";
import { downloadBackup } from "../download";
import { cloudAvailable, mountCloud } from "../cloud-save";
import { mapRecipeText, MAX_MAP_RECIPE_LENGTH } from "../map-recipe-transfer.mjs";
import {OPENING_PRESETS, openingPreset} from "../world-presets.mjs";
import {OPENING_SEASONS} from "../opening-season.mjs";
const backupDateFormats=new Map();
function savedBackupLabel(w,language){
  const label=w.name+" · "+w.size+"×"+w.size;
  if(!Number.isFinite(w.updatedAt)||Math.abs(w.updatedAt)>8.64e15)return label;
  const locale=language==="zh"?"zh-CN":"en-US";
  if(!backupDateFormats.has(locale))backupDateFormats.set(locale,new Intl.DateTimeFormat(locale,{dateStyle:"short",timeStyle:"short"}));
  return label+" · "+backupDateFormats.get(locale).format(w.updatedAt);
}


export default class WorldMenu extends React.Component {
  state = { name: "", size: 450, busy: false, error: "", cloud: false, environment: "", seed: "", startSeason:"spring", evolutionSeed:"", noStartingSeeds:false, wetShore:false, seedCopy: "", recipeText: "", recipeName: "", recipeCopy: "", progressCopy: null, terrainPreview:null, previousTerrainPreview:null, highlightSeedBeds:false, starterPreset:"", presetTitle:"", savedBackupId:"" };
  cloudStop = null;
  cloudCancelled = false;
  cloudSlot = (node) => { this.slotNode = node; };
  dialog = null;
  opener = null;
  focusable = () => Array.from(this.dialog?.querySelectorAll(
    'button:not(:disabled),input:not(:disabled),select:not(:disabled),textarea:not(:disabled),summary,a[href],[tabindex]'
  ) || []).filter(node => node.tabIndex >= 0 && !node.matches(":disabled") &&
    !node.closest("[hidden],[inert]") && node.getClientRects().length);
  onDialogKey = event => {
    if (!this.dialog || event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
        event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === "Escape") {
      event.preventDefault();
      if (!this.state.busy) this.props.close();
      return;
    }
    if (event.key !== "Tab") return;
    const targets = this.focusable();
    const focused = document.activeElement;
    const index = targets.indexOf(focused);
    if (index < 0 || (event.shiftKey ? index === 0 : index === targets.length - 1)) {
      event.preventDefault();
      // A wrapped target can sit outside the scrollable dialog viewport.
      (targets[event.shiftKey ? targets.length - 1 : 0] || this.dialog).focus();
    }
  };
  componentDidMount() {
    this.opener = document.activeElement;
    document.addEventListener("keydown",this.onDialogKey);
    (this.focusable()[0] || this.dialog)?.focus({preventScroll:true});
    // The document keeps the queue alive after this view closes.
    cloudAvailable().then(ok => {
      if (!ok || this.cloudCancelled) return;
      this.setState({ cloud: true }, () => {
        if (this.cloudCancelled || !this.slotNode) return;
        try { this.cloudStop = mountCloud(this.slotNode,this.props.language,ok); }
        catch (e) { console.warn("Cloud save panel:", e); }
      });
    });
  }
  componentWillUnmount() {
    document.removeEventListener("keydown",this.onDialogKey);
    const opener = this.opener;
    const focused = document.activeElement;
    if (focused === document.body || this.dialog?.contains(focused)) {
      requestAnimationFrame(()=>{
        if (document.activeElement !== document.body || document.querySelector(".world-menu")) return;
        const target = opener?.isConnected && opener !== document.body && !opener.matches?.(":disabled")
          ? opener : document.querySelector(".world-manager-button");
        if (target?.getClientRects().length) target.focus({preventScroll:true});
      });
    }
    this.cloudCancelled = true;
    if (this.cloudStop) { this.cloudStop(); this.cloudStop = null; }
  }
  seedLabel = null;
  copySeed = async (seed,worldId) => {
    const label = this.seedLabel;
    try {
      await navigator.clipboard.writeText(seed);
      if (this.seedLabel === label && label?.isConnected && this.props.storage.current?.id === worldId) {
        this.setState({seedCopy:"copied"});
      }
    } catch {
      if (this.seedLabel !== label || !label?.isConnected || this.props.storage.current?.id !== worldId) return;
      const selection = window.getSelection();
      if (selection) {
        const range = document.createRange();
        range.selectNodeContents(label);
        selection.removeAllRanges();
        selection.addRange(range);
      }
      this.setState({seedCopy:selection ? "selected" : "unavailable"});
    }
  };
  recipeFallback = null;
  copyRecipe = async (text, id) => {
    const same = () => !this.cloudCancelled && this.props.storage.current?.id === id;
    try {
      await navigator.clipboard.writeText(text);
      if (same()) this.setState({recipeCopy:"copied"});
    } catch {
      if (same()) this.setState({recipeCopy:"manual"},()=>{
        if (same()) {
          this.recipeFallback?.focus();
          this.recipeFallback?.select();
        }
      });
    }
  };
  chooseStarterPreset = (id) => {
    if(this.state.busy)return;
    if(!id){this.setState({starterPreset:"",error:""});return;}
    const p=openingPreset(id);
    if(!p)return;
    const name=p.name[this.props.language]||p.name.en;
    this.setState(state=>{
      const usePresetName=!state.name.trim()||state.name===state.presetTitle;
      return {starterPreset:p.id,size:p.size,environment:p.environment,seed:p.seed,startSeason:"spring",evolutionSeed:"",noStartingSeeds:false,wetShore:false,
        name:usePresetName?name:state.name,presetTitle:usePresetName?name:"",terrainPreview:null,previousTerrainPreview:null,error:""};
    });
  };
  sameOpeningDraft = (preview) => {
    const {size,environment,startSeason,evolutionSeed,noStartingSeeds,wetShore}=this.state;
    return !!preview&&preview.size===size&&preview.environment===environment&&
      preview.startSeason===startSeason&&preview.evolutionInput===evolutionSeed&&preview.noStartingSeeds===noStartingSeeds&&preview.wetShore===wetShore;
  };
  previewTerrain = () => this.makeOpeningPreview(false);
  previewAnotherTerrain = () => this.makeOpeningPreview(true);
  restoreOpeningPreview = () => {
    const {seed,busy,terrainPreview,previousTerrainPreview}=this.state;
    if(busy||terrainPreview?.seed!==seed||!this.sameOpeningDraft(terrainPreview)||!this.sameOpeningDraft(previousTerrainPreview))return;
    this.setState({seed:previousTerrainPreview.seed,terrainPreview:previousTerrainPreview,previousTerrainPreview:terrainPreview,error:""});
  };
  makeOpeningPreview = (another) => {
    const {size,environment,seed,startSeason,evolutionSeed,noStartingSeeds,wetShore,busy,terrainPreview,starterPreset,presetTitle,name}=this.state;
    if(busy || !environment || (another && (terrainPreview?.seed!==seed || !this.sameOpeningDraft(terrainPreview))))return;
    const zh=this.props.language==="zh";
    const cannotShow=()=>Error(zh?"无法显示开局预览。":"Opening map preview is unavailable.");
    try{
      const options={environment,seed:another?"":seed,startSeason,evolutionSeed,noStartingSeeds,wetShore};
      let map=worlds.previewTerrain(size,options);
      if(another && map.terrain.seed===seed)map=worlds.previewTerrain(size,options);
      if(another && map.terrain.seed===seed)throw cannotShow();
      const c=document.createElement("canvas");
      c.width=c.height=map.size;
      const ctx=c.getContext("2d");
      if(!ctx)throw cannotShow();
      ctx.putImageData(new ImageData(map.pixels,map.size,map.size),0,0);
      const image=c.toDataURL("image/png");
      if(!image.startsWith("data:image/png;base64,"))throw cannotShow();
      // Only a successful preview can select a new seed. The earlier image
      // is a single-session comparison, never a save or a second world.
      const next={...map.ledger,...map.sites,image,size:map.size,seed:map.terrain.seed,environment:map.terrain.environment,
        startSeason:map.terrain.startSeason??"spring",simulationSeed:map.terrain.simulationSeed,
        evolutionInput:evolutionSeed,noStartingSeeds:map.terrain.noStartingSeeds===true,wetShore:map.terrain.wetShore===true};
      const custom=another?{starterPreset:"",presetTitle:"",
        ...(starterPreset&&presetTitle&&name===presetTitle?{name:zh?"随机地图":"Random map"}:{})}:{};
      this.setState({...custom,seed:next.seed,terrainPreview:next,previousTerrainPreview:another?terrainPreview:null,error:""});
    } catch(e){
      this.setState({...(another?{}:{terrainPreview:null,previousTerrainPreview:null}),error:e?.message||String(e)});
    }
  };
  backupInput = null;
  async downloadBackup(worldId) {
    const result=await worlds.exportBackup(worldId);
    if(result) downloadBackup(result);
  }
  async downloadOtherSavedBackup(worldId,activeId) {
    const stillSelected=()=>!this.cloudCancelled&&this.props.storage.current?.id===activeId&&
      worldId!==activeId&&this.props.storage.list.some(w=>w.id===worldId);
    if(!stillSelected())return;
    let backup;
    try{backup=await savedBackup(worldId);}
    catch{
      if(!stillSelected())return;
      throw Error(this.props.language==="zh"?"无法读取该世界的已保存备份。当前世界未切换。":
        "The saved backup could not be read. The current world was not switched.");
    }
    if(stillSelected())downloadBackup(backup);
  }
  async run(fn) {
    if (this.state.busy) return;
    this.setState({ busy: true, error: "" });
    try { await fn(); }
    catch (e) { this.setState({ error: e?.message || String(e) }); }
    finally { this.setState({ busy: false }); }
  }
  render() {
    const { language, storage, close } = this.props;
    const t = (en, zh) => language === "zh" ? zh : en;
    const { name, size, busy, error, environment, seed, startSeason, evolutionSeed, noStartingSeeds, wetShore, seedCopy, recipeText, recipeName, recipeCopy, progressCopy, starterPreset, savedBackupId } = this.state;
    const current = storage.current;
    const backupWorlds=current?storage.list.filter(w=>w.id!==current.id):[];
    const backupTarget=backupWorlds.find(w=>w.id===savedBackupId);
    const originalRecipe = mapRecipeText(current?.size, current?.terrain);
    const alternatives = !storage.ready && storage.failedWorldId
      ? storage.list.filter(w=>w.id!==storage.failedWorldId) : [];
    const environments = {grassland:t("Grassland","草地"),wetland:t("Wetland","湿地"),mountain:t("Mountains","山地"),desert:t("Desert","沙漠")};
    const openingNames={spring:t("Spring","春季"),summer:t("Summer","夏季"),autumn:t("Autumn","秋季"),winter:t("Winter","冬季")};
    const status = { saved: t("Saved", "已保存"), saving: t("Saving…", "保存中…"), error: t("Save failed", "保存失败"), loading: t("Loading…", "加载中…") }[storage.status];
    return (
      <div className="menu-scrim world-menu-scrim" onClick={e => { if (e.target === e.currentTarget && !busy) close(); }}>
        <section className="menu world-menu" ref={node=>{this.dialog=node;}} tabIndex={-1} role="dialog" aria-modal="true" aria-label={t("Worlds", "世界管理")}>
          <header className="world-menu-heading"><strong>{t("Worlds", "世界管理")}</strong><button type="button" onClick={close} disabled={busy} aria-label={t("Close", "关闭")}>×</button></header>
          <p className="world-save-status" role="status">{status}{current ? " · " + current.name : ""}</p>
          {current?.terrain && <p className="world-storage-note world-terrain-info">
            {environments[current.terrain.environment] || current.terrain.environment} · {t("Seed", "地图种子")} <code ref={node=>{this.seedLabel=node;}}>{current.terrain.seed}</code>{" "}
            {current.terrain.startSeason&&current.terrain.startSeason!=="spring"&&<span data-saved-opening-season={current.terrain.startSeason}>{t("Opening season: ","开局季节：")}{openingNames[current.terrain.startSeason]}{" · "}</span>}
            {current.terrain.wetShore===true&&<span data-saved-wet-shore>{t("Wet-bank meadow","湿岸草甸")}{" · "}</span>}
            {current.terrain.noStartingSeeds===true&&<span data-saved-no-starting-seeds>{t("No grass seeds at opening", "开局未预撒草籽")}{" · "}</span>}
            <button className="world-seed-copy" type="button" disabled={busy} onClick={()=>this.copySeed(current.terrain.seed,current.id)}>{t("Copy seed","复制种子")}</button>
            <span className="world-seed-status" role="status">{{
              copied:t("Seed copied.","已复制地图种子。"),
              selected:t("Seed selected. Copy it manually.","已选中地图种子，请手动复制。"),
              unavailable:t("Copy is unavailable. Select the seed to copy it.","无法自动复制，请选中地图种子后手动复制。"),
            }[seedCopy] || ""}</span>
            {originalRecipe && <>
              {" "}<button type="button" className="world-recipe-copy" disabled={busy}
                onClick={()=>this.copyRecipe(originalRecipe,current.id)}>{t("Copy map recipe","复制地图配方")}</button>
              <span className="world-recipe-status" role="status">{{
                copied:t("Opening map recipe copied.","已复制开局地图配方。"),
                manual:t("Copy the selected recipe manually.","请手动复制已选中的配方。"),
              }[recipeCopy] || ""}</span>
              {recipeCopy==="manual" && <input type="text" className="world-recipe-manual" value={originalRecipe} readOnly
                aria-label={t("Opening map recipe","开局地图配方")} ref={node=>{this.recipeFallback=node;}}/>}
            </>}
          </p>}
          {(error || storage.error) && <p className="world-error" role="alert">{error || storage.error}</p>}
          {alternatives.length>0 && <>
            <p className="world-storage-note">{t("The selected world could not be opened. You can open another saved world without replacing it.", "当前世界打不开。可以打开另一个已有世界，原存档不会被覆盖。")}</p>
            <div className="world-list">
              {alternatives.map(w=><div className="world-row" key={w.id}>
                <button type="button" className="world-open world-open-alternative" data-world-id={w.id}
                  disabled={busy} onClick={()=>this.run(()=>worlds.openAvailable(w.id))}>
                  <strong>{w.name}</strong><small>{w.size}×{w.size}</small>
                </button>
              </div>)}
            </div>
          </>}
          {storage.ready && <>
            <div className="world-list">
              {storage.list.map(w => (
                <div className="world-row" key={w.id}>
                  <button type="button" className="world-open" data-world-id={w.id} aria-current={current?.id === w.id ? "true" : undefined} disabled={busy || current?.id === w.id} onClick={() => this.run(() => worlds.open(w.id))}>
                    <strong>{w.name}</strong><small>{w.size}×{w.size}{current?.id === w.id ? " · " + t("Current", "当前") : ""}</small>
                  </button>
                  <button type="button" className="world-rename" disabled={busy} onClick={() => {
                    const value = window.prompt(t("Rename world", "重命名世界"), w.name);
                    if (value !== null) this.run(() => worlds.rename(w.id, value));
                  }}>{t("Rename", "重命名")}</button>
                  <button type="button" className="world-delete" disabled={busy || current?.id === w.id} title={current?.id === w.id ? t("Switch to another world first", "请先切换到其他世界") : t("Delete world", "删除世界")} onClick={() => {
                    if (window.confirm(t("Permanently delete ", "永久删除世界：") + w.name + "?")) this.run(() => worlds.remove(w.id));
                  }}>{t("Delete", "删除")}</button>
                </div>
              ))}
            </div>
            <div className="world-progress-copy">
              <button type="button" data-world-copy-progress disabled={busy || !current} onClick={()=>this.run(async()=>{
                this.setState({progressCopy:null});
                const copy=await worlds.copyCurrentProgress(current.id);
                if(copy?.created)this.setState({progressCopy:copy});
              })}>{t("Copy current progress","复制当前进度")}</button>
              <p className="world-storage-note">{t("Saves this moment as a separate local world. Does not copy Undo or cloud links.",
                "把这一刻另存为本机世界。不会复制撤销历史或云端关联。")}</p>
              {progressCopy && <p className="world-copy-status" role="status">
                {progressCopy.listed?t("Saved local copy: ","已保存本机副本："):
                  t("Copy saved. Reload to refresh the list: ","副本已保存，请重新加载以更新列表：")}
                <span data-copy-id={progressCopy.created.id}>{progressCopy.created.name}</span>
              </p>}
            </div>
            <form className="world-create" onSubmit={e => { e.preventDefault(); this.run(() => worlds.create(name, size, { environment, seed, startSeason, evolutionSeed, noStartingSeeds, wetShore })); }}>
              <input className="world-name" value={name} onChange={e => this.setState({ name: e.target.value,presetTitle:"" })} maxLength={60} required placeholder={t("New world name", "新世界名称")} aria-label={t("New world name", "新世界名称")} disabled={busy}/>
              <select className="world-new-size" value={size} onChange={e => this.setState({ size: Number(e.target.value),terrainPreview:null,starterPreset:"" })} aria-label={t("New world size", "新世界尺寸")} disabled={busy}><option value={300}>300×300</option><option value={450}>450×450</option></select>
              <button type="submit" className="world-create-button" disabled={busy || !name.trim()}>{environment ? t("Generate", "生成") : t("Create", "新建")}</button>
              <details className="world-terrain-options">
                <summary>{t("Random terrain and presets", "随机地形与预设")}</summary>
                <label>{t("Starting map preset", "开局地图预设")} <select value={starterPreset} data-opening-preset disabled={busy}
                  onChange={e=>this.chooseStarterPreset(e.target.value)}>
                  <option value="">{t("Custom", "自定义")}</option>
                  {OPENING_PRESETS.map(p=><option value={p.id} key={p.id}>{p.name[language]||p.name.en} · {p.size}×{p.size}</option>)}
                </select></label>
                {starterPreset&&<p className="world-storage-note">{t(
                  "A fixed opening with editable settings. Preview real starting resources or Generate to create a separate world.",
                  "固定开局，参数仍可修改。可先预览真实开局资源，点击生成才建立独立世界。")}</p>}
                <label>{t("Environment", "环境")} <select className="world-environment" value={environment} disabled={busy} onChange={e => this.setState({ environment:e.target.value,noStartingSeeds:false,wetShore:false,terrainPreview:null,starterPreset:"" })}>
                  <option value="">{t("Blank", "空白世界")}</option>
                  {Object.entries(environments).map(([key,label])=><option value={key} key={key}>{label}</option>)}
                </select></label>
                {environment && <input className="world-terrain-seed" maxLength={80} value={seed} disabled={busy}
                  onChange={e => this.setState({ seed:e.target.value,terrainPreview:null,starterPreset:"" })} placeholder={t("Seed (optional)", "地图种子（可留空）")}
                  aria-label={t("Terrain seed", "地图种子")}/>}
                {environment&&<label>{t("Evolution seed (optional)","演化种子（可留空）")}
                  <input name="evolutionSeed" data-evolution-seed type="text" inputMode="numeric" maxLength={10}
                    value={evolutionSeed} disabled={busy} aria-describedby="world-evolution-seed-help"
                    onChange={e=>this.setState({evolutionSeed:e.target.value,terrainPreview:null,starterPreset:""})}/>
                </label>}
                {environment&&<p id="world-evolution-seed-help" className="world-storage-note">{t(
                  "Try a different evolution on the same map. Leave blank to use the usual map-derived seed.",
                  "同一张图可试不同的演化结果。留空则沿用地图种子派生的默认值。")}</p>}
                {environment&&<label>{t("Opening season", "开局季节")} <select data-opening-season value={startSeason} disabled={busy}
                  onChange={e=>this.setState({startSeason:e.target.value,terrainPreview:null,starterPreset:""})}>
                  {Object.keys(OPENING_SEASONS).map(s=><option key={s} value={s}>{openingNames[s]}</option>)}
                </select></label>}
                {environment&&startSeason!=="spring"&&<p className="world-storage-note">{t(
                  "Only the new world starts in this season. Terrain and water/mineral amounts stay the same. Use a local backup or map recipe to keep the opening settings.",
                  "只改变新世界的开局季节，地形、水量和养分不变。请用本机备份或地图配方保留开局设置。")}</p>}
                {environment==="grassland"&&<label>
                  <input type="checkbox" data-wet-shore checked={wetShore} disabled={busy}
                    onChange={e=>this.setState({wetShore:e.target.checked,terrainPreview:null,starterPreset:""})}/>
                  {" "}{t("Wet-bank meadow (moist seedbeds)","湿岸草甸（湿润苗床）")}
                </label>}
                {environment==="grassland"&&wetShore&&<p className="world-storage-note">{t(
                  "The opening pond keeps real water; nearby seedbeds start wetter and richer. This option only changes starting resources. Maps without ponds stay unchanged. Keep the choice with a local backup or map recipe.",
                  "开局池塘保留真实水体，草籽附近苗床更湿润、肥沃。此选项只调整开局资源；无池塘的地图维持原样。用本机备份或地图配方保留此选择。")}</p>}
                {environment&&<label>
                  <input type="checkbox" data-no-starting-seeds checked={noStartingSeeds} disabled={busy}
                    onChange={e=>this.setState({noStartingSeeds:e.target.checked,terrainPreview:null,starterPreset:""})}/>
                  {" "}{t("Do not sow grass at opening","开局不预撒草籽")}
                </label>}
                {environment&&noStartingSeeds&&<p className="world-storage-note">{t(
                  "Terrain, water and soil stay the same. Plants can still appear later. Use a local backup or map recipe to keep this choice.",
                  "地形、水和土壤保持不变；之后仍可能自然定殖。请用本机备份或地图配方保留此选项。")}</p>}
                {environment&&<button type="button" data-preview-opening disabled={busy} onClick={this.previewTerrain}>
                  {t("Preview opening map", "预览开局地图")}
                </button>}
                {environment&&this.state.terrainPreview?.seed===seed&&this.sameOpeningDraft(this.state.terrainPreview)&&(()=>{
                  const p=this.state.terrainPreview;
                  const previous=this.sameOpeningDraft(this.state.previousTerrainPreview)?this.state.previousTerrainPreview:null;
                  return <section aria-label={t("Opening map preview","开局地图预览")} data-opening-preview>
                    <p className="world-storage-note" role="status">
                      {t("Preview only. Generate to create this map.", "仅预览。点击生成才会建立这个世界。")}
                      {p.wetShore&&<>{" "}<span data-preview-wet-shore>{t("Wet-bank meadow","湿岸草甸")}</span></>}
                      {p.startSeason!=="spring"&&<>{" "}<span data-preview-opening-season={p.startSeason}>{t("Opening season: ","开局季节：")}{openingNames[p.startSeason]}</span></>}
                    </p>
                    <p>
                      <button type="button" data-preview-another-opening disabled={busy} onClick={this.previewAnotherTerrain}>
                        {t("Preview another random map","换一张随机开局")}
                      </button>
                      {previous&&<>{" "}<button type="button" data-preview-other-opening disabled={busy} onClick={this.restoreOpeningPreview}>
                        {t("Switch to the other preview","切换到另一张预览")}
                      </button></>}
                    </p>
                    {previous&&<p className="world-storage-note">{t("Other map seed: ","对照地图种子：")}
                      <code data-preview-other-seed style={{overflowWrap:"anywhere"}}>{previous.seed}</code>
                      {" · "}{t("Liquid water: ","地表水：")}{previous.liquid}
                      {" · "}{t("Soil minerals: ","土壤养分：")}{previous.minerals}
                      {" · "}{t("Largest water body: ","最大水体：")}<span data-preview-other-largest-water>{previous.largestWaterBody}</span>
                      {" · "}{t("Seeds on moist fertile soil: ","湿肥土上的草籽：")}<span data-preview-other-seed-beds>{previous.sites.length}</span>
                    </p>}
                    <div style={{position:"relative",width:"min(220px,100%)"}}>
                      <img alt={t("Opening terrain","开局地形")} data-opening-image src={p.image} width={p.size} height={p.size}
                        style={{display:"block",width:"100%",height:"auto",imageRendering:"pixelated"}} />
                      {this.state.highlightSeedBeds&&<svg data-opening-seed-sites viewBox={`0 0 ${p.size} ${p.size}`} aria-hidden="true"
                        style={{position:"absolute",inset:0,width:"100%",height:"100%",pointerEvents:"none"}}>
                        {p.sites.map(i=><circle key={i} data-opening-seed-cell={i} cx={Math.floor(i/p.size)+.5} cy={i%p.size+.5}
                          r="4" fill="none" stroke="#74ffe0" strokeWidth="2" />)}
                      </svg>}
                    </div>
                    <label><input type="checkbox" data-highlight-opening-seed-beds checked={this.state.highlightSeedBeds}
                      onChange={e=>this.setState({highlightSeedBeds:e.target.checked})}/>
                      {t("Highlight seeds on moist fertile soil","标出湿肥土上的草籽")}</label>
                    <p className="world-storage-note">{t(
                      "Blue is liquid water; darker soil is wetter. Water bodies share an edge. Seed markers require open air above and unfrozen soil with water and minerals immediately below; they do not predict germination.",
                      "蓝色是地表水，土越深色越湿。水体按相邻边连通。标记的草籽上方为空，下方紧贴未冻且有水有肥的土；不代表一定会发芽。")}</p>
                    <p className="world-storage-note">{t("Evolution seed: ","演化种子：")}
                      <span data-preview-evolution-seed>{p.simulationSeed}</span>
                    </p>
                    <dl aria-label={t("Actual opening resources","开局实际资源")} style={{display:"grid",gridTemplateColumns:"minmax(0,1fr) auto",gap:".15rem .5rem"}}>
                      {[
                        ["liquid",t("Liquid water","地表水")],
                        ["waterBodies",t("Separate water bodies","连通水体数")],
                        ["largestWaterBody",t("Largest water body (cells)","最大水体格数")],
                        ["soilWater",t("Water in soil","土壤含水")],
                        ["minerals",t("Soil minerals","土壤养分")],
                        ["seeds",t("Grass seeds","草籽")],
                        ["seedBeds",t("Seeds on moist fertile soil","湿肥土上的草籽")],
                      ].map(([k,label])=><React.Fragment key={k}>
                        <dt>{label}</dt><dd data-opening-resource={k} style={{margin:0,textAlign:"end"}}>{k==="seedBeds"?p.sites.length:p[k]}</dd>
                      </React.Fragment>)}
                    </dl>
                  </section>;
                })()}
              </details>
            </form>
            <details className="world-recipe-options">
              <summary>{t("Rebuild from map recipe", "按地图配方重建")}</summary>
              <p className="world-storage-note">{t("Rebuilds only the opening map as a new world. Saved edits and time stay in their original world.", "只把开局地图重建为新世界。原存档的改动和时间不受影响。")}</p>
              <form className="world-recipe-form" onSubmit={e=>{e.preventDefault();this.run(()=>worlds.rebuildFromRecipe(recipeName,recipeText));}}>
                <label>{t("Map recipe", "地图配方")}
                  <textarea className="world-recipe-input" value={recipeText} onChange={e=>this.setState({recipeText:e.target.value})}
                    rows={3} spellCheck={false} maxLength={MAX_MAP_RECIPE_LENGTH} required disabled={busy}/>
                </label>
                <label>{t("New world name", "新世界名称")}
                  <input className="world-recipe-name" value={recipeName} onChange={e=>this.setState({recipeName:e.target.value})}
                    maxLength={60} required disabled={busy}/>
                </label>
                <button type="submit" className="world-recipe-create" disabled={busy || !recipeText.trim() || !recipeName.trim()}>
                  {t("Rebuild as new world", "重建为新世界")}
                </button>
              </form>
            </details>
            <div className="world-menu-actions">
              <button type="button" className="world-save" disabled={busy} onClick={() => this.run(() => worlds.save())}>{t("Save now", "立即保存")}</button>
              <button type="button" disabled={busy} onClick={() => this.run(async () => {
                const persistent = await worlds.requestPersistence();
                window.alert(persistent ? t("Persistent browser storage granted.", "浏览器已允许持久存储。") : t("Storage is saved locally, but the browser did not grant eviction protection.", "存档已保存在本地，但浏览器未授予防自动清理权限。"));
              })}>{t("Protect storage", "保护存档")}</button>
            </div>
            <div className="world-menu-actions world-backup-actions">
              <button type="button" className="world-backup-export" disabled={busy || !current}
                title={t("Download this moment without saving or syncing it","下载这一刻的进度，不写存档或同步")}
                onClick={() => this.run(() => this.downloadBackup(current?.id))}>{t("Export backup","导出备份")}</button>
              <button type="button" className="world-backup-import" disabled={busy} onClick={() => this.backupInput?.click()}>{t("Import as new world","导入为新世界")}</button>
              <input type="file" className="world-backup-file" hidden accept=".json,application/json"
                ref={node=>{this.backupInput=node;}}
                onChange={event=>{
                  const file=event.target.files?.[0];
                  event.target.value="";
                  if(file)void this.run(()=>worlds.importBackup(file));
                }}/>
            </div>
            {backupWorlds.length>0 && <details className="world-other-backup" style={{minWidth:0,marginTop:6}}>
              <summary style={{cursor:"pointer"}}>{t("Back up another saved world","备份其他已保存世界")}</summary>
              <p className="world-storage-note">{t(
                "Downloads its last saved progress without opening it, not unsaved edits.",
                "只下载该世界已保存的进度，不切换世界，不包含未保存的改动。")}</p>
              <label>{t("Saved world","已保存的世界")}
                <select data-other-saved-world value={backupTarget?.id||""} disabled={busy}
                  style={{display:"block",width:"100%",maxWidth:"100%"}}
                  onChange={e=>this.setState({savedBackupId:e.target.value,error:""})}>
                  <option value="">{t("Choose a saved world","选择一个已保存的世界")}</option>
                  {backupWorlds.map(w=><option key={w.id} value={w.id}>{savedBackupLabel(w,language)}</option>)}
                </select>
              </label>
              <button type="button" data-download-other-saved disabled={busy||!backupTarget}
                onClick={()=>this.run(()=>this.downloadOtherSavedBackup(backupTarget?.id,current?.id))}>
                {t("Download saved backup","下载已保存的备份")}
              </button>
            </details>}
            {this.state.cloud && <section className="world-cloud" ref={this.cloudSlot} />}
          </>}
          <p className="world-storage-note">{t("Saved on this browser. Worlds are paused while closed; clearing site data removes saves. Switch worlds before deleting the current one.", "存档保存在此浏览器。关闭后世界暂停；清除网站数据会删除存档。删除当前世界前请先切换。")}</p>
        </section>
      </div>
    );
  }
}
