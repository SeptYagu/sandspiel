use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

#[derive(Default)]
struct Seen{first:Option<Value>,eligible:u32,paid:Option<Value>}
#[derive(Default)]
struct Tape{using:bool,seen:BTreeMap<usize,Seen>,meals:[u32;6],meal_energy:[u32;6]}
thread_local!{static FIELD:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{FIELD.with(|p|p.borrow().is_some())}
fn start(using:bool){FIELD.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape{using,..Tape::default()});});}
fn take()->Tape{FIELD.with(|p|p.borrow_mut().take().unwrap())}
pub(crate) struct Probe{pub(crate) host:usize,pub(crate) pay:bool,id:usize,donor:usize,i:usize,tick:u32,before:Cell,root:usize,sample:Value}

fn current_ground(u:&Universe,start:usize)->Option<(usize,usize)>{
 use Species::*;
 const CAP:usize=64;
 let h=u.height as usize;let mut q=[usize::MAX;CAP];let mut tail=1;let mut at=0;q[0]=start;
 while at<tail{
  let i=q[at];at+=1;
  let n=faces(i,h,u.cells.len());
  if let Some(k)=n[..3].iter().flatten().copied().find(|&j|matches!(u.cells[j].species,Soil|Organic)&&u.temperatures[j]>0){
   return Some((k,at));
  }
  for j in n.iter().flatten().copied(){
   if tail<CAP&&u.cells[j].species==Plant&&u.cells[j].ra>0&&!q[..tail].contains(&j){q[tail]=j;tail+=1;}
  }
 }
 None
}
pub(crate) fn probe(u:&Universe,i:usize)->Option<Probe>{
 use Species::*;
 if !tracking()||i%u.height as usize+1>=u.height as usize{return None;}
 let h=i+1;let seed=u.cells[i];let a=u.cells[h];
 assert_eq!(seed.species,Seed);
 if a.species!=Plant||a.ra==0||botany::water(a.rb)<2||botany::nutrient(a.rb)<1||
    !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[h])||botany::water(seed.rb)>=botany::MAX_WATER||
    botany::nutrient(seed.rb)>=botany::MAX_RESERVE{return None;}
 let (root,visited)=current_ground(u,h)?;
 let tr=u.life_trial.as_ref()?;
 let id=tr.positions[i].expect("initial real seed");let donor=tr.positions[h].expect("actual known nurse tissue");
 assert_eq!(tr.records[id].species,Seed);assert_eq!(tr.records[donor].species,Plant);
 let born=tr.records[id].birth;let tick=u.simulation_ticks;
 let sample=json!({"id":id,"i":i,"tick":tick,"seedBorn":born,"host":h,"hostOwner":donor,
    "actualMother":tr.records[id].parent,"fromOwnMother":tr.records[id].parent==Some(donor),
    "localRoot":root,"visited":visited,"rootKind":u.cells[root].species,"rootTemp":u.temperatures[root],
    "seedW":botany::water(seed.rb),"seedN":botany::nutrient(seed.rb),"hostW":botany::water(a.rb),"hostN":botany::nutrient(a.rb),"hostE":a.ra});
 let pay=FIELD.with(|p|{
  let mut p=p.borrow_mut();let t=p.as_mut().unwrap();
  let z=t.seen.entry(id).or_default();if z.first.is_none(){z.first=Some(sample.clone());}
  z.eligible+=1;t.using
 });
 Some(Probe{host:h,pay,id,donor,i,tick,before:a,root,sample})
}
pub(crate) fn paid(u:&Universe,i:usize,q:Probe,dw:u8,dn:u8){
 use Species::*;
 assert!(q.pay);assert_eq!((q.i,q.tick,dw,dn),(i,u.simulation_ticks,1,1));
 let host=u.cells[q.host];
 assert_eq!((host.species,host.ra,host.clock),(Plant,q.before.ra,q.before.clock));
 assert_eq!((botany::water(host.rb),botany::nutrient(host.rb)),
        (botany::water(q.before.rb)-1,botany::nutrient(q.before.rb)-1));
 assert!(current_ground(u,q.host).is_some());
 assert_eq!(json!(u.cells[q.root].species),q.sample["rootKind"]);
 assert_eq!(json!(u.temperatures[q.root]),q.sample["rootTemp"]);
 assert_eq!((u.cells[i].species,u.cells[i].ra),(Plant,55));
 assert_eq!(u64::from(botany::water(u.cells[i].rb)),q.sample["seedW"].as_u64().unwrap()+1);
 assert_eq!(u64::from(botany::nutrient(u.cells[i].rb)),q.sample["seedN"].as_u64().unwrap()+1);
 let t=u.life_trial.as_ref().unwrap();let child=t.positions[i].unwrap();let r=&t.records[child];
 assert_eq!((r.parent,r.birth),(Some(q.id),q.tick));
 assert_eq!(t.positions[q.host],Some(q.donor));
 assert_eq!(t.records[q.id].finish,Some((q.tick,Outcome::Germinated)));
 let z=json!({"trace":q.sample,"child":child,"hostWAfter":botany::water(host.rb),"hostNAfter":botany::nutrient(host.rb),"hostEAfter":host.ra});
 FIELD.with(|p|{let mut p=p.borrow_mut();assert!(p.as_mut().unwrap().seen.get_mut(&q.id).unwrap().paid.replace(z).is_none());});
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

const R205_DAY:u32=crate::climate::DAY_TICKS;
const R205_CUT:u32=42;
const R205_END:u32=R205_CUT+7;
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
          "f0-g-s"=>(3026240931u32,0,1,false),"f0-g-a"=>(1967034259u32,64,3,true),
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
       s.u.restore_simulation_ticks(day*R205_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R205_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R205_OPEN").unwrap());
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
fn r205_field_live_nursing(){
 use Species::*;
 let label=env::var("R205_CASE").unwrap();
 let arm=env::var("R205_ARM").unwrap();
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
 for d in 0..=R205_END{
    if d>0{s.run(R205_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R205_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R205_CUT*R205_DAY
          ||!(7*R205_DAY..8*R205_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R205_CUT*R205_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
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
    assert!((start..=start+R205_CUT*R205_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R205_CUT*R205_DAY&&true_grass_seed(t,*id,f0,&roster))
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
 let effects=e.seen.iter().map(|(&id,q)|{
  let seed=&t.records[id];
  json!({"id":id,"mother":seed.parent,"born":seed.birth,"actualFamily":true_grass_seed(t,id,f0,&roster),
    "first":q.first,"eligible":q.eligible,"actualPaid":q.paid})
 }).collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "nursing":effects});
 fs::write(env::var("R205_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r205_native_paid_nursing(){
 use Species::*;
 let go=|mode:u8,on:bool|{
  let mut s=Scenario::new(13,15);s.u.test_shared_bed=true;let (x,y)=(4,5);let i=s.idx(x,y);let host=s.idx(x,y+1);let low=s.idx(x,y+2);
  s.u.seed_initial_simulation(2573947132);
  s.u.temperatures.fill(18);
  let ordinary=mode==5;let parked=mode==6;
  let base=if parked{host}else{low};
  if ordinary{
   s.set_with(x,y,Seed,30,0);s.set_with(x,y+1,Soil,5,3);s.set(x,y+2,Wall);
  }else if parked{
   s.set_with(x,y+1,Plant,76,botany::pack(3,2));s.set_with(x,y+2,Soil,5,3);s.set(x,y+3,Wall);
  }else{
   s.set_with(x,y+2,Plant,76,botany::pack(3,1));
   if mode!=4{s.set_with(x,y+3,Soil,5,3);s.set(x,y+4,Wall);}
   if mode==1{s.set_with(x+1,y,Soil,0,0);s.set(x+1,y+1,Wall);}
  }
  Trial::start(&mut s.u,false);
  let donor;
  if ordinary {
   lifecycle::born(&mut s.u,i);donor=None;
  }else{
   lifecycle::born(&mut s.u,base);
   if !parked{
    crate::lifetime::grow(&mut s.u,base,host,Plant,false);
    s.u.cells[host]=crate::Cell{species:Plant,ra:76,rb:botany::pack(if mode==2{1}else{3},if mode==3{0}else{2}),clock:0};
    s.u.birth[host]=s.u.birth[base];
   }
   crate::lifetime::grow(&mut s.u,host,i,Plant,false);
   s.u.cells[i]=crate::Cell{species:Plant,ra:77,rb:botany::pack(2,0),clock:0};
   s.u.birth[i]=s.u.birth[host];
   donor=s.u.life_trial.as_ref().unwrap().positions[host];
   s.u.simulation_ticks=8032;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
   let l=crate::climate::light_at(&s.u,x,y);
   assert!(l>=botany::LIGHT_MIN);
   botany::step_cell(&mut s.u,x,y,l);
   assert_eq!(s.u.cells[i].species,Seed);
  }
  let tr=s.u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();
  assert_eq!(tr.records[id].parent,donor);tr.audit(&s.u);
  let budget=s.u.ecology_stats()[25..=26].to_vec();
  let before=s.u.cells[host];
  start(on);
  if !ordinary{
   let c=s.u.cells[i];
   crate::species::update_seed(c,crate::SandApi{x:x as i32,y:y as i32,universe:&mut s.u});
   if parked {s.set(x,y,Wall);assert_eq!(s.u.shared_bed.count_parked_grass_seeds(),1);}
   else {assert_eq!(s.u.cells[i].species,Seed);}
  }
  for _ in 0..80{
   s.u.simulation_ticks+=8;s.u.marks.clear();
   if parked {crate::shared_bed::step(&mut s.u);}
   else if s.u.cells[i].species==Seed {botany::step_cell(&mut s.u,x,y,100);}
   else {break;}
  }
  let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
  assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
  let end=tr.records[id].finish;
  let own_immediate=s.u.cells[i].species==Plant&&faces(i,s.h,s.u.cells.len())[..3].iter().flatten().any(|&j|matches!(s.u.cells[j].species,Soil|Organic));
  let lead=take();
  (state(&s.u),id,end,own_immediate,lead,before,s.u.cells[host],s.u.cells[i],donor)
 };
 let mut cases=Vec::new();
 for mode in 0..=6{
  let a=go(mode,false);let b=go(mode,true);assert_eq!(a.1,b.1);
  if mode<2{
   assert!(a.2.is_none()&&a.7.species==Seed);
   assert_eq!(b.2.map(|(_,o)|o),Some(Outcome::Germinated));
   assert_eq!((b.7.species,b.7.ra),(Plant,55));
   assert_eq!(b.3,mode==1);
   assert_eq!((botany::water(b.6.rb),botany::nutrient(b.6.rb)),(botany::water(b.5.rb)-1,botany::nutrient(b.5.rb)-1));
   assert_eq!(b.5.ra,b.6.ra);assert!(b.8.is_some());
   let proof=b.4.seen[&b.1].paid.as_ref().unwrap();
   assert_eq!(proof["trace"]["fromOwnMother"],true);
   assert!(a.4.seen[&a.1].paid.is_none());
   cases.push(json!({"mode":mode,"actualNursing":proof,"ownImmediateSoil":b.3}));
  }else{
   assert_eq!(a.0,b.0);
   assert!(a.4.seen.is_empty()&&b.4.seen.is_empty());
   if mode==5{assert_eq!(b.2.map(|(_,o)|o),Some(Outcome::Germinated));}
   cases.push(json!({"mode":mode,"sameExactNativeState":true,"actualEndpoint":b.7.species}));
  }
 }
 let out=json!({"native":true,"conservation":true,"cases":cases,"controlCount":7});
 fs::write(env::var("R205_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
