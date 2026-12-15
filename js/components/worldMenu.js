import React from "react";
import { worlds } from "../worlds";
import { downloadBackup } from "../download";
import { cloudAvailable, mountCloud } from "../cloud-save";

export default class WorldMenu extends React.Component {
  state = { name: "", size: 450, busy: false, error: "", cloud: false, environment: "", seed: "" };
  cloudStop = null;
  cloudCancelled = false;
  cloudSlot = (node) => { this.slotNode = node; };
  componentDidMount() {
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
    this.cloudCancelled = true;
    if (this.cloudStop) { this.cloudStop(); this.cloudStop = null; }
  }
  backupInput = null;
  async downloadBackup() {
    const result=await worlds.exportBackup();
    if(result) downloadBackup(result);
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
    const { name, size, busy, error, environment, seed } = this.state;    const current = storage.current;
    const environments = {grassland:t("Grassland","草地"),wetland:t("Wetland","湿地"),mountain:t("Mountains","山地"),desert:t("Desert","沙漠")};
    const status = { saved: t("Saved", "已保存"), saving: t("Saving…", "保存中…"), error: t("Save failed", "保存失败"), loading: t("Loading…", "加载中…") }[storage.status];
    return (
      <div className="menu-scrim world-menu-scrim" onClick={e => { if (e.target === e.currentTarget && !busy) close(); }}>
        <section className="menu world-menu" role="dialog" aria-modal="true" aria-label={t("Worlds", "世界管理")}>
          <header className="world-menu-heading"><strong>{t("Worlds", "世界管理")}</strong><button type="button" onClick={close} disabled={busy} aria-label={t("Close", "关闭")}>×</button></header>
          <p className="world-save-status" role="status">{status}{current ? " · " + current.name : ""}</p>
          {current?.terrain && <p className="world-storage-note world-terrain-info">
            {environments[current.terrain.environment] || current.terrain.environment} · {t("Seed", "地图种子")} <code>{current.terrain.seed}</code>
          </p>}
          {(error || storage.error) && <p className="world-error" role="alert">{error || storage.error}</p>}
          {storage.recoveryNotice==="recovered"&&<p className="world-storage-note world-recovery-notice" role="status">{t("The other tab’s changes are in a separate Recovered copy world.", "另一个标签页的修改已保存为独立的「恢复副本」。")}</p>}
          {storage.recoveryNotice==="retained"&&<p className="world-error world-recovery-notice" role="alert">{t("The additional recovery data was kept, but could not be verified as a separate world.", "已保留额外的恢复数据，但未能核验它已保存为独立世界。")}</p>}
          {storage.recoveryNotice==="capacity"&&<p className="world-error world-recovery-notice" role="alert">{t("This tab could not save a recovery copy. Keep it open and download a backup.", "本标签页未能保存恢复副本。请保持页面打开并下载备份。")} <button type="button" className="world-unsaved-export" disabled={busy} onClick={()=>this.run(async()=>{const file=await worlds.exportUnsavedBackup();if(file)downloadBackup(file);})}>{t("Download this tab", "下载当前标签页")}</button></p>}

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
            <form className="world-create" onSubmit={e => { e.preventDefault(); this.run(() => worlds.create(name, size, { environment, seed })); }}>
              <input className="world-name" value={name} onChange={e => this.setState({ name: e.target.value })} maxLength={60} required placeholder={t("New world name", "新世界名称")} aria-label={t("New world name", "新世界名称")} disabled={busy}/>
              <select className="world-new-size" value={size} onChange={e => this.setState({ size: Number(e.target.value) })} aria-label={t("New world size", "新世界尺寸")} disabled={busy}><option value={300}>300×300</option><option value={450}>450×450</option></select>
              <button type="submit" className="world-create-button" disabled={busy || !name.trim()}>{environment ? t("Generate", "生成") : t("Create", "新建")}</button>
              <details className="world-terrain-options">
                <summary>{t("Random terrain", "随机地形")}</summary>
                <label>{t("Environment", "环境")} <select className="world-environment" value={environment} disabled={busy} onChange={e => this.setState({ environment:e.target.value })}>
                  <option value="">{t("Blank", "空白世界")}</option>
                  {Object.entries(environments).map(([key,label])=><option value={key} key={key}>{label}</option>)}
                </select></label>
                {environment && <input className="world-terrain-seed" maxLength={80} value={seed} disabled={busy}
                  onChange={e => this.setState({ seed:e.target.value })} placeholder={t("Seed (optional)", "地图种子（可留空）")}
                  aria-label={t("Terrain seed", "地图种子")}/>}
              </details>
            </form>
            <div className="world-menu-actions">
              <button type="button" className="world-save" disabled={busy} onClick={() => this.run(() => worlds.save())}>{t("Save now", "立即保存")}</button>
              <button type="button" disabled={busy} onClick={() => this.run(async () => {
                const persistent = await worlds.requestPersistence();
                window.alert(persistent ? t("Persistent browser storage granted.", "浏览器已允许持久存储。") : t("Storage is saved locally, but the browser did not grant eviction protection.", "存档已保存在本地，但浏览器未授予防自动清理权限。"));
              })}>{t("Protect storage", "保护存档")}</button>
            </div>
            <div className="world-menu-actions world-backup-actions">
              <button type="button" className="world-backup-export" disabled={busy} onClick={() => this.run(() => this.downloadBackup())}>{t("Export backup","导出备份")}</button>
              <button type="button" className="world-backup-import" disabled={busy} onClick={() => this.backupInput?.click()}>{t("Import as new world","导入为新世界")}</button>
              <input type="file" className="world-backup-file" hidden accept=".json,application/json"
                ref={node=>{this.backupInput=node;}}
                onChange={event=>{
                  const file=event.target.files?.[0];
                  event.target.value="";
                  if(file)void this.run(()=>worlds.importBackup(file));
                }}/>
            </div>
            {this.state.cloud && <section className="world-cloud" ref={this.cloudSlot} />}
          </>}
          <p className="world-storage-note">{t("Saved on this browser. Worlds are paused while closed; clearing site data removes saves. Switch worlds before deleting the current one.", "存档保存在此浏览器。关闭后世界暂停；清除网站数据会删除存档。删除当前世界前请先切换。")}</p>
        </section>
      </div>
    );
  }
}
