import React from "react";
import { SPEEDS, BASE_TPS } from "../simulation-speed.mjs";
import { markWorldChanged } from "../worlds";
import { metrics, metricById } from "../dataOverlay";
import { census, observationHistory, sampleEcology, clearObservation, clockLabel, DAY_TICKS, MAX_SAMPLES } from "../ecology";

const lines=[
  {i:1,en:"Grass",zh:"草本",color:"#437e32"},
  {i:2,en:"Mites",zh:"螨虫",color:"#9860ae"},
  {i:3,en:"Predators",zh:"捕食者",color:"#bc4d39"},
  {i:4,en:"Fungi",zh:"真菌",color:"#807045"},
  {i:5,en:"Grass seeds",zh:"草籽",color:"#bb8b22"}
];
// Weather is a continuous state, so the label is derived from the same numbers
// the panel prints, not from a scripted cycle.
const weatherLabel=(w,t)=>w.snow>0?t("Snow","雪"):w.rain>0?t("Rain","雨"):w.cloud>=45?t("Overcast","阴"):w.cloud>=12?t("Cloudy","多云"):t("Clear","晴");
const waterCompartments=[
  ["Liquid", "液态水"], ["Ice", "冰"], ["Vapor", "水汽"], ["Cloud", "云"],
  ["Shallow soil", "浅层土"], ["Deeper soil", "深层土"],
  ["Living reserves", "活体储水"], ["Organic reserves", "有机质储水"]
];
const seasonNames=[["Spring","春"],["Summer","夏"],["Autumn","秋"],["Winter","冬"]];
function windDir(x,y,t){
  if(Math.abs(x)+Math.abs(y)<4)return t("calm","静风");
  const dirs=[["E","东"],["SE","东南"],["S","南"],["SW","西南"],["W","西"],["NW","西北"],["N","北"],["NE","东北"]];
  // Screen y grows downward, so a negative y component blows toward the north.
  const a=Math.atan2(y,x);
  const i=Math.round(((a+Math.PI*2)%(Math.PI*2))/(Math.PI/4))%8;
  return t(dirs[i][0],dirs[i][1]);
}
function graph(rows,label) {  if(!rows.length)return null;
  const x0=rows[0][0],span=Math.max(1,rows[rows.length-1][0]-x0);
  const peak=Math.max(1,...rows.map(r=>Math.max(...r.slice(1,6))));
  return <svg className="ecology-chart" viewBox="0 0 300 124" role="img" aria-label={label}>
    {[0,1,2,3].map(k=><g key={k}><line x1="32" x2="296" y1={10+30*k} y2={10+30*k} stroke="#c8c8c8" strokeWidth=".6"/><text x="29" y={13+30*k} textAnchor="end" fontSize="9" fill="#555">{Math.round(peak*(3-k)/3)}</text></g>)}
    {lines.map(l=><polyline key={l.i} fill="none" stroke={l.color} strokeWidth="1.7" points={rows.map(r=>[32+264*(r[0]-x0)/span,100-90*r[l.i]/peak].join(",")).join(" ")}/>)}
    <text x="32" y="119" fontSize="9" fill="#555">{x0}</text>
    <text x="296" y="119" fontSize="9" textAnchor="end" fill="#555">{rows[rows.length-1][0]}</text>
  </svg>;
}
export default class EcologyMenu extends React.Component {
  state={data:null,rows:[],waterReading:null};
  measureWater=()=>{
    const {universe,worldIdentity}=this.props;
    let values=null,tick=null;
    try {
      const numbers=Array.from(universe.ecology_water_ledger());
      if(numbers.length===waterCompartments.length&&numbers.every(n=>Number.isSafeInteger(n)&&n>=0)){
        values=numbers; tick=universe.simulation_ticks();
      }
    } catch {}
    this.setState({waterReading:{worldIdentity,values,tick}});
  };
  refresh=()=>{
    const u=this.props.universe;
    const revision=this.props.observationRevision();
    const tick=u.simulation_ticks();
    let cached=this.lastCensus;
    if(!cached || cached.universe!==u || cached.revision!==revision || cached.tick!==tick){
      cached=this.lastCensus={universe:u,revision,tick,data:census(u)};
    }
    // The graph may have been cleared or restored even when the census is
    // still valid. Always sample/read its current history independently.
    sampleEcology(u,false,cached.data);
    this.setState({data:cached.data,rows:observationHistory()});
  };
  componentDidMount(){this.refresh();this.timer=setInterval(this.refresh,750);}
  componentWillUnmount(){clearInterval(this.timer);}
  render(){
    const {language,paused,speed,setSpeed,togglePause,step,close,universe,dataLayer,dataSummary,chooseLayer,docked}=this.props;
    const t=(en,zh)=>language==="zh"?zh:en;
    const {data:c,rows,waterReading}=this.state;
    const water=waterReading?.worldIdentity===this.props.worldIdentity?waterReading:null;
    const m=metricById(dataLayer),s=dataSummary;
    const rate=paused ? null : this.props.simulationRate();
    return <section className="ecology-menu ecology-inline" aria-label={t("Ecology data","生态数据")}>
        <header className="ecology-heading"><strong>{t("Ecology data","生态数据")}</strong>{!docked && <button type="button" className="ecology-back" onClick={close}>{t("Elements","返回元素")}</button>}</header>
        <div className="ecology-content">
        <section className="data-layer-menu">
          <strong>{t("Map contours","全图等值线")}</strong>
          <div className="data-layer-options">
            <button type="button" data-layer="" aria-pressed={!dataLayer} onClick={()=>chooseLayer("")}>{t("Off","关闭图层")}</button>
            {metrics.map(m=><button type="button" key={m.id} data-layer={m.id} aria-pressed={dataLayer===m.id} onClick={()=>chooseLayer(m.id)}><i style={{background:m.color}}/>{t(m.en,m.zh)}</button>)}
          </div>
          <div className="data-layer-legend" aria-live="off" style={{color:m?.color||"#555"}}>
            {m ? <><strong>{t(m.en,m.zh)}</strong> · {s?.id===m.id?(s.count?s.min+"–"+s.max+m.unit+" · "+t("Interval","间隔")+" "+s.step:t("No applicable cells","无适用区域")):t("Reading…","读取中…")}</> : t("No layer displayed","未显示图层")}
          </div>
        </section>
        {c&&<>
          <div className="ecology-time"><strong data-ecology-clock={c.ticks}>{t("Day","第")} {Math.floor((c.ticks+DAY_TICKS/2)/DAY_TICKS)+1}{t("","天")} {clockLabel(c.ticks)}</strong><span data-ecology-season={c.season.index}>{t(seasonNames[c.season.index][0],seasonNames[c.season.index][1])} · {t("Year","年")} {c.season.year} · {t("Day","日")} {c.season.day+1}/40</span><span>{t("Light","光照")} {c.light}% · {t("Day length","日长")} {Math.round(c.season.dayLength*24/DAY_TICKS)}h · {c.ticks} tick</span></div>
          <div className="ecology-weather" data-weather={weatherLabel(c.weather,t)}>
            <span>{weatherLabel(c.weather,t)}</span>
            <span>{t("Humidity","湿度")} <b data-weather-humidity={c.weather.humidity}>{c.weather.humidity==null?"—":c.weather.humidity+"%"}</b></span>
            <span>{t("Wind","风")} {windDir(c.weather.peakX,c.weather.peakY,t)} <b data-weather-wind={Math.abs(c.weather.peakX)+Math.abs(c.weather.peakY)}>{Math.round((Math.abs(c.weather.peakX)+Math.abs(c.weather.peakY))*100/160)}%</b></span>
            <span>{t("Precip.","降水")} <b data-weather-rain={c.weather.rain}>{c.weather.rain}%</b>{c.weather.snow>0&&<> · {t("Snow share","雪占比")} {c.weather.snow}%</>}</span>
          </div>
          <div className="ecology-controls"><button onClick={()=>{togglePause();this.refresh();}}>{paused?t("Play","播放"):t("Pause","暂停")}</button><button className="ecology-step" disabled={!paused} onClick={()=>{step();this.refresh();}}>{t("Step","单步")}</button><button onClick={()=>{if(window.confirm(t("Clear observation history only?","仅清除观测记录？"))){clearObservation(universe);markWorldChanged();this.refresh();}}}>{t("Clear graph","清除曲线")}</button></div>
          <label className="ecology-speed-row">{t("Speed","模拟速度")}
            {rate!=null && <span className="ecology-rate" data-slow={rate<speed*BASE_TPS*0.95}
              title={t("Completed steps per second","实际每秒完成步数")}>
              {rate<speed*BASE_TPS*0.95?"↓ ":""}{t("Actual ","实际 ")}{Math.round(rate)}{t("/s","步/秒")}
            </span>}
            <select className="ecology-speed" value={speed} onChange={e=>setSpeed(Number(e.target.value))} title={t("1× targets 60 steps/s. ↓ means below target.","1× 目标为每秒 60 步，↓ 表示低于目标。")}>
              {SPEEDS.map(rate=><option key={rate} value={rate}>{rate}×</option>)}
            </select>
          </label>
          <div className="ecology-counts">
            {[[t("Grass","草本"),c.plants,"plants"],[t("Seeds","草籽"),c.seeds,"seeds"],[t("Acorns","树种"),c.treeSeeds,"treeSeeds"],[t("Roots","树根"),c.roots,"roots"],[t("Stems","树干"),c.stems,"stems"],[t("Leaves","树叶"),c.leaves,"leaves"],[t("Mites","螨虫"),c.mites,"mites"],[t("Predators","捕食者"),c.predators,"predators"],[t("Fungi","真菌"),c.fungi,"fungi"],[t("Organic","有机质"),c.organic,"organic"],[t("Water units","总水量"),c.water,"water"],[t("Mineral units","总养分"),c.minerals,"minerals"]].map(([label,n,key])=><div key={key}><small>{label}</small><strong data-ecology-stat={key}>{n}</strong></div>)}
          </div>
          <details className="ecology-water-details">
            <summary>{t("Water breakdown", "水量分项")}</summary>
            <p className="world-storage-note">{t("A snapshot of modeled water, not a measure of water available to roots. Shallow soil means the first four cells of each continuous soil column.", "这是模型水量的单次快照，不等于根系能取得的水。浅层土指每段连续土柱的前四格。")}</p>
            <div className="ecology-controls"><button type="button" className="ecology-water-measure" onClick={this.measureWater}>{t("Measure now", "现在测量")}</button></div>
            {water&&<div role="status">
              {water.values ? <>
                <p className="world-storage-note" data-water-tick={water.tick}>{t("Sampled at step ", "采样步数：")}{water.tick} · {t("Total: ", "合计：")}{water.values.reduce((total,n)=>total+n,0)}</p>
                <div className="ecology-counts">{waterCompartments.map(([en,zh],i)=><div key={en}><small>{t(en,zh)}</small><strong data-water-part={i}>{water.values[i]}</strong></div>)}</div>
              </> : <p className="world-storage-note">{t("Water details unavailable.", "水量分项不可用。")}</p>}
            </div>}
          </details>
          <div className="ecology-legend">{lines.map(l=><span key={l.i}><i style={{background:l.color}}/>{t(l.en,l.zh)}</span>)}</div>
          {graph(rows,t("Population trends","种群趋势"))}
          <p className="world-storage-note">{t("Population counts by simulation tick; up to "+MAX_SAMPLES+" saved samples (recent: dense; older: daily or weekly). Water and minerals include stored resources; classic reactions and editing can change totals. Seasons derive from the saved simulation clock. Humidity is the dampest air touching the ground; precipitation is the share of the cloud deck releasing water or snow.","按模拟时间步记录种群，最多保存"+MAX_SAMPLES+"个采样点，近期细记、较早按日或周保留。总水量、总养分含内部储备；经典物质反应及编辑可能改变总量。四季由已保存的模拟时钟推导。湿度取贴近地面最湿的一层空气，降水为正在释放雨或雪的云所占比例。")}</p>
        </>}
        </div>
      </section>;
  }
}
