use super::*;
use crate::{SandApi,scenarios::Scenario};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;

pub(crate) struct Sight{
    tick:u32, src:usize,dst:usize, depth:usize,water:u8,mineral:u8,heat:i16,
    rooted_id:Option<usize>,shoot:Option<usize>,root_has_neighbour_footing:bool,
    second_physical_substrate:bool,anchors_when_excluding_old_soil:Option<u32>,
}
#[derive(Default)]
struct Trace {
    actual:u64,merely_bare:u64,above_plant:u64,rooted_rows:Vec<Sight>,
}
thread_local!{static ACTIVE:RefCell<Option<Trace>>=const{RefCell::new(None)};}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn structural_alternatives(u:&Universe,start:usize,except:usize)->u32{
    let len=u.cells.len();let h=u.height as usize;
    let mut seen=BTreeSet::new();let mut grounded=BTreeSet::new();let mut q=VecDeque::from([start]);
    seen.insert(start);
    while let Some(i)=q.pop_front(){
        let n=faces(i,h,len);
        for j in n[..3].iter().flatten().copied(){
            if j!=except&&matches!(u.cells[j].species,Species::Soil|Species::Organic){grounded.insert(j);}
        }
        for j in n.iter().flatten().copied(){
            if u.cells[j].species==Species::Plant&&seen.insert(j){q.push_back(j);}
        }
    }
    grounded.len() as u32
}
pub(crate) fn before(u:&Universe,x:usize,y:usize)->Option<Sight>{
    if !ACTIVE.with(|v|v.borrow().is_some()){return None;}
    let h=u.height as usize;let n=u.cells.len();
    let src=x*h+y;let dst=src+1;assert!(y+1<h);
    assert_eq!(u.cells[src].species,Species::Soil);assert_eq!(u.cells[dst].species,Species::Water);
    let shoot=src.checked_sub(1).filter(|&i|y>0&&u.cells[i].species==Species::Plant);
    let rooted_id=shoot.and_then(|i|u.life_trial.as_ref()?.positions[i]);
    let sides=faces(src,h,n);
    let side=sides[1..3].iter().flatten().copied()
       .filter(|&i|u.cells[i].species==Species::Soil&&u.temperatures[i]>0).collect::<Vec<_>>();
    let second=side.iter().any(|&i|u.cells[i+1].species==Species::Soil&&u.temperatures[i+1]>0);
    Some(Sight{tick:u.simulation_ticks,src,dst,depth:y,water:u.cells[src].rb,mineral:u.cells[src].ra,
      heat:u.temperatures[src],rooted_id,shoot,root_has_neighbour_footing:!side.is_empty(),
      second_physical_substrate:second,anchors_when_excluding_old_soil:shoot.map(|p|structural_alternatives(u,p,src))})
}
pub(crate) fn after(u:&Universe,z:Sight){
    assert_eq!(u.simulation_ticks,z.tick);
    assert_eq!(u.cells[z.src].species,Species::Water);assert_eq!(u.cells[z.dst].species,Species::Soil);
    assert_eq!((u.cells[z.dst].ra,u.cells[z.dst].rb,u.temperatures[z.dst]),(z.mineral,z.water,z.heat));
    ACTIVE.with(|x|{
        let mut x=x.borrow_mut();let a=x.as_mut().unwrap();a.actual+=1;
        if z.shoot.is_none(){a.merely_bare+=1;}else{
            a.above_plant+=1;assert!(z.rooted_id.is_some());a.rooted_rows.push(z);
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
fn read_stock(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R144_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));let n=m["n"].as_u64().unwrap() as usize;
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("stock cells")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let q=s.u.ecology_stats();
    assert_eq!([q[25],q[26],q[Seed as usize],q[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m)
}
fn trace_result(u:&Universe,mut tr:Trace)->serde_json::Value{
    let l=u.life_trial.as_ref().unwrap();
    let mut rows=Vec::new();
    for e in tr.rooted_rows.drain(..){
        let id=e.rooted_id.unwrap();let r=&l.records[id];assert_eq!(r.species,Species::Plant);
        assert!(r.birth<=e.tick);
        let finished=r.finish;
        let nearby_finish=finished.filter(|(t,z)|e.tick<=*t&&*t-e.tick<=8&&*z==Outcome::Detached);
        let generation0=r.parent.is_some_and(|p|{
            let a=&l.records[p];a.species==Species::Seed&&a.parent.is_none()&&!a.arrival
        });
        rows.push(json!({"tick":e.tick,"from":e.src,"to":e.dst,"depth":e.depth,"owner":id,
            "shoot":e.shoot.unwrap(),"realSoil":[e.mineral,e.water,e.heat],"rootedPlantBirth":r.birth,
            "sameOpeningSeedFamily":generation0,"sideSoil":e.root_has_neighbour_footing,
            "sideOverSoil":e.second_physical_substrate,"structuralAlternatives":e.anchors_when_excluding_old_soil,
            "actualOwnerFinish":finished,"sameOwnerNativeDetachedWithin8":nearby_finish}));
    }
    assert_eq!(tr.actual,tr.merely_bare+tr.above_plant);
    assert_eq!(tr.above_plant,rows.len() as u64);
    json!({"allTrueSwaps":tr.actual,"bareAbove":tr.merely_bare,"abovePlant":tr.above_plant,"events":rows})
}
fn set(on:bool){ACTIVE.with(|v|*v.borrow_mut()=on.then(Trace::default));}
fn finish()->Option<Trace>{ACTIVE.with(|v|v.borrow_mut().take())}
#[test]
#[ignore]
fn r144_natural_actual_soil_water_movement(){
    let case=env::var("R144_CASE").unwrap();let arm=env::var("R144_ARM").unwrap();
    assert!(matches!(arm.as_str(),"on"|"off"));
    let (mut s,o)=read_stock(&case);let init=s.u.simulation_ticks;let ledger=s.u.ecology_stats()[25..=26].to_vec();
    set(arm=="on");let mut points=Vec::new();
    for day in 0..=END{
        if day>0{s.run(DAY);}
        let u=&s.u;let r=u.life_trial.as_ref().unwrap();r.audit(u);
        assert_eq!(u.simulation_ticks,init+day*DAY);assert!(!r.no_expiry);
        assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
        points.push((u.simulation_ticks,digest(u),u.simulation_random_state(),ledger.clone()));
    }
    let x=finish().map(|q|trace_result(&s.u,q));
    let out=json!({"case":case,"arm":arm,"opening":o,"normalAge":true,"checkpoints":points,"nativeObserver":x});
    fs::write(env::var("R144_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
fn isolated(bare:bool,other:bool)->serde_json::Value{
    use Species::*;
    let mut s=Scenario::new(8,10);
    s.set_with(3,4,Soil,5,3);s.set_with(3,5,Water,110,0);
    s.set_with(2,4,Soil,4,4);s.set_with(2,5,Soil,3,2);
    if !bare{s.set_with(3,3,Plant,53,crate::botany::pack(2,1));}
    if other{s.set_with(2,3,Soil,2,1);}
    s.u.temperatures.fill(15);let i=s.idx(3,4);let j=s.idx(3,5);s.u.temperatures[j]=8;
    Trial::start(&mut s.u,false);let before=s.u.ecology_stats()[25..=26].to_vec();
    if !bare {let k=s.idx(3,3);lifecycle::born(&mut s.u,k);}
    set(true);
    let c=s.u.cells[i];
    crate::species::update_soil(c,SandApi{x:3,y:4,universe:&mut s.u});
    assert_eq!(s.u.cells[i].species,Water);assert_eq!(s.u.cells[j].species,Soil);
    assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb,s.u.temperatures[j]),(5,3,15));
    assert_eq!(s.u.temperatures[i],8);
    crate::botany::transport(&mut s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
    let q=trace_result(&s.u,finish().unwrap());
    assert_eq!(q["allTrueSwaps"],1);
    if bare {assert_eq!(q["bareAbove"],1);}
    else{
        let event=&q["events"][0];assert_eq!(event["sideOverSoil"],true);
        if other{
            assert_ne!(event["structuralAlternatives"],0);
            assert!(event["sameOwnerNativeDetachedWithin8"].is_null());
        }else{
            assert_eq!(event["structuralAlternatives"],0);
            assert_eq!(event["sameOwnerNativeDetachedWithin8"][1],"Detached");
        }
    }
    json!({"bare":bare,"alternativeRoot":other,"exactWN":before,"native":q})
}
#[test]
#[ignore]
fn r144_committed_stock_soil_water_swap_guard(){
    let out=json!({"nativeLiveLastSupport":isolated(false,false),"nativeAlternativeStillAttached":isolated(false,true),
        "nativeBareSwap":isolated(true,false),"noPhysicsChange":true});
    fs::write(env::var("R144_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
