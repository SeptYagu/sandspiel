use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
const LIMIT:usize=256;

#[derive(Clone)]
struct Probe { label:&'static str, sites:Vec<usize> }
pub(crate) struct Head {
 tick:u32, at:usize, lower:usize, owner:usize, lower_owner:usize, seed:usize,
 root_label:&'static str, side_info:Vec<(usize,&'static str)>, zones:BTreeMap<usize,usize>,
 loss:Vec<Value>,
}
#[derive(Default)]
struct Trace {
 fixture:bool, f0:bool, events:Vec<Head>, watch:BTreeMap<usize,Vec<(usize,usize)>>,
 ambiguous:u64,
}
thread_local!{static TAPE:RefCell<Option<Trace>>=const{RefCell::new(None)};}
fn active(on:bool,fixture:bool,f0:bool){
 TAPE.with(|v|*v.borrow_mut()=on.then(||Trace{fixture,f0,..Trace::default()}));
}
fn take()->Option<Trace>{TAPE.with(|v|v.borrow_mut().take())}
fn edges(u:&Universe,i:usize)->[Option<usize>;4]{
 let h=u.height as usize;let n=u.cells.len();let y=i%h;
 [(y+1<h).then_some(i+1),i.checked_sub(h),(i+h<n).then_some(i+h),(y>0).then(||i-1)]
}
fn soil_like(s:Species)->bool{matches!(s,Species::Organic|Species::Soil)}
fn probe(u:&Universe,begin:usize,omit:usize)->Probe{
 let mut seen=BTreeSet::from([begin]);let mut q=VecDeque::from([begin]);
 while let Some(i)=q.pop_front(){
  let es=edges(u,i);
  if es[..3].iter().flatten().any(|&j|soil_like(u.cells[j].species)){
   return Probe{label:"rooted",sites:Vec::new()};
  }
  for &j in es.iter().flatten(){
   if j==omit||u.cells[j].species!=Species::Plant||!seen.insert(j){continue;}
   if seen.len()>LIMIT{return Probe{label:"unresolvedCap",sites:Vec::new()};}
   q.push_back(j);
  }
 }
 Probe{label:"closedUnrooted",sites:seen.into_iter().collect()}
}
fn original(t:&Trial,o:usize,f0:bool)->bool{
 let r=&t.records[o];
 r.species==Species::Plant&&!r.arrival&&if f0{r.parent.is_none()}else{
  r.parent.is_some_and(|i|{
   let seed=&t.records[i];seed.species==Species::Seed&&!seed.arrival&&seed.parent.is_none()
  })
 }
}

pub(crate) fn before_head(u:&Universe,i:usize)->Option<Head>{
 TAPE.with(|slot|{
  let tape=slot.borrow();let tape=tape.as_ref()?;
  let tr=u.life_trial.as_ref()?;
  let owner=tr.positions[i].expect("actual seedhead parent");
  if !tape.fixture&&!original(tr,owner,tape.f0){return None;}
  let lower=i+1;let lower_owner=tr.positions[lower].expect("existing lower living tissue");
  let root_label=probe(u,lower,i).label;
  let mut side_info=Vec::new();let mut zones=BTreeMap::new();
  for &j in edges(u,i)[1..3].iter().flatten(){
   if u.cells[j].species!=Species::Plant{continue;}
   // Evaluate side regions independently, excluding only the real focal tissue.
   let view=probe(u,j,i);side_info.push((j,view.label));
   if root_label=="rooted"&&lower_owner==owner&&view.label=="closedUnrooted" {
    for k in view.sites{
     zones.insert(k,tr.positions[k].expect("actual connected tissue lineage"));
    }
   }
  }
  Some(Head{tick:u.simulation_ticks,at:i,lower,owner,lower_owner,seed:usize::MAX,
       root_label,side_info,zones,loss:Vec::new()})
 })
}
pub(crate) fn after_head(u:&Universe,i:usize,h:Option<Head>){
 let Some(mut h)=h else{return;};let tr=u.life_trial.as_ref().unwrap();
 let seed=tr.positions[i].expect("really registered seed");
 let r=&tr.records[seed];assert_eq!(u.cells[i].species,Species::Seed);
 assert_eq!((r.species,r.birth,r.parent),(Species::Seed,h.tick,Some(h.owner)));
 h.seed=seed;
 TAPE.with(|slot|{
  let mut tape=slot.borrow_mut();let tape=tape.as_mut().unwrap();
  let key=tape.events.len();
  {
   let events=&tape.events;
   for (&k,&who) in &h.zones{
    let seen=tape.watch.entry(k).or_default();
    seen.retain(|&(e,_)|events[e].tick.saturating_add(8)>=h.tick);
    seen.push((key,who));
   }
  }
  tape.events.push(h);
 });
}

pub(crate) struct Loss { key:usize, owner:usize, seed_present:bool, lower_present:bool }
pub(crate) fn before_detach(u:&Universe,i:usize,rooted:&[bool])->Option<Loss>{
 TAPE.with(|slot|{
  let mut tc=slot.borrow_mut();let tc=tc.as_mut()?;
  let t=u.life_trial.as_ref()?;
  let owner=t.positions[i].expect("actual detaching grass tissue");
  let now=u.simulation_ticks;
  let mut matches=tc.watch.get(&i)?.iter().copied().filter(|&(k,o)|{
   o==owner&&tc.events[k].tick+8==now
  });
  let (key,_)=matches.next()?;
  if matches.next().is_some(){tc.ambiguous+=1;return None;}
  let e=&tc.events[key];
  let seed_present=u.cells[e.at].species==Species::Seed&&t.positions[e.at]==Some(e.seed);
  let lower_present=u.cells[e.lower].species==Species::Plant&&rooted[e.lower]&&t.positions[e.lower]==Some(e.owner);
  Some(Loss{key,owner,seed_present,lower_present})
 })
}
pub(crate) fn after_detach(u:&Universe,i:usize,prior:Cell,l:Option<Loss>){
 let Some(l)=l else{return;};
 let tr=u.life_trial.as_ref().unwrap();let c=u.cells[i];
 assert!(tr.positions[i].is_none());
 assert_eq!((prior.species,c.species),(Species::Plant,Species::Organic));
 let w=botany::water(prior.rb);let n=botany::nutrient(prior.rb)+1;
 assert_eq!(c.ra,botany::pack(w,n));
 TAPE.with(|slot|{
  let mut tc=slot.borrow_mut();let tc=tc.as_mut().unwrap();
  let h=&mut tc.events[l.key];
  assert_eq!(h.zones[&i],l.owner);
  h.loss.push(json!({"tick":u.simulation_ticks,"site":i,"owner":l.owner,
       "stillSameSeed":l.seed_present,"stillOwnLowerRoot":l.lower_present,"W":w,"N":n}));
 })
}
fn outline(t:Trace)->Value{
 json!({"ambiguous":t.ambiguous,"events":t.events.into_iter().map(|e|json!({
   "tick":e.tick,"site":e.at,"lower":e.lower,"mother":e.owner,"lowerOwner":e.lower_owner,
   "seed":e.seed,"lowerWithoutHead":e.root_label,"sideWithoutHead":e.side_info,
   "possibleRealPieces":e.zones,"actualDetachedNext":e.loss,
 })).collect::<Vec<_>>()})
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
fn open(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R198_OPEN").unwrap());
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



fn shelf(label:&str)->(Scenario,Value){
 let (rng,day,web,temp)=match label{
  "f0-g-s"=>(3905152373,0,false,18),
  "f0-g-a"=>(2913377305,64,true,23),
  _=>panic!("case outside frozen founders"),
 };
 let(n,h,y)=(301,17,9);
 let mut s=Scenario::new(n,h);
 s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
 s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
 for x in 0..n{s.set(x,16,Species::Wall);}
 for k in 0..100{s.set_with(1+3*k,y,Species::Plant,55,crate::botany::pack(1,1));}
 if web{
  for k in 0..10{
   let a=30*k;
   s.set(a+3,y,Species::Wood);
   s.set_with(a+6,y,Species::Organic,crate::botany::pack(2,4),0);
   s.set(a+12,y,Species::Water);
   s.set(a+18,y-1,Species::Mite);
  }
  for x in [35,185]{s.set(x,y-1,Species::Predator);}
 }
 s.u.temperatures.fill(temp);
 s.u.restore_simulation_ticks(day*DAY);Trial::start(&mut s.u,false);
 for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
 assert_eq!(s.count(Species::Plant),100);
 let q=s.u.ecology_stats();
 let m=json!({"label":label,"n":n,"height":h,"openingTick":day*DAY,"evolution":rng,"starterTemperature":temp,
              "mixedWeb":web,"W":q[25],"N":q[26]});
 (s,m)
}

#[test]
#[ignore]
fn r198_native_head_guard(){
 use Species::*;
 let go=|mode:u8,on:bool|{
  let mut s=Scenario::new(12,13);
  s.u.seed_initial_simulation(50392173);
  let (x,y)=(4,5);let i=s.idx(x,y);let lo=s.idx(x,y+1);let right=s.idx(x+1,y);
  s.set_with(x,y+1,Plant,76,botany::pack(2,1));
  s.set_with(x,y+2,Soil,5,3);
  if mode==1{s.set_with(x+1,y+1,Soil,5,3);}
  if mode==2{s.set_with(x+1,y,Plant,68,botany::pack(2,1));}
  s.u.temperatures.fill(18);Trial::start(&mut s.u,false);
  lifecycle::born(&mut s.u,lo);
  let plant=crate::Cell{species:Plant,ra:77,rb:botany::pack(2,0),clock:0};
  for j in [i,right] {
   if j==right&&matches!(mode,2|3){continue;}
   crate::lifetime::grow(&mut s.u,lo,j,Plant,false);
   s.u.cells[j]=plant;s.u.birth[j]=s.u.birth[lo];
  }
  let budget=s.u.ecology_stats()[25..=26].to_vec();
  let tr=s.u.life_trial.as_ref().unwrap();
  let mother=tr.positions[lo].unwrap();
  let side_owner=tr.positions[right];
  assert_eq!(tr.positions[i],Some(mother));tr.audit(&s.u);
  if mode==2{assert_ne!(side_owner,Some(mother));}
  active(on,true,true);
  s.u.simulation_ticks=if mode==4{8040}else{8032};
  s.u.generation=s.u.generation.wrapping_add(2);
  s.u.marks.clear();
  let light=crate::climate::light_at(&s.u,x,y);assert!(light>=botany::LIGHT_MIN);
  botany::step_cell(&mut s.u,x,y,light);
  let seed=if mode==4{
   assert_eq!(s.u.cells[i].species,Plant);None
  }else{
   assert_eq!(s.u.cells[i].species,Seed);
   let tr=s.u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();
   assert_eq!((tr.records[id].species,tr.records[id].parent),(Seed,Some(mother)));
   Some(id)
  };
  if mode==5{
   let c=s.u.cells[i];
   crate::SandApi{x:x as i32,y:y as i32,universe:&mut s.u}.move_to(-1,0,c,false);
   assert_eq!(s.u.life_trial.as_ref().unwrap().positions[s.idx(x-1,y)],seed);
  }
  s.u.simulation_ticks+=8;s.u.marks.clear();
  botany::transport(&mut s.u);
  let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
  assert_eq!(Some(mother),tr.positions[lo]);
  assert!(tr.records[mother].finish.is_none());
  let side=s.u.cells[right].species;
  match mode {
   0|2|5=>assert_eq!(side,Organic),
   1|4=>assert_eq!(side,Plant),
   3=>assert_eq!(side,Empty),
   _=>unreachable!()
  }
  assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
  let raw=take().map(outline);
  (digest(&s.u),raw)
 };
 let mut results=Vec::new();
 for mode in 0..=5{
  let (before,z)=go(mode,false);let(after,result)=go(mode,true);
  assert_eq!(before,after);assert!(z.is_none());
  let r=result.unwrap();let es=r["events"].as_array().unwrap();assert_eq!(es.len(),usize::from(mode!=4));
  if mode!=4{
   let ev=&es[0];assert_eq!(ev["lowerWithoutHead"],json!("rooted"));
   let lost=ev["actualDetachedNext"].as_array().unwrap();
   assert_eq!(lost.len(),usize::from(matches!(mode,0|2|5)));
   if !lost.is_empty(){
    let l=&lost[0];assert_eq!(l["tick"],json!(8040));
    assert_eq!(l["stillSameSeed"],json!(mode!=5));assert_eq!(l["stillOwnLowerRoot"],json!(true));
    assert_eq!(l["owner"]==ev["mother"],mode!=2);
   }
  }
  results.push(json!({"case":mode,"exactState":before,"result":r}));
 }
 let g=json!({"native":true,"exactPairs":6,"noTreatment":true,"results":results});
 fs::write(env::var("R198_RESULT").unwrap(),serde_json::to_vec(&g).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r198_field_head_fates(){
 let label=env::var("R198_CASE").unwrap();let arm=env::var("R198_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("unknown audit arm")};
 let f0=label.starts_with("f0-");
 let (mut s,input)=if f0{shelf(&label)}else{open(&label)};
 let start=s.u.simulation_ticks;let reserve=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_grass_mineral_flow_observation();s.u.start_water_flow_observation();
 active(on,false,f0);
 let mut checks=Vec::new();
 for day in 0..=END{
  if day>0{s.run(DAY);}
  let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
  assert!(!t.no_expiry);assert_eq!(u.simulation_ticks,start+day*DAY);
  assert_eq!(&u.ecology_stats()[25..=26],reserve.as_slice());
  checks.push(json!([day,u.simulation_ticks,digest(u),u.simulation_random_state(),reserve]));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let o=t.records.iter().enumerate().filter(|(i,_)|original(t,*i,f0))
  .map(|(i,r)|json!([i,r.birth,r.finish.map(|(at,c)|(at,format!("{c:?}")))]))
  .collect::<Vec<_>>();
 let originals=t.records.iter().enumerate().filter_map(|(i,r)|{
  if r.species!=Species::Seed||r.arrival{return None;}
  let p=r.parent?;
  original(t,p,f0).then(||json!([i,p,r.birth,r.finish.map(|(at,c)|(at,format!("{c:?}")))]))
 }).collect::<Vec<_>>();
 let marks=take().map(outline);
 let result=json!({"case":label,"arm":arm,"normalAge":true,"f0":f0,"opening":input,
   "checks":checks,"actualOriginalOwners":o,"actualDirectSeeds":originals,"trace":marks});
 fs::write(env::var("R198_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
