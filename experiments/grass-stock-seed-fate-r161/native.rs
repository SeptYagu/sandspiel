use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
const CUT:u32=28;
const WITNESS:u32=7;
#[derive(Default)]
struct Tape {
    fixture: bool, windows:BTreeMap<usize,Window>,
}
#[derive(Default)]
struct Window {
    sample:[u64;9], routes:[u64;3], no_overlap:[u64;8], mixed:u64,
    first:Option<u32>, last:Option<u32>, first_ready:Option<u32>, first_mask:u16,
}
thread_local! {static TAPE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn active(on:bool,fixture:bool){TAPE.with(|q|*q.borrow_mut()=on.then(||Tape{fixture,..Tape::default()}));}
fn take()->Option<Tape>{TAPE.with(|q|q.borrow_mut().take())}
pub(crate) fn is_active()->bool {TAPE.with(|t|t.borrow().is_some())}
fn actual_opening_parent(t:&Trial,p:usize)->bool {
    let v=&t.records[p];
    v.species==Species::Plant && !v.arrival && v.parent.is_some_and(|s|{
        let seed=&t.records[s];
        seed.species==Species::Seed && seed.parent.is_none() && !seed.arrival
    })
}
fn org_direct(t:&Trial,i:usize)->bool {
    let s=&t.records[i];
    s.species==Species::Seed && !s.arrival && s.parent.is_some_and(|p|actual_opening_parent(t,p))
}
pub(crate) fn observe(u:&Universe,id:Option<usize>,i:usize,gate:usize,mask:u16,route:usize) {
 TAPE.with(|m|{
    let mut m=m.borrow_mut();let Some(m)=m.as_mut()else{return;};
    let Some(t)=u.life_trial.as_ref()else{return;};
    let id=id.expect("actual projected stock Seed");
    assert_eq!(t.records[id].species,Species::Seed);
    assert_eq!(u.cells[i].species,Species::Seed);
    assert!(gate<8&&route<=1);
    if !m.fixture&&!org_direct(t,id){return;}
    let age=u.simulation_ticks-t.records[id].birth;
    if age>=WITNESS*DAY{return;}
    let w=m.windows.entry(id).or_default();
    if w.first.is_none(){w.first=Some(age);w.first_mask=mask;}
    w.last=Some(age);
    w.sample[gate]+=1;w.routes[route]+=1;
    if gate==0{assert_eq!(mask,0);if w.first_ready.is_none(){w.first_ready=Some(age);}}
    else if mask.count_ones()==1 {w.no_overlap[mask.trailing_zeros() as usize]+=1;}
    else{w.mixed+=1;}
 });
}
pub(crate) fn observe_closed_bank(u:&Universe,id:Option<usize>,i:usize){
 TAPE.with(|m|{
    let mut m=m.borrow_mut();let Some(m)=m.as_mut()else{return;};
    let Some(t)=u.life_trial.as_ref()else{return;};
    let id=id.expect("actual hidden stock Seed");
    assert_eq!(t.records[id].species,Species::Seed);
    assert_eq!(u.cells[i].species,Species::Plant);
    assert_ne!(u.cells[i-1].species,Species::Empty);
    if !m.fixture&&!org_direct(t,id){return;}
    let age=u.simulation_ticks-t.records[id].birth;
    if age>=WITNESS*DAY{return;}
    let w=m.windows.entry(id).or_default();
    w.sample[8]+=1;w.routes[2]+=1;
 });
}
fn render(m:Tape)->Value {
 json!(m.windows.into_iter().map(|(i,w)|json!({"id":i,"gate":w.sample,"paths":w.routes,
     "only":w.no_overlap,"overlap":w.mixed,"first":w.first,"last":w.last,"firstReady":w.first_ready,"firstMask":w.first_mask})).collect::<Vec<_>>())
}
fn faces(i:usize,h:usize,l:usize)->[Option<usize>;4] {
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
  if i+h<l{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
// The same conservative own-tissue rooted and physically graze-eligible definition
// used in the historical stock measurements. This is not an observed bite.
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>){
 let u=&s.u;let r=u.life_trial.as_ref().unwrap();
 let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
 for (i,c) in u.cells.iter().enumerate(){
   if c.species==Species::Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)){
     seen[i]=true;q.push_back(i);
   }
 }
 let mut roots=BTreeSet::new();let mut food=BTreeSet::new();
 while let Some(i)=q.pop_front(){
   let owner=r.positions[i].expect("actual rooted tissue owner");
   let n=faces(i,s.h,u.cells.len());
   roots.insert(owner);
   if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Species::Mite|Species::Fungus)){
       food.insert(owner);
   }
   for j in n.iter().flatten().copied(){
     if !seen[j]&&u.cells[j].species==Species::Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
   }
 }
 (roots,food)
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
    let p=PathBuf::from(env::var("R161_OPEN").unwrap());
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
fn r161_native_stock_fate(){
 let trial=|mode:u8,on:bool|{
   let mut s=Scenario::new(5,9);s.u.seed_initial_simulation(801947352);
   let x=2;let y=3;let i=s.idx(x,y);
   s.set_with(x,y,Species::Seed,30,0);
   s.set_with(x,y+1,Species::Soil,if mode==2 {0}else{4},if mode==1||mode==2 {0}else{4});
   s.u.temperatures.fill(18);
   if mode==3{s.u.temperatures[i]=-13;}
   if mode==4{
     s.set_with(x,y+1,Species::Plant,80,botany::pack(1,0));
     s.set_with(x,y+2,Species::Soil,4,4);
   }
   Trial::start(&mut s.u,false);
   lifecycle::born(&mut s.u,i);
   let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
   let budget=s.u.ecology_stats()[25..=26].to_vec();
   active(on,true);
   if mode==4{
      assert!(crate::shared_bed::try_park(&mut s.u,i));
      s.set(x,y,Species::Wall);
      crate::shared_bed::step(&mut s.u);
      assert_eq!(s.u.shared_bed.count_parked_grass_seeds(),1);
   }else{
      for _ in 0..48{
          s.u.simulation_ticks+=8;s.u.marks.clear();
          if s.u.cells[i].species!=Species::Seed{break;}
          botany::step_cell(&mut s.u,x,y,100);
      }
      assert_eq!(s.u.cells[i].species,match mode{0=>Species::Plant,3=>Species::Organic,_=>Species::Seed});
   }
   assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
   let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
   let finish=tr.records[id].finish.map(|(t,c)|(t,format!("{c:?}")));
   if mode==0{assert!(tr.records.iter().any(|r|r.species==Species::Plant&&r.parent==Some(id)));}
   (digest(&s.u),id,finish,take())
 };
 let mut cases=Vec::new();
 for mode in 0..=4 {
   let (a,id,end,t)=trial(mode,true);let (b,n,end0,off)=trial(mode,false);
   assert_eq!((a,id,&end),(b,n,&end0));assert!(off.is_none());
   let t=t.unwrap();let w=&t.windows[&id];
   match mode {
     0=>{assert!(w.sample[0]>0);assert_eq!(end.as_ref().unwrap().1,"Germinated");}
     1=>{assert!(w.no_overlap[2]>0);assert!(w.first_ready.is_none());assert!(end.is_none());}
     2=>{assert!(w.mixed>0&&w.first_mask==((1<<2)|(1<<3)));assert!(end.is_none());}
     3=>{assert_eq!(w.no_overlap[4],1);assert_eq!(end.as_ref().unwrap().1,"Temperature");}
     _=>{assert_eq!(w.sample[8],1);assert_eq!(w.routes[2],1);assert!(w.first_ready.is_none()&&end.is_none());}
   }
   cases.push(json!({"mode":mode,"birthOutcome":end,"probe":render(t)}));
 }
 let r=json!({"native":true,"exactPairs":5,"noTreatment":true,"cases":cases});
 fs::write(env::var("R161_RESULT").unwrap(),serde_json::to_vec(&r).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r161_normal_seed_fate(){
 let label=env::var("R161_CASE").unwrap();let arm=env::var("R161_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
 let (mut s,input)=open(&label);
 let start=s.u.simulation_ticks;let reserve=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
 active(on,false);
 let mut check=Vec::new();let mut viable=BTreeMap::new();
 for d in 0..=END{
   if d>0{s.run(DAY);}
   let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
   assert!(!t.no_expiry);assert_eq!(u.simulation_ticks,start+d*DAY);
   assert_eq!(&u.ecology_stats()[25..=26],reserve.as_slice());
   check.push(json!([d,u.simulation_ticks,digest(u),u.simulation_random_state(),reserve]));
   let (roots,food)=rooted_food(&s);
   for (i,c) in t.records.iter().enumerate(){
     if c.species!=Species::Plant||c.arrival||!(WITNESS*DAY..(WITNESS+1)*DAY).contains(&(u.simulation_ticks-c.birth)){continue;}
     if let Some(j)=c.parent{
        if org_direct(t,j)&&t.records[j].birth<=start+CUT*DAY&&c.birth<t.records[j].birth+WITNESS*DAY{
            assert!(viable.insert(i,json!([i,j,c.birth,u.simulation_ticks,roots.contains(&i),food.contains(&i)])).is_none());
        }
     }
   }
 }
 let t=s.u.life_trial.as_ref().unwrap();
 let mut germs=BTreeMap::new();
 for (i,p) in t.records.iter().enumerate(){
   if p.species==Species::Plant&&!p.arrival{
     if let Some(j)=p.parent {if org_direct(t,j){
        assert!(germs.insert(j,json!([i,p.birth,p.finish.map(|(q,c)|(q,format!("{c:?}")))])).is_none());
     }}
   }
 }
 let body=t.records.iter().enumerate().filter(|&(i,_)|org_direct(t,i))
     .map(|(i,r)|json!({"id":i,"parent":r.parent.unwrap(),"born":r.birth,
        "finish":r.finish.map(|(p,k)|(p,format!("{k:?}"))),"germ":germs.get(&i)})).collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"normalAge":true,"opening":input,"checks":check,
     "trueBodies":body,"livingAtSevenDays":viable.values().collect::<Vec<_>>(),"trace":take().map(render)});
 fs::write(env::var("R161_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
