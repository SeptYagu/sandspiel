//! Stock unmodified: observe successful old paid native mite broods only.
use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=28;
#[derive(Default)]
struct Census{on:bool,actual:u64,paid:u64,room:u64,rows:Vec<Row>,
    owners:BTreeSet<usize>,originals:BTreeSet<usize>,eligible_originals:BTreeSet<usize>}
#[derive(serde::Serialize)]
struct Row{
    tick:u32,parent:usize,child:usize,original:bool,source:usize,first:usize,second:usize,
    age_stamp:u16,unused_second_stamp:u16,parent_e:u8,parent_w:u8,parent_n:u8,
}
thread_local!{static OBS:RefCell<Census>=RefCell::new(Census::default());}
pub(crate) fn observing()->bool{OBS.with(|p|p.borrow().on)}
fn enable(on:bool){OBS.with(|p|*p.borrow_mut()=Census{on,..Census::default()});}
pub(crate) fn observe(u:&Universe,i:usize,j:usize,pre:Cell,second:Option<usize>){
    let z=u.life_trial.as_ref().unwrap();
    let parent=z.positions[i].unwrap();let child=z.positions[j].unwrap();
    let original=z.records[parent].parent.is_none()&&!z.records[parent].arrival;
    assert_eq!(z.records[parent].species,Mite);
    assert_eq!(z.records[child].species,Mite);
    assert_eq!(z.records[child].parent,Some(parent));
    assert_eq!(z.records[child].birth,u.simulation_ticks);
    assert_eq!(u.cells[j].species,Mite);assert_eq!(u.cells[j].ra,35);
    assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature));
    assert!(z.records[parent].finish.is_none());
    let (w,n)=(botany::water(pre.rb),botany::nutrient(pre.rb));
    assert!(w>=1&&n>=1&&pre.ra>=72);
    assert_eq!(u.cells[i].ra,pre.ra-36);
    assert_eq!(botany::nutrient(u.cells[i].rb),n-1);
    assert_eq!(botany::water(u.cells[i].rb),w-u8::from(w>=2));
    OBS.with(|p|{let mut a=p.borrow_mut();
        assert!(a.on);a.actual+=1;
        if let Some(k)=second{
            assert!(i!=k&&j!=k&&u.cells[k].species==Species::Empty&&z.positions[k].is_none());
            a.room+=1;
        }
        if w>=3&&n>=2{
            a.paid+=1;
            if let Some(k)=second {
                assert!(a.rows.len()<20000);
                a.owners.insert(parent);
                if original{a.eligible_originals.insert(parent);}
                a.rows.push(Row{tick:u.simulation_ticks,parent,child,original,source:i,first:j,second:k,
                  age_stamp:u.birth[i],unused_second_stamp:u.birth[k],parent_e:pre.ra,parent_w:w,parent_n:n});
            }
        }
        if original{a.originals.insert(child);}
    });
}
fn closed(u:&Universe)->[u32;2]{let a=u.ecology_stats();[a[25],a[26]]}
fn report(w:usize,h:usize)->Value{
    OBS.with(|p|{let a=p.borrow();json!({"enabled":a.on,"width":w,"height":h,"actualPaidStockBirths":a.actual,
      "actualExtraBudget":a.paid,"actualSecondSite":a.room,"both":a.rows.len(),"eligibleOriginalOwners":a.eligible_originals,
      "actualTrackedOriginalChildren":a.originals,"eligibleAllOwners":a.owners,"events":a.rows})})
}
fn fixture(seed:u32,mode:&str)->(Scenario,usize){
    use Species::*;
    let x=7;let y=7;let mut q=Scenario::new(17,13);
    q.soil(0,y+1,17,y+2,4,4);
    for x in 0..17{q.set(x,y+2,Wall);}
    for j in x-1..=x+1{q.set(j,y-1,Wall);}
    if mode=="room"{q.set(x+1,y,Stone);}
    let p=q.idx(x,y);
    q.set_with(x,y,Mite,96,botany::pack(if mode=="water"{2}else{3},if mode=="mineral"{1}else{2}));
    q.u.seed_initial_simulation(seed);
    q.u.restore_simulation_ticks(3*DAY);Trial::start(&mut q.u,false);
    lifecycle::born(&mut q.u,p);
    q.u.restore_simulation_ticks(3*DAY+2400+1104);
    (q,p)
}
#[test]
fn r110_actual_stock_clutch_exposure_guard(){
    let seed=(1..=256).find(|&s|{
        let(mut q,i)=fixture(s,"valid");enable(false);fauna::step(&mut q.u);
        q.u.animal_birth_observation()[2]==1&&q.u.cells[i].rb==botany::pack(2,1)
    }).unwrap();
    let mut v=Vec::new();
    for mode in ["valid","water","mineral","room"]{
        let(mut a,_)=fixture(seed,mode);let(mut b,_)=fixture(seed,mode);
        assert_eq!(actual_snapshot(&a.u),actual_snapshot(&b.u));let wn=closed(&a.u);
        enable(false);fauna::step(&mut a.u);
        enable(true);fauna::step(&mut b.u);
        assert_eq!(actual_snapshot(&a.u),actual_snapshot(&b.u));
        assert_eq!(closed(&a.u),wn);assert_eq!(closed(&b.u),wn);
        let t=b.u.life_trial.as_ref().unwrap();t.audit(&b.u);
        let r=report(b.w,b.h);
        assert_eq!(r["actualPaidStockBirths"],json!(1));assert_eq!(r["both"],json!(usize::from(mode=="valid")));
        assert_eq!(b.u.animal_birth_observation()[2],1);
        v.push(json!({"mode":mode,"wn":wn,"parity":true,"count":r}));
    }
    enable(false);
    println!("R110_GUARD {}",json!({"cases":v,"neverWritesSimulation":true,"newEcologyRule":false}));
}
fn actual_snapshot(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let b=serde_json::to_vec(&json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
          "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
          "bed":u.shared_bed_checkpoint(),"grass":u.grass_seed_birth_observation(),"birthAnimals":u.animal_birth_observation(),
          "deathAnimals":u.animal_death_observation(),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}
fn authored(case:&str)->Scenario{
   use Species::*;
   let (seed,day)=match case{
     "mites100-spring"=>(2966377101,4),"mites100-summer"=>(2169277127,14),
     "mites100-autumn"=>(164439811,24),"mites100-winter"=>(3703981171,33),_=>panic!("unknown authored case")
   };
   let mut a=Scenario::new(501,19);let y=9;
   a.u.test_shared_bed=true;a.u.seed_initial_simulation(seed);
   a.soil(0,y+1,501,18,4,crate::soil::INITIAL_FERTILITY);
   for x in 0..501{a.set(x,18,Wall);}
   for k in 0..100{
      let x=2+5*k;
      a.set_with(x,y,Mite,65,0); // existing ordinary painted mite reserves
      for dx in [1,2,3]{a.set_with(x+dx,y,Plant,55,botany::pack(2,1));}
   }
   a.u.restore_simulation_ticks(day*DAY);Trial::start(&mut a.u,false);
   for k in 0..100{let i=a.idx(2+5*k,y);lifecycle::born(&mut a.u,i);}
   assert_eq!(a.count(Mite),100);a
}
fn natural(case:&str)->Scenario{
   use Species::*;
   let d=PathBuf::from(env::var("R110_LAYOUT").unwrap());
   let m:Value=serde_json::from_slice(&fs::read(d.join("meta.json")).unwrap()).unwrap();
   assert_eq!(m["label"].as_str(),Some(case));
   let n=m["size"].as_u64().unwrap() as usize;
   let raw=fs::read(d.join("cells.bin")).unwrap();let heat=fs::read(d.join("heat.bin")).unwrap();
   assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
   use sha2::{Digest,Sha256};
   assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
   assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
   let mut q=Scenario::new(n,n);
   for (i,c) in raw.chunks_exact(4).enumerate() {
     let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown opening element")};
     q.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
     q.u.temperatures[i]=i16::from_le_bytes([heat[2*i],heat[2*i+1]]);
   }
   q.u.test_shared_bed=true;
   q.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
   q.u.restore_simulation_ticks(m["openingTicks"].as_u64().unwrap() as u32);
   assert_eq!(closed(&q.u),[m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32]);
   Trial::start(&mut q.u,false);
   assert_eq!(q.count(Mite),0);q
}
#[test]
#[ignore]
fn r110_stock_paid_clutch_exposure_case(){
   let k=env::var("R110_CASE").unwrap();let arm=env::var("R110_ARM").unwrap();
   assert!(matches!(arm.as_str(),"off"|"on"));
   let founders=k.starts_with("mites100-");let mut q=if founders{authored(&k)}else{natural(&k)};
   enable(arm=="on");
   let start=q.u.simulation_ticks;let wn=closed(&q.u);let mut days=Vec::new();
   for day in 0..=END{
     if day>0{q.run(DAY);}
     let u=&q.u;
     assert_eq!(closed(u),wn);
     let t=u.life_trial.as_ref().unwrap();
     t.audit(u);
     let count=|role|t.records.iter().filter(|a|a.species==role&&!a.arrival&&a.parent.is_some()).count();
     let stats=u.ecology_stats();
     days.push(json!({"d":day,"state":actual_snapshot(u),"newMite":count(Mite),"newGrassSeed":count(Seed),
        "grass":stats[Plant as usize],"fungi":stats[Fungus as usize],"mites":stats[Mite as usize],"wn":wn}));
   }
   let t=q.u.life_trial.as_ref().unwrap();
   let mut hits:BTreeMap<usize,Vec<(usize,u32)>>=t.records.iter().enumerate()
     .filter(|(_,r)|r.species==Mite&&!r.arrival&&r.parent.is_none() && r.birth==start)
     .map(|(i,_)|(i,Vec::new())).collect();
   assert_eq!(hits.len(),if founders{100}else{0});
   for (i,r) in t.records.iter().enumerate(){
        if r.species==Mite&&!r.arrival {
          if let Some(v)=r.parent.and_then(|j|hits.get_mut(&j)){v.push((i,r.birth));}
        }
   }
   let roster:Vec<_>=hits.iter().map(|(&i,v)| {
     let a=&t.records[i];let end=a.finish.expect("normal mite original lifespan ended");
     assert!(v.iter().all(|(_,birth)| (a.birth..=end.0).contains(birth)));
     json!({"owner":i,"trueBirthTick":a.birth,"end":end,"realDirectChildren":v})
   }).collect();
   fs::write(env::var("R110_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&report(q.w,q.h)).unwrap())).unwrap();
   println!("R110_CASE {}",json!({"case":k,"arm":arm,"originalNormal":!t.no_expiry,"days":days,"start":start,"initialWN":wn,"roster":roster}));
}
