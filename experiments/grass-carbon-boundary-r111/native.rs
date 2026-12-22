//! Stock-only immutable accounting of actual horizontal sharing between live plants.
use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=super::super::climate::DAY_TICKS;
const END:u32=18;
const MARK:u8=77;
#[derive(Default)]
struct Meter {
    on:bool, footing:Vec<bool>, tallies:[u64;5], energy:[u64;5], pass:BTreeMap<usize,Event>,
    confirmed:u64, actualDays:BTreeSet<u32>, donors:BTreeSet<usize>, initialDonors:BTreeSet<usize>, examples:Vec<Event>,
}
#[derive(serde::Serialize,Clone)]
struct Event {
    tick:u32, source:usize, recipient:usize, owner:usize, other:usize, stamp:u16, other_stamp:u16,
    before:u8, paid:u8, after:u8, end:u8, initial:bool,
}
thread_local!{static M:RefCell<Meter>=RefCell::new(Meter::default());}
pub(crate) fn on()->bool{M.with(|p|p.borrow().on)}
fn enable(on:bool){M.with(|p|*p.borrow_mut()=Meter{on,..Meter::default()});}
pub(crate) fn begin(u:&Universe,plants:&[usize]){
    let tr=u.life_trial.as_ref().unwrap();
    let h=u.height as usize;let n=tr.records.len();
    M.with(|p|{let mut m=p.borrow_mut();
        assert!(m.on&&m.pass.is_empty());
        m.footing.resize(n,false);m.footing.fill(false);
        for &i in plants {
            if u.cells[i].species!=Plant||i%h+1==h {continue;}
            // Strict own tissue above actual warm Soil, not the neighbour's rooted component.
            if u.cells[i+1].species!=Species::Soil||u.temperatures[i+1]<=0{continue;}
            m.footing[tr.positions[i].unwrap()]=true;
        }
    });
}
pub(crate) fn transfer(u:&Universe,i:usize,j:usize,e:u8){
    let tr=u.life_trial.as_ref().unwrap();
    let (a,b)=(tr.positions[i].unwrap(),tr.positions[j].unwrap());
    let (s,t)=(u.birth[i],u.birth[j]);
    assert!(e>0 && (i.abs_diff(j)==u.height as usize) && u.cells[i].species==Plant && u.cells[j].species==Plant);
    M.with(|p|{let mut m=p.borrow_mut();
      m.tallies[0]+=1;m.energy[0]+=u64::from(e);
      if a==b {return;}
      m.tallies[1]+=1;m.energy[1]+=u64::from(e);
      if s==0||t==0||s==t {return;}
      m.tallies[2]+=1;m.energy[2]+=u64::from(e);
      if !m.footing[a]||!m.footing[b] {return;}
      m.tallies[3]+=1;m.energy[3]+=u64::from(e);
      let after=u.cells[i].ra;let before=after+e;
      if after>=MARK||before<MARK||!matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature|lifecycle::Stage::Old) {return;}
      m.tallies[4]+=1;m.energy[4]+=u64::from(e);
      let q=Event{tick:u.simulation_ticks,source:i,recipient:j,owner:a,other:b,stamp:s,other_stamp:t,
        before,paid:e,after,end:0,initial:tr.records[a].parent.is_none()&&!tr.records[a].arrival};
      m.pass.entry(i).or_insert(q);
    });
}
fn opens(u:&Universe,i:usize)->bool{
   let n=u.cells.len();let h=u.height as usize;
   [i.checked_sub(h),if i+h<n {Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
    .iter().flatten().any(|&j|u.cells[j].species==Species::Empty)
}
pub(crate) fn finish(u:&Universe){
    let tr=u.life_trial.as_ref().unwrap();
    M.with(|p|{let mut m=p.borrow_mut();
        for (i,mut q) in std::mem::take(&mut m.pass) {
            assert_eq!(tr.positions[i],Some(q.owner));
            assert_eq!(u.cells[i].species,Plant);
            q.end=u.cells[i].ra;
            if q.end>=MARK||!(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||
              botany::nutrient(u.cells[i].rb)==0||!opens(u,i){continue;}
            m.confirmed+=1;m.actualDays.insert(u.simulation_ticks/DAY);
            m.donors.insert(q.owner);
            if q.initial{m.initialDonors.insert(q.owner);}
            if m.examples.len()<64{m.examples.push(q);}
        }
    });
}
fn report(w:usize,h:usize)->Value{
   M.with(|p|{let z=p.borrow();json!({"enabled":z.on,"w":w,"h":h,"events":z.tallies,
     "energy":z.energy,"persist":z.confirmed,"days":z.actualDays,"owners":z.donors,
     "originalOwners":z.initialDonors,"witnesses":z.examples})})
}
fn closed(u:&Universe)->[u32;2]{let a=u.ecology_stats();[a[25],a[26]]}
fn snapshot(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let b=serde_json::to_vec(&json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "bed":u.shared_bed_checkpoint(),"age":u.life_trial.as_ref().unwrap(),"actualSeeds":u.grass_seed_birth_observation(),
      "faunaBirth":u.animal_birth_observation(),"faunaDeath":u.animal_death_observation()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}
fn guard_setup(mode:&str)->(Scenario,usize,usize){
   let mut s=Scenario::new(13,11);s.u.seed_initial_simulation(54201);
   let a=s.idx(5,5);let b=s.idx(6,5);let born=4*DAY;
   s.soil(0,6,13,8,4,4);for x in 0..13{s.set(x,8,Species::Wall);}
   if mode=="shared_root_only"{s.set(6,6,Species::Empty);s.set(6,7,Species::Wall);}
   s.set_with(5,5,Plant,84,botany::pack(2,2));s.u.restore_simulation_ticks(born);
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,a);
   s.u.restore_simulation_ticks(born+if matches!(mode,"same_stamp"|"same_owner"){0}else{1200});
   let t=s.u.simulation_ticks;
   if mode=="same_owner"{grow(&mut s.u,a,b,Plant,false);}
   else{s.u.life_trial.as_mut().unwrap().register(b,Plant,t,None);}
   s.set_with(6,5,Plant,36,botany::pack(2,2));lifecycle::born(&mut s.u,b);
   s.u.restore_simulation_ticks(born+7200);(s,a,b)
}
#[test]
fn r111_stock_carbon_boundary_guard(){
    let mut q=Vec::new();
    for mode in ["two_rooted_distinct","same_stamp","same_owner","shared_root_only"] {
        let (mut a,i,j)=guard_setup(mode);let (mut b,_,_)=guard_setup(mode);
        assert_eq!(snapshot(&a.u),snapshot(&b.u));let wn=closed(&a.u);
        enable(false);botany::transport(&mut a.u);
        enable(true);botany::transport(&mut b.u);
        assert_eq!(snapshot(&a.u),snapshot(&b.u));assert_eq!(closed(&a.u),wn);
        assert_eq!(closed(&b.u),wn);b.u.life_trial.as_ref().unwrap().audit(&b.u);
        assert_eq!([b.u.cells[i].ra,b.u.cells[j].ra],[72,48]);
        let r=report(b.w,b.h);assert_eq!(r["persist"],json!(usize::from(mode=="two_rooted_distinct")));
        q.push(json!({"mode":mode,"wn":wn,"same":true,"pairEnergy":[[84,36],[72,48]],"counts":r}));
    }
    enable(false);
    println!("R111_GUARD {}",json!({"rows":q,"noEcologyChange":true,"noAdditionalSeed":true}));
}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{
          "f0-spring"=>(3297596849,4,true),"f0-summer"=>(2754820073,14,true),
          "f0-autumn"=>(3938719631,24,true),"f0-winter"=>(2584475029,33,true),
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
        let dir=PathBuf::from(env::var("R111_LAYOUT").unwrap());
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

#[test]
#[ignore]
fn r111_stock_carbon_boundary_case(){
   let label=env::var("R111_CASE").unwrap();let arm=env::var("R111_ARM").unwrap();
   assert!(matches!(arm.as_str(),"off"|"on"));
   let (mut s,controlled)=open(&label);let wn=closed(&s.u);let start=s.u.simulation_ticks;
   assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
   enable(arm=="on");
   let mut days=Vec::new();
   for d in 0..=END{
        if d>0{s.run(DAY);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);assert_eq!(closed(u),wn);
        let seed=t.records.iter().filter(|a|a.species==Seed&&a.parent.is_some()&&!a.arrival).count();
        let original=t.records.iter().filter(|a|a.species==Plant&&a.parent.is_none()&&!a.arrival&&a.birth==start).count();
        let fol=u.ecology_stats()[Plant as usize];
        assert_eq!(original,if controlled{100}else{0});
        days.push(json!({"d":d,"samePhysical":snapshot(u),"wn":wn,"actualSeeds":seed,"grassTiles":fol,"original":original}));
   }
   fs::write(env::var("R111_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&report(s.w,s.h)).unwrap())).unwrap();
   println!("R111_CASE {}",json!({"case":label,"arm":arm,"start":start,"wn":wn,"normalAge":true,"days":days}));
}
