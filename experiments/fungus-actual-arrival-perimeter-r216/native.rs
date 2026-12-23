use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::BTreeMap,env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=22;
const FOCUS:u32=21;
pub(crate) struct Window{
    pub(crate) originalFood:Vec<usize>,
    pub(crate) alt:Vec<(usize,Vec<usize>)>,
    pub(crate) before:Cell,
}
struct Arrival {
    at:u32,
    site:usize,
    bed:usize,
    window:Window,
    actualPaidAfter:[u8;2],
    meal:Option<(u32,usize,usize,u8)>,
}
#[derive(Default)]
struct Survey{
    at:BTreeMap<usize,Arrival>,
}
thread_local!{static TRACE:RefCell<Option<Survey>>=const{RefCell::new(None)};}
pub(crate) fn on()->bool{TRACE.with(|p|p.borrow().is_some())}
fn set_on(enabled:bool){TRACE.with(|p|*p.borrow_mut()=enabled.then(Survey::default));}
fn get()->Option<Survey>{TRACE.with(|p|p.borrow_mut().take())}
fn material(c:Cell)->[u8;2]{
    match c.species{
        Species::Soil=>[c.rb,c.ra],
        Species::Organic=>[botany::water(c.ra),botany::nutrient(c.ra)],
        _=>panic!("physical payer unsupported"),
    }
}
pub(crate) fn food_faces(u:&Universe,i:usize)->Vec<usize>{
    use Species::*;
    let h=u.height as usize;
    [i.checked_sub(h),i.checked_add(h).filter(|&j|j<u.cells.len()),
     if i%h!=0{Some(i-1)}else{None},if i%h+1<h{Some(i+1)}else{None}]
     .iter().flatten().copied().filter(|&j| {
        let c=u.cells[j];
        c.species==Wood||c.species==Organic&&u.temperatures[j]>0&&c.rb<crate::soil::DECAY_DONE
     }).collect()
}
pub(crate) fn arrived(u:&Universe,bed:usize,site:usize,w:Window){
    TRACE.with(|p|{
       let mut p=p.borrow_mut();let Some(s)=p.as_mut()else{return;};
       let t=u.life_trial.as_ref().expect("ordinary native trial");
       let id=t.positions[site].expect("real independently tracked fungal body");
       let r=&t.records[id];assert_eq!(r.species,Species::Fungus);
       assert!(r.arrival&&r.parent.is_none());
       let before=material(w.before);let after=material(u.cells[bed]);
       assert_eq!(before,[after[0]+1,after[1]+1]);
       assert_eq!(site+1,bed);assert_eq!(u.cells[site].species,Species::Fungus);
       assert!(s.at.insert(id,Arrival{at:u.simulation_ticks,site,bed,window:w,
          actualPaidAfter:after,meal:None}).is_none());
    });
}
pub(crate) fn paid(u:&Universe,i:usize,food:usize,kind:u8){
   TRACE.with(|p|{
      let mut p=p.borrow_mut();let Some(s)=p.as_mut()else{return;};
      let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].expect("actual live digesting fungus");
      if let Some(a)=s.at.get_mut(&id){
          assert!(u.simulation_ticks>=a.at&&kind<=1);
          a.meal.get_or_insert((u.simulation_ticks,i,food,kind));
      }
   });
}
fn seal(s:Survey,u:&Universe)->Vec<Value>{
    let t=u.life_trial.as_ref().unwrap();
    s.at.into_iter().map(|(id,r)| {
      let q=&t.records[id];assert!(q.arrival&&q.parent.is_none()&&q.species==Species::Fungus&&q.birth==r.at);
      json!({"id":id,"born":r.at,"site":r.site,"bed":r.bed,"originalFood":r.window.originalFood,
          "alternativeBedsAndIndependentFood":r.window.alt,"paidBefore":material(r.window.before),"paidAfter":r.actualPaidAfter,
          "firstRealMeal":r.meal,"terminal":q.finish.map(|(a,o)|(a,format!("{o:?}")))})
    }).collect()
}
fn full_field_state(u:&Universe)->String{
    let data=json!({"seedBirth":u.grass_seed_birth_observation(),"grassGermination":u.grass_germination_observation(),"physical":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "weather":u.weather_checkpoint(),"parked":u.shared_bed_checkpoint(),"rng":u.simulation_random_state(),
       "actualLineage":u.life_trial.as_ref().unwrap(),"waterFlow":u.water_flow_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation(),"trueAmbients":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}
fn open(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R216_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m)
}

#[test]
#[ignore]
fn r216_stock_placement_physical_guard(){
 use Species::*;
 let trial=|mode:u8,watch:bool|{
   let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(6102293);
   s.u.temperatures.fill(20);
   s.set_with(3,4,Soil,4,3);s.set_with(4,4,Soil,4,if mode==2{0}else{3});
   for (x,y) in [(2,6),(3,6),(4,6)]{s.set_with(x,y,Organic,botany::pack(2,4),1);}
   s.set(5,3,Wood);
   if mode==1{s.set(2,3,Wood);}
   if mode==3{s.set(4,3,Wall);}
   if mode==4{s.set(5,3,Empty);}
   if mode==5{s.set_with(3,4,Soil,4,0);}
   Trial::start(&mut s.u,false);s.u.restore_simulation_ticks(9600);
   s.u.start_grass_mineral_flow_observation();
   let m=s.u.ecology_stats()[25..=26].to_vec();
   set_on(watch);let i=s.idx(3,4);let site=i-1;
   let rng=s.u.simulation_random_state();
   crate::colonization::r216_test_original_establish(&mut s.u,i);
   assert_eq!(s.u.simulation_random_state(),rng);
   assert_eq!(s.u.cells[site].species,if mode==5{Empty}else{Fungus});
   if mode!=5{assert_eq!((s.u.cells[i].rb,s.u.cells[i].ra),(2,3));}
   if mode==1{
      for _ in 0..48{
         s.u.simulation_ticks+=8;s.u.marks.clear();
         botany::step_cell(&mut s.u,3,3,90);
         if s.u.cells[s.idx(2,3)].species!=Wood {break;}
      }
      assert_ne!(s.u.cells[s.idx(2,3)].species,Wood);
   }
   s.u.life_trial.as_ref().unwrap().audit(&s.u);
   assert_eq!(&s.u.ecology_stats()[25..=26],m.as_slice());
   (full_field_state(&s.u),get().map(|v|seal(v,&s.u)))
 };
 let mut rows=Vec::new();
 for mode in 0..6{
   let (a,x)=trial(mode,true);let(b,y)=trial(mode,false);
   assert_eq!(a,b);assert!(y.is_none());
   let x=x.unwrap();assert_eq!(x.len(),usize::from(mode!=5));
   if mode!=5{
      let r=&x[0];
      assert_eq!(!r["originalFood"].as_array().unwrap().is_empty(),mode==1);
      assert_eq!(!r["alternativeBedsAndIndependentFood"].as_array().unwrap().is_empty(),mode==0);
      assert_eq!(!r["firstRealMeal"].is_null(),mode==1);
   }
   rows.push(json!({"fixture":mode,"actual":x}));
 }
 let value=json!({"native":true,"unchanged":true,"matched":6,"rows":rows});
 fs::write(env::var("R216_RESULT").unwrap(),serde_json::to_vec(&value).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r216_stock_ordinary_entry_and_actual_meal(){
 let label=env::var("R216_CASE").unwrap();let arm=env::var("R216_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("wrong observe mode")};
 let (mut s,m)=open(&label);
 s.u.start_grass_mineral_flow_observation();set_on(on);
 let start=s.u.simulation_ticks;let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut checks=Vec::new();
 for i in 0..=END{
   if i>0{s.run(DAY);}
   let u=&s.u;u.life_trial.as_ref().unwrap().audit(u);
   assert!(!u.life_trial.as_ref().unwrap().no_expiry);
   assert_eq!(u.simulation_ticks,start+i*DAY);
   assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
   assert_eq!([u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()],
     [budget[0],budget[1]]);
   checks.push(json!([i,u.simulation_ticks,full_field_state(u),u.natural_colony_arrivals(),budget]));
 }
 let u=&s.u;
 let results=get().map(|v|seal(v,u));
 if let Some(x)=&results{
     assert_eq!(x.len(),u.natural_colony_arrivals()[3] as usize);
     let w=x.iter().filter(|j|j["born"].as_u64().unwrap()<=u64::from(start+FOCUS*DAY)).count();
     assert_eq!(w,checks[FOCUS as usize][3][3].as_u64().unwrap() as usize);
 }
 let out=json!({"case":label,"arm":arm,"normalAge":true,"opening":m,"checks":checks,"arrivals":results});
 fs::write(env::var("R216_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
