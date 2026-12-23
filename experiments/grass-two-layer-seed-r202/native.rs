use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Seen{first:Option<Value>,first_ready:Option<u32>,eligible:u32,last_unit:u32,paid:Option<Value>}
#[derive(Default)]
struct Tape{using:bool,seen:BTreeMap<usize,Seen>,meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FIELD:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FIELD.with(|p|p.borrow().is_some())}
fn start(using:bool){FIELD.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape{using,..Tape::default()});});}
fn take()->Tape{FIELD.with(|p|p.borrow_mut().take().unwrap())}
pub(crate) struct Probe{pub(crate) lower:usize,pub(crate) pay:bool,id:usize,i:usize,tick:u32,w:u8,n:u8,sample:Value}
pub(crate) fn probe(u:&Universe,i:usize,dry:bool,normal_ready:bool)->Option<Probe>{
 use Species::*;
 let h=u.height as usize;
 let tr=u.life_trial.as_ref()?;
 let id=tr.positions[i].expect("visible Seed before paid transition");
 let source=u.cells[i];assert_eq!(source.species,Seed);assert_eq!(tr.records[id].species,Seed);
 let tick=u.simulation_ticks;
 if normal_ready{
  FIELD.with(|p|{p.borrow_mut().as_mut().unwrap().seen.entry(id).or_default().first_ready.get_or_insert(tick);});
  return None;
 }
 if !dry||i%h+2>=h || botany::water(source.rb)!=0 || botany::nutrient(source.rb)>=botany::MAX_RESERVE{return None;}
 let (a,b)=(u.cells[i+1],u.cells[i+2]);let (ta,tb)=(u.temperatures[i+1],u.temperatures[i+2]);
 if a.species!=Soil||b.species!=Soil||a.rb!=0||a.ra==0||ta<=0||b.rb==0||tb<=0{return None;}
 assert!(b.rb<=botany::MAX_WATER);
 let sample=json!({"id":id,"i":i,"tick":tick,"surfaceN":a.ra,"surfaceW":a.rb,"lowerW":b.rb,
      "surfaceTemp":ta,"lowerTemp":tb,"originalSeedN":botany::nutrient(source.rb),"lowerN":b.ra});
 let pay=FIELD.with(|p|{
  let mut p=p.borrow_mut();let t=p.as_mut().unwrap();let z=t.seen.entry(id).or_default();
  if z.first.is_none(){z.first=Some(sample.clone());}
  z.eligible+=1;z.last_unit+=u32::from(b.rb==1);
  t.using
 });
 Some(Probe{lower:i+2,pay,id,i,tick,w:b.rb,n:a.ra,sample})
}
pub(crate) fn paid(u:&Universe,i:usize,p:Probe,dw:u8,dn:u8){
 use Species::*;
 assert!(p.pay);assert_eq!((p.i,p.tick,dw,dn),(i,u.simulation_ticks,1,1));
 assert_eq!((u.cells[i+1].species,u.cells[i+1].ra,u.cells[i+1].rb),(Soil,p.n-1,0));
 assert_eq!((u.cells[p.lower].species,u.cells[p.lower].rb),(Soil,p.w-1));
 assert_eq!(u64::from(u.cells[p.lower].ra),p.sample["lowerN"].as_u64().unwrap());
 assert_eq!((u.cells[i].species,u.cells[i].ra,botany::water(u.cells[i].rb)),(Plant,55,1));
 let tr=u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();
 let newborn=&tr.records[id];assert_eq!((newborn.parent,newborn.birth),(Some(p.id),p.tick));
 assert_eq!(tr.records[p.id].finish,Some((p.tick,Outcome::Germinated)));
 assert_eq!(u64::from(botany::nutrient(u.cells[i].rb)),p.sample["originalSeedN"].as_u64().unwrap()+1);
 let proof=json!({"trace":p.sample,"child":id,"topNAfter":u.cells[i+1].ra,"topWAfter":u.cells[i+1].rb,"lowerWAfter":u.cells[p.lower].rb});
 FIELD.with(|p0|{
  let mut p0=p0.borrow_mut();let z=p0.as_mut().unwrap().seen.get_mut(&p.id).unwrap();
  assert!(z.paid.replace(proof).is_none());
 });
}

pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 assert_eq!(a.species,u.cells[i].species);assert!(u.cells[i].ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 FIELD.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();p.meals[k]+=1;p.meal_energy[k]+=u32::from(u.cells[i].ra-a.ra);});
}
fn state(u:&Universe)->String{
 let data=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
   "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"weather":u.weather_checkpoint(),
   "rng":u.simulation_random_state(),"bed":u.shared_bed_checkpoint(),"trial":u.life_trial,
   "seedBirth":u.grass_seed_birth_observation(),"seedGermination":u.grass_germination_observation()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}
fn meals()->([u32;6],[u32;6]){FIELD.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}

const R202_DAY:u32=crate::climate::DAY_TICKS;
const R202_CUT:u32=42;
const R202_END:u32=R202_CUT+7;
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u; let r=u.life_trial.as_ref().unwrap();
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut rooted=BTreeSet::new();let mut food=BTreeSet::new();let mut cells=0;
    while let Some(i)=q.pop_front(){
      let owner=r.positions[i].expect("real rooted owner");rooted.insert(owner);
      let n=faces(i,s.h,u.cells.len());
      if u.cells[i].ra>=46 && n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
          food.insert(owner);cells+=1;
      }
      for j in n.iter().flatten().copied(){
        if !seen[j]&&u.cells[j].species==Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
      }
    }
    (rooted,food,cells)
}
fn full_field_state(u:&Universe)->String{
    let data=json!({"physicalAndLineage":state(u),"waterFlow":u.water_flow_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation(),"trueAmbients":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}
fn active_surface(s:&Scenario)->u32{
    s.u.cells.iter().enumerate().filter(|(i,c)|{
     i%s.h>0&&c.species==Species::Soil&&c.ra>0&&c.rb>0&&s.u.temperatures[*i]>0
       &&matches!(s.u.cells[*i-1].species,Species::Empty|Species::Seed|Species::Plant|Species::Organic)
    }).count() as u32
}
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(1957308641u32,0,1,false),"f0-g-a"=>(2742519367u32,64,3,true),
          _=>panic!("unknown frozen 100-founder case")};
       let (n,h,y)=(301,17,9);
       let mut s=Scenario::new(n,h);s.u.test_shared_bed=true;
       s.u.seed_initial_simulation(rng);
       s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
       for x in 0..n {s.set(x,16,Wall);}
       for k in 0..100 {s.set_with(1+3*k,y,Plant,55,crate::botany::pack(1,1));}
       if web{
          for patch in 0..10{
              let x=3+30*patch;s.set(x,y,Wood);
              s.set_with(x+6,y,Organic,crate::botany::pack(2,4),0);
              let pool=s.idx(x+12,y+1);
              assert!(s.u.cells[pool].species==Soil&&s.u.cells[pool].rb>=2);
              s.u.cells[pool].rb-=1;s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
          }
          for x in [35,185]{s.set(x,y-1,Predator);}
       }
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*R202_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R202_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R202_OPEN").unwrap());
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
    (s,m,false)
}
fn true_grass_seed(t:&Trial,j:usize,f0:bool,roster:&BTreeSet<usize>)->bool {
    use Species::*;
    let a=&t.records[j];
    if a.species!=Seed||a.arrival{return false;}
    let Some(parent)=a.parent else{return false;};
    let b=&t.records[parent];
    if b.species!=Plant||b.arrival{return false;}
    if f0 {roster.contains(&parent)} else {b.parent.is_some_and(|p|roster.contains(&p))}
}
#[test]
#[ignore]
fn r202_field_split_water(){
 use Species::*;
 let label=env::var("R202_CASE").unwrap();
 let arm=env::var("R202_ARM").unwrap();
 let using=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("frozen field mode")};
 let (mut s,m,f0)=open(&label);
 start(using);
 let start=s.u.simulation_ticks();
 let role=if f0{Plant}else{Seed};
 let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
    (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(i)).collect();
 assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut durable=Vec::new();let mut seen=BTreeSet::new();
 for d in 0..=R202_END{
    if d>0{s.run(R202_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R202_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R202_CUT*R202_DAY
          ||!(7*R202_DAY..8*R202_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R202_CUT*R202_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
    let animal=|kind:Species|t.records.iter().filter(|r|r.species==kind&&!r.arrival&&r.parent.is_some_and(|k|t.records[k].species==kind)).count();
    let (meal_count,meal_energy)=meals();
    days.push(json!({"day":d,"tick":tick,"state":full_field_state(u),"budget":budget,"seeds":direct,"foliage":foliage,
        "grass":q[Plant as usize],"seedsInStock":q[Seed as usize],"fungi":q[Fungus as usize],"mites":q[Mite as usize],
        "predators":q[Predator as usize],"fungalBirths":animal(Fungus),"miteBirths":animal(Mite),"predatorBirths":animal(Predator),
        "typedMeals":meal_count,"typedMealEnergy":meal_energy,"water":water,"minerals":m_ledger,"wetFertileSurface":active_surface(&s),
        "organic":q[Organic as usize],"naturalArrivalsNotOffspring":u.natural_colony_arrivals()}));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let parents:Vec<_>=if f0{roster.iter().map(|&id|{
    let (end,reason)=t.records[id].finish.expect("inactive shelf cannot censor a true 100 original parent cohort");
    assert!((start..=start+R202_CUT*R202_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R202_CUT*R202_DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let e=take();
 let qualifies=|&owner:&usize|{
  let m=&t.records[owner];!m.arrival&&m.species==Plant&&
   if f0{roster.contains(&owner)}else{m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let life=t.records.iter().enumerate().filter(|(i,_)|qualifies(i)).map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let effects=e.seen.iter().filter(|(_,q)|q.eligible>0).map(|(&id,q)|{
  let seed=&t.records[id];
  json!({"id":id,"mother":seed.parent,"born":seed.birth,"actualFamily":true_grass_seed(t,id,f0,&roster),
    "first":q.first,"firstStockReady":q.first_ready,"eligible":q.eligible,"lastUnit":q.last_unit,"actualPaid":q.paid})
 }).collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "twoLayerWater":effects});
 fs::write(env::var("R202_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r202_native_split_water(){
 use Species::*;
 let run=|mode:u8,on:bool|{
  let mut s=Scenario::new(11,14);let (x,y)=(5,5);let i=s.idx(x,y);let j=s.idx(x,y+1);let k=s.idx(x,y+2);
  s.u.seed_initial_simulation(561627091);
  s.set_with(x,y,Seed,30,botany::pack(u8::from(mode==6),0));
  let ww=match mode{1=>3,2=>0,_=>1};
  s.set_with(x,y+1,Soil,if mode==4 {0}else{5},u8::from(mode==3));
  s.set_with(x,y+2,Soil,4,ww);
  s.set(x,y+3,Wall);
  if mode==7{s.set(x,y+2,Wall);}
  if mode==8{
     s.set_with(x,y+1,Plant,55,botany::pack(1,0));
     s.set_with(x,y+2,Soil,5,0);
     s.set_with(x,y+3,Soil,4,1);
     s.set(x,y+4,Wall);
  }
  s.u.temperatures.fill(18);if mode==5{s.u.temperatures[k]=0;}
  Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
  let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  let b=s.u.ecology_stats()[25..=26].to_vec();
  start(on);
  if mode==8{
   assert!(crate::shared_bed::try_park(&mut s.u,i));
   for _ in 0..24 {s.u.simulation_ticks+=8;s.u.marks.clear();crate::shared_bed::step(&mut s.u);}
   assert_eq!(s.u.shared_bed.count_parked_grass_seeds(),1);
  }else{
   for _ in 0..80 {
    if s.u.cells[i].species!=Seed{break;}
    s.u.simulation_ticks+=8;s.u.marks.clear();
    botany::step_cell(&mut s.u,x,y,100);
   }
  }
  let trial=s.u.life_trial.as_ref().unwrap();trial.audit(&s.u);
  assert_eq!(&s.u.ecology_stats()[25..=26],b.as_slice());
  let real=(trial.records[id].finish,trial.positions[i],s.u.cells[i],s.u.cells[j],s.u.cells[k]);
  (state(&s.u),real,take(),id)
 };
 let mut rows=Vec::new();
 for mode in 0..=8{
  let a=run(mode,false);let b=run(mode,true);assert_eq!(a.3,b.3);
  let ia=a.2.seen.get(&a.3);let ib=b.2.seen.get(&b.3);
  if mode<2{
     assert!(a.1.0.is_none() && a.1.2.species==Seed);
     assert_eq!(b.1.0.map(|(_,r)|r),Some(Outcome::Germinated));
     assert_ne!(b.1.1,Some(b.3));
     assert_eq!((b.1.2.species,b.1.2.ra,b.1.2.rb),(Plant,55,botany::pack(1,1)));
     assert_eq!((b.1.3.ra,b.1.3.rb,b.1.4.rb),(4,0,if mode==0{0}else{2}));
     let q=ib.unwrap();assert!(q.first_ready.is_none());assert_eq!(q.last_unit>0,mode==0);
     assert!(ia.unwrap().paid.is_none());assert!(q.paid.is_some());
     rows.push(json!({"mode":mode,"actualPaid":q.paid,"trueSeed":a.3,"sameCoordinate":true}));
  }else{
     assert_eq!(a.0,b.0);
     if mode==3{
        assert_eq!(a.1.0.map(|(_,r)|r),Some(Outcome::Germinated));
        assert_eq!((a.1.3.ra,a.1.3.rb,a.1.4.rb),(4,0,1));
        assert!(ib.unwrap().first_ready.is_some());
     }else{assert!(ib.is_none());}
     rows.push(json!({"mode":mode,"nativeExact":true,"existingPath":b.1.2.species}));
  }
 }
 let out=json!({"native":true,"conservation":true,"cases":rows});
 fs::write(env::var("R202_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
