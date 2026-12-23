use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};
#[derive(Default)]
struct Observe { deferred:Vec<Value> }
thread_local!{static MODEL:RefCell<Option<Observe>>=const {RefCell::new(None)};}
fn active(on:bool){MODEL.with(|m|*m.borrow_mut()=on.then(Observe::default));}
fn has_deferred()->bool{MODEL.with(|m|m.borrow().as_ref().is_some_and(|t|!t.deferred.is_empty()))}
fn take()->Option<Observe>{MODEL.with(|m|m.borrow_mut().take())}
pub(crate) fn defer_approved(u:&Universe,i:usize,j:usize)->bool{
 MODEL.with(|r|{
   let mut r=r.borrow_mut();let Some(r)=r.as_mut()else{return false;};
   let h=u.height as usize;
   if j!=i+1||j%h+1>=h||u.cells[i].species!=Species::Seed||u.cells[j].species!=Species::Organic||
      u.cells[j+1].species!=Species::Empty||u.temperatures[j]<=0{return false;}
   let c=u.cells[j];
   assert!(botany::water(c.ra)>0&&botany::nutrient(c.ra)>0);
   let seed=u.cells[i];
   if r.deferred.len()<512{
      r.deferred.push(json!({"tick":u.simulation_ticks,"seed":i,"stillTrueSeedOwner":u.life_trial.as_ref().and_then(|t|t.positions[i]),
         "realOrganic":j,"oldDescendTarget":j+1,"paidNothing":true,"seedReserve":seed.rb,"seedEnergy":seed.ra,
         "bedReserveBeforeDefer":c.ra,"bodyTemperature":u.temperatures[i],"bedTemperature":u.temperatures[j],
         "birthStamp":u.birth[i],"retainedOldRngDrawState":u.simulation_random_state()}));
   }
   true
 })
}
fn digest(u:&Universe)->String {
 let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
     "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
     "track":u.life_trial,"bed":u.shared_bed_checkpoint(),"waterFlow":u.water_flow_observation(),
     "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
     "grassBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
     "arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
#[test]
#[ignore]
fn r165_native_settled_seed_bed_guard(){
 let run=|case:u8,on:bool|{
   let mut s=Scenario::new(7,9);s.u.seed_initial_simulation(597483251);
   let (x,y)=(3,2);let g=s.idx(x,y);let bed=s.idx(x,y+1);let landing=s.idx(x,y+2);
   s.set_with(x,y,Species::Seed,30,0);
   if case==2{s.set_with(x,y+1,Species::Soil,5,4);}
   else{s.set_with(x,y+1,Species::Organic,botany::pack(if case==4{0}else{6},5),0);}
   s.set(x,y+3,Species::Wall);
   if case==1{s.set(x,y+2,Species::Wall);}
   if case==3{s.set_with(x,y+2,Species::Fungus,67,botany::pack(1,1));}
   s.u.temperatures.fill(18);s.u.temperatures[g]=19;
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,g);
   let seed=s.u.life_trial.as_ref().unwrap().positions[g].unwrap();let original_birth=s.u.birth[g];
   let before=digest(&s.u);let reserves=s.u.ecology_stats()[25..=26].to_vec();
   let organic_initial=s.u.cells[bed];let original_seed=s.u.cells[g];let start=s.u.simulation_ticks;
   active(on);
   for _ in 0..64{
     s.u.simulation_ticks+=8;s.u.marks.clear();
     botany::step_cell(&mut s.u,x,y,100);
     if has_deferred()||s.u.cells[g].species!=Species::Seed{break;}
   }
   let first_rng=s.u.simulation_random_state();let first=s.u.simulation_ticks;
   let before_moved=s.u.cells[bed];let mut first_plant=s.u.life_trial.as_ref().unwrap().records.iter().position(|v|v.species==Species::Plant&&v.parent==Some(seed));
   let delayed=has_deferred();
   if case==0{
     assert_eq!(delayed,on);
     if on{
        assert_eq!(s.u.cells[g],original_seed);assert_eq!(before_moved,organic_initial);
        assert_eq!(s.u.birth[g],original_birth);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[g],Some(seed));
        assert_eq!(s.u.temperatures[g],19);assert!(first_plant.is_none());
     } else {
        assert_eq!(s.u.cells[g].species,Species::Plant);
        assert_eq!((botany::water(before_moved.ra),botany::nutrient(before_moved.ra)),(5,4));
        assert!(first_plant.is_some());
     }
     s.u.simulation_ticks+=8;s.u.marks.clear();
     crate::species::update_organic(before_moved,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
     let after=s.u.cells[landing];
     assert_eq!((after.species,after.ra,after.rb),(Species::Organic,before_moved.ra,before_moved.rb));
     assert_eq!(s.u.cells[bed].species,Species::Empty);
     if on {
        let grain=s.u.cells[g];
        crate::species::update_seed(grain,crate::SandApi{x:x as i32,y:y as i32,universe:&mut s.u});
        assert_eq!(s.u.cells[g].species,Species::Empty);
        assert_eq!(s.u.cells[bed].species,Species::Seed);
        assert_eq!(s.u.temperatures[bed],19);
        assert_eq!(s.u.birth[bed],original_birth);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[bed],Some(seed));
        for _ in 0..64{
          s.u.simulation_ticks+=8;s.u.marks.clear();
          if s.u.cells[bed].species!=Species::Seed{break;}
          botany::step_cell(&mut s.u,x,y+1,100);
        }
        assert_eq!(s.u.cells[bed].species,Species::Plant);
        let j=s.u.life_trial.as_ref().unwrap().positions[bed].unwrap();
        assert_ne!(j,seed);assert_eq!(s.u.life_trial.as_ref().unwrap().records[j].parent,Some(seed));
        first_plant=Some(j);
        let q=s.u.cells[landing];assert_eq!((botany::water(q.ra),botany::nutrient(q.ra)),(5,4));
     }
     botany::transport(&mut s.u);
     s.run(lifecycle::TICKS_PER_PHASE+8);
   }
   let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
   assert_eq!(&s.u.ecology_stats()[25..=26],reserves.as_slice());
   let p=first_plant.map(|j|{
      let r=&tr.records[j];
      json!({"id":j,"parent":r.parent,"birth":r.birth,"end":r.finish.map(|(t,k)|(t,format!("{k:?}"))),
        "sameRootedVigor":if tr.positions[bed]==Some(j)&&r.finish.is_none()&&matches!(s.u.cells[landing].species,Species::Soil|Species::Organic){s.u.cells[bed].ra}else{0}})
   });
   let body=json!({"case":case,"pre":before,"state":digest(&s.u),"start":start,"firstRealDecision":first,"rngAfterFirstDecision":first_rng,"sampled":s.u.simulation_ticks,
      "actualSeedId":seed,"actualDeferred":delayed,"actualSeedTerminal":tr.records[seed].finish.map(|(a,b)|(a,format!("{b:?}"))),
      "actualPlant":p,"ledger":reserves});
   (body,take())
 };
 let mut cases=Vec::new();
 for case in 0..=4{
   let(a,trace)=run(case,true);let(b,off)=run(case,false);assert!(off.is_none());
   let trace=trace.unwrap();
   assert_eq!(a["pre"],b["pre"]);assert_eq!(a["ledger"],b["ledger"]);
   assert_eq!(a["firstRealDecision"],b["firstRealDecision"]);
   assert_eq!(a["rngAfterFirstDecision"],b["rngAfterFirstDecision"]);
   if case==0{
      assert_eq!(trace.deferred.len(),1);assert_eq!(trace.deferred[0]["stillTrueSeedOwner"],a["actualSeedId"]);
      assert_eq!(b["actualPlant"]["end"][1],json!("Detached"));
      assert!(a["actualPlant"]["end"].is_null());assert!(a["actualPlant"]["sameRootedVigor"].as_u64().unwrap()>=46);
      assert!(a["sampled"].as_u64().unwrap()-a["actualPlant"]["birth"].as_u64().unwrap()>=lifecycle::TICKS_PER_PHASE as u64);
      assert!(a["actualPlant"]["birth"].as_u64().unwrap()>b["actualPlant"]["birth"].as_u64().unwrap());
   }else{
      assert_eq!(a,b);assert!(trace.deferred.is_empty());
   }
   cases.push(json!({"control":b,"selected":a,"actualDefers":trace.deferred}));
 }
 let out=json!({"native":true,"guardOnly":true,"cases":cases});
 fs::write(env::var("R165_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
