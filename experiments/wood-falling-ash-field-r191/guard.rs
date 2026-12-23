use super::*;
use crate::{mineral_ledger,SandApi};
use serde_json::{json,Value};
use std::{cell::RefCell,env,fs};

#[derive(Default)]
struct Tape{on:bool,sites:Vec<Value>}
thread_local!{static ASH:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn start(on:bool){ASH.with(|v|{let mut v=v.borrow_mut();assert!(v.is_none());*v=Some(Tape{on,sites:vec![]});});}
fn end()->Tape{ASH.with(|v|v.borrow_mut().take().unwrap())}
pub(crate) fn recover(api:&mut SandApi<'_>,wood:Cell,near:Species)->bool{
 if !ASH.with(|v|v.borrow().is_some()){return false;}
 let below=api.get(0,1);
 let eligible=below.species==Species::Empty&&api.y+1<api.universe.height&&near!=Species::Lava;
 assert_eq!((wood.species,wood.rb,mineral_ledger::modeled_units(wood)),(Species::Wood,1,(0,4)));
 let on=ASH.with(|a|{
  let mut a=a.borrow_mut();let a=a.as_mut().unwrap();
  a.sites.push(json!({"tick":api.universe.simulation_ticks(),"x":api.x,"y":api.y,
    "oldWood":wood,"actualBelow":below,"actualSelectedNeighbor":near,"matchedOldTrigger":eligible,"rngAtTerminal":api.universe.simulation_random_state()}));
  a.on
 });
 if !on||!eligible{return false;}
 // Stock Organic with one finite original body's exact mineral content.
 // No stored water, no added Fertility to an existing site, and no new ID.
 api.set(0,0,Cell{species:Species::Organic,ra:botany::pack(0,4),rb:0,clock:0});
 true
}

const N:usize=17;const X:usize=8;const Y:usize=7;
fn stock(seed:u32,bed:usize,w:u8,support:Species,fire:bool)->Scenario{
 use Species::*;
 let mut s=Scenario::new(N,N);
 s.u.seed_initial_simulation(seed);
 for x in X-1..=X+1{s.set(x,Y-2,Wall);}
 for y in Y-1..=bed+1{s.set(X-1,y,Wall);s.set(X+1,y,Wall);}
 s.set(X,bed+1,Wall);
 s.set_with(X,bed,support,0,w);
 if support==Stone{assert_eq!(w,0);}
 s.set_with(X,Y,Wood,91,0);
 if fire{s.set_with(X,Y-1,Fire,200,0);}
 s
}
fn budget(s:&Scenario)->[u32;2]{
 let u=&s.u;let a=u.ecology_stats();let tally=[a[25],a[26]];
 assert_eq!(tally,[u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()]);
 tally
}
fn exact(a:&Scenario,b:&Scenario){
 let (a,b)=(&a.u,&b.u);
 assert_eq!(a.cells,b.cells);assert_eq!(a.temperatures,b.temperatures);assert_eq!(a.birth,b.birth);
 assert_eq!(a.winds,b.winds);assert_eq!(a.burns,b.burns);assert_eq!(a.fluid_source,b.fluid_source);
 assert_eq!(a.simulation_ticks(),b.simulation_ticks());assert_eq!(a.simulation_random_state(),b.simulation_random_state());
 assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint());
 assert_eq!(a.natural_colony_arrivals(),b.natural_colony_arrivals());
}
fn one(s:&mut Scenario,on:bool)->Tape{
 start(on);s.run(1);end()
}
// Stock-only eligibility calibration, recorded before the candidate is ever
// run. A flame or other finite particle may actually occupy the free shaft
// after the authored opening; the observed native terminal cell is authority.
fn first_stock_open_terminal(nominal:u32,bed:usize,w:u8,support:Species)->(u32,Vec<Value>){
 let mut trials=Vec::new();
 for seed in nominal..nominal+24 {
  let mut a=stock(seed,bed,w,support,true);
  let mut first=None;
  for _ in 0..384 {
   let q=one(&mut a,false);
   if !q.sites.is_empty(){
    assert_eq!(q.sites.len(),1);
    first=Some(q.sites.into_iter().next().unwrap());
    break;
   }
  }
  let got=first.as_ref().is_some_and(|r|r["matchedOldTrigger"].as_bool()==Some(true));
  let row=json!({"stockSeed":seed,"bed":bed,"actualInitialW":w,"nativeTerminal":first});
  println!("R190_STOCK_PRETREATMENT {}",row);
  trials.push(row);
  if got{return(seed,trials);}
 }
 panic!("bounded original-stock fixture pool proved no physically open terminal for this geometry: {trials:?}");
}
// Separate stock-only calibration of the actual quench negative. The water
// must really induce the native Wood ra50/rb0 transition; attempting to
// quench but ultimately still burning Wood is not a valid negative fixture.
fn first_native_quench(nominal:u32,bed:usize,w:u8,support:Species)->(u32,Vec<Value>){
 use Species::*;
 let mut audited=Vec::new();
 for seed in nominal..nominal+24{
  let mut a=stock(seed,bed,w,support,true);
  let j=a.idx(X,Y);
  let (mut ignition,mut supplied,mut quenched,mut completed)=(0,0,0,0);
  let mut terminal=None;
  for _ in 0..384{
   let trace=one(&mut a,false);
   let c=a.u.cells[j];
   if c.species==Empty{
    completed=a.u.simulation_ticks();
    terminal=trace.sites.into_iter().next();break;
   }
   if ignition==0&&c.species==Wood&&c.rb==90{
    ignition=a.u.simulation_ticks();
    if a.u.cells[j-1].species!=Fire{break;}
    a.set(X,Y-1,Water);
    supplied=a.u.simulation_ticks();
    assert_eq!(budget(&a),[u32::from(w)+1,4]);
   }
   if supplied>0&&c.species==Wood&&c.rb==0&&c.ra==50{
    quenched=a.u.simulation_ticks();
    assert_eq!(budget(&a),[u32::from(w)+1,4]);
    break;
   }
  }
  let item=json!({"stockSeed":seed,"nativeIgnitionTick":ignition,"actualWaterInputTick":supplied,
    "nativeQuenchTick":quenched,"nativeBurnedOutTick":completed,"nativeTerminal":terminal});
  println!("R190_STOCK_QUENCH_PRETREATMENT {}",item);
  audited.push(item);
  if ignition>0&&supplied==ignition&&quenched>supplied&&completed==0{return(seed,audited);}
 }
 panic!("bounded exact stock quench pool never produced actual ra50/rb0: {audited:?}");
}
fn sow(s:&mut Scenario,at:usize)->usize{
 assert_eq!(s.u.cells[at].species,Species::Empty);
 s.set(X,at%s.h,Species::Seed);
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,at);
 s.u.life_trial.as_ref().unwrap().positions[at].unwrap()
}

#[test]
#[ignore]
fn r190_actual_falling_wood_ash_guard(){
 use Species::*;
 let mut evidence=Vec::new();
 let recipes=[
  ("wet-short-a",29071,Y+4,6,Soil,true,false),
  ("wet-long-b",29177,Y+6,6,Soil,true,false),
  ("dry-landing",29287,Y+4,0,Soil,true,false),
  ("direct-soil-old-path",29083,Y+1,6,Soil,true,false),
  ("stone-old-path",29093,Y+1,0,Stone,true,false),
  ("no-ignition",29101,Y+4,6,Soil,false,false),
  ("ordinary-water-quench",29107,Y+4,6,Soil,true,true),
 ];
 for (case,seed,bed,w,base,fire,quench) in recipes{
  let emits=fire&&!quench&&bed>Y+1;
  let (seed,stock_probes)=if emits{first_stock_open_terminal(seed,bed,w,base)}else{(seed,vec![])};
  let (seed,quench_probes)=if quench{first_native_quench(seed,bed,w,base)}else{(seed,vec![])};
  let mut a=stock(seed,bed,w,base,fire);let mut b=stock(seed,bed,w,base,fire);exact(&a,&b);
  let j=a.idx(X,Y);let landing=a.idx(X,bed-1);
  let mut initial=budget(&a);assert_eq!(initial,budget(&b));assert_eq!(initial,[u32::from(w),4]);
  let mut ignition=0;let mut finish=0;let mut quenching=0;
  let mut actual=None;
  for _ in 0..384{
   let z0=one(&mut a,false);let z1=one(&mut b,true);
   let a0=a.u.cells[j];
   assert_eq!(z0.sites,z1.sites,"before actual old terminal pass: {case}");
   if a0.species==Empty{
    assert!(fire&&!quench&&ignition>0);
    finish=a.u.simulation_ticks();assert!(finish>ignition);
    assert_eq!(budget(&a),[initial[0],initial[1]-4]);
    if emits{
     assert_eq!(z1.sites.len(),1);assert_eq!(z1.sites[0]["matchedOldTrigger"].as_bool(),Some(true));
     assert_eq!(z1.sites[0],stock_probes.last().unwrap()["nativeTerminal"]);
     let ash=b.u.cells[j];assert_eq!((ash.species,ash.ra,ash.rb),(Organic,botany::pack(0,4),0));
     assert_eq!(budget(&b),initial);
     actual=Some(json!({"oldTerminal":z1.sites[0],"releasedActualAsh":ash,"modeledStock":budget(&a),"modeledRetained":budget(&b)}));
    }else{exact(&a,&b);assert_eq!(z1.sites.len(),1);assert_eq!(z1.sites[0]["matchedOldTrigger"].as_bool(),Some(false));}
    break;
   }
   assert!(z1.sites.is_empty());exact(&a,&b);
   assert_eq!(a0.species,Wood);
   if a0.rb==90&&ignition==0{
    ignition=a.u.simulation_ticks();
    if quench{
     assert_eq!(a.u.cells[j-1].species,Fire);
     a.set(X,Y-1,Water);b.set(X,Y-1,Water);initial[0]+=1;
    }
   }
   if quench&&ignition!=0&&a0.rb==0{
    assert_eq!(a0.ra,50);
    quenching=a.u.simulation_ticks();assert_eq!(budget(&a),initial);assert_eq!(budget(&b),initial);
    break;
   }
  }
  if fire&&!quench{assert!(finish>ignition&&ignition>0,"{case}: no native completed ignition");}
  if !fire{assert_eq!((ignition,finish,budget(&a)),(0,0,initial));}
  if quench{
   assert!(quenching>ignition&&ignition>0&&finish==0);
   let proof=quench_probes.last().unwrap();
   assert_eq!(proof["nativeQuenchTick"].as_u64(),Some(u64::from(quenching)));
   assert_eq!(proof["nativeIgnitionTick"].as_u64(),Some(u64::from(ignition)));
  }
  let (mut first_land,mut fertile,mut later)=(None,None,None);
  if emits{
   for _ in 0..12000{
    a.run(1);b.run(1);
    if first_land.is_none()&&b.u.cells[landing].species==Organic{
     let c=b.u.cells[landing];let vacated=b.u.cells[j];
     assert_eq!(botany::nutrient(c.ra),4);
     // A later stock flame may occupy the origin after the one ash body fell.
     // What must not remain at the old origin is a duplicate of that real ash.
     assert_ne!(vacated.species,Organic);assert_eq!(b.count(Organic),1);
     first_land=Some(json!([b.u.simulation_ticks(),landing,c,vacated]));
    }
    if b.u.cells[landing].species==Soil&&b.u.cells[landing].rb>0&&
       a.count(Fire)==0&&b.count(Fire)==0{
     assert!(first_land.is_some()&&w>0);
     let c=b.u.cells[landing];assert_eq!(c.ra,4);
     fertile=Some(json!([b.u.simulation_ticks(),landing,c]));
     break;
    }
   }
   assert!(first_land.is_some(),"ash must be a real transported object");
   assert_eq!(budget(&a),[initial[0],initial[1]-4]);assert_eq!(budget(&b),initial);
   if w==0{
    assert!(fertile.is_none());
    let c=b.u.cells[landing];assert_eq!((c.species,c.ra,c.rb),(Organic,botany::pack(0,4),0));
   }else{
    assert!(fertile.is_some(),"the original native wet bed did not really mature the finite ash");
    let target=landing-1;
    assert!(b.u.cells[landing].rb>0);
    let old0=sow(&mut a,target);let old1=sow(&mut b,target);
    let mut new=None;
    for _ in 0..512{
     a.run(1);b.run(1);
     let t=b.u.life_trial.as_ref().unwrap();
     if let Some(child)=t.positions[target].filter(|&i|i!=old1){
      assert_eq!(t.records[child].parent,Some(old1));
      assert_eq!(t.records[old1].finish.unwrap().1,Outcome::Germinated);
      assert_eq!(b.u.cells[target].species,Plant);
      assert_eq!(b.u.cells[target].rb,botany::pack(1,1));
      assert_eq!(b.u.cells[landing].ra,3);
      assert_eq!(a.u.life_trial.as_ref().unwrap().positions[landing],Some(old0));
      assert_eq!(a.u.cells[landing].species,Seed);
      new=Some((child,b.u.simulation_ticks()));
      break;
     }
    }
    let (child,at)=new.expect("no real native Ash-to-Soil paid independent sprout");
    a.run(320);b.run(320);
    let t=b.u.life_trial.as_ref().unwrap();t.audit(&b.u);
    assert_eq!(t.records[child].parent,Some(old1));assert!(t.records[child].finish.is_none());
    assert_eq!(t.positions[target],Some(child));assert_eq!(b.u.cells[target].species,Plant);
    assert!(b.u.cells[target].ra>=12&&botany::grass_root_water(&b.u,X,target%N)>=0);
    assert_eq!(a.u.cells[landing].species,Seed);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[landing],Some(old0));
    assert_eq!(budget(&a),[initial[0],initial[1]-3]);assert_eq!(budget(&b),[initial[0],initial[1]+1]);
    later=Some(json!({"seedID":old1,"plantID":child,"germinationTick":at,"rootedTick":b.u.simulation_ticks(),
     "alive":true,"afterWholeStock":budget(&a),"afterWholeAsh":budget(&b)}));
   }
  }
  let complete=json!({"case":case,"runtimeSeed":seed,"stockProbeAttempts":stock_probes,"stockQuenchProbeAttempts":quench_probes,"ignition":ignition,"finish":finish,"quench":quenching,
       "actual":actual,"nativeFall":first_land,"actualFertileSoil":fertile,"trueControlledSprout":later});
  println!("R190_COMPLETED_NATIVE_CASE {}",complete);
  evidence.push(complete);
 }
 fs::write(env::var("R190_RESULT").unwrap(),serde_json::to_vec(&json!({"cases":evidence,
   "physicalGuardOnly":true,"noNaturalIgnitionsClaim":true,"noNewWorN":true})).unwrap()).unwrap();
}
