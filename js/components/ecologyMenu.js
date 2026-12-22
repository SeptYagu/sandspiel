import React from "react";
import { SPEEDS, BASE_TPS } from "../simulation-speed.mjs";
import { observationCsv } from "../observation-history.mjs";
import { animalEventCsv } from "../animal-event-csv.mjs";
import { grassReproductionCsv } from "../grass-reproduction-csv.mjs";
import { observationDay } from "../birth-observation.mjs";
import { DEATH_ROW_WIDTH } from "../death-observation.mjs";
import { downloadText } from "../download";
import { markWorldChanged } from "../worlds";
import { metrics, metricById, seedLocationKinds } from "../dataOverlay";
import { census, observationHistory, observationHistoryRevision, sampleEcology, clearObservation, clockLabel, DAY_TICKS, MAX_SAMPLES } from "../ecology";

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
const mineralCompartments=[
  ["Shallow soil","浅层土"],["Deeper soil","深层土"],
  ["Grass tissue","草本组织"],["Grass seeds","草籽"],["Trees and acorns","木本和树种"],
  ["Fungi","真菌"],["Animals","动物"],["Organic matter","有机质"],["Dead wood","死木"]
];
const grassStages=[
  ["Young","幼年"],["Mature","成熟"],["Old","老年"],
  ["Age limit reached","已到龄待更新"],["No age record","无年龄记录"]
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
  const firstOnly=rows.length===1;
  return <svg className="ecology-chart" viewBox="0 0 300 124" role="img" aria-label={label}>
    {[0,1,2,3].map(k=><g key={k}><line x1="32" x2="296" y1={10+30*k} y2={10+30*k} stroke="#c8c8c8" strokeWidth=".6"/><text x="29" y={13+30*k} textAnchor="end" fontSize="9" fill="#555">{Math.round(peak*(3-k)/3)}</text></g>)}
    {firstOnly
      ? lines.map(l=><circle key={l.i} cx="164" cy={100-90*rows[0][l.i]/peak} r="2.5" fill={l.color}/>)
      : lines.map(l=><polyline key={l.i} fill="none" stroke={l.color} strokeWidth="1.7" points={rows.map(r=>[32+264*(r[0]-x0)/span,100-90*r[l.i]/peak].join(",")).join(" ")}/>)}
    {firstOnly
      ? <text x="164" y="119" fontSize="9" textAnchor="middle" fill="#555">{x0}</text>
      : <>
        <text x="32" y="119" fontSize="9" fill="#555">{x0}</text>
        <text x="296" y="119" fontSize="9" textAnchor="end" fill="#555">{rows[rows.length-1][0]}</text>
      </>}
  </svg>;
}
export default class EcologyMenu extends React.Component {
  state={data:null,rows:[],births:[],seedBirths:[],seedConditions:null,arrivalReading:null,waterFlowReading:null,grassMineralFlowReading:null,germinations:[],deaths:[],deathDay:null,waterReading:null,mineralReading:null,grassStagesReading:null,coverReading:null};
  measureWater=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(), epoch=waterEditEpoch();
    let values=null;
    try {
      const raw=Array.from(universe.ecology_water_ledger());
      if(raw.length===waterCompartments.length && raw.every(n=>Number.isSafeInteger(n)&&n>=0)) values=raw;
    } catch {}
    this.setState({waterReading:{universe,worldIdentity,epoch,tick,values}});
  };
  renderWater(t,ticks){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const reading=this.state.waterReading;
    const water=reading?.universe===universe && reading.worldIdentity===worldIdentity &&
      reading.epoch===waterEditEpoch() && reading.tick<=ticks ? reading : null;
    return <details className="ecology-water-details">
      <summary>{t("Water breakdown","水量分项")}</summary>
      <p className="world-storage-note">{t("A snapshot of modeled water, not water available to roots. Shallow soil means the first four cells of each continuous soil column.","这是模型水量的单次快照，不等于根系能取得的水。浅层土指每段连续土柱的前四格。")}</p>
      <div className="ecology-controls"><button type="button" className="ecology-water-measure" onClick={this.measureWater}>{t("Measure now","现在测量")}</button></div>
      {water&&<div role="status">
        {water.values ? <>
          <p className="world-storage-note" data-water-tick={water.tick}>{t("Sampled at step ","采样步数：")}{water.tick} · {t("Total: ","合计：")}{water.values.reduce((total,n)=>total+n,0)}</p>
          <div className="ecology-counts">{waterCompartments.map(([en,zh],i)=><div key={en}><small>{t(en,zh)}</small><strong data-water-part={i}>{water.values[i]}</strong></div>)}</div>
        </> : <p className="world-storage-note">{t("Water details unavailable.","水量分项不可用。")}</p>}
      </div>}
    </details>;
  }
  measureMinerals=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(),epoch=waterEditEpoch();
    let values=null;
    try {
      const raw=Array.from(universe.ecology_mineral_ledger());
      if(raw.length===mineralCompartments.length && raw.every(n=>Number.isSafeInteger(n)&&n>=0) &&
        Number.isSafeInteger(raw.reduce((a,b)=>a+b,0)))values=raw;
    } catch {}
    this.setState({mineralReading:{universe,worldIdentity,epoch,tick,values}});
  };
  renderMinerals(t,ticks){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const reading=this.state.mineralReading;
    const minerals=reading?.universe===universe && reading.worldIdentity===worldIdentity &&
      reading.epoch===waterEditEpoch() && reading.tick<=ticks ? reading : null;
    return <details className="ecology-mineral-details">
      <summary>{t("Mineral storage","养分库存分项")}</summary>
      <p className="world-storage-note">{t("Modeled mineral units at one moment, not nutrients roots can reach. Shallow soil means the first four cells of each continuous soil column. Seed and organic totals include shared beds.","这是该时刻的模型养分库存，不等于根系能吸收的养分。浅层土指每段连续土柱的前四格。草籽和有机质含同床储存。")}</p>
      <div className="ecology-controls"><button type="button" data-measure-minerals onClick={this.measureMinerals}>{t("Measure now","现在测量")}</button></div>
      {minerals&&<div role="status">
        {minerals.values ? <>
          <p className="world-storage-note" data-mineral-tick={minerals.tick}>{t("Sampled at step ","采样步数：")}{minerals.tick} · {t("Total: ","合计：")}{minerals.values.reduce((total,n)=>total+n,0)}</p>
          <div className="ecology-counts">{mineralCompartments.map(([en,zh],i)=><div key={en}><small>{t(en,zh)}</small><strong data-mineral-part={i}>{minerals.values[i]}</strong></div>)}</div>
        </> : <p className="world-storage-note">{t("Mineral details unavailable.","养分库存分项不可用。")}</p>}
      </div>}
    </details>;
  }
  measureGrassStages=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(),epoch=waterEditEpoch();
    let values=null;
    try {
      const raw=Array.from(universe.ecology_grass_stages());
      if(raw.length===grassStages.length && raw.every(n=>Number.isSafeInteger(n)&&n>=0) &&
        raw.reduce((sum,n)=>sum+n,0)<=universe.width()*universe.height()) values=raw;
    } catch {}
    this.setState({grassStagesReading:{universe,worldIdentity,epoch,tick,values}});
  };
  renderGrassStages(t,ticks){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const r=this.state.grassStagesReading;
    const reading=r?.universe===universe && r.worldIdentity===worldIdentity &&
      r.epoch===waterEditEpoch() && r.tick<=ticks ? r : null;
    return <details className="ecology-grass-stages-details">
      <summary>{t("Grass age stages","草本年龄分布")}</summary>
      <p className="world-storage-note">{t("Counts grass cells, not individual plants. Connected shoots can share an age. Excludes seeds and trees; an age stage alone does not tell whether grass will set seed.","按草本组织格计数，不是株数。相连枝叶可以同龄。不计草籽和木本；年龄阶段本身不能判断是否会结籽。")}</p>
      <div className="ecology-controls"><button type="button" data-measure-grass-stages onClick={this.measureGrassStages}>{t("Measure now","现在测量")}</button></div>
      {reading&&<div role="status">
        {reading.values ? <>
          <p className="world-storage-note" data-grass-stage-tick={reading.tick}>{t("Sampled at step ","采样步数：")}{reading.tick} · {t("Total grass cells: ","草本组织格合计：")}{reading.values.reduce((sum,n)=>sum+n,0)}</p>
          <div className="ecology-counts">{grassStages.map(([en,zh],i)=><div key={en}><small>{t(en,zh)}</small><strong data-grass-stage-part={i}>{reading.values[i]}</strong></div>)}</div>
        </> : <p className="world-storage-note">{t("Grass age details unavailable.","草本年龄分布不可用。")}</p>}
      </div>}
    </details>;
  }
  measureVegetation=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const epoch=waterEditEpoch(), tick=universe.simulation_ticks();
    let values=null;
    try {
      const rows=Array.from(universe.ecology_vegetation_cover());
      const [width,grass,leaves,union]=rows;
      if(rows.length===4 && rows.every(n=>Number.isSafeInteger(n)&&n>=0) &&
        width===universe.width() && width>0 && union<=width &&
        union>=Math.max(grass,leaves) && union<=grass+leaves)values=rows;
    } catch {}
    this.setState({coverReading:{universe,worldIdentity,epoch,tick,values}});
  };
  renderVegetation(t,ticks){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const reading=this.state.coverReading;
    const cover=reading?.universe===universe && reading.worldIdentity===worldIdentity &&
      reading.epoch===waterEditEpoch() && reading.tick<=ticks ? reading : null;
    const metrics=[["Grass","草本"],["Tree foliage","树叶"],["Either","合计覆盖"]];
    return <details className="ecology-water-details ecology-cover-details">
      <summary>{t("Vegetation coverage","植被覆盖")}</summary>
      <p className="world-storage-note">{t("Share of world columns containing grass or tree leaves. An overlapping column counts once in the total. Roots and stems are not counted.","统计有草本或树叶的列占全图宽度的比例。两者重叠的列在合计中只算一次，不计树根和树干。")}</p>
      <div className="ecology-controls"><button type="button" className="ecology-cover-measure" onClick={this.measureVegetation}>{t("Measure now","现在测量")}</button></div>
      {cover&&<div role="status">
        {cover.values ? <>
          <p className="world-storage-note" data-cover-tick={cover.tick}>{t("Sampled at step ","采样步数：")}{cover.tick}</p>
          <div className="ecology-counts">{metrics.map(([en,zh],i)=>{
            const count=cover.values[i+1], width=cover.values[0];
            return <div key={en}><small>{t(en,zh)}</small><strong data-cover-part={i} data-covered-columns={count}>{(100*count/width).toFixed(1)}%</strong><small>{count} / {width}</small></div>;
          })}</div>
        </> : <p className="world-storage-note">{t("Vegetation coverage unavailable.","植被覆盖不可用。")}</p>}
      </div>}
    </details>;
  }
  exportAnimals=()=>{
    // Both native counters correspond to the same live step. Never mark
    // dirty, take a new observation, or combine distinct cohort histories.
    const {universe}=this.props;
    const tick=universe.simulation_ticks();
    const csv=animalEventCsv(this.readBirths(),this.readDeaths(),tick);
    if(csv)downloadText({filename:"sandspiel-animal-events-"+tick+".csv",text:csv,type:"text/csv;charset=utf-8"});
  };
  readBirths=()=>Array.from(this.props.universe.animal_birth_observation());
  readDeaths=()=>Array.from(this.props.universe.animal_death_observation());
  toggleDeaths=e=>{
    this.deathsOpen=e.currentTarget.open;
    this.setState({deaths:this.deathsOpen?this.readDeaths():[],deathDay:null});
  };
  renderDeaths(t,ticks){
    const [since,...values]=this.state.deaths;
    const latest=values.length-DEATH_ROW_WIDTH;
    const start=values.findIndex((day,i)=>i%DEATH_ROW_WIDTH===0&&day===this.state.deathDay);
    const selected=start>=0?start:latest;
    const causes=[["Old age","到龄"],["Exhaustion","耗竭"],["Extreme temperature","极端温度"],["Nearby hazard","邻近危险"],["Eaten","被捕食"]];
    const partial=day=>day===observationDay(ticks)||(day===observationDay(since)&&(since+DAY_TICKS/2)%DAY_TICKS!==0);
    return <details className="ecology-deaths" onToggle={this.toggleDeaths}>
      <summary>{t("Recorded animal deaths","动物死因记录")}</summary>
      {selected>=0&&<>
        <label>{t("Simulation day","模拟日")} <select data-death-day value={start>=0&&start!==latest?values[start]:"latest"}
          onChange={e=>this.setState({deathDay:e.target.value==="latest"?null:Number(e.target.value)})}>
          <option value="latest">{t("Latest","最新")} ({values[latest]+1}{partial(values[latest])?"*":""})</option>
          {Array.from({length:latest/DEATH_ROW_WIDTH},(_,i)=>values[latest-(i+1)*DEATH_ROW_WIDTH])
            .map(day=><option key={day} value={day}>{day+1}{partial(day)?"*":""}</option>)}
        </select></label>
        <table aria-label={t("Deaths by recorded cause","按已记录死因统计")}>
          <thead><tr><th scope="col">{t("Cause","死因")}</th><th scope="col">{t("Mites","螨虫")}</th><th scope="col">{t("Predators","捕食者")}</th></tr></thead>
          <tbody>{causes.map(([en,zh],i)=><tr key={en}><th scope="row">{t(en,zh)}</th>
            <td data-death-mites={i}>{values[selected+i+1]}</td><td data-death-predators={i}>{values[selected+i+6]}</td></tr>)}</tbody>
        </table>
      </>}
      <p className="world-storage-note">{t("Up to 28 observed days. * Partial day. Only these five causes are counted; painting and direct cell replacement are excluded. Kept in local saves and manual backups, not cloud sync.","最多保留 28 个已观测日，* 为未观测整日。只记录表中五类死因，不计画笔删改或格子直接替换。随本机存档和手动备份保留，暂不同步到云端。")}</p>
    </details>;
  }

  readSeedBirths=()=>{
    try {return Array.from(this.props.universe.grass_seed_birth_observation());}
    catch {return [];}
  };
  toggleSeedBirths=e=>{
    this.seedBirthsOpen=e.currentTarget.open;
    this.setState({seedBirths:this.seedBirthsOpen?this.readSeedBirths():[]});
  };
  exportGrassReproduction=()=>{
    // Both native observations come from one live tick. Never sample or
    // reconstruct missing events, and never change an open world.
    const tick=this.props.universe.simulation_ticks();
    let germinations=[];
    try {germinations=this.readGerminations();} catch {}
    const text=grassReproductionCsv(this.readSeedBirths(),germinations,tick);
    if(text) downloadText({filename:"sandspiel-grass-reproduction-"+tick+".csv",text,type:"text/csv;charset=utf-8"});
  };
  inspectGrassSeeds=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(), epoch=waterEditEpoch();
    let counts=null;
    try {
      const values=Array.from(universe.grass_seed_conditions());
      if(values.length===9 && values.every(n=>Number.isSafeInteger(n)&&n>=0)) counts=values;
    } catch {}
    this.setState({seedConditions:{universe,worldIdentity,epoch,tick,counts}});
  };
  renderSeedConditions(t){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const currentTick=universe.simulation_ticks();
    const read=this.state.seedConditions;
    const result=read?.universe===universe && read.worldIdentity===worldIdentity &&
      read.epoch===waterEditEpoch() && read.tick<=currentTick ? read : null;
    const titles=[
      t("Suitable site; waiting for a germination attempt","位置合适，等待发芽"),
      t("No soil or litter bed directly beneath","正下方无土壤或有机质种床"),
      t("Bed too dry","种床太干"),
      t("Bed lacks nutrients","种床缺养分"),
      t("Temperature unsuitable or ground frozen","温度不合适或种床冻结"),
      t("Covered too deeply","盖得太深"),
      t("Adjacent fire or lava","旁有火或熔岩"),
      t("Seed has reached its age limit","已到种子寿命上限"),
    ];
    return <section className="grass-seed-conditions">
      <button type="button" onClick={this.inspectGrassSeeds} data-inspect-grass-seeds>
        {t("Check grass seed conditions","检查现存草籽")}
      </button>
      {result&&!result.counts&&<p role="status">{t("Seed check unavailable.","暂不能检查草籽。")}</p>}
      {result?.counts&&<section>
        <p role="status" className="world-storage-note">{t("Snapshot at step","检查步数")}{" "}
          <strong data-grass-condition-tick>{result.tick}</strong>{" · "}
          {t("visible grass seeds","可见草籽")}{" "}<strong data-grass-condition-visible>{result.counts.slice(0,8).reduce((a,b)=>a+b,0)}</strong>
        </p>
        {result.tick<currentTick&&<p className="world-storage-note" data-grass-condition-older>
          {t("The simulation has advanced since this check. Check again for current conditions.",
            "模拟已向前推进。如需当前条件，请重新检查。")}
        </p>}
        <table aria-label={t("Conditions of visible grass seeds at the sampled step","采样时可见草籽的条件")}>
          <tbody>{titles.map((label,i)=>result.counts[i]===0?null:
            <tr key={i}><th scope="row">{label}</th><td data-grass-condition={i}>{result.counts[i]}</td></tr>
          )}<tr><th scope="row">{t("Parked in shared beds (not classified)","同床暂存（未分类）")}</th>
             <td data-grass-conditioned-parked>{result.counts[8]}</td></tr></tbody>
        </table>
        <p className="world-storage-note">{t("A suitable site does not guarantee germination. This check does not move seeds or advance the simulation.",
          "位置合适不等于已经发芽。检查不会移动草籽或推进模拟。")}</p>
      </section>}
    </section>;
  }
  renderSeedBirths(t,ticks){
    const [since,...values]=this.state.seedBirths;
    const current=observationDay(ticks);
    const rows=[];
    let total=0;
    for(let i=values.length-3;i>=0;i-=3){
      const [day,onStem,fromBranch]=values.slice(i,i+3);
      const partial=day===current||(day===observationDay(since)&&(since+DAY_TICKS/2)%DAY_TICKS!==0);
      total+=onStem+fromBranch;
      rows.push(<tr key={day} data-seed-birth-day={day+1}><th scope="row">{day+1}{partial?"*":""}</th>
        <td data-seed-birth-stem>{onStem}</td><td data-seed-birth-branch>{fromBranch}</td></tr>);
    }
    return <details className="ecology-seed-births" onToggle={this.toggleSeedBirths}>
      <summary>{t("Grass seed births","草本结籽记录")}</summary>
      {rows.length>0?<section>
        <p className="world-storage-note"><strong data-seed-birth-total>{total}</strong>{" "}
          {t("new seeds recorded in the days below","颗新草籽（下表所列日期合计）")}</p>
        <table aria-label={t("New grass seeds by simulation day","按模拟日统计新草籽")}>
          <thead><tr><th scope="col">{t("Day","日")}</th><th scope="col">{t("On stem","原位结籽")}</th><th scope="col">{t("From branch","枝条散籽")}</th></tr></thead>
          <tbody>{rows}</tbody>
        </table>
        <button type="button" className="ecology-grass-export" onClick={this.exportGrassReproduction}>
          {t("Export grass records CSV","导出草本记录 CSV")}
        </button>
        <p className="world-storage-note">{t("The CSV includes separate birth and germination coverage. Blank counts are unobserved, not zero.",
          "CSV 分别标记结籽和发芽的观测范围。空白表示未观测，不是零。")}</p>
      </section>:this.seedBirthsOpen&&<p className="world-storage-note">{t("Observation unavailable.","结籽记录暂不可用。")}</p>}
      {this.renderSeedConditions(t)}
      <p className="world-storage-note">{t("Up to 56 observed days; * partial day. Only newly formed seeds count, not placed seeds, natural arrivals, movement, or germination. Earlier unobserved days are unknown. This history stays in local saves and manual backups, not in the cloud. Export a backup before using an older game version.","最多保留 56 个观测日，* 为未观测整天。只计草本实际新结的籽，不计开局或画笔放置、自然定殖、种子移动或发芽。未观测的旧日期未知。记录仅随本机存档和手动备份保留，不进云存档；使用旧版前请导出备份。")}</p>
    </details>;
  }

  readGerminations=()=>Array.from(this.props.universe.grass_germination_observation());
  toggleGerminations=e=>{
    this.germinationsOpen=e.currentTarget.open;
    this.setState({germinations:this.germinationsOpen?this.readGerminations():[]});
  };
  renderGerminations(t,ticks){
    const [since,...values]=this.state.germinations;
    const rows=[];
    for(let i=values.length-3;i>=0;i-=3){
      const [day,direct,shared]=values.slice(i,i+3);
      const partial=day===observationDay(ticks)||
        (day===observationDay(since)&&(since+DAY_TICKS/2)%DAY_TICKS!==0);
      rows.push(<tr key={day} data-germination-day={day+1}><th scope="row">{day+1}{partial?"*":""}</th>
        <td data-germination-direct>{direct}</td><td data-germination-shared>{shared}</td></tr>);
    }
    return <details className="ecology-germinations" onToggle={this.toggleGerminations}>
      <summary>{t("Grass germination","草籽发芽记录")}</summary>
      {rows.length>0&&<table aria-label={t("Grass germination by simulation day","按模拟日统计草籽发芽")}>
        <thead><tr><th scope="col">{t("Day","日")}</th><th scope="col">{t("Regular bed","普通种床")}</th><th scope="col">{t("Shared bed","共享籽床")}</th></tr></thead>
        <tbody>{rows}</tbody>
      </table>}
      <p className="world-storage-note">{t("Only seeds that actually sprout count. Placing grass or seeds, parking a seed, and growing branches do not count. Up to 28 observed days; * partial day. Older, unobserved days are unknown. Local saves and manual backups only.","只计实际出苗。放置草或种子、种子进入共享籽床、枝条长出都不计。最多记录 28 个观测日，* 表示未观测整天；旧档的未观测日期不补记。仅本机存档和手动备份保存。")}</p>
    </details>;
  }
  toggleBirths=e=>{
    this.birthsOpen=e.currentTarget.open;
    this.setState({births:this.birthsOpen?this.readBirths():[]});
  };
  sampleWaterFlow=(start=false)=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(),epoch=waterEditEpoch();
    let reading=null;
    try {
      if(start) universe.start_water_flow_observation();
      const values=Array.from(universe.water_flow_observation());
      if(values.length===0&& !start) reading=[];
      if(values.length===9 && values[1]===tick && values[0]<=tick &&
        values.every(n=>Number.isInteger(n)&&n>=0&&n<=0xffffffff)) reading=values;
    } catch {}
    this.setState({waterFlowReading:{universe,worldIdentity,epoch,tick,values:reading}});
  };
  renderWaterFlow(t){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const r=this.state.waterFlowReading;
    const valid=r?.universe===universe && r.worldIdentity===worldIdentity &&
      r.epoch===waterEditEpoch() && r.tick<=universe.simulation_ticks() ? r : null;
    const data=valid?.values;
    const routes=[
      ["above",t("Liquid into soil from above","液水从上方进土")],
      ["side",t("Liquid into soil from the side","液水从侧方进土")],
      ["cover",t("Liquid through porous cover into soil","液水穿过疏松覆盖进土")],
      ["seep",t("Stored soil water released as liquid","土中储水渗出成液水")],
      ["surface",t("Non-falling liquid evaporated","非下落液水蒸发")],
      ["falling",t("Falling liquid evaporated","下落液水蒸发")],
      ["soil-vapor",t("Stored soil water evaporated","土中储水蒸发")]];
    return <details className="ecology-water-flow">
      <summary>{t("Water movement","水量流向")}</summary>
      <p className="world-storage-note">{t("Counts these actual transfers after starting, not net storage or individual drops. One unit can count more than once. Does not include rain, freezing, boiling, uptake or edits.","从开始记录起，统计下列实际转移，不是净库存，也不追踪单颗水滴。同一单位可多次计入。不含降雨、冻结、沸腾、生物吸水或画笔编辑。")}</p>
      <button type="button" data-water-flow-start="" onClick={()=>this.sampleWaterFlow(true)}>{t("Start new measurement","从现在开始测量")}</button>
      <button type="button" data-water-flow-read="" onClick={()=>this.sampleWaterFlow()}>{t("Read totals","读取累计量")}</button>
      {valid&&!data&&<p role="status">{t("Water movement unavailable.","暂不能读取水量流向。")}</p>}
      {data?.length===0&&<p role="status">{t("No active measurement. Start to count future transfers.","当前未测量；开始后才记录后续转移。")}</p>}
      {data?.length===9&&<>
        <div className="world-storage-note">{t("Observed ticks","观察步数")} <span data-water-flow-start-tick="">{data[0]}</span>–<span data-water-flow-sampled-tick="">{data[1]}</span></div>
        <table className="ecology-seed-table"><tbody>{routes.map(([key,label],i)=>
          <tr key={key}><th scope="row">{label}</th><td data-water-flow-route={key}>{data[i+2]===0xffffffff?"≥4294967295":data[i+2]}</td></tr>)}</tbody></table>
      </>}
      <p className="world-storage-note">{t("Reopen, clear, undo or redo ends the measurement. The counters are not saved or shared.","重开、清空、撤销或重做会结束测量。累计量不写档、不共享。")}</p>
    </details>;
  }
  sampleGrassMineralFlow=(command="read")=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(),epoch=waterEditEpoch();
    let values=null;
    try {
      if(command==="start")universe.start_grass_mineral_flow_observation();
      if(command==="stop")universe.stop_grass_mineral_flow_observation();
      const reading=Array.from(universe.grass_mineral_flow_observation());
      if(reading.length===0&&command!=="start")values=[];
      if(reading.length===7&&reading.every(n=>Number.isInteger(n)&&n>=0&&n<=0xffffffff)&&
        reading[0]<=reading[1]&&reading[1]<=tick&&(reading[2]===0||(reading[2]===1&&reading[1]===tick)))values=reading;
    } catch {}
    this.setState({grassMineralFlowReading:{universe,worldIdentity,epoch,tick,values}});
  };
  renderGrassMineralFlow(t){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const reading=this.state.grassMineralFlowReading;
    const valid=reading?.universe===universe && reading.worldIdentity===worldIdentity &&
      reading.epoch===waterEditEpoch() && reading.tick<=universe.simulation_ticks() ? reading : null;
    const data=valid?.values;
    const routes=[
      ["soil",t("Soil into grass reserves","土壤进入草本储备")],
      ["new-tissue",t("Grass reserves into new tissue","草本储备投入新组织")],
      ["cover-tissue",t("Cover into new grass tissue","覆盖层投入新草本组织")],
      ["branch-seed",t("Grass reserves into branch-grown seeds","草本储备投入枝生草籽")]
    ];
    return <details className="ecology-grass-mineral-flow">
      <summary>{t("Grass mineral flow","草本养分流向")}</summary>
      <p className="world-storage-note">{t("Selected actual transfers, in mineral units. One unit can count again as it moves. Not net storage or nutrient availability.","只统计下列真实转移，单位是养分单位。同一单位在不同时段转移时可多次计入，不代表净库存或可用养分。")}</p>
      <button type="button" data-grass-flow-start="" onClick={()=>this.sampleGrassMineralFlow("start")}>{t("Start new measurement","开始新测量")}</button>
      <button type="button" data-grass-flow-read="" onClick={()=>this.sampleGrassMineralFlow()}>{t("Read totals","读取累计量")}</button>
      <button type="button" data-grass-flow-stop="" onClick={()=>this.sampleGrassMineralFlow("stop")}>{t("Stop and read","停止并读取")}</button>
      {valid&&!data&&<p role="status">{t("Grass mineral flow unavailable.","暂不能读取草本养分流向。")}</p>}
      {data?.length===0&&<p role="status">{t("No measurement. Start to count future transfers.","当前未测量；开始后才记录后续转移。")}</p>}
      {data?.length===7&&<>
        <div className="world-storage-note"><span data-grass-flow-active="">{data[2]===1?t("Recording","正在记录"):t("Stopped","已停止")}</span>
          {" · "}{t("Observed ticks","观察步数")} <span data-grass-flow-start-tick="">{data[0]}</span>–<span data-grass-flow-end-tick="">{data[1]}</span></div>
        <table className="ecology-seed-table"><tbody>{routes.map(([key,label],i)=>
          <tr key={key}><th scope="row">{label}</th><td data-grass-flow-route={key}>{data[i+3]===0xffffffff?"≥4294967295":data[i+3]}</td></tr>)}</tbody></table>
      </>}
      <p className="world-storage-note">{t("Seed heads that ripen in place reuse existing structure. Germination, animal feeding, litter decay and edits are not included. Reopening, clearing or undo/redo discards the measurement; nothing is saved or shared.","原位成熟的籽沿用原有组织，不另计养分。不含发芽、动物取食、腐解或编辑。重开、清空、撤销或重做会清除本次测量；不写档、不共享。")}</p>
    </details>;
  }
  readNaturalArrivals=()=>{
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const tick=universe.simulation_ticks(),epoch=waterEditEpoch();
    let data=null;
    try {
      const values=Array.from(universe.natural_colony_arrivals());
      if(values.length===7 && values[1]===tick && values[0]<=tick &&
        values.every(n=>Number.isInteger(n)&&n>=0&&n<=0xffffffff)) data=values;
    } catch {}
    this.setState({arrivalReading:{universe,worldIdentity,epoch,tick,data}});
  };
  renderNaturalArrivals(t,ticks){
    const {universe,worldIdentity,waterEditEpoch}=this.props;
    const r=this.state.arrivalReading;
    const valid=r?.universe===universe && r.worldIdentity===worldIdentity &&
      r.epoch===waterEditEpoch() && r.tick<=ticks ? r : null;
    const read=valid?.data;
    const species=[[t("Grass seeds","草籽"),"seed"],[t("Fungi","真菌"),"fungus"],
      [t("Tree seeds","树种"),"tree"],[t("Mites","螨虫"),"mite"],[t("Predators","捕食者"),"predator"]];
    return <details className="ecology-natural-arrivals">
      <summary>{t("Natural arrivals","自然迁入")}</summary>
      <p className="world-storage-note">{t("Actual natural appearances only. Excludes initial contents, drawing, or offspring. Reopening, undo/redo and clearing begin a new interval. This reading is not saved or synced.","只数模拟中实际自然出现的个体，不算开局、画笔或亲本后代。重开、撤销／重做、清空后从新时点记录，不写入存档或同步。")}</p>
      <button type="button" data-inspect-natural-arrivals="" onClick={this.readNaturalArrivals}>{t("Measure now","现在测量")}</button>
      {valid&&!read&&<p role="status">{t("Natural arrivals unavailable.","暂不能读取自然迁入。")}</p>}
      {read&&<>
        <div className="world-storage-note">{t("Observed ticks","观察步数")} <span data-natural-arrival-start={read[0]}>{read[0]}</span>–<span data-natural-arrival-end={read[1]}>{read[1]}</span></div>
        <table className="ecology-seed-table"><tbody>
          {species.map(([label,key],i)=><tr key={key}><th scope="row">{label}</th><td data-natural-arrival={key}>{read[i+2]}</td></tr>)}
        </tbody></table>
      </>}
    </details>;
  }
  renderBirths(t,ticks){
    const [since,...values]=this.state.births;
    const rows=[];
    for(let i=values.length-3;i>=0;i-=3){
      const [day,mite,predator]=values.slice(i,i+3);
      const partial=day===observationDay(ticks)||
        (day===observationDay(since)&&(since+DAY_TICKS/2)%DAY_TICKS!==0);
      rows.push(<tr key={day} data-birth-day={day+1}><th scope="row">{day+1}{partial?"*":""}</th>
        <td data-birth-mites>{mite}</td><td data-birth-predators>{predator}</td></tr>);
    }
    return <details className="ecology-births" onToggle={this.toggleBirths}>
      <summary>{t("Natural animal births","动物自然出生")}</summary>
      {rows.length>0&&<table aria-label={t("Natural births by simulation day","按模拟日统计自然出生")}>
        <thead><tr><th scope="col">{t("Day","日")}</th><th scope="col">{t("Mites","螨虫")}</th><th scope="col">{t("Predators","捕食者")}</th></tr></thead>
        <tbody>{rows}</tbody>
      </table>}
      <button type="button" className="ecology-animal-event-export" onClick={this.exportAnimals}>
        {t("Export animal records CSV","导出动物记录 CSV")}
      </button>
      <p className="world-storage-note">{t("The export lists births and recorded causes of death separately. Blank means not observed.","导出分别注明出生和已记录的死因。空白表示未观测。")}</p>
      <p className="world-storage-note">{t("Up to 28 observed days. * Partial day. Painting and movement do not count. Earlier days in old saves are unknown. Kept in local saves and exported backups, not cloud sync.","最多保留 28 个已观测日，* 为未观测整日。画笔放置和移动不计入。旧存档中未观测的日期不补记。数据随本机存档与手动备份保留，暂不同步到云端。")}</p>
    </details>;
  }
  refresh=()=>{
    const u=this.props.universe;
    const revision=this.props.observationRevision();
    const tick=u.simulation_ticks();
    const previous=this.lastCensus;
    let cached=previous;
    if(!cached || cached.universe!==u || cached.revision!==revision || cached.tick!==tick){
      cached=this.lastCensus={universe:u,revision,tick,data:census(u)};
    }
    // A restore or clear can change graph rows even if the census is unchanged.
    // Read their revision after sampling. While running, keep the live rate
    // label refreshing even between completed ticks.
    sampleEcology(u,false,cached.data);
    const rowsRevision=observationHistoryRevision();
    if(this.props.paused && previous===cached && this.rowsRevision===rowsRevision)return;
    const rows=this.rowsRevision===rowsRevision?this.lastRows:observationHistory();
    this.rowsRevision=rowsRevision; this.lastRows=rows;
    this.setState({data:cached.data,rows,...(this.birthsOpen?{births:this.readBirths()}:{}),...(this.germinationsOpen?{germinations:this.readGerminations()}:{}),...(this.seedBirthsOpen?{seedBirths:this.readSeedBirths()}:{}),...(this.deathsOpen?{deaths:this.readDeaths()}:{})});
  };
  exportHistory=()=>{
    // A download does not sample, advance time, or mark the world dirty.
    const rows=observationHistory();
    const text=observationCsv(rows);
    if(text) downloadText({filename:"sandspiel-observations-"+rows[rows.length-1][0]+".csv",text,type:"text/csv;charset=utf-8"});
  };
  componentDidMount(){this.refresh();this.timer=setInterval(this.refresh,750);}
  componentWillUnmount(){clearInterval(this.timer);}
  render(){
    const {language,paused,speed,setSpeed,togglePause,step,oneDayTarget,oneDayResult,startOneDay,cancelOneDay,close,universe,dataLayer,dataSummary,chooseLayer,docked}=this.props;
    const t=(en,zh)=>language==="zh"?zh:en;
    const {data:c,rows}=this.state;
    const m=metricById(dataLayer),s=dataSummary;
    const rate=paused ? null : this.props.simulationRate();
    return <section className="ecology-menu ecology-inline" aria-label={t("Ecology data","生态数据")}>
        <header className="ecology-heading"><strong>{t("Ecology data","生态数据")}</strong>{!docked && <button type="button" className="ecology-back" onClick={close}>{t("Elements","返回元素")}</button>}</header>
        <div className="ecology-content">
        <section className="data-layer-menu">
          <strong>{t("Map layers","地图图层")}</strong>
          <div className="data-layer-options">
            <button type="button" data-layer="" aria-pressed={!dataLayer} onClick={()=>chooseLayer("")}>{t("Off","关闭图层")}</button>
            {metrics.map(m=><button type="button" key={m.id} data-layer={m.id} aria-pressed={dataLayer===m.id} onClick={()=>chooseLayer(m.id)}><i style={{background:m.color}}/>{t(m.en,m.zh)}</button>)}
          </div>
          <div className="data-layer-legend" aria-live="off" style={{color:m?.color||"#555"}}>
            {m?.seedLocations ? <>
              <strong>{t("Visible grass seed locations","可见草籽位置")}</strong> · {
                !paused || s?.waitingForPause ? t("Pause to mark current seeds.","暂停后标记当前草籽。") :
                s?.id!==m.id || s.pending ? t("Reading…","读取中…") :
                s.unavailable ? t("Seed locations unavailable.","暂不能读取草籽位置。") : <>
                  <span data-seed-location-tick={s.ticks}>{t("Step ","步数 ")}{s.ticks}</span>
                  {" · "}<span data-seed-location-visible={s.count}>{s.count} {t("visible","粒可见")}</span>
                  {s.count>0&&<div className="data-layer-options">{seedLocationKinds.map((k,i)=>
                    <span key={i} data-seed-location-kind={i} style={{borderBottom:"2px solid "+k.color}}>
                      {t(k.en,k.zh)} {s.counts[i]}
                    </span>)}</div>}
                  <p className="world-storage-note">{t("First real blocker at each visible seed. Ready only allows an attempt. Parked seeds have no marker.","每粒可见草籽只标第一项实际阻碍。「可尝试」不等于会发芽。同床暂存的草籽不标。")}</p>
                </>}
            </> : m ? <><strong>{t(m.en,m.zh)}</strong> · {s?.id===m.id?(s.count?s.min+"–"+s.max+m.unit+" · "+t("Interval","间隔")+" "+s.step:t("No applicable cells","无适用区域")):t("Reading…","读取中…")}</> : t("No layer displayed","未显示图层")}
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
          <div className="ecology-controls ecology-day-controls">
            {oneDayTarget===null ?
              <button type="button" className="ecology-run-day" disabled={!paused} onClick={()=>{startOneDay();this.refresh();}}>
                {t("Run one simulation day","运行一个模拟日")}
              </button> :
              <button type="button" className="ecology-cancel-day" onClick={()=>{cancelOneDay();this.refresh();}}>
                {t("Cancel and pause","取消并暂停")}
              </button>}
            {oneDayTarget!==null && <span role="status" data-one-day-target={oneDayTarget}>
              {paused?t("Paused; still set to stop at step ","已暂停；继续后将在步数 "):t("Pauses automatically at step ","将在步数 ")}
              {oneDayTarget}{language==="zh"?" 自动暂停。":"."}
            </span>}
            {oneDayTarget===null && oneDayResult && <span role="status" data-one-day-result={oneDayResult.result}>
              {oneDayResult.result==="reached"?t("Completed one simulation day at step ","已运行一个模拟日，暂停于步数 ")+oneDayResult.tick:
                oneDayResult.result==="range"?t("Not enough steps remain in this clock.","当前时钟剩余步数不足。"):
                t("One-day run cancelled.","已取消单日运行。")}
            </span>}
          </div>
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
          <div className="ecology-legend">{lines.map(l=><span key={l.i}><i style={{background:l.color}}/>{t(l.en,l.zh)}</span>)}</div>
          {graph(rows,t("Population trends","种群趋势"))}
          <button type="button" className="ecology-history-export" disabled={!rows.length} onClick={this.exportHistory}
            title={t("Download recorded samples only","仅导出已记录的观测采样")}>{t("Export CSV","导出 CSV")}</button>
          {this.renderBirths(t,c.ticks)}
          {this.renderNaturalArrivals(t,c.ticks)}
          {this.renderWaterFlow(t)}
          {this.renderSeedBirths(t,c.ticks)}
          {this.renderGerminations(t,c.ticks)}
          {this.renderDeaths(t,c.ticks)}
          {this.renderWater(t,c.ticks)}
          {this.renderMinerals(t,c.ticks)}
          {this.renderGrassMineralFlow(t)}
          {this.renderVegetation(t,c.ticks)}
          {this.renderGrassStages(t,c.ticks)}
          <p className="world-storage-note">{t("Population counts by simulation tick; up to "+MAX_SAMPLES+" saved samples (recent: dense; older: daily or weekly). Water and minerals include stored resources; classic reactions and editing can change totals. Seasons derive from the saved simulation clock. Humidity is the dampest air touching the ground; precipitation is the share of the cloud deck releasing water or snow.","按模拟时间步记录种群，最多保存"+MAX_SAMPLES+"个采样点，近期细记、较早按日或周保留。总水量、总养分含内部储备；经典物质反应及编辑可能改变总量。四季由已保存的模拟时钟推导。湿度取贴近地面最湿的一层空气，降水为正在释放雨或雪的云所占比例。")}</p>
        </>}
        </div>
      </section>;
  }
}
