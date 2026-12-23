use super::*;
use crate::{Cell,botany,scenarios::Scenario};
use crate::Species;
use serde_json::{json,Value};
use std::{cell::Cell as RustCell,env,fs,path::PathBuf,time::Instant};
thread_local!{static SWITCH:RustCell<bool>=const{RustCell::new(false)};}
pub(super) fn enabled()->bool{SWITCH.with(RustCell::get)}
fn arm(on:bool){SWITCH.with(|q|q.set(on));}
fn generated(name:&str,offset:u32)->Scenario {
    use sha2::{Digest,Sha256};
    let path=PathBuf::from(env::var("R224_LAYOUT").unwrap()).join(name);
    let meta:Value=serde_json::from_slice(&fs::read(path.join("meta.json")).unwrap()).unwrap();
    let raw=fs::read(path.join("cells.bin")).unwrap();
    let heat=fs::read(path.join("heat.bin")).unwrap();
    let n=meta["size"].as_u64().unwrap() as usize;
    assert_eq!(meta["label"].as_str(),Some(name));
    assert_eq!((raw.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(meta["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
    assert_eq!(meta["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut sc=Scenario::new(n,n);
    for (i,c) in raw.chunks_exact(4).enumerate(){
        let species=match c[0] {
            0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,
            13=>Species::Stone,19=>Species::Seed,22=>Species::Soil,
            _=>panic!("unexpected opening material {}",c[0]),
        };
        sc.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        sc.u.temperatures[i]=i16::from_le_bytes([heat[2*i],heat[2*i+1]]);
    }
    sc.u.test_shared_bed=true;
    sc.u.seed_initial_simulation(meta["rng"].as_u64().unwrap() as u32);
    sc.u.restore_simulation_ticks(meta["ticks"].as_u64().unwrap() as u32+offset);
    let d=sc.u.ecology_stats();
    assert_eq!([d[25],d[26],d[Species::Seed as usize]].map(u64::from),
        [meta["W"].as_u64().unwrap(),meta["N"].as_u64().unwrap(),meta["S"].as_u64().unwrap()]);
    sc
}
fn exact(a:&Universe,b:&Universe,tag:&str,t:usize){
    assert!(a.cells==b.cells && a.temperatures==b.temperatures && a.birth==b.birth
       && a.winds==b.winds && a.burns==b.burns, "{tag} state first difference at {t}");
    assert_eq!((a.simulation_ticks(),a.generation,a.thermal_tick),
               (b.simulation_ticks(),b.generation,b.thermal_tick),"{tag} clock at {t}");
    assert_eq!(a.simulation_random_state(),b.simulation_random_state(),"{tag} RNG at {t}");
    assert_eq!(a.weather_checkpoint(),b.weather_checkpoint(),"{tag} weather at {t}");
    assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint(),"{tag} bed at {t}");
    assert_eq!(a.natural_colony_arrivals(),b.natural_colony_arrivals(),"{tag} arrivals at {t}");
    assert_eq!(a.water_flow_observation(),b.water_flow_observation(),"{tag} liquid at {t}");
    assert_eq!(a.grass_mineral_flow_observation(),b.grass_mineral_flow_observation(),"{tag} minerals at {t}");
    assert_eq!(a.grass_seed_birth_observation(),b.grass_seed_birth_observation(),"{tag} seed at {t}");
    assert_eq!(a.grass_germination_observation(),b.grass_germination_observation(),"{tag} germination at {t}");
    assert_eq!(a.animal_birth_observation(),b.animal_birth_observation(),"{tag} animal birth at {t}");
    assert_eq!(a.animal_death_observation(),b.animal_death_observation(),"{tag} animal death at {t}");
}

const SCENES:[&str;9]=["grass300","wet450","active300","active450","mixedcap300","mixedcap450","interrupted450","empty300","dense450"];
fn board(key:&str)->Scenario {
    use Species::*;
    match key{
        "grass300"|"wet450"=>generated(key,0),
        "empty300"=>Scenario::new(300,300),
        "active300"|"active450"|"mixedcap300"|"mixedcap450"|"dense450"=>{
            let n=if key.ends_with("300"){300}else{450};
            let mut q=Scenario::new(n,n);q.u.test_shared_bed=true;
            q.u.seed_initial_simulation(98153213+n as u32);
            q.u.restore_simulation_ticks(192000);
            for x in 0..n{
                let y=n/2+(x/23)%9;
                for yy in y..n-1{
                    if (x/29+yy/37)%23==9{q.set_with(x,yy,Organic,botany::pack(2,4),7);}
                    else{q.set_with(x,yy,Soil,5,3);}
                }
                q.set(x,n-1,Wall);
                if x%4==1 {q.set_with(x,y-1,Plant,55,botany::pack(2,1));}
                if x%27==3 {q.set_with(x,y-1,Fungus,33,botany::pack(2,1));}
                if x%23==2 {q.set_with(x,y-2,Mite,55,botany::pack(2,1));}
                if x%53==3 {q.set_with(x,y-3,Predator,65,botany::pack(2,1));}
                if x%17==0 {q.set(x,y-1,Water);}
                if x%37==0 {q.set_with(x,y-2,Seed,30,botany::pack(0,0));}
                // Explicit real supported mixed woody tissue to exercise shared workspace ownership.
                if x%43==11 {
                    q.set_with(x,y,TreeRoot,55,botany::pack(3,2));
                    q.set_with(x,y-1,TreeStem,60,botany::pack(3,2));
                    q.set_with(x,y-2,TreeStem,60,botany::pack(3,2));
                    q.set_with(x,y-3,TreeLeaf,60,botany::pack(3,2));
                }
                if key.starts_with("mixedcap") {
                    // A legitimate editable layered landscape. Air lies above a broad
                    // heterogeneous porous retaining layer; a deep wet soil bed lies below.
                    // At least three whole mixed groups are plausible before the lower bed.
                    let cap=80usize;
                    for yy in y-cap..y{
                        let (dx,dy)=((x/7+yy)%13,(x+yy*3)%19);
                        if dx==0||dx==7 {
                            q.set(x,yy,Wall);
                        }else if dy<=6 {
                            q.set_with(x,yy,Soil,5,3);
                        }else if dy==7 {
                            q.set_with(x,yy,Organic,botany::pack(2,4),7);
                        }else if dy==8 {
                            q.set(x,yy,Water);
                        }else if dy==9 {
                            q.set(x,yy,Stone);
                        }else if dy==10 {
                            q.set_with(x,yy,Plant,55,botany::pack(2,1));
                        }
                    }
                }
                if key=="dense450"&&x%43!=11 {
                    for k in 1..=16 {q.set_with(x,y-k,Plant,55,botany::pack(2,1));}
                }
            }
            q
        },
        "interrupted450"=>{
            let n=450;let mut q=Scenario::new(n,n);q.u.seed_initial_simulation(237104166);
            for x in 0..n{
                for y in 0..n{
                    let v=(x+y)%8;
                    q.set_with(x,y,match v{0|2=>Soil,1=>Organic,3=>Stone,4=>Sand,5=>Water,6=>Wall,_=>Empty},
                       if v==1{botany::pack(2,1)}else if v==0||v==2{4}else if v==7{0}else{110},if v==0||v==2{4}else{0});
                }
            }
            q
        },
        _=>panic!("case"),
    }
}
#[derive(Default,Debug,Clone)]
struct Profile {fallbacks:u64,resumed:u64,recovered_cells:u64,probes:u64}
thread_local!{static PROFILE:std::cell::RefCell<Option<Profile>>=const{std::cell::RefCell::new(None)};}
pub(super) fn profiling()->bool{PROFILE.with(|v|v.borrow().is_some())}
pub(super) fn observe(fallback:bool,resume:bool,slots:usize,probe:bool){
 PROFILE.with(|v|{let mut v=v.borrow_mut();let p=v.as_mut().unwrap();
  p.fallbacks+=u64::from(fallback);p.resumed+=u64::from(resume);
  if resume{p.recovered_cells+=slots as u64;}p.probes+=u64::from(probe);});
}
// Direct step guard: same stock vs resumed particles after a genuine >3-group
// interrupted top layer across several heights, RNG seeds and clock wrap.
fn direct_guard()->u64 {
 use Species::*;
 let mut checks=0;
 for h in [64,96,111,128,191,225]{
  for seed in [0,1,19,129,255,0xffff]{
   let make=||{let mut u=Universe::new(5,h);u.seed_initial_simulation(seed);
    u.generation=255;
    let hh=h as usize;
    for x in 0..5{for y in 0..hh{
     let i=x*hh+y;
     u.cells[i]=if y<48 {Cell{species: if (x+y)%2==0{Wall}else{Plant},ra:55,rb:botany::pack(2,1),clock:0}} else {Cell{species:Soil,ra:5,rb:3,clock:0}};
     if y+1==hh{u.cells[i].species=Wall;}
     if y==47&&x==2{u.cells[i]=Cell{species:Water,ra:110,rb:0,clock:0};}
     u.temperatures[i]=(y%90) as i16;
    }}
    u};
   let mut a=make();let mut b=make();
   for x in 0..5{arm(false);a.particles::<true,true,16>(x);arm(true);b.particles::<true,true,16>(x);exact(&a,&b,"direct",x as usize);}
   checks+=1;
  }
 }
 arm(false);checks
}
fn edits(q:&mut Scenario,n:usize,stage:usize){
    let x=(n/4) as i32;let y=(n/4) as i32;
    if stage==0{
      q.u.paint(x,y+1,1,Species::Soil);q.u.paint(x,y,1,Species::Plant);
      q.u.paint(x+4,y+1,1,Species::Soil);q.u.paint(x+4,y,1,Species::TreeRoot);
      q.u.paint(x+4,y-1,1,Species::TreeStem);q.u.paint(x+4,y-2,1,Species::TreeLeaf);
    }else{for dx in -1..=5{for dy in -3..=2{q.u.paint(x+dx,y+dy,1,Species::Empty);}}}
}
fn compare_world(k:&str)->Value{
 let mut a=board(k);let mut b=board(k);let n=a.w;let mut checks=0;
 for q in [&mut a,&mut b]{q.u.start_water_flow_observation();q.u.start_grass_mineral_flow_observation();}
 exact(&a.u,&b.u,k,0);let mut max=0usize;let mut observed_grass=false;let mut observed_tree=false;
 for i in 1..=4800{
    if matches!(i,801|1601){let stage=usize::from(i==1601);edits(&mut a,n,stage);edits(&mut b,n,stage);}
    arm(false);a.u.tick();arm(true);b.u.tick();
    if i<=128||i%32==0||matches!(i,801|1601){
      exact(&a.u,&b.u,k,i);assert_eq!(a.u.rooted_plants,b.u.rooted_plants);assert_eq!(a.u.root_queue,b.u.root_queue);
      max=max.max(b.u.root_queue.len());checks+=1;
      let counts=b.u.ecology_stats();observed_grass|=counts[Species::Plant as usize]>0;observed_tree|=counts[Species::TreeRoot as usize+2]>0;
    }
 }
 arm(false);
 json!({"case":k,"steps":4800,"checks":checks,"maximumRooted":max,"sawGrass":observed_grass,"sawTreeRoot":observed_tree,"stateExact":true})
}
// Record every timed workload's complete final physical state outside the timer.
fn timed_digest(u:&Universe)->String{
 use sha2::{Digest,Sha256};
 let d=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
  "clock":[u.simulation_ticks(),u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),
  "weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),"rootMask":u.rooted_plants,"rootQueue":u.root_queue,
  "arrivals":u.natural_colony_arrivals(),"waterFlow":u.water_flow_observation(),"mineralFlow":u.grass_mineral_flow_observation(),
  "grainBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),"animalBirth":u.animal_birth_observation(),
  "animalDeath":u.animal_death_observation(),"stats":u.ecology_stats(),"water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&d).unwrap()))
}
fn measured(label:&str,fast:bool,profile:bool)->(u64,Option<Profile>,String){
 let mut s=board(label);arm(fast);s.run(120);PROFILE.with(|x|*x.borrow_mut()=profile.then(Profile::default));
 let now=Instant::now();s.run(1024);std::hint::black_box(&s.u.cells);let ns=now.elapsed().as_nanos() as u64;
 let p=PROFILE.with(|x|x.borrow_mut().take());arm(false);let h=timed_digest(&s.u);(ns,p,h)
}
#[test]
#[ignore]
fn r224_resume_after_mixed_cap(){
 let case=env::var("R224_CASE").unwrap();assert!(SCENES.contains(&case.as_str()));
 let checks=direct_guard();let parity=compare_world(&case);let mut out=Vec::new();
 for profile in [false,true] {
  let mut times=Vec::new();let mut profiles=Vec::new();let mut hashes=Vec::new();
  for i in 0..9{
   let first=i%2!=0;
   let (x,xp,xh)=measured(&case,first,profile);let(y,yp,yh)=measured(&case,!first,profile);
   assert_eq!(xh,yh);hashes.push(xh);
   let (a,b,aa,bb)=if first{(y,x,yp,xp)}else{(x,y,xp,yp)};
   times.push([a,b]);
   if profile{let f=aa.unwrap();let s=bb.unwrap();assert_eq!(f.resumed,0);assert_eq!(f.recovered_cells,0);
    profiles.push([[f.fallbacks,f.resumed,f.recovered_cells,f.probes],[s.fallbacks,s.resumed,s.recovered_cells,s.probes]]);}
  }
  out.push(json!({"profile":profile,"pairsNs":times,"actualReentryProfiles":profiles,"stateHashesEqual":hashes,"stepsPerPairArm":1024}));
 }
 fs::write(env::var("R224_RESULT").unwrap(),serde_json::to_vec(&json!({"case":case,"directCases":checks,"parity":parity,"timings":out})).unwrap()).unwrap();
}
