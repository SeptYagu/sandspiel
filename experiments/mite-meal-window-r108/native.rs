//! Read-only stock accounting of direct true mite offspring and genuine missed windows.
use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=28;
#[derive(Default)]
struct Observe{
  on:bool, all:u64,mature:u64,scheduled:u64,pays:u64, actual:u64,
  first:Option<Window>,
  owner_set:BTreeSet<usize>,
  first_owner_set:BTreeSet<usize>,
  cases:Vec<Window>,
}
#[derive(Clone,serde::Serialize)]
struct Window {
  tick:u32, owner:usize, founder:bool, birth_tick:u32, stamp:u16,
  position:usize, eaten_from:usize, room:usize,
  before_e:u8, after_e:u8, before_w:u8, after_w:u8, before_n:u8, after_n:u8,
}
thread_local!{static OBS:RefCell<Observe>=RefCell::new(Observe::default());}
pub(crate) fn is_observing()->bool{OBS.with(|r|r.borrow().on)}
fn enable(on:bool){OBS.with(|r|*r.borrow_mut()=Observe{on,..Observe::default()});}
pub(crate) fn note(u:&Universe,i:usize,j:usize,pre:Cell,mature:bool,scheduled:bool,pays:bool,site:Option<usize>){
  OBS.with(|p|{
    let mut z=p.borrow_mut();assert!(z.on);z.all+=1;
    z.mature+=u64::from(mature);z.scheduled+=u64::from(scheduled);z.pays+=u64::from(pays);
    if let Some(k)=site {
      assert!(mature&&scheduled&&pays);
      assert!(k!=i && u.cells[k].species==Species::Empty && u.cells[i].species==Species::Mite);
      let q=u.cells[i];let t=u.life_trial.as_ref().unwrap();let owner=t.positions[i].unwrap();let record=&t.records[owner];
      let first=record.parent.is_none()&&!record.arrival;
      let a=Window{tick:u.simulation_ticks,owner,founder:first,birth_tick:record.birth,stamp:u.birth[i],position:i,
         eaten_from:j,room:k,before_e:pre.ra,after_e:q.ra,before_w:botany::water(pre.rb),after_w:botany::water(q.rb),
         before_n:botany::nutrient(pre.rb),after_n:botany::nutrient(q.rb)};
      assert!(a.after_e>=72&&a.after_n>=1&&a.after_w>=1);
      assert!(a.after_e>a.before_e&&z.cases.len()<50000);
      assert!(record.finish.is_none());
      assert_eq!(record.species,Species::Mite);
      if z.first.is_none(){z.first=Some(a.clone());}
      z.owner_set.insert(owner);
      if first{z.first_owner_set.insert(owner);}
      z.actual+=1;z.cases.push(a);
    }
  });
}
fn report(w:usize,h:usize)->Value{OBS.with(|p|{let z=p.borrow();
  json!({"enabled":z.on,"width":w,"height":h,"lines":[z.all,z.mature,z.scheduled,z.pays,z.actual],
  "first":z.first,"distinctOwners":z.owner_set,"distinctOriginalOwners":z.first_owner_set,"rows":z.cases})
})}
fn closed(u:&Universe)->[u32;2]{let a=u.ecology_stats();[a[25],a[26]]}
fn build_guard(mode:&str)->(Scenario,usize,usize) {
   use Species::*;
   let mut q=Scenario::new(18,13);let x=8;let y=6;let born=3*DAY;
   q.soil(0,y+1,18,12,4,4);
   let p=q.idx(x,y);let j=q.idx(x+1,y);
   let (e,water,nutrient,vigor,tw,tick)=match mode{
       "normal"=>(64,2,1,64,2,born+2400+1104),
       "offphase"=>(64,2,1,64,2,born+2400+1112),
       "young"=>(64,2,1,64,2,born+1104),
       "hungry"=>(20,2,1,64,2,born+2400+1104),
       "dry"=>(64,0,0,64,0,born+2400+1104),
       "no_cell"=>(64,2,1,64,2,born+2400+1104),
       _=>panic!("unlisted guard mode")
   };
   q.set_with(x,y,Mite,e,botany::pack(water,nutrient));
   q.set_with(x+1,y,Plant,vigor,botany::pack(tw,if mode=="dry"{0}else{2}));
   if mode=="no_cell" {for dx in -1..=1 {for dy in -1..=1{
       if (dx,dy)!=(0,0)&&(dx,dy)!=(1,0) {q.set((x as i32+dx)as usize,(y as i32+dy)as usize,Wall);}
   }}}
   q.u.seed_initial_simulation(58813);
   q.u.restore_simulation_ticks(born);Trial::start(&mut q.u,false);
   lifecycle::born(&mut q.u,p);lifecycle::born(&mut q.u,j);
   q.u.restore_simulation_ticks(tick);
   (q,p,j)
}
fn actual_snapshot(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let b=serde_json::to_vec(&json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
          "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
          "bed":u.shared_bed_checkpoint(),"grass":u.grass_seed_birth_observation(),"birthAnimals":u.animal_birth_observation(),
          "deathAnimals":u.animal_death_observation(),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}
#[test]
fn r108_actual_stock_meal_window_guard(){
   let mut r=Vec::new();
   for mode in ["normal","offphase","young","hungry","dry","no_cell"]{
     let (mut off,p,_)=build_guard(mode);let (mut on,_,_)=build_guard(mode);
     assert_eq!(actual_snapshot(&on.u),actual_snapshot(&off.u));
     let wn=closed(&off.u);
     enable(false);fauna::step(&mut off.u);
     enable(true);fauna::step(&mut on.u);
     assert_eq!(actual_snapshot(&on.u),actual_snapshot(&off.u));
     assert_eq!(closed(&on.u),wn);
     assert_eq!(on.u.test_fauna_tally[0],1);
     assert_eq!(on.u.cells[p].ra,if mode=="hungry"{44}else{88});
     let t=on.u.life_trial.as_ref().unwrap();t.audit(&on.u);
     assert_eq!(t.records.iter().filter(|r|r.species==Species::Mite).count(),1);
     let z=report(on.w,on.h);
     assert_eq!(z["lines"][0],json!(1));assert_eq!(z["lines"][4],json!(if mode=="normal"{1}else{0}));
     r.push(json!({"case":mode,"parity":true,"stockRealBroods":0,"measurement":z,"wn":wn}));
   }
   enable(false);
   println!("R108_GUARD {}",json!({"cases":r,"stockOnly":true,"newBiologicalRule":false}));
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
   let d=PathBuf::from(env::var("R108_LAYOUT").unwrap());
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
fn r108_stock_normal_mite_window_case(){
   let k=env::var("R108_CASE").unwrap();let arm=env::var("R108_ARM").unwrap();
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
   fs::write(env::var("R108_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&report(q.w,q.h)).unwrap())).unwrap();
   println!("R108_CASE {}",json!({"case":k,"arm":arm,"originalNormal":!t.no_expiry,"days":days,"start":start,"initialWN":wn,"roster":roster}));
}
