use super::*;
use std::{collections::{BTreeMap,BTreeSet,VecDeque},path::PathBuf};

#[derive(Default)]
struct Seen{
    first: Option<Value>,
    first_real_retention: Option<Value>,
    first_actual_payment: Option<Value>,
    actual_own7_standard_edible: Option<u32>,
    actual_whole_stock_loss: Option<u32>,
    steps:u64,
}
struct Contact {
    i:usize,t:usize,id:usize,lay:Cell,soil:Cell,k:usize,
    origin:Option<usize>,own_parts:usize
}
#[derive(Default)]
struct FieldTape {
    pending:Vec<Contact>,
    traces:BTreeMap<usize,Seen>,
    events:u64,
    leaves_physically_retained:u64,
    real_paid_w:u64,
    real_paid_n:u64,
    meals:[u32;6],
    meal_energy:[u32;6],
}
thread_local!{static TRACK:RefCell<Option<FieldTape>>=const{RefCell::new(None)};}
pub(crate) fn tracking()->bool{TRACK.with(|a|a.borrow().is_some())}
fn begin(using:bool){TRACK.with(|a|{let mut a=a.borrow_mut();assert!(a.is_none());*a=Some(FieldTape::default());});start(using);}
fn end()->(Control,FieldTape){(finish(),TRACK.with(|a|a.borrow_mut().take().unwrap()))}
pub(crate) fn survey(u:&Universe,plants:&[usize],rooted:&[bool]){
    assert!(tracking());let t=u.life_trial.as_ref().unwrap();
    TRACK.with(|q|{
        let mut b=q.borrow_mut();let a=b.as_mut().unwrap();assert!(a.pending.is_empty());
        for &i in plants{
            if rooted[i]{continue;}
            let Some((top,_side_top,side,_base))=route(u,i)else{continue;};
            let id=t.positions[i].unwrap();let own=&t.records[id];
            assert_eq!(own.species,Species::Plant);assert!(own.finish.is_none());
            a.pending.push(Contact{i,t:top,id,lay:u.cells[i],soil:u.cells[top],k:side,
                origin:own.parent,own_parts:own.parts[0]});
        }
    });
}
pub(crate) fn settle(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    TRACK.with(|q|{
        let mut b=q.borrow_mut();let a=b.as_mut().unwrap();
        for v in a.pending.drain(..) {
            let c=u.cells[v.i];let now=u.simulation_ticks;
            let row=a.traces.entry(v.id).or_default();
            a.events+=1;row.steps+=1;
            if row.first.is_none(){row.first=Some(json!({"realID":v.id,"tick":now,"source":v.i,"upper":v.t,"brace":v.k,
                "oldPhysicalCell":v.lay,"actualUpperSoil":v.soil,"realOrigin":v.origin,"parentParts":v.own_parts}));}
            if c.species==Species::Plant {
                assert_eq!(t.positions[v.i],Some(v.id));
                assert!(u.rooted_plants[v.i]&&t.records[v.id].finish.is_none());
                assert_eq!(u.cells[v.t].species,Species::Soil);
                let water=botany::water(c.rb)-botany::water(v.lay.rb);
                let n=botany::nutrient(c.rb)-botany::nutrient(v.lay.rb);
                assert!(water<=1&&n<=1);
                assert!(u.cells[v.t].rb+water<=v.soil.rb&&u.cells[v.t].ra+n<=v.soil.ra);
                a.leaves_physically_retained+=1;a.real_paid_w+=u64::from(water);a.real_paid_n+=u64::from(n);
                if row.first_real_retention.is_none(){row.first_real_retention=Some(json!([now,v.i,v.t,water,n]));}
                if row.first_actual_payment.is_none()&&(water>0||n>0){row.first_actual_payment=Some(json!([now,v.i,v.t,water,n]));}
            }else{
                assert_eq!(c.species,Species::Organic);assert!(t.positions[v.i].is_none());
                if t.records[v.id].finish==Some((now,Outcome::Detached)) {row.actual_whole_stock_loss=Some(now);}
            }
        }
    });
}
fn remember_supported_at_own7(u:&Universe,food:&BTreeSet<usize>){
    let t=u.life_trial.as_ref().unwrap();
    TRACK.with(|q|{
        let mut b=q.borrow_mut();let a=b.as_mut().unwrap();
        for &i in food {
            let Some(v)=a.traces.get_mut(&i)else{continue;};
            let r=&t.records[i];
            let age=u.simulation_ticks-r.birth;
            if v.actual_own7_standard_edible.is_none()&&!r.arrival&&r.finish.is_none()&&(7*DAY_TICKS..8*DAY_TICKS).contains(&age){
                v.actual_own7_standard_edible=Some(u.simulation_ticks);
            }
        }
    });
    // Raw isolated-guard commits in this unchanged old test-only hook
    // can be released after their exact independent field receipts.
    C.with(|q|q.borrow_mut().as_mut().unwrap().commits.clear());
}
pub(crate) fn meal(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool){
 use Species::*;
 let k=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
     (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>panic!("unexpected real meal type")};
 assert_eq!(a.species,u.cells[i].species);assert!(u.cells[i].ra>=a.ra);
 if partial{assert_eq!((u.cells[j].species,u.cells[j].ra),(b.species,b.ra-24));}
 else{assert!(matches!(u.cells[j].species,Empty|Organic));}
 TRACK.with(|p|{let mut p=p.borrow_mut();let p=p.as_mut().unwrap();p.meals[k]+=1;p.meal_energy[k]+=u32::from(u.cells[i].ra-a.ra);});
}
fn meals()->([u32;6],[u32;6]){TRACK.with(|p|{let p=p.borrow();let a=p.as_ref().unwrap();(a.meals,a.meal_energy)})}

const R195_DAY:u32=crate::climate::DAY_TICKS;
const R195_CUT:u32=42;
const R195_END:u32=R195_CUT+7;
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
          "f0-g-s"=>(3690225291u32,0,0,false),"f0-g-a"=>(1566088596u32,20,0,true),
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
              s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
          }
          for x in [35,185]{s.set(x,y-1,Predator);}
       }
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*R195_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R195_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R195_OPEN").unwrap());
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
fn r195_field_actual_braced_young_grass(){
 use Species::*;
 let label=env::var("R195_CASE").unwrap();
 let arm=env::var("R195_ARM").unwrap();
 let using=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("frozen field mode")};
 let (mut s,m,f0)=open(&label);
 begin(using);
 let start=s.u.simulation_ticks();
 let role=if f0{Plant}else{Seed};
 let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
    (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(i)).collect();
 assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
 let budget=s.u.ecology_stats()[25..=26].to_vec();
 let mut days=Vec::new();let mut durable=Vec::new();let mut seen=BTreeSet::new();
 for d in 0..=R195_END{
    if d>0{s.run(R195_DAY);}
    let (roots,edible,foliage)=rooted_food(&s);
    remember_supported_at_own7(&s.u,&edible);
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    let q=u.ecology_stats();let tick=u.simulation_ticks;let water=u.ecology_water_ledger();let m_ledger=u.ecology_mineral_ledger();
    assert_eq!(tick,start+d*R195_DAY);assert_eq!(&q[25..=26],budget.as_slice());
    assert_eq!([water.iter().sum::<u32>(),m_ledger.iter().sum::<u32>()],[q[25],q[26]]);
    for (id,c) in t.records.iter().enumerate(){
       if c.species!=Plant||c.arrival||c.birth<=start||c.birth>start+R195_CUT*R195_DAY
          ||!(7*R195_DAY..8*R195_DAY).contains(&(tick-c.birth))||!roots.contains(&id){continue;}
       if let Some(j)=c.parent{
          if true_grass_seed(t,j,f0,&roster){
             assert!(seen.insert(id));
             durable.push(json!([id,j,c.birth,tick,edible.contains(&id),t.records[j].parent.unwrap(),t.records[j].birth]));
          }
       }
    }
    let direct=t.records.iter().enumerate().filter(|(i,r)|r.birth<=start+R195_CUT*R195_DAY&&true_grass_seed(t,*i,f0,&roster)).count();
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
    assert!((start..=start+R195_CUT*R195_DAY).contains(&end));
    json!([id,end,format!("{reason:?}")])
 }).collect()}else{vec![]};
 let bodies=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start+R195_CUT*R195_DAY&&true_grass_seed(t,*id,f0,&roster))
   .map(|(id,r)|{let p=r.parent.unwrap();json!([id,p,r.birth,t.records[p].birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))])}).collect::<Vec<_>>();
 let mut germs=BTreeMap::<usize,(usize,u32)>::new();
 for (id,r) in t.records.iter().enumerate(){
    if r.species==Plant&&!r.arrival {
       if let Some(j)=r.parent{if true_grass_seed(t,j,f0,&roster){assert!(germs.insert(j,(id,r.birth)).is_none());}}
    }
 }
 let (done,events)=end();
 assert!(done.commits.is_empty());
 assert!(events.pending.is_empty());
 let trace=events.traces.iter().map(|(&id,e)|{
     let r=&t.records[id];
     json!({"id":id,"trueBirth":r.birth,"fromActualSeed":r.parent.is_some_and(|j|t.records[j].species==Seed&&!t.records[j].arrival),
         "isNaturalArrival":r.arrival,"first":e.first,"firstRetention":e.first_real_retention,"actualPaid":e.first_actual_payment,
         "sameOwnerOrdinaryRootEdibleAt7":e.actual_own7_standard_edible,"actualWholeDetached":e.actual_whole_stock_loss,
         "visits":e.steps,"originalIndependentEnd":r.finish.map(|(t,o)|(t,format!("{o:?}")))})
 }).collect::<Vec<_>>();
 let above=json!({"contacts":events.events,"retained":events.leaves_physically_retained,
     "totalPaidW":events.real_paid_w,"totalPaidN":events.real_paid_n,"actualDistinct":trace});
 let qualifies=|&owner:&usize|{
     let m=&t.records[owner]; !m.arrival && m.species==Plant &&
       if f0 {roster.contains(&owner)} else {m.parent.is_some_and(|g|roster.contains(&g))}
 };
 let life=t.records.iter().enumerate().filter(|(i,_)|qualifies(i)).map(|(i,x)|json!([i,x.birth,x.finish.map(|(q,o)|(q,format!("{o:?}")))]))
    .collect::<Vec<_>>();
 let out=json!({"case":label,"arm":arm,"f0":f0,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
     "days":days,"parents":parents,"actualCohortLifetimes":life,"trueSeeds":bodies,"durable":durable,"realGerms":germs,
     "actualBracedOverhead":above});
 fs::write(env::var("R195_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
