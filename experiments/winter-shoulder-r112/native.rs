use super::*;
use crate::climate::{ambient_at_time,Season,daylight,day_of_year,YEAR_TICKS};
use serde_json::{json,Value};
use std::cell::{Cell as Flag,RefCell};
use std::collections::{BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};
thread_local!{
    static ENABLED:Flag<bool>=Flag::new(false);
    static MEALS:RefCell<Option<[u32;6]>>=RefCell::new(None);
}
const DAY:u32=crate::climate::DAY_TICKS;
const BEGIN:u32=30*DAY-DAY/2;
const SPRING:u32=40*DAY-DAY/2;
const END:u32=43;
pub(crate) fn enabled()->bool{ENABLED.with(Flag::get)}
fn enable(on:bool){ENABLED.with(|p|p.set(on));}
pub(crate) fn meal(u:&Universe,a:Species,b:Species){
  let index=match (a,b) {
      (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,Species::TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,
      _=>return
  };
  let _=u;MEALS.with(|p|{if let Some(m)=p.borrow_mut().as_mut(){m[index]+=1;}});
}
fn closed(u:&Universe)->[u32;2]{let a=u.ecology_stats();[a[25],a[26]]}
fn snapshots(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let p=serde_json::to_vec(&json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,
      "burn":u.burns,"time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "bed":u.shared_bed_checkpoint(),"life":u.life_trial,"birthsM":u.animal_birth_observation(),
      "birthsG":u.grass_seed_birth_observation(),"deathM":u.animal_death_observation()})).unwrap();
    format!("{:x}",Sha256::digest(p))
}
fn chamber(tick:u32,phase:Species)->Scenario{
   use Species::*;
   let mut a=Scenario::new(24,20);a.u.seed_initial_simulation(15638);
   // Real fixture pool: wet soil underneath, inert side constraints, liquid Water or ordinary Ice.
   a.soil(0,15,24,19,6,4);
   for x in 0..24{a.set(x,19,Wall);}
   for x in [4,19]{for y in 11..15{a.set(x,y,Wall);}}
   for x in 5..19{for y in 12..15{a.set(x,y,phase);}}
   for x in [1,22]{a.set_with(x,14,Plant,55,botany::pack(2,1));}
   a.u.restore_simulation_ticks(tick);
   Trial::start(&mut a.u,false);
   for x in [1,22] {let i=a.idx(x,14);lifecycle::born(&mut a.u,i);}
   a
}
fn micro_records(tick:u32,kind:Species,horizon:u32)->Value{
    use Species::*;
    let mut a=chamber(tick,kind);let mut b=chamber(tick,kind);let wn=closed(&a.u);
    assert_eq!(snapshots(&a.u),snapshots(&b.u));
    let r=a.idx(1,14);let mut obs=Vec::new();
    for (arm,scene) in [(false,&mut a),(true,&mut b)] {
       enable(arm);let mut h=Vec::new();
       let mut high_ice=scene.count(Ice);
       let mut high_liquid=scene.count(Water);
       for t in 1..=horizon {
          scene.u.tick();
          if t%160==0 {
             assert_eq!(closed(&scene.u),wn);
             h.push(scene.u.temperatures[r]);
             high_ice=high_ice.max(scene.count(Ice));high_liquid=high_liquid.max(scene.count(Water));
          }
       }
       scene.u.life_trial.as_ref().unwrap().audit(&scene.u);
       assert_eq!(closed(&scene.u),wn);
       obs.push(json!({"state":snapshots(&scene.u),"rootTemperature":h,"mostIce":high_ice,
            "mostLiquid":high_liquid,"actualSnow":scene.u.climate.snow,"wn":wn}));
    }
    json!(obs)
}
#[test]
fn r112_winter_forcing_and_ice_guard(){
    use Species::*;
    let samples:Vec<u32>=(0..=YEAR_TICKS*2).step_by(120).collect();
    let read=|times:&[u32]|times.iter().map(|&t|ambient_at_time(13,20,t)).collect::<Vec<_>>();
    enable(false);let x=read(&samples);
    enable(true);let y=read(&samples);
    let mut edges=0;let mut central=0;
    for (k,&t) in samples.iter().enumerate(){
        let season=crate::climate::season_at(t);
        let z=if t>=BEGIN{(t-BEGIN)%(40*DAY)}else{u32::MAX};
        if season!=Season::Winter || (2*DAY..8*DAY).contains(&z) {
            assert_eq!(x[k],y[k]);if season==Season::Winter{central+=1;}
        }else{assert!((0..=12).contains(&(y[k]-x[k])));edges+=u32::from(y[k]>x[k]);}
        assert!(daylight(t)<=100&&day_of_year(t)<40);
    }
    assert!(edges>500&&central>800);
    let winter= micro_records(BEGIN+4*DAY,Water,4800);
    assert_eq!(winter[0],winter[1]);
    assert!(winter[0]["mostIce"].as_u64().unwrap()>0);
    let spring=micro_records(SPRING,Ice,9600);
    assert_eq!(spring[0],spring[1]);
    assert!(spring[0]["mostLiquid"].as_u64().unwrap()>0);
    let entering=micro_records(BEGIN,Water,4800);
    assert_ne!(entering[0]["state"],entering[1]["state"]);
    let m=|v:&Value|v["rootTemperature"].as_array().unwrap().iter().map(|x|x.as_i64().unwrap()).sum::<i64>();
    assert!(m(&entering[1])>m(&entering[0]));
    enable(false);
    println!("R112_GUARD {}",json!({"positiveActualWarmerRoot":true,"stockOutsideAndMidwinterExact":true,
        "frozenSamples":central,"changedEdgeSamples":edges,"entering":entering,"ice":winter,"thaw":spring,
        "noNewWaterOrMineral":true,"notEcologyOrRelease":true}));
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn root_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut planted=BTreeSet::new();let mut edible=BTreeSet::new();let mut count=0;
    while let Some(i)=q.pop_front(){
        let owner=t.positions[i].expect("same rooted tissue");planted.insert(owner);
        let n=faces(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            edible.insert(owner);count+=1;
        }
        for j in n.iter().flatten().copied(){
            if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
        }
    }
    (planted,edible,count)
}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{
          "f0-autumn"=>(3938719649,24,true),"f0-winter-edge"=>(2584475077,30,true),
          _=>panic!("unexpected founding case")
        };
        let mut s=Scenario::new(301,17);let y=9;
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.soil(0,y+1,301,16,4,crate::soil::INITIAL_FERTILITY);
        for x in 0..301{s.set(x,16,Wall);}
        for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
        if web {
            for patch in 0..10{
                let x=3+30*patch;s.set(x,y,Wood);
                s.set_with(x+6,y,Organic,botany::pack(2,4),0);
                s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
            }
            for x in [35,185]{s.set(x,y-1,Predator);}
        }
        s.u.restore_simulation_ticks(season*DAY);Trial::start(&mut s.u,false);
        for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let dir=PathBuf::from(env::var("R112_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"].as_str(),Some(label));
        let n=m["size"].as_u64().unwrap() as usize;
        let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
        assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
        use sha2::{Digest,Sha256};
        assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
        assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
        let mut s=Scenario::new(n,n);
        for (i,c) in raw.chunks_exact(4).enumerate(){
            let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown pinned opening material")};
            s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
            s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
        }
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
        s.u.restore_simulation_ticks((m["absoluteDay"].as_u64().unwrap() as u32)*DAY);
        let stats=s.u.ecology_stats();
        assert_eq!((stats[25],stats[26],stats[Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
        Trial::start(&mut s.u,false);
        (s,false)
    }
}

fn seed_from_real_producer(t:&Trial,id:usize,controlled:bool)->bool{
   let s=&t.records[id];
   if s.species!=Seed||s.arrival{return false;}
   let Some(k)=s.parent else{return false;};
   let p=&t.records[k];p.species==Plant&&!p.arrival&&(!controlled||p.parent.is_none())
}
#[test]
#[ignore]
fn r112_winter_shoulder_field_case(){
    use Species::*;
    let label=env::var("R112_CASE").unwrap();let mode=env::var("R112_ARM").unwrap();
    assert!(matches!(mode.as_str(),"stock"|"shoulder"));
    let (mut q,f0)=open(&label);let start=q.u.simulation_ticks;let wn=closed(&q.u);
    enable(mode=="shoulder");MEALS.with(|p|*p.borrow_mut()=Some([0;6]));
    let roster:BTreeSet<_>=q.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter(|(_,r)|r.species==Plant&&r.birth==start&&r.parent.is_none()&&!r.arrival).map(|(i,_)|i).collect();
    assert_eq!(roster.len(),if f0{100}else{0});
    let mut days=Vec::new();
    let mut recorded=BTreeSet::<usize>::new();
    let mut ripe=BTreeSet::<usize>::new();
    let mut typed=Vec::new();
    let mut durable=Vec::new();
    for d in 0..=END {
       if d>0{q.run(DAY);}
       let (beds,food,foliage)=root_food(&q);
       let u=&q.u;
       let t=u.life_trial.as_ref().unwrap();assert_eq!(closed(u),wn);t.audit(u);
       for (j,a) in t.records.iter().enumerate(){
          if a.species!=Plant||a.arrival||a.birth<start||a.birth>start+36*DAY
             || !(7*DAY..8*DAY).contains(&(u.simulation_ticks-a.birth)){continue;}
          if !a.parent.is_some_and(|p|seed_from_real_producer(t,p,f0)){continue;}
          let edible=food.contains(&j);
          if beds.contains(&j){
            assert!(recorded.insert(j));
            durable.push(json!([j,a.parent.unwrap(),a.birth,u.simulation_ticks,edible]));
          }
          if edible{assert!(ripe.insert(j));}
       }
       let count=|s|u.ecology_stats()[s as usize];
       let new=t.records.iter().enumerate().filter(|(j,s)|s.birth<=start+36*DAY&&seed_from_real_producer(t,*j,f0)).count();
       let brood=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some()).count();
       let sample=MEALS.with(|p|p.borrow().as_ref().copied().unwrap());
       typed.push(sample);
       days.push(json!({"d":d,"tick":u.simulation_ticks,"state":snapshots(u),"wn":wn,
          "seed":new,"rooted7":recorded.len(),"edible7":ripe.len(),"foliage":foliage,"plant":count(Plant),"fungus":count(Fungus),
          "mites":count(Mite),"brood":brood,"predator":count(Predator),"liquid":count(Water),"ice":count(Ice),
          "precipitation":u.climate.precipitation,"snow":u.climate.snow}));
    }
    let tr=q.u.life_trial.as_ref().unwrap();
    let parents:Vec<_>=roster.iter().map(|&id| {
       let r=&tr.records[id];let end=r.finish.expect("normal initial grass cohort completed");
       assert!(end.0<=start+36*DAY);
       let direct=tr.records.iter().filter(|a|a.species==Seed&&!a.arrival&&a.parent==Some(id)&&a.birth<=end.0).count();
       json!([id,end,direct])
    }).collect();
    let total_m=MEALS.with(|p|p.borrow_mut().take().unwrap());
    assert_eq!(typed[END as usize],total_m);
    let out=json!({"label":label,"arm":mode,"initialSize":roster.len(),"initialTick":start,
       "normalAge":!tr.no_expiry,"parents":parents,"initialWN":wn,"days":days,"realMeals":typed,"durable":durable});
    fs::write(env::var("R112_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&out).unwrap())).unwrap();
    println!("R112_CASE {}",json!({"case":label,"arm":mode,"initialSize":roster.len(),"finalDigest":snapshots(&q.u)}));
    enable(false);
}
