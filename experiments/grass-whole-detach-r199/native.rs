use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;

#[derive(Clone,Copy)]
struct Anchor { body:usize, soil:usize, role:Species }
struct Frame { tick:u32, roots:usize, parts:usize, via:&'static str, holds:Vec<Anchor> }
#[derive(Clone,Copy)]
struct Action { tick:u32, kind:&'static str, owner:Option<usize> }
#[derive(Default)]
struct Chain {
 fixture:bool, f0:bool,
 last:BTreeMap<usize,Frame>, embryos:BTreeMap<usize,Frame>,
 beds:BTreeSet<usize>, bodies:BTreeSet<usize>,
 events:BTreeMap<usize,Vec<Action>>, losses:BTreeMap<usize,Value>,
}
thread_local!{static TAPE:RefCell<Option<Chain>>=const{RefCell::new(None)};}
fn active(on:bool,fixture:bool,f0:bool){
 TAPE.with(|t|*t.borrow_mut()=on.then(||Chain{fixture,f0,..Chain::default()}));
}
fn take()->Option<Chain>{TAPE.with(|t|t.borrow_mut().take())}
fn support(s:Species)->bool{matches!(s,Species::Soil|Species::Organic)}
fn adjacent(u:&Universe,i:usize)->[Option<usize>;3]{
 let h=u.height as usize;
 [(i%h+1<h).then_some(i+1),i.checked_sub(h),(i+h<u.cells.len()).then_some(i+h)]
}
fn enrollment(t:&Trial,owner:usize,f0:bool)->Option<u8>{
 let r=&t.records[owner];
 if r.species!=Species::Plant||r.arrival{return None;}
 if f0{
   if r.parent.is_none(){return Some(0);}
 }else if r.parent.is_some_and(|id|{
   let s=&t.records[id];s.species==Species::Seed&&s.parent.is_none()&&!s.arrival
 }){return Some(0);}
 let g=r.parent?;let a=&t.records[g];if a.arrival||a.species!=Species::Seed{return None;}
 let m=a.parent?;let b=&t.records[m];if b.species!=Species::Plant||b.arrival{return None;}
 if f0{return b.parent.is_none().then_some(1);}
 b.parent.is_some_and(|ss|{
  let s=&t.records[ss];s.species==Species::Seed&&!s.arrival&&s.parent.is_none()
 }).then_some(1)
}

#[derive(Clone,Copy)]
pub(crate) struct Leg { from:Cell, heat:i16, source:usize, dest:usize, swap:bool }
pub(crate) fn before_move(u:&Universe,src:usize,dst:usize,swap:bool)->[Option<Leg>;2]{
 TAPE.with(|slot|{
  let t=slot.borrow();
  let Some(t)=t.as_ref() else{return [None,None];};
  let leg=|a:usize,b:usize| (t.beds.contains(&a)&&support(u.cells[a].species))
      .then_some(Leg{from:u.cells[a],heat:u.temperatures[a],source:a,dest:b,swap});
  [leg(src,dst),if swap{leg(dst,src)}else{None}]
 })
}
pub(crate) fn after_move(u:&Universe,_src:usize,_dst:usize,reads:[Option<Leg>;2]){
 if reads[0].is_none()&&reads[1].is_none(){return;}
 TAPE.with(|slot|{
  let mut t=slot.borrow_mut();let t=t.as_mut().unwrap();
  for l in reads.iter().flatten(){
   if l.source==l.dest||support(u.cells[l.source].species){continue;}
   let after=u.cells[l.dest];
   if (after.species,after.ra,after.rb,u.temperatures[l.dest])!=(l.from.species,l.from.ra,l.from.rb,l.heat){continue;}
   let h=u.height as usize;let (y,yy)=(l.source%h,l.dest%h);
   let k=if l.from.species==Species::Organic{"OrganicMoved"}
      else if l.from.rb==0&&!l.swap&&yy==y+1&&l.source/h!=l.dest/h{"DrySoilDownSlope"}
      else {"OtherSoilMoved"};
   t.events.entry(l.source).or_default().push(Action{tick:u.simulation_ticks,kind:k,owner:None});
  }
 })
}
pub(crate) fn fungus_recast(u:&Universe,j:usize,prior:Cell){
 TAPE.with(|slot|{
  let mut t=slot.borrow_mut();let Some(t)=t.as_mut()else{return;};
  if !t.beds.contains(&j){return;}
  assert_eq!((prior.species,u.cells[j].species),(Species::Organic,Species::Fungus));
  assert_eq!(botany::nutrient(prior.ra),botany::nutrient(u.cells[j].rb)+1);
  let tr=u.life_trial.as_ref().unwrap();
  let who=tr.positions[j].expect("living native fungus replaced organic");
  assert_eq!(tr.records[who].species,Species::Fungus);
  t.events.entry(j).or_default().push(Action{tick:u.simulation_ticks,kind:"FungusRecast",owner:None});
 })
}
pub(crate) fn tissue_exit(u:&Universe,i:usize,cause:&Outcome){
 TAPE.with(|slot|{
  let mut t=slot.borrow_mut();let Some(t)=t.as_mut()else{return;};
  if matches!(cause,Outcome::Detached)||!t.bodies.contains(&i)||u.cells[i].species!=Species::Plant{return;}
  let tr=u.life_trial.as_ref().unwrap();
  let who=tr.positions[i].expect("actuated root tissue");
  let k=match cause {
   Outcome::Eaten=>"RootTissueEaten",Outcome::Exhausted=>"RootTissueExhausted",
   Outcome::Expired=>"RootTissueExpired",Outcome::SeedSet=>"RootTissueSeedSet",
   Outcome::LeafFall=>"RootTissueLeafFall",Outcome::Hazard|Outcome::Temperature=>"RootTissueHazard",
   _=>"RootTissueOtherActual",
  };
  t.events.entry(i).or_default().push(Action{tick:u.simulation_ticks,kind:k,owner:Some(who)});
 })
}
pub(crate) fn germinated(u:&Universe,i:usize,j:usize,prior:Cell,dw:u8,dn:u8,visible:bool){
 if !visible{return;}
 TAPE.with(|slot|{
  let mut t=slot.borrow_mut();let Some(t)=t.as_mut()else{return;};let tr=u.life_trial.as_ref().unwrap();
  let who=tr.positions[i].expect("actual visible new plant");
  if !t.fixture&&enrollment(tr,who,t.f0).is_none(){return;}
  let after=u.cells[j];
  assert_eq!(prior.species,after.species);assert!(support(prior.species));
  let units=|c:Cell| if c.species==Species::Soil{(c.rb,c.ra)}else{(botany::water(c.ra),botany::nutrient(c.ra))};
  let(a,b)=units(prior);let(c,d)=units(after);assert_eq!((a-c,b-d),(dw,dn));
  let holds=adjacent(u,i).iter().flatten().copied().filter_map(|q|{
   let role=u.cells[q].species;
   support(role).then_some(Anchor{body:i,soil:q,role})
  }).collect::<Vec<_>>();
  assert!(holds.iter().any(|z|z.soil==j));
  for q in &holds{t.beds.insert(q.soil);t.bodies.insert(i);}
  assert!(t.embryos.insert(who,Frame{tick:u.simulation_ticks,roots:1,parts:1,via:"visiblePaidGermination",holds}).is_none());
 })
}

fn outcome(u:&Universe,obs:&Chain,past:Option<&Frame>,whose:usize,parts:usize,birth:u32)->Value{
 let now=u.simulation_ticks;
 let Some(p)=past.filter(|x|x.tick.saturating_add(8)==now)else{
  return json!({"owner":whose,"born":birth,"tick":now,"bodyPartsBeforeCleanup":parts,"explanation":"NoExactPriorRootFrame","contacts":[]});
 };
 let tr=u.life_trial.as_ref().unwrap();let mut cats=BTreeSet::new();let mut contacts=Vec::new();
 for a in &p.holds{
  let live_here=u.cells[a.body].species==Species::Plant&&tr.positions[a.body]==Some(whose);
  let still_bed=support(u.cells[a.soil].species);
  let mut found:Vec<&Action>=Vec::new();
  if !still_bed {
   if let Some(v)=obs.events.get(&a.soil){found.extend(v.iter().filter(|x|x.owner.is_none()&&p.tick<=x.tick&&x.tick<=now));}
  }
  if !live_here {
   if let Some(v)=obs.events.get(&a.body){found.extend(v.iter().filter(|x|x.owner==Some(whose)&&p.tick<=x.tick&&x.tick<=now));}
  }
  let known=if found.len()==1&&((still_bed&& !live_here) || (!still_bed&&live_here)){
   found[0].kind
  }else if still_bed&&live_here{"ContactValueInconsistency"}else if found.len()>1{"MultipleActualActions"}else{"NoSingleWitness"};
  cats.insert(known);
  contacts.push(json!({"body":a.body,"bed":a.soil,"oldBed":a.role,
    "newBed":u.cells[a.soil].species,"samePlantCell":live_here,"category":known,
    "actualMovesOrRemovals":found.into_iter().map(|x|[json!(x.tick),json!(x.kind),json!(x.owner)]).collect::<Vec<_>>()}));
 }
 let tag=if cats.is_empty(){"OnlyIndirectOrNoOwnContact"}
    else if cats.len()!=1{"MixedContactCauses"}
    else{*cats.iter().next().unwrap()};
 json!({"owner":whose,"born":birth,"tick":now,"bodyPartsBeforeCleanup":parts,
   "prior":[p.tick,p.roots,p.parts,p.via],"explanation":tag,"contacts":contacts})
}

pub(crate) fn root_phase(u:&Universe,plants:&[usize],rooted:&[bool]){
 TAPE.with(|slot|{
  let mut ch=slot.borrow_mut();let Some(ch)=ch.as_mut()else{return;};let tr=u.life_trial.as_ref().unwrap();
  let now=u.simulation_ticks;
  let mut groups:BTreeMap<usize,Frame>=BTreeMap::new();
  for &i in plants {
   let who=tr.positions[i].expect("actual stock transport Plant");
   if !ch.fixture&&enrollment(tr,who,ch.f0).is_none(){continue;}
   let g=groups.entry(who).or_insert(Frame{tick:now,roots:0,parts:0,via:"actualPriorRetainedNativeRootPass",holds:Vec::new()});
   g.parts+=1;
   if rooted[i]{
    g.roots+=1;
    for q in adjacent(u,i).iter().flatten().copied(){
     let role=u.cells[q].species;
     if support(role){g.holds.push(Anchor{body:i,soil:q,role});}
    }
   }
  }
  for (&who,g) in &groups{
   if g.roots>0||g.parts!=tr.records[who].parts[0]{continue;}
   let prev=ch.last.get(&who).or_else(||ch.embryos.get(&who));
   let row=outcome(u,ch,prev,who,g.parts,tr.records[who].birth);
   assert!(ch.losses.insert(who,row).is_none());
  }
  groups.retain(|_,g|g.roots>0);
  let mut beds=BTreeSet::new();let mut bodies=BTreeSet::new();
  for g in groups.values(){for z in &g.holds{beds.insert(z.soil);bodies.insert(z.body);}}
  ch.last=groups;ch.events.clear();ch.embryos.clear();ch.beds=beds;ch.bodies=bodies;
 })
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
    let p=PathBuf::from(env::var("R199_OPEN").unwrap());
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
  "f0-g-s"=>(1552157321,0,false,18),
  "f0-g-a"=>(3282774151,64,true,23),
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

fn fixture(name:u8,rng:u32,on:bool)->Option<(String,Option<Value>)>{
 use Species::*;
 let mut s=Scenario::new(10,13);s.u.seed_initial_simulation(rng);
 let(x,y)=(4,4);
 let piece=s.idx(x,y);
 match name{
  0|1=>{
   s.set_with(x,y,Plant,66,botany::pack(1,1));
   s.set_with(x,y+1,Soil,4,0);s.set(x,y+2,Stone);
   if name==1{s.set_with(x-1,y,Soil,4,1);}
  }
  2=>{
   s.set_with(x,y,Plant,65,botany::pack(1,1));
   s.set_with(x,y+1,Organic,botany::pack(2,4),0);
   s.set(x,y+2,Stone);
   s.set_with(x+1,y+1,Fungus,74,botany::pack(4,2));
  }
  3=>{
   s.set_with(x,y-1,Plant,1,0);s.set_with(x-1,y-1,Soil,5,0);
   s.set(x-1,y,Stone);
  }
  4=>{
   s.set_with(x,y,Seed,30,0);
   s.set_with(x,y+1,Organic,botany::pack(2,4),0);
  }
  _=>unreachable!()
 }
 s.u.temperatures.fill(18);
 Trial::start(&mut s.u,false);
 if name==3{
  let root=s.idx(x,y-1);
  lifecycle::born(&mut s.u,root);
  crate::lifetime::grow(&mut s.u,root,piece,Plant,false);
  s.u.cells[piece]=crate::Cell{species:Plant,ra:1,rb:0,clock:0};
  s.u.birth[piece]=s.u.birth[root];
 }else{lifecycle::born(&mut s.u,piece);}
 let wn=s.u.ecology_stats()[25..=26].to_vec();
 active(on,true,true);
 s.u.simulation_ticks=if name==3{8072}else{8032};s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
 if name==4{
  botany::step_cell(&mut s.u,x,y,100);
  if s.u.cells[piece].species!=Plant{assert!(take().is_some()==on);return None;}
 }else{botany::transport(&mut s.u);}
 let owner=s.u.life_trial.as_ref().unwrap().positions[piece].unwrap();
 let k=s.idx(x,y+1);
 let c=s.u.cells[k];
 match name{
  0|1=>{
   crate::species::update_soil(c,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
   assert_eq!(s.u.cells[k].species,Empty);
  }
  2=>{
   botany::step_cell(&mut s.u,x+1,y+1,100);
   if s.u.cells[k].species!=Fungus{assert!(take().is_some()==on);return None;}
  }
  3=>{
   assert_eq!((s.u.simulation_ticks as usize/8+s.idx(x,y-1))%8,0);
   botany::step_cell(&mut s.u,x,y-1,100);
   assert_eq!(s.u.cells[s.idx(x,y-1)].species,Organic);
   assert_eq!(s.u.cells[s.idx(x-1,y-1)].species,Soil);
  }
  4=>{
   crate::species::update_organic(c,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
   assert_eq!(s.u.cells[k].species,Empty);
  }
  _=>unreachable!(),
 }
 s.u.simulation_ticks+=8;s.u.marks.clear();
 botany::transport(&mut s.u);
 let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
 assert_eq!(&s.u.ecology_stats()[25..=26],wn.as_slice());
 let terminal=tr.records[owner].finish.as_ref().map(|(at,out)|(*at,format!("{out:?}")));
 if name==1 {
    assert!(terminal.is_none());assert_eq!(s.u.cells[piece].species,Plant);
 }else{
    assert_eq!(terminal,Some((if name==3{8080}else{8040},"Detached".to_string())));
    assert_eq!(s.u.cells[piece].species,Organic);
 }
 let logs=take().map(|ch|{
  if name==1{assert!(ch.losses.is_empty());json!(null)}
  else{assert_eq!(ch.losses.len(),1);ch.losses[&owner].clone()}
 });
 Some((digest(&s.u),logs))
}
#[test]
#[ignore]
fn r199_native_detach_guard(){
 let cases=["DrySoilDownSlope","RetainedAlternateRoot","FungusRecast","RootTissueExhausted","OrganicMoved"];
 let mut results=Vec::new();
 for (i,kind) in cases.iter().copied().enumerate(){
  let id=i as u8;
  let seed=(1..=128).find(|&r|fixture(id,r,false).is_some()).unwrap();
  let (a,off)=fixture(id,seed,false).unwrap();
  let (b,on)=fixture(id,seed,true).unwrap();
  assert!(off.is_none());assert_eq!(a,b);
  let proof=on.unwrap();
  if id==1{assert!(proof.is_null());}
  else{
   assert_eq!(proof["explanation"],json!(kind));
   assert_eq!(proof["tick"],json!(if id==3{8080}else{8040}));
   assert_eq!(proof["contacts"].as_array().unwrap().len(),1);
   if id==4{assert_eq!(proof["prior"][3],json!("visiblePaidGermination"));}
  }
  results.push(json!({"case":id,"kind":kind,"rng":seed,"exactState":a,"receipt":proof}));
 }
 let g=json!({"native":true,"noTreatment":true,"exactPairs":5,"results":results});
 fs::write(env::var("R199_RESULT").unwrap(),serde_json::to_vec(&g).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r199_field_whole_fate(){
 let label=env::var("R199_CASE").unwrap();let arm=env::var("R199_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("unknown audit arm")};
 let f0=label.starts_with("f0-");
 let (mut s,input)=if f0{shelf(&label)}else{open(&label)};
 let start=s.u.simulation_ticks;let budget=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_grass_mineral_flow_observation();s.u.start_water_flow_observation();
 active(on,false,f0);
 let mut checks=Vec::new();
 for day in 0..=END{
  if day>0{s.run(DAY);}
  let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
  assert!(!t.no_expiry);assert_eq!(u.simulation_ticks,start+day*DAY);
  assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
  checks.push(json!([day,u.simulation_ticks,digest(u),u.simulation_random_state(),budget]));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let cohort=t.records.iter().enumerate().filter_map(|(i,r)|enrollment(t,i,f0).map(|group|{
  json!([i,group,r.birth,r.finish.map(|(at,c)|(at,format!("{c:?}")))])
 })).collect::<Vec<_>>();
 let direct=t.records.iter().enumerate().filter_map(|(i,r)|{
  if r.species!=Species::Seed||r.arrival{return None;}
  let o=r.parent?;
  (enrollment(t,o,f0)==Some(0)).then(||json!([i,o,r.birth,r.finish.map(|(at,c)|(at,format!("{c:?}")))]))
 }).collect::<Vec<_>>();
 let trace=take().map(|ch|ch.losses);
 let x=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":input,"checks":checks,
  "actualCohorts":cohort,"actualDirectSeeds":direct,"wholeDetachTrace":trace});
 fs::write(env::var("R199_RESULT").unwrap(),serde_json::to_vec(&x).unwrap()).unwrap();
}
