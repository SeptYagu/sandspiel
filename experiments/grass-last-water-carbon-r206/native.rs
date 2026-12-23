use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Seen{first:Option<Value>,windows:u64,max_e:u8}
#[derive(Default)]
struct Tape{using:bool,seen:BTreeMap<usize,Seen>,paid:Vec<Value>,meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FIELD:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FIELD.with(|p|p.borrow().is_some())}
fn start(using:bool){FIELD.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape{using,..Tape::default()});});}
fn take()->Tape{FIELD.with(|p|p.borrow_mut().take().unwrap())}

pub(crate) struct Probe{pub(crate) use_cap:bool,owner:usize,i:usize,raw:u8,stock:u8,old_n:u8,
 anchor:usize,target:usize}
pub(crate) fn probe(u:&Universe,i:usize,light:u8,n:u8,e:u8,stock:u8)->Option<Probe>{
 use Species::*;
 if !tracking(){return None;}
 let h=u.height as usize;let ns=faces(i,h,u.cells.len());
 let anchor=ns[..3].iter().flatten().copied().find(|&j|
   matches!(u.cells[j].species,Soil|Organic)&&u.temperatures[j]>0)?;
 let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Empty)?;
 let t=u.life_trial.as_ref()?;
 let owner=t.positions[i].expect("real existing grass owner");
 assert_eq!((t.records[owner].species,u.cells[i].species),(Plant,Plant));
 assert!(light>=botany::LIGHT_MIN&&(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i]));
 assert_eq!(botany::water(u.cells[i].rb),1);
 assert_eq!(botany::nutrient(u.cells[i].rb),n);
 assert!(n>0&&e<=76&&stock==e.max((e+8).min(56)));
 let more=(e+8).min(77);assert!(more>stock);
 let using=FIELD.with(|p|{
   let mut p=p.borrow_mut();let p=p.as_mut().unwrap();
   let s=p.seen.entry(owner).or_default();s.windows+=1;s.max_e=s.max_e.max(more);
   if s.first.is_none(){s.first=Some(json!({"tick":u.simulation_ticks,"i":i,"root":anchor,
     "rootKind":u.cells[anchor].species,"rootTemp":u.temperatures[anchor],
     "light":light,"target":target,"n":n,"w":1,"raw":e,"stock":stock,"hypothetical":more}));}
   p.using
 });
 Some(Probe{use_cap:using,owner,i,raw:e,stock,old_n:n,anchor,target})
}
pub(crate) fn grown(u:&Universe,i:usize,j:usize,q:Probe,before:u8,a:u8,n:u8,e:u8){
 use Species::*;
 let role=u.cells[j].species;
 assert_eq!((q.i,q.target),(i,j));
 assert!(role==Seed||role==Plant);
 assert!(q.use_cap&&q.stock<before&&before==(q.raw+8).min(77));
 assert_eq!((n+1,a,e+30),(q.old_n,0,before));
 assert_eq!((botany::water(u.cells[j].rb),botany::nutrient(u.cells[j].rb),u.cells[j].ra),(1,0,30));
 assert!(matches!(u.cells[q.anchor].species,Soil|Organic)&&u.temperatures[q.anchor]>0);
 let t=u.life_trial.as_ref().unwrap();
 assert_eq!(t.positions[i],Some(q.owner));
 let child=t.positions[j].unwrap();
 let fresh=role==Seed;
 if fresh {
   assert_eq!((t.records[child].species,t.records[child].parent,t.records[child].birth),
     (Seed,Some(q.owner),u.simulation_ticks));
 }else{assert_eq!(child,q.owner);}
 FIELD.with(|p|{
  p.borrow_mut().as_mut().unwrap().paid.push(json!({"owner":q.owner,"tick":u.simulation_ticks,"i":i,"j":j,
   "root":q.anchor,"child":child,"seed":fresh,"before":before,"stock":q.stock,
   "motherAfter":[a,n,e],"daughter":[1,0,30],"ordinaryGrowthGateWasClosed":q.stock<65,
   "ordinarySeedEnergyGateWasClosed":fresh&&q.stock<77}));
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

const R206_DAY:u32=crate::climate::DAY_TICKS;
const R206_CUT:u32=42;
const R206_END:u32=R206_CUT+7;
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
          "f0-g-s"=>(3861550047u32,0,1,false),"f0-g-a"=>(3571041923u32,64,3,true),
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
       s.u.restore_simulation_ticks(day*R206_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R206_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R206_OPEN").unwrap());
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
fn r206_field_last_water(){
 use Species::*;
 let label=env::var("R206_CASE").unwrap();
 let arm=env::var("R206_ARM").unwrap();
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
 for d in 0..=R206_END{
    if d>0{s.run(R206_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R206_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R206_CUT*R206_DAY
          ||!(7*R206_DAY..8*R206_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R206_CUT*R206_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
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
    assert!((start..=start+R206_CUT*R206_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R206_CUT*R206_DAY&&true_grass_seed(t,*id,f0,&roster))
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
 let effects=e.seen.iter().map(|(&id,q)|json!({"id":id,"actualFamily":qualifies(&id),
     "first":q.first,"affectedPasses":q.windows,"maxPossibleE":q.max_e})).collect::<Vec<_>>();
 let commits=e.paid.iter().map(|q|{
   let owner=q["owner"].as_u64().unwrap() as usize;
   let mut q=q.clone();q["actualFamily"]=json!(qualifies(&owner));q
 }).collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,
     "realGerms":germs,"lastWaterWindows":effects,"actualPaidBranches":commits});
 fs::write(env::var("R206_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r206_native_paid_reserve(){
 use Species::*;
 let go=|mode:u8,rng:u32,on:bool|{
  let mut s=Scenario::new(11,14);let (x,y)=(5,5);let i=s.idx(x,y);let below=i+1;
  s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);s.u.temperatures.fill(18);
  let w=if mode==5{0}else if mode==6{2}else{1};
  let n=if mode==2{0}else{2};
  s.set_with(x,y,Plant,56,botany::pack(w,n));
  if mode==1{s.set_with(x,y+1,Organic,botany::pack(2,2),0);}
  else if mode==3{s.set(x,y+1,Wall);}
  else{s.set_with(x,y+1,Soil,5,2);}
  s.set(x,y+2,Wall);
  if mode==7{s.set(x,y-1,Wall);s.set(x-1,y,Wall);s.set(x+1,y,Wall);}
  if mode==9{s.u.temperatures[below]=0;}
  Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
  let age=if mode==8{0}else if mode==10{
    (8032u32..8032+701*8).step_by(8).find(|&v|botany::transpiration_window(i,((v+8)/8) as usize)).unwrap()
  }else{8032};
  s.u.simulation_ticks=age;
  if mode==8{
    assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Young));
  }else{
    assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Mature));
  }
  let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  let budget=s.u.ecology_stats()[25..=26].to_vec();
  start(on);
  for _ in 0..4{
   s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
   assert_eq!(botany::transpiration_window(i,(s.u.simulation_ticks/8) as usize),mode==10);
   let light=if mode==4{0}else{100};
   botany::step_cell(&mut s.u,x,y,light);
   if s.u.cells[i].species!=Plant||botany::water(s.u.cells[i].rb)<w{break;}
  }
  let tape=take();let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
  assert_eq!(t.positions[i],Some(owner));
  assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
  if mode==10{assert_eq!((s.count(Steam),botany::water(s.u.cells[i].rb)),(1,0));}
  let direct=t.records.iter().filter(|r|r.species==Seed&&r.parent==Some(owner)).count();
  (state(&s.u),tape,direct,budget,s.u.cells[i])
 };
 let mut rows=Vec::new();
 for mode in 0..=1{
  let (seed,a,b)=(1..=128u32).find_map(|seed|{
     let a=go(mode,seed,false);let b=go(mode,seed,true);
     (a.2==0&&b.2==1&&b.1.paid.len()==1
      &&b.1.paid[0]["ordinarySeedEnergyGateWasClosed"]==true).then_some((seed,a,b))
  }).expect("must observe an actual unforced native energy-limited paid Seed");
  assert_eq!(a.3,b.3);
  assert_eq!((botany::water(a.4.rb),botany::nutrient(a.4.rb)),(1,2));
  assert_eq!((botany::water(b.4.rb),botany::nutrient(b.4.rb)),(0,1));
  assert_eq!(a.4.ra,56);assert!(a.1.paid.is_empty());assert_eq!(a.1.seen.len(),1);
  assert_eq!(b.1.seen.len(),1);assert_ne!(a.0,b.0);
  rows.push(json!({"mode":mode,"rng":seed,"budget":a.3,"stockSeedCount":a.2,"newSeedCount":b.2,
    "actualPaid":b.1.paid[0],"first":b.1.seen.values().next().unwrap().first}));
 }
 for mode in 2..=10 {
   let a=go(mode,29,false);let b=go(mode,29,true);
   assert_eq!(a.0,b.0);assert_eq!(a.2,b.2);
   assert!(a.1.seen.is_empty()&&b.1.seen.is_empty()&&a.1.paid.is_empty()&&b.1.paid.is_empty());
   rows.push(json!({"mode":mode,"sameExactNativeState":true,"actualBirths":b.2}));
 }
 let out=json!({"native":true,"conservation":true,"cases":rows,"controlCount":11});
 fs::write(env::var("R206_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
