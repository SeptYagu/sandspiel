use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=21;

#[derive(Default,Serialize)]
struct Survey {
    // Delta +1, delta +3, already >=96 at the next soil pass.
    terminal:[u32;3], digest_to_threshold:u32, ambient_losing:[u32;2],
    arrivals:[u32;2], arrivals_near_recent_loss:[u32;2],
    districts:BTreeSet<(usize,usize)>, qualifying_sites:BTreeSet<usize>,
    // conversion tick, mineral-bearing source cell, actual susceptible
    // ground cells + stock route bits at this instant, not imagined births
    lost_events:Vec<(u32,usize,Vec<(usize,u8)>)>,
    #[serde(skip)] recent:BTreeMap<usize,u32>,
}
thread_local!{static OBS:RefCell<Option<Survey>>=const{RefCell::new(None)};}
fn idx(u:&Universe,x:i32,y:i32)->Option<usize>{
    if x>=0&&x<u.width&&y>=0&&y<u.height {Some(x as usize*u.height as usize+y as usize)}else{None}
}
fn nearby(u:&Universe,x:i32,y:i32,d:i32)->Vec<usize>{
    let mut cells=Vec::new();
    for dx in -d..=d{let r=d-dx.abs();for dy in -r..=r{
        if let Some(i)=idx(u,x+dx,y+dy){cells.push(i);}
    }}
    cells
}
fn can_lose(u:&Universe,ground:usize)->u8{
    use Species::*;
    let h=u.height as usize; let x=(ground/h) as i32; let y=(ground%h) as i32;
    if y==0||u.cells[ground-1].species!=Empty||!(5..=37).contains(&u.temperatures[ground-1])
       ||u.temperatures[ground]<=0{return 0;}
    let c=u.cells[ground];
    let (w,n)=match c.species{
        Soil=>(c.rb,c.ra),Organic=>(crate::botany::water(c.ra),crate::botany::nutrient(c.ra)),
        _=>return 0};
    if w==0||n==0{return 0;}
    for dx in -1..=1 {for dy in -2..=0{
        if let Some(i)=idx(u,x+dx,y+dy){
            if matches!(u.cells[i].species,Fire|Acid|Lava){return 0;}
        }
    }}
    let mut litter=0;let mut fungi=0;let mut seeds=0;let mut grasses=0;
    for i in nearby(u,x,y,4){
        let c=u.cells[i];match c.species{
          Organic if crate::botany::nutrient(c.ra)>0=>litter+=1,
          Plant if c.ra>=40=>grasses+=1,
          Fungus=>fungi+=1,Seed=>seeds+=1,_=>{},
        }
    }
    if litter!=3{return 0;}
    u8::from(n>1&&seeds==0&&grasses<4) | (u8::from(fungi<2)<<1)
}

pub(crate) fn terminal(u:&Universe,i:usize,before:u8){
    OBS.with(|slot|{
      let mut access=slot.borrow_mut(); let Some(v)=access.as_mut()else{return;};
      let delta=u.cells[i].rb.checked_sub(before).unwrap();
      let class=if before>=crate::soil::DECAY_DONE{assert!(delta<=3);2}
        else{match delta {1=>0,3=>1,_=>panic!("unclassified organic completion")}};
      v.terminal[class]+=1;
      if class!=0||crate::botany::nutrient(u.cells[i].ra)==0{return;}
      let h=u.height as usize;let x=i/h;let y=i%h;
      let sites:Vec<_>=nearby(u,x as i32,y as i32,4).into_iter().filter_map(|j|{
          let m=can_lose(u,j);if m==0{None}else{Some((j,m))}
      }).collect();
      if sites.is_empty(){return;}
      v.districts.insert((x/32,y/32));
      for &(j,_) in &sites{v.qualifying_sites.insert(j);v.recent.insert(j,u.simulation_ticks());}
      for t in 0..2{if sites.iter().any(|&(_,m)|m&(1<<t)!=0){v.ambient_losing[t]+=1;}}
      v.lost_events.push((u.simulation_ticks(),i,sites));
    });
}
pub(crate) fn actual_fungal_digest(prior:u8,next:u8){
    if prior>=crate::soil::DECAY_DONE||next<crate::soil::DECAY_DONE{return;}
    OBS.with(|slot|if let Some(v)=slot.borrow_mut().as_mut(){v.digest_to_threshold+=1;});
}
pub(crate) fn actual_paid_arrival(u:&Universe,ground:usize,s:Species){
    let t=match s{Species::Seed=>0,Species::Fungus=>1,_=>return};
    OBS.with(|slot|if let Some(v)=slot.borrow_mut().as_mut(){
        v.arrivals[t]+=1;
        let h=u.height as usize;
        let there=nearby(u,(ground/h) as i32,(ground%h) as i32,4);
        if there.iter().any(|j|v.recent.get(j).is_some_and(|&last|u.simulation_ticks()-last<=DAY)){
            v.arrivals_near_recent_loss[t]+=1;
        }
    });
}

fn digest(u:&Universe)->String{
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
      "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
      "grassBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
      "arrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn begin()->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R126_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    let b=fs::read(p.join("cells.bin")).unwrap();let heat=fs::read(p.join("heat.bin")).unwrap();
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial cell")};
        assert_eq!(c[3],0);
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let q=s.u.ecology_stats();
    assert_eq!([q[25],q[26],q[Seed as usize],q[Water as usize]].map(u64::from),
       ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    assert_eq!(q[Organic as usize],0);
    (s,m)
}

#[test]
#[ignore]
fn r126_ordinary_native_observer(){
    use Species::*;
    let on=match env::var("R126_ARM").unwrap().as_str(){"on"=>true,"off"=>false,_=>panic!("bad arm")};
    let (mut s,m)=begin();
    OBS.with(|slot|*slot.borrow_mut()=on.then(Survey::default));
    let tick0=s.u.simulation_ticks();let rr=s.u.simulation_random_state();
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let mut outputs=Vec::new();let mut last=0;
    for at in [0,4096].iter().copied().chain((1..=END).map(|x|x*DAY)){
       s.run(at-last);last=at;let u=&s.u;assert_eq!(u.simulation_ticks(),tick0+at);
       let q=u.ecology_stats();assert_eq!(&q[25..=26],budget.as_slice());
       let tracking=u.life_trial.as_ref().unwrap();assert!(!tracking.no_expiry);tracking.audit(u);
       let seed=tracking.records.iter().filter(|k| k.species==Seed&&!k.arrival
         && k.parent.is_some_and(|p|tracking.records[p].species==Plant)).count();
       outputs.push(json!({"relativeStep":at,"hash":digest(u),"ledger":budget,"stockArrivals":u.natural_colony_arrivals(),
           "realPlantDirectSeeds":seed,"fungi":q[Fungus as usize],"plants":q[Plant as usize],"organic":q[Organic as usize]}));
    }
    let observer=OBS.with(|slot|slot.borrow_mut().take());
    let result=json!({"opening":m,"rng0":rr,"normalAges":true,"candidateNone":true,"arm":if on{"on"}else{"off"},
       "out":outputs,"observer":observer});
    fs::write(env::var("R126_REPORT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}

fn bench_litter(dry:bool, n:u8, cover:bool, fungus:bool, threshold:u8)->Scenario{
    use Species::*;
    let mut s=Scenario::new(11,8);
    for x in 2..=8{s.set_with(x,6,Soil,0,0);}
    let use_x=if n==3{vec![4,5,6]}else{vec![5]};
    for x in use_x{
        s.set_with(x,4,Organic,crate::botany::pack(if dry{0}else{2},3),if x==5{threshold}else{0});
        if cover{s.set(x,3,Wall);}
    }
    if dry{s.set_with(5,5,Soil,0,1);}
    if fungus{s.set_with(5,5,Fungus,35,crate::botany::pack(1,0));}
    s.u.temperatures.fill(18);
    s.u.simulation_ticks=24;
    s
}

#[test]
#[ignore]
fn r126_actual_stock_attribution_guard(){
    use Species::*;
    let mut details=Vec::new();
    for (name,dry,n,covered,fungus,prior,expected,lose) in [
        ("actual-ambient",false,3,false,false,95,[1,0,0],true),
        ("not-enough-litter",false,1,false,false,95,[1,0,0],false),
        ("no-paid-moisture",true,3,false,false,95,[1,0,0],false),
        ("no-empty-air",false,3,true,false,95,[1,0,0],false),
        ("actual-adjacent-fungus",false,3,false,true,93,[0,1,0],false),
       ] {
      let mut s=bench_litter(dry,n,covered,fungus,prior);let i=s.idx(5,4);
      let budget=s.u.ecology_stats()[25..=26].to_vec();
      OBS.with(|slot|*slot.borrow_mut()=Some(Survey::default()));
      crate::soil::step_rows(&mut s.u,0..s.h);
      let v=OBS.with(|slot|slot.borrow_mut().take().unwrap());
      assert_eq!(s.u.cells[i].species,Soil,"{name}");
      assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice(),"{name}");
      assert_eq!(v.terminal,expected,"{name}");
      assert_eq!(!v.lost_events.is_empty(),lose,"{name}");
      details.push(json!({"name":name,"terminal":v.terminal,"loss":v.ambient_losing}));
    }
    let mut actuated=None;
    for seed in 0..64 {
      let mut s=bench_litter(false,3,false,true,93);let j=s.idx(5,4);
      // Install the initial seed on the true pre-step state, then restore tick.
      s.u.simulation_ticks=0;s.u.seed_initial_simulation(seed);s.u.simulation_ticks=24;
      OBS.with(|slot|*slot.borrow_mut()=Some(Survey::default()));
      crate::botany::step_cell(&mut s.u,5,5,200);
      if s.u.cells[j].species==Organic&&s.u.cells[j].rb==crate::soil::DECAY_DONE {
        let budget=s.u.ecology_stats()[25..=26].to_vec();
        crate::soil::step_rows(&mut s.u,0..s.h);
        let v=OBS.with(|slot|slot.borrow_mut().take().unwrap());
        assert_eq!(v.digest_to_threshold,1);assert_eq!(v.terminal,[0,0,1]);
        assert_eq!(s.u.cells[j].species,Soil);assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
        actuated=Some(seed);
        break;
      }
      OBS.with(|slot|*slot.borrow_mut()=None);
    }
    assert!(actuated.is_some(),"never exercised real stock digestive threshold");
    details.push(json!({"name":"actual-earlier-in-place-fungal-digestion","stockSeed":actuated,"terminal":[0,0,1]}));
    fs::write(env::var("R126_REPORT").unwrap(),serde_json::to_vec(&details).unwrap()).unwrap();
}
