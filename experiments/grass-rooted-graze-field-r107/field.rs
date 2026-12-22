//! Fresh whole-stock lineages, genuine actual meal and basal post-bite physiology.
use super::*;
use super::super::{soil,climate};
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=climate::DAY_TICKS;
const END:u32=50;
const ORIGIN_END:u32=42;
#[derive(Default)]
struct Observer {
  enabled:bool, counts:[u64;5], energy:[u64;5], matched:u64, commits:u64,
  first:Option<(u32,String)>,
  vulnerable:BTreeMap<usize,(u32,usize,u16)>,
  pending:BTreeMap<u32,Vec<(usize,usize,u16)>>,
  alive320:BTreeSet<usize>,
  raw:Vec<[u32;10]>,
}
thread_local!{
 static OBS:RefCell<Observer>=RefCell::new(Observer::default());
}
pub(crate) fn ordinary_transaction(eater:Species,prey:Species,before:u8,after:u8){
    OBS.with(|p|{let mut s=p.borrow_mut();if !s.enabled{return;}
      let k=match (eater,prey){
        (Species::Mite,Species::Plant)=>0,
        (Species::Mite,Species::Seed)=>1,
        (Species::Mite,Species::Fungus)=>2,
        (Species::Mite,_)=>3,
        (Species::Predator,Species::Mite)=>4,
        _=>return
      };
      s.counts[k]+=1;
      s.energy[k]+=u64::from(after.checked_sub(before).expect("eater reserve increased or capped"));
    });
}
pub(crate) struct Mark {
  owner:usize,birth:u16, e_m:u8,e_p:u8,
  wn:[u32;2],
}
fn two_wn(u:&Universe,i:usize,j:usize)->[u32;2]{
  let (a,b)=crate::mineral_ledger::modeled_units(u.cells[i]);
  let (c,d)=crate::mineral_ledger::modeled_units(u.cells[j]);[a+c,b+d]
}
pub(crate) fn before_actual_bite(u:&Universe,i:usize,j:usize)->Option<Mark>{
  OBS.with(|p|{
    let mut s=p.borrow_mut();if !s.enabled{return None;}
    let owner=u.life_trial.as_ref().unwrap().positions[j].unwrap();
    if s.first.is_none(){s.first=Some((u.simulation_ticks,keyed(u)));}
    Some(Mark{owner,birth:u.birth[j],e_m:u.cells[i].ra,e_p:u.cells[j].ra,wn:two_wn(u,i,j)})
  })
}
pub(crate) fn after_actual_bite(u:&Universe,i:usize,j:usize,m:Option<Mark>,partial:bool){
  let Some(m)=m else{return;};
  assert_eq!(partial,rooted_graze_r106::is_candidate());
  assert_eq!(m.wn,two_wn(u,i,j));
  let time=u.simulation_ticks;
  let l=u.life_trial.as_ref().unwrap();
  if partial {
    assert_eq!(l.positions[j],Some(m.owner));assert_eq!(u.birth[j],m.birth);
    assert_eq!(u.cells[j].ra,m.e_p-24);
    assert_eq!(u.cells[i].ra,m.e_m.saturating_add(24).min(100));
  } else {
    assert!(l.positions[j].is_none());assert_eq!(u.cells[i].ra,m.e_m.saturating_add(30).min(100));
  }
  OBS.with(|p|{
     let mut s=p.borrow_mut();s.matched+=1;s.commits+=u64::from(partial);
     assert!(s.raw.len()<50000,"observer disclosure cap for authored site data");
     s.raw.push([time,m.owner as u32,j as u32,m.birth as u32,m.e_m as u32,m.e_p as u32,
        u.cells[i].ra as u32,u.cells[j].ra as u32,partial as u32,l.records[m.owner].birth]);
     if !s.vulnerable.contains_key(&m.owner) {
        s.vulnerable.insert(m.owner,(time,j,m.birth));
        s.pending.entry(time+320).or_default().push((m.owner,j,m.birth));
     }
  });
}
fn at_tick(u:&Universe){
    if u.simulation_ticks%8!=0{return;}
    OBS.with(|o|{
      let mut s=o.borrow_mut();
      let Some(data)=s.pending.remove(&u.simulation_ticks) else{return;};
      let t=u.life_trial.as_ref().unwrap();
      for (id,p,age) in data {
        if t.positions[p]==Some(id)&&u.cells[p].species==Species::Plant&&u.birth[p]==age&&u.cells[p+1].species==Species::Soil {
          s.alive320.insert(id);
        }
      }
    });
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn root_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut planted=BTreeSet::new();let mut edible=BTreeSet::new();let mut count=0;
    while let Some(i)=q.pop_front(){
        let owner=t.positions[i].expect("same rooted tissue");planted.insert(owner);
        let n=faces(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            edible.insert(owner);count+=1;
        }
        for j in n.iter().flatten().copied(){
            if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
        }
    }
    (planted,edible,count)
}
fn seeded_family(t:&Trial,id:usize,controlled:bool)->bool{
    use Species::*;
    let a=&t.records[id];if a.species!=Seed||a.arrival{return false;}
    let Some(parent)=a.parent else{return false;};let p=&t.records[parent];
    if p.species!=Plant||p.arrival{return false;}
    if controlled{return p.parent.is_none();}
    p.parent.is_some_and(|s|{let q=&t.records[s];q.species==Seed&&!q.arrival&&q.parent.is_none()})
}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{
          "f0-spring"=>(3297596849,4,true),"f0-summer"=>(2754820073,14,true),
          "f0-autumn"=>(3938719631,24,true),"f0-winter"=>(2584475029,33,true),
          _=>panic!("unexpected founding case")
        };
        let mut s=Scenario::new(301,17);let y=9;
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.soil(0,y+1,301,16,4,soil::INITIAL_FERTILITY);
        for x in 0..301{s.set(x,16,Wall);}
        for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
        if web {
            for patch in 0..10{
                let x=3+30*patch;s.set(x,y,Wood);
                s.set_with(x+6,y,Organic,botany::pack(2,4),0);
                s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
            }
            for x in [35,185]{s.set(x,y-1,Predator);}
        }
        s.u.restore_simulation_ticks(season*DAY);Trial::start(&mut s.u,false);
        for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let dir=PathBuf::from(env::var("R107_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"].as_str(),Some(label));
        let n=m["size"].as_u64().unwrap() as usize;
        let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
        assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
        use sha2::{Digest,Sha256};
        assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
        assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
        let mut s=Scenario::new(n,n);
        for (i,c) in raw.chunks_exact(4).enumerate(){
            let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown pinned opening material")};
            s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
            s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
        }
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
        s.u.restore_simulation_ticks((m["absoluteDay"].as_u64().unwrap() as u32)*DAY);
        let stats=s.u.ecology_stats();
        assert_eq!((stats[25],stats[26],stats[Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
        Trial::start(&mut s.u,false);
        (s,false)
    }
}

fn keyed(u:&Universe)->String {
    use sha2::{Digest,Sha256};
    let b=serde_json::to_vec(&json!({"cells":u.cells,"temps":u.temperatures,"birth":u.birth,
       "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
       "bed":u.shared_bed_checkpoint(),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}
#[test]
#[ignore]
fn r107_full_paired_core_producer(){
    let label=env::var("R107_CASE").unwrap();let arm=env::var("R107_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"crown"));
    let (mut s,controlled)=open(&label);let start=s.u.simulation_ticks;
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
    let original=s.u.ecology_stats();let hash=keyed(&s.u);
    rooted_graze_r106::set_field_arm(arm=="crown");
    OBS.with(|p|{*p.borrow_mut()=Observer{enabled:true,..Observer::default()};});
    let mut rooted1=BTreeSet::new();let mut edible7=BTreeSet::new();
    let mut recover7=BTreeSet::new();let mut days=Vec::new();
    for day in 0..=END {
        if day>0 {for _ in 0..DAY {s.u.tick();at_tick(&s.u);}}
        let u=&s.u;let a=u.ecology_stats();
        assert_eq!(a[25..=26],original[25..=26],"checked real finite W/N");
        let (root,edible,food)=root_food(&s);
        let t=u.life_trial.as_ref().unwrap();
        OBS.with(|p|{
            let obs=p.borrow();
            for i in edible.iter().copied(){
               if let Some(&(bite,_,_))=obs.vulnerable.get(&i) {
                   if (7*DAY..8*DAY).contains(&(u.simulation_ticks-bite))&&obs.alive320.contains(&i){recover7.insert(i);}
               }
            }
        });
        for i in root.iter().copied(){
            let child=&t.records[i];
            let Some(seed)=child.parent else{continue;};
            if !seeded_family(t,seed,controlled)||t.records[seed].birth>start+ORIGIN_END*DAY {continue;}
            let age=u.simulation_ticks-child.birth;
            if (DAY..2*DAY).contains(&age){rooted1.insert(i);}
            if (7*DAY..8*DAY).contains(&age)&&edible.contains(&i){edible7.insert(i);}
        }
        let births=t.records.iter().enumerate().filter(|&(i,b)|b.birth<=start+ORIGIN_END*DAY&&seeded_family(t,i,controlled)).count();
        let directly_germinated=t.records.iter().enumerate().filter(|&(i,b)|
           b.birth<=start+ORIGIN_END*DAY&&seeded_family(t,i,controlled)&&b.finish.is_some_and(|(_,way)|way==Outcome::Germinated)).count();
        let new=|s|t.records.iter().filter(|r|r.species==s && !r.arrival && r.parent.is_some()).count();
        t.audit(u);
        days.push(json!({"d":day,"seeds":births,"germinated":directly_germinated,
          "rooted1":rooted1.len(),"edible7":edible7.len(),"afterMatchedRootEdible7":recover7.len(),
          "fungi":a[Species::Fungus as usize],"mites":a[Species::Mite as usize],"predators":a[Species::Predator as usize],
          "miteNew":new(Species::Mite),"predatorNew":new(Species::Predator),"food":food,
          "actualMeals":OBS.with(|m|m.borrow().counts),"realMealEnergy":OBS.with(|m|m.borrow().energy),"closed":[a[25],a[26]]}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let times:Vec<_>=if controlled {t.records.iter().filter(|v|
        v.species==Species::Plant&&!v.arrival&&v.parent.is_none()).map(|v|v.finish.map(|(t,_)|t-v.birth)).collect()}else{Vec::new()};
    if controlled {assert_eq!(times.len(),100);assert!(times.iter().all(|v|v.is_some_and(|q|q<=ORIGIN_END*DAY)));}
    let retained:Vec<_>=if controlled {
        let mut counts:BTreeMap<usize,usize>=t.records.iter().enumerate().filter(|(_,r)|r.species==Species::Plant&&!r.arrival&&r.parent.is_none())
            .map(|(i,_)|(i,0)).collect();
        assert_eq!(counts.len(),100);
        for (id,r) in t.records.iter().enumerate(){
           if seeded_family(t,id,true) {
             assert!(r.birth<=start+ORIGIN_END*DAY);
             *counts.get_mut(&r.parent.unwrap()).unwrap()+=1;
           }
        }
        let v:Vec<_>=counts.into_iter().collect();
        assert_eq!(v.iter().map(|x|x.1).sum::<usize>(),days[END as usize]["seeds"].as_u64().unwrap() as usize);v
    }else{Vec::new()};
    let mut assay=OBS.with(|p|{
      let s=p.borrow();
      json!({"first":s.first,"matchedActualMeals":s.matched,"genuinePartialCommits":s.commits,"raw":s.raw,
        "firstPerOwner":s.vulnerable,"trackedAt320":s.alive320,"afterMatchedRootEdible7":recover7})
    });
    assay["start"]=json!(start);assay["height"]=json!(s.h);
    fs::write(env::var("R107_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&assay).unwrap())).unwrap();
    println!("R107_DAYS {}",json!({"case":label,"arm":arm,"initial":hash,"initialWN":[original[25],original[26]],"last":keyed(&s.u),
      "normalAge":!t.no_expiry,"founders":times.len(),"cohortTicks":times,"founderBirths":retained,"days":days}));
}
