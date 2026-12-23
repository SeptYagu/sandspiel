use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};
#[derive(Default)]
struct Observe { moves:Vec<Value> }
thread_local!{static MODEL:RefCell<Option<Observe>>=const {RefCell::new(None)};}
fn active(on:bool){MODEL.with(|m|*m.borrow_mut()=on.then(Observe::default));}
fn take()->Option<Observe>{MODEL.with(|m|m.borrow_mut().take())}
pub(crate) struct Newborn {
 x:i32,y:i32, source:usize,bed:usize,destination:usize,body:Cell,anchor:Cell,
 birth:u16,body_heat:i16,litter_heat:i16,real_owner:Option<usize>,
}
pub(crate) fn prepare(u:&Universe,x:i32,y:i32,anchor:Cell)->Option<Newborn> {
 if !MODEL.with(|m|m.borrow().is_some())||y<=0||y+1>=u.height||x<0||x>=u.width{return None;}
 let h=u.height as usize;let bed=u.get_index(x,y);let source=bed-1;let destination=bed+1;
 let body=u.cells[source];
 if anchor.species!=Species::Organic||u.cells[bed]!=anchor||u.cells[destination].species!=Species::Empty
       ||body.species!=Species::Plant||u.temperatures[bed]<=0||!(-12..=55).contains(&u.temperatures[source]){return None;}
 let birth=u.birth[source];
 if birth==0||lifecycle::age(u.simulation_ticks,birth)!=0{return None;}
 let sides=[source.checked_sub(h),if x+1<u.width{Some(source+h)}else{None}];
 if sides.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Plant|Species::Soil|Species::Organic|Species::Fire|Species::Lava)){return None;}
 if y>1&&matches!(u.cells[source-1].species,Species::Plant|Species::Fire|Species::Lava){return None;}
 let body_heat=u.temperatures[source];let litter_heat=u.temperatures[bed];
 let real_owner=u.life_trial.as_ref().and_then(|t|t.positions[source]);
 Some(Newborn{x,y,source,bed,destination,body,anchor,birth,body_heat,litter_heat,real_owner})
}
pub(crate) fn commit(u:&mut Universe,v:Newborn){
 let a=u.cells[v.destination];
 if u.cells[v.bed].species!=Species::Empty
    ||(a.species,a.ra,a.rb,u.temperatures[v.destination])!=(v.anchor.species,v.anchor.ra,v.anchor.rb,v.litter_heat)
    ||u.cells[v.source]!=v.body||u.temperatures[v.source]!=v.body_heat||u.birth[v.source]!=v.birth{return;}
 let rng=u.simulation_random_state();
 crate::SandApi{x:v.x,y:v.y-1,universe:&mut *u}.move_to(0,1,v.body,false);
 let moved=u.cells[v.bed];let heat=u.temperatures[v.bed];let birth=u.birth[v.bed];
 let owner=u.life_trial.as_ref().and_then(|t|t.positions[v.bed]);
 assert_eq!((moved.species,moved.ra,moved.rb,heat,birth,owner),
        (v.body.species,v.body.ra,v.body.rb,v.body_heat,v.birth,v.real_owner));
 assert_eq!(u.cells[v.source].species,Species::Empty);
 assert_eq!(u.simulation_random_state(),rng);
 MODEL.with(|m|{
   let mut m=m.borrow_mut();let Some(m)=m.as_mut()else{return;};
   if m.moves.len()<512{
     m.moves.push(json!({"tick":u.simulation_ticks,"originalPlant":v.source,"originalLitter":v.bed,
       "currentPlant":v.bed,"currentLitter":v.destination,"plantEnergy":moved.ra,
       "plantReserve":moved.rb,"plantTemperature":heat,"plantBirth":birth,"actualOwner":owner,
       "trueLitterReserve":a.ra,"trueLitterTemperature":v.litter_heat}));
   }
 });
}
fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
     "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
     "track":u.life_trial,"bed":u.shared_bed_checkpoint(),"waterFlow":u.water_flow_observation(),
     "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
     "animalDeath":u.animal_death_observation(),"grassBirth":u.grass_seed_birth_observation(),
     "germ":u.grass_germination_observation(),"arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
#[test]
#[ignore]
fn r163_native_follow_litter_guard(){
 let trial=|case:u8,on:bool|{
   let mut s=Scenario::new(7,9);s.u.seed_initial_simulation(597483251);
   let (x,y)=(3,2);let p=s.idx(x,y);let b=s.idx(x,y+1);let d=s.idx(x,y+2);
   s.set_with(x,y,Species::Seed,30,0);s.set_with(x,y+1,Species::Organic,botany::pack(6,5),0);
   s.set(x,y+3,Species::Wall);
   if case==1{s.set_with(x+1,y,Species::Soil,6,5);}
   if case==2{s.set_with(x,y+2,Species::Fungus,65,botany::pack(1,1));}
   if case==4{
      s.set_with(x-1,y,Species::Plant,65,botany::pack(1,0));
      s.set_with(x-1,y+1,Species::Soil,6,5);
   }
   s.u.temperatures.fill(18);s.u.temperatures[p]=19;
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,p);
   let seed=s.u.life_trial.as_ref().unwrap().positions[p].unwrap();
   let ledger=s.u.ecology_stats()[25..=26].to_vec();
   for _ in 0..64{
      s.u.simulation_ticks+=8;s.u.marks.clear();
      if s.u.cells[p].species!=Species::Seed{break;}
      botany::step_cell(&mut s.u,x,y,100);
   }
   assert_eq!(s.u.cells[p].species,Species::Plant);
   assert_eq!((botany::water(s.u.cells[b].ra),botany::nutrient(s.u.cells[b].ra)),(5,4));
   let child=s.u.life_trial.as_ref().unwrap().positions[p].unwrap();
   assert_eq!(s.u.life_trial.as_ref().unwrap().records[child].parent,Some(seed));
   let born=s.u.simulation_ticks;
   if case==3{let time=s.u.simulation_ticks+lifecycle::TICKS_PER_PHASE;s.u.restore_simulation_ticks(time);}
   s.u.simulation_ticks+=8;s.u.marks.clear();
   let pre=digest(&s.u);let temp=s.u.temperatures[b];let rng=s.u.simulation_random_state();
   let original=s.u.cells[b];let prop=s.u.cells[d].species;
   active(on);
   crate::species::update_organic(original,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
   let landed=s.u.cells[d];assert_eq!((landed.species,landed.ra,landed.rb,s.u.temperatures[d]),(Species::Organic,original.ra,original.rb,temp));
   assert_eq!(rng,s.u.simulation_random_state());
   if case==2{assert_eq!(s.u.cells[b].species,prop);}
   let moved=s.u.life_trial.as_ref().unwrap().positions[b]==Some(child);
   assert_eq!(moved,on&&case==0);
   botany::transport(&mut s.u);
   let mid=s.u.life_trial.as_ref().unwrap().records[child].finish.map(|(t,k)|(t,format!("{k:?}")));
   if case==0 {s.run(lifecycle::TICKS_PER_PHASE+8);}
   let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);
   assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
   let same=tr.positions[b]==Some(child)&&tr.records[child].finish.is_none();
   let grounded=same&&matches!(u.cells[d].species,Species::Soil|Species::Organic);
   let pwr=if same{u.cells[b].ra}else{0};
   let a=json!({"case":case,"pre":pre,"state":digest(u),"born":born,"sampled":u.simulation_ticks,
      "realSeed":seed,"childIdentity":child,"didFollow":moved,"originalLitterMoved":true,
      "wholeChildEarlyLoss":mid,"sameGroundedVigor":if grounded{pwr}else{0},"ledger":ledger});
   (a,take())
 };
 let mut facts=Vec::new();
 for k in 0..=4{
    let (a,r)=trial(k,true);let (b,o)=trial(k,false);
    assert!(o.is_none());let r=r.unwrap();
    assert_eq!(a["pre"],b["pre"]);assert_eq!(a["ledger"],b["ledger"]);
    if k==0 {
       assert!(a["wholeChildEarlyLoss"].is_null());assert_eq!(b["wholeChildEarlyLoss"][1],json!("Detached"));
       assert!(a["sameGroundedVigor"].as_u64().unwrap()>=46);
       assert!(a["sampled"].as_u64().unwrap()-a["born"].as_u64().unwrap()>=lifecycle::TICKS_PER_PHASE as u64);
       assert_eq!(r.moves.len(),1);assert_eq!(r.moves[0]["actualOwner"],a["childIdentity"]);
    }else{
       assert!(r.moves.is_empty());assert_eq!(a,b);
    }
    facts.push(json!({"off":b,"on":a,"genuineMovement":r.moves}));
 }
 let result=json!({"native":true,"originalLitterMovementKept":true,"guardOnly":true,"cases":facts});
 fs::write(env::var("R163_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
