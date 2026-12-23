use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Body{
 first:Option<Value>, movement:Option<Value>, old_food_at7:Option<Value>,windows:u32,
}
#[derive(Default)]
struct Tape{using:bool,seen:BTreeMap<usize,Body>,meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FIELD:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FIELD.with(|s|s.borrow().is_some())}
fn start(using:bool){FIELD.with(|s|{assert!(s.borrow().is_none());*s.borrow_mut()=Some(Tape{using,..Tape::default()});});}
fn take()->Tape{FIELD.with(|s|s.borrow_mut().take().unwrap())}
pub(crate) struct Carry{
 x:i32,y:i32,dx:i32,source:usize,soil_to:usize,body:usize,body_to:usize,
 plant:Cell,bed:Cell,plant_heat:i16,bed_heat:i16,birth:u16,id:usize,seed:usize,
}
pub(crate) fn before(u:&Universe,x:i32,y:i32,dx:i32,cell:Cell)->Option<Carry>{
 if !tracking()||y<=0||y+1>=u.height||x+dx<0||x+dx>=u.width||dx.abs()!=1{return None;}
 let body=u.get_index(x,y-1);let plant=u.cells[body];
 let source=u.get_index(x,y);let soil_to=u.get_index(x+dx,y+1);let body_to=u.get_index(x+dx,y);
 let bed=u.cells[source];let bed_heat=u.temperatures[source];let plant_heat=u.temperatures[body];
 if plant.species!=Species::Plant||plant.ra==0||bed.species!=Species::Soil||cell!=bed||bed.rb!=0||
     bed_heat<=0||!(3..=42).contains(&plant_heat)||u.cells[soil_to].species!=Species::Empty
     ||u.cells[body_to].species!=Species::Empty{return None;}
 let tr=u.life_trial.as_ref()?;let id=tr.positions[body].expect("native living young grass");
 let a=&tr.records[id];let seed=a.parent?;
 if tr.records[seed].species!=Species::Seed||a.species!=Species::Plant||a.arrival||
     a.parts[0]!=1||u.simulation_ticks-a.birth>=R200_DAY{return None;}
 let safe=|i:usize|faces(i,u.height as usize,u.cells.len()).iter().flatten()
     .all(|&j|!matches!(u.cells[j].species,Species::Fire|Species::Lava));
 let mixed=faces(body,u.height as usize,u.cells.len());
 if mixed.iter().flatten().any(|&j|u.cells[j].species==Species::Plant)
    ||mixed[1..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic))
    ||!safe(body)||!safe(body_to){return None;}
 let birth=u.birth[body];
 FIELD.with(|s|{
  let mut t=s.borrow_mut();let t=t.as_mut().unwrap();let using=t.using;
  let q=t.seen.entry(id).or_default();q.windows+=1;
  if q.first.is_none(){
   q.first=Some(json!({"tick":u.simulation_ticks,"body":body,"bodyTo":body_to,"soil":source,"soilTo":soil_to,
    "dx":dx,"wholePlant":id,"paidSeed":seed,"nativePlantBorn":a.birth,"nativeBirthStamp":birth,
    "bodyBefore":plant,"soilBefore":bed,"trueBodyHeatBefore":plant_heat,"trueSoilHeatBefore":bed_heat}));
  }
  if !using||q.movement.is_some(){return None;}
  Some(Carry{x,y,dx,source,soil_to,body,body_to,plant,bed,plant_heat,bed_heat,birth,id,seed})
 })
}
pub(crate) fn after(u:&mut Universe,carry:Option<Carry>){
 let Some(c)=carry else{return;};
 let got=u.cells[c.soil_to];
 assert_eq!(u.cells[c.source].species,Species::Empty);
 assert_eq!((got.species,got.ra,got.rb,u.temperatures[c.soil_to]),
            (c.bed.species,c.bed.ra,c.bed.rb,c.bed_heat));
 assert_eq!((u.cells[c.body],u.cells[c.body_to].species),(c.plant,Species::Empty));
 assert_eq!(u.life_trial.as_ref().unwrap().positions[c.body],Some(c.id));
 crate::SandApi{x:c.x,y:c.y-1,universe:u}.move_to(c.dx,1,c.plant,false);
 let tr=u.life_trial.as_ref().unwrap();
 assert_eq!((tr.positions[c.body],tr.positions[c.body_to]),(None,Some(c.id)));
 assert_eq!((tr.records[c.id].species,tr.records[c.id].parent),(Species::Plant,Some(c.seed)));
 let next=u.cells[c.body_to];assert_eq!((next.species,next.ra,next.rb),(c.plant.species,c.plant.ra,c.plant.rb));
 assert_eq!((u.temperatures[c.body_to],u.birth[c.body_to]),(c.plant_heat,c.birth));
 assert_eq!(u.cells[c.body_to+1].species,Species::Soil);
 FIELD.with(|s|{
  let mut t=s.borrow_mut();let t=t.as_mut().unwrap();let q=t.seen.get_mut(&c.id).unwrap();
  assert!(q.movement.is_none());
  q.movement=Some(json!({"tick":u.simulation_ticks,"body":c.body,"bodyTo":c.body_to,"soil":c.source,"soilTo":c.soil_to,
   "dx":c.dx,"wholePlant":c.id,"paidSeed":c.seed,"nativePlantBorn":tr.records[c.id].birth,"nativeBirthStamp":c.birth,
   "bodyNow":next,"soilNow":got,"trueBodyHeatAfter":u.temperatures[c.body_to],"trueSoilHeatAfter":u.temperatures[c.soil_to]}));
 });
}
fn own_food(u:&Universe,ids:&BTreeSet<usize>){
 let tr=u.life_trial.as_ref().unwrap();
 FIELD.with(|s|{
  let mut t=s.borrow_mut();let t=t.as_mut().unwrap();
  for &i in ids{
   let Some(q)=t.seen.get_mut(&i)else{continue;};let child=&tr.records[i];
   assert_eq!(child.species,Species::Plant);
   let age=u.simulation_ticks-child.birth;
   if q.old_food_at7.is_none()&&!child.arrival&&child.finish.is_none()&&(7*R200_DAY..8*R200_DAY).contains(&age){
    q.old_food_at7=Some(json!([i,child.parent.unwrap(),child.birth,u.simulation_ticks]));
   }
  }
 });
}
fn state(u:&Universe)->String{
 let data=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
   "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"weather":u.weather_checkpoint(),
   "rng":u.simulation_random_state(),"bed":u.shared_bed_checkpoint(),"trial":u.life_trial,
   "seedBirth":u.grass_seed_birth_observation(),"seedGermination":u.grass_germination_observation()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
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
fn meals()->([u32;6],[u32;6]){FIELD.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}

const R200_DAY:u32=crate::climate::DAY_TICKS;
const R200_CUT:u32=42;
const R200_END:u32=R200_CUT+7;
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
          "f0-g-s"=>(2351758313u32,0,1,false),"f0-g-a"=>(2977030217u32,64,3,true),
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
       s.u.restore_simulation_ticks(day*R200_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R200_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R200_OPEN").unwrap());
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
fn r200_field_dry_soil_carry(){
 use Species::*;
 let label=env::var("R200_CASE").unwrap();
 let arm=env::var("R200_ARM").unwrap();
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
 for d in 0..=R200_END{
    if d>0{s.run(R200_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    own_food(&s.u,&edible);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R200_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R200_CUT*R200_DAY
          ||!(7*R200_DAY..8*R200_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R200_CUT*R200_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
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
    assert!((start..=start+R200_CUT*R200_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R200_CUT*R200_DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let e=take();
 let trace=e.seen.iter().map(|(&i,q)|{
   let r=&t.records[i];let seed=r.parent.unwrap();let grain=&t.records[seed];
   json!({"id":i,"seed":seed,"seedMother":grain.parent,"eligibleFirstFamily":true_grass_seed(t,seed,f0,&roster),
    "nativePlantBorn":r.birth,"nativePlantFinished":r.finish.map(|(at,c)|(at,format!("{c:?}"))),
    "oldOpportunity":q.first,"windows":q.windows,"actualCarry":q.movement,"actualOwnedFoodAt7":q.old_food_at7})
 }).collect::<Vec<_>>();
 let moves=json!({"wholeYoungCropWindows":e.seen.values().map(|a|u64::from(a.windows)).sum::<u64>(),
    "wholePlantMoves":e.seen.values().filter(|a|a.movement.is_some()).count(),"actualBodies":trace});
 let qualifies=|&owner:&usize|{
  let m=&t.records[owner];!m.arrival&&m.species==Plant&&
   if f0{roster.contains(&owner)}else{m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let life=t.records.iter().enumerate().filter(|(i,_)|qualifies(i)).map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "actualDrySoilCarry":moves});
 fs::write(env::var("R200_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}

fn diagnose_fixture(s:&Scenario,owner:usize)->Value{
 let u=&s.u;let tr=u.life_trial.as_ref().unwrap();let r=&tr.records[owner];
 let (rooted,food,_)=rooted_food(s);
 let mut body=Vec::new();
 for (i,id) in tr.positions.iter().enumerate() {
  if *id!=Some(owner){continue;}
  let n=faces(i,s.h,u.cells.len());
  let neighbors=n.iter().flatten().copied().map(|j|{
   json!([j,u.cells[j],u.temperatures[j],tr.positions[j]])
  }).collect::<Vec<_>>();
  body.push(json!({"p":i,"cell":u.cells[i],"heat":u.temperatures[i],"birthStamp":u.birth[i],
   "nativeLight":crate::climate::light_at(u,i/s.h,i%s.h),"neighbors":neighbors}));
 }
 json!({"parent":r.parent,"born":r.birth,"finish":r.finish.map(|(t,c)|(t,format!("{c:?}"))),
   "terminal":r.endpoint,"rooted":rooted.contains(&owner),"food":food.contains(&owner),
   "stockRng":u.simulation_random_state(),"tick":u.simulation_ticks,"budget":&u.ecology_stats()[25..=26],"body":body})
}
#[test]
#[ignore]
fn r200_native_real_dry_soil_carry(){
 use Species::*;
 fn one(side:i32,mode:u8,on:bool)->(String,Option<Value>,u32,bool){
  let mut s=Scenario::new(16,18);s.u.seed_initial_simulation(40417837);
  let(x,y)=(7,5);let x1=(x as i32+side)as usize;let x2=(x as i32+2*side)as usize;
  let opposite=(x as i32-side)as usize;let i=s.idx(x,y);let root=s.idx(x,y+1);
  let target=s.idx(x1,y+1);let soil_to=s.idx(x1,y+2);
  s.set_with(x,y,Seed,30,0);
  s.set_with(x,y+1,Soil,8,if mode==3{2}else{1});
  for q in 2..14{s.set(q,y+3,Wall);}
  s.set(x,y+2,Stone);s.set(opposite,y+2,Stone);
  s.set_with(x2,y+2,Soil,8,crate::soil::CAPACITY);
  if mode==1{s.set(x1,y+1,Stone);}
  if mode==2{s.set_with(opposite,y,Soil,5,4);}
  s.u.temperatures.fill(18);s.u.temperatures[root]=13;
  Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
  let seed=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  let wn=s.u.ecology_stats()[25..=26].to_vec();
  for _ in 0..32{
   s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
   if s.u.cells[i].species==Plant{break;}
   botany::step_cell(&mut s.u,x,y,100);
  }
  assert_eq!(s.u.cells[i].species,Plant);
  let tr=s.u.life_trial.as_ref().unwrap();let child=tr.positions[i].unwrap();
  let born=tr.records[child].birth;assert_eq!(tr.records[child].parent,Some(seed));
  assert_eq!(s.u.cells[root].rb,if mode==3{1}else{0});assert_eq!(s.u.cells[root].ra,7);
  if mode==4{s.u.simulation_ticks=born+R200_DAY;}
  if mode==5{s.u.temperatures[root]=0;}
  assert_eq!(&s.u.ecology_stats()[25..=26],wn.as_slice());
  start(on);
  for _ in 0..32{
   s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
   s.u.simulation_ticks+=1;
   let c=s.u.cells[root];assert_eq!(c.species,Soil);
   crate::species::update_soil(c,crate::SandApi{x:x as i32,y:(y+1)as i32,universe:&mut s.u});
   if s.u.cells[root].species!=Soil{break;}
  }
  let tick=s.u.simulation_ticks;
  if mode==3{assert_eq!(s.u.cells[root].species,Soil);}
  else{assert_eq!(s.u.cells[root].species,Empty);assert_eq!(s.u.cells[soil_to].species,Soil);}
  let soil_heat=if mode==5{0}else{13};
  if mode!=3{assert_eq!((s.u.cells[soil_to].ra,s.u.cells[soil_to].rb,s.u.temperatures[soil_to]),(7,0,soil_heat));}
  let moved=on&&mode==0;
  if moved{
   assert_eq!((s.u.cells[i].species,s.u.cells[target].species),(Empty,Plant));
   let tr=s.u.life_trial.as_ref().unwrap();
   assert_eq!((tr.positions[target],tr.records[child].parent),(Some(child),Some(seed)));
  }else{assert_eq!(s.u.cells[i].species,Plant);}
  s.u.simulation_ticks=tick+8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
  botany::transport(&mut s.u);
  let q=s.u.life_trial.as_ref().unwrap();q.audit(&s.u);
  if moved{
    assert_eq!(q.positions[target],Some(child));
    assert!(q.records[child].finish.is_none());
  }else if matches!(mode,2|3) {
    assert_eq!(q.positions[i],Some(child));
    assert!(q.records[child].finish.is_none());
  }else{
    assert_eq!(q.records[child].finish,Some((tick+8,Outcome::Detached)));
  }
  if mode==0{
   eprintln!("R200_DIAG before side={} on={} moved={} soil_at={} soil={}",side,on,moved,soil_to,
      json!([s.u.cells[soil_to],s.u.temperatures[soil_to]]));
   eprintln!("R200_DIAG before320 {}",diagnose_fixture(&s,child));
   s.run(320);
   eprintln!("R200_DIAG after side={} on={} moved={} soil_at={} soil={}",side,on,moved,soil_to,
      json!([s.u.cells[soil_to],s.u.temperatures[soil_to]]));
   eprintln!("R200_DIAG after320 {}",diagnose_fixture(&s,child));
   assert_eq!(s.u.cells[soil_to].species,Soil);
   if moved{let (roots,food,_)=rooted_food(&s);assert!(roots.contains(&child)&&food.contains(&child));}
  }
  assert_eq!(&s.u.ecology_stats()[25..=26],wn.as_slice());
  let q=take();assert_eq!(q.seen.len(),usize::from(mode==0));
  let v=q.seen.get(&child).map(|b|json!({"window":b.first,"carry":b.movement,"windows":b.windows}));
  assert_eq!(v.as_ref().is_some_and(|w|!w["carry"].is_null()),moved);
  (state(&s.u),v,tick,moved)
 }
 let mut checks=Vec::new();
 for side in [-1,1]{
  for mode in 0..=5 {
   let (a,ar,at,ao)=one(side,mode,false);let (b,br,bt,bo)=one(side,mode,true);
   assert_eq!(at,bt);assert!(!ao);assert_eq!(bo,mode==0);
   if mode!=0{assert_eq!(a,b);assert!(ar.is_none()&&br.is_none());}
   else{assert_eq!(ar.as_ref().unwrap()["window"],br.as_ref().unwrap()["window"]);}
   checks.push(json!({"direction":side,"mode":mode,"original":ar,"candidate":br,"agreementForNegative":mode!=0&&a==b,
     "nativeStep":at,"trueSamePlantRootAndFoodAfter320":bo}));
  }
 }
 let result=json!({"native":true,"guardModes":6,"checks":checks,"conservation":true});
 fs::write(env::var("R200_GUARD").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
