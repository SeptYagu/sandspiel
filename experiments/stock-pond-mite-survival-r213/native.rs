use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;

#[derive(Default, Clone, serde::Serialize)]
struct Intake {
    by_type: [u32;6],
    first: Option<u32>,
    last: Option<u32>,
}
thread_local!{
    static REAL_MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};
    static INDIVIDUAL:RefCell<Option<BTreeMap<usize,Intake>>>=const{RefCell::new(None)};
}
pub(crate) fn meal(u:&Universe,actor:usize,a:Species,b:Species){
 use Species::*;
 let k=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,
   (Predator,Mite)=>5,_=>return};
 REAL_MEALS.with(|p|{if let Some(t)=p.borrow_mut().as_mut(){t[k]+=1;}});
 if a!=Mite{return;}
 INDIVIDUAL.with(|p|{if let Some(t)=p.borrow_mut().as_mut(){
    let owner=u.life_trial.as_ref().unwrap().positions[actor].expect("true mite eater");
    let r=t.entry(owner).or_default();
    r.by_type[k]+=1;
    let tick=u.simulation_ticks;
    if r.first.is_none(){r.first=Some(tick);}
    r.last=Some(tick);
 }});
}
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
fn opening(m:&Value,b:&[u8],heat:&[u8])->Scenario {
    use Species::*;
    let n=m["n"].as_u64().unwrap() as usize;
    assert!(matches!(n,300|450));
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,
            22=>Soil,_=>panic!("unexpected physical opening material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let initial=s.u.ecology_stats();
    assert_eq!([initial[25],initial[26],initial[Seed as usize],initial[Water as usize]].map(u64::from),
        ["W","N","seeds","liquid"].map(|k|m[k].as_u64().unwrap()));
    assert_eq!(s.u.life_trial.as_ref().unwrap().records.len(),initial[Seed as usize] as usize);
    assert!(s.u.water_flow_observation().is_empty());
    s
}

fn actual_pool(s:&Scenario,box_bounds:[usize;4])->(usize,usize) {
    let [x0,y0,x1,y1]=box_bounds;
    assert!(x0<=x1&&y0<=y1&&x1<s.w&&y1<s.h);
    let (w,h)=(x1-x0+1,y1-y0+1);
    let mut water=vec![false;w*h];
    for x in 0..w {
        for y in 0..h {
            water[x*h+y]=s.u.cells[(x0+x)*s.h+y0+y].species==Species::Water;
        }
    }
    let count=water.iter().filter(|&&x|x).count();
    let mut largest=0;
    let mut queue=VecDeque::new();
    for i in 0..water.len(){
        if !water[i] {continue;}
        water[i]=false;queue.push_back(i);
        let mut group=0;
        while let Some(j)=queue.pop_front() {
            group+=1;
            let adjacent=[j.checked_sub(h),(j+h<water.len()).then_some(j+h),
               (j%h>0).then(||j-1),(j%h+1<h).then_some(j+1)];
            for k in adjacent.iter().flatten().copied(){
                if water[k] {water[k]=false;queue.push_back(k);}
            }
        }
        largest=largest.max(group);
    }
    (count,largest)
}

fn physical(u:&Universe)->String {
    let data=json!({"clock":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "weather":u.weather_checkpoint(),"weatherSummary":u.weather_summary(),"parked":u.shared_bed_checkpoint(),
       "rng":u.simulation_random_state(),"lineage":u.life_trial.as_ref().unwrap(),
       "grassSeed":u.grass_seed_birth_observation(),"germination":u.grass_germination_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation(),"actualArrivals":u.natural_colony_arrivals(),"waterFlow":u.water_flow_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}

#[test]
#[ignore]
fn r213_pond_individual_mite_survival() {
    use Species::*;
    let label=env::var("R213_CASE").unwrap();let arm=env::var("R213_ARM").unwrap();
    assert!(matches!(label.as_str(),"grass-a"|"grass-b"|"grass-c")&&matches!(arm.as_str(),"stock"|"paid"));
    let p=PathBuf::from(env::var("R213_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!((m["label"].as_str(),m["arm"].as_str()),(Some(label.as_str()),Some(arm.as_str())));
    let (b,h)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let mut s=opening(&m,&b,&h);
    let start=s.u.simulation_ticks;
    assert_eq!(start,10*DAY);
    let box_bounds=[0,1,2,3].map(|i|m["box"][i].as_u64().unwrap() as usize);
    let liquid=m["liquid"].as_u64().unwrap() as usize;
    assert_eq!(actual_pool(&s,box_bounds),(liquid,liquid));
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter_map(|(i,r)|(!r.arrival&&r.species==Seed&&r.parent.is_none()&&r.birth==start).then_some(i)).collect();
    assert_eq!(roster.len(),m["seeds"].as_u64().unwrap() as usize);
    s.u.start_water_flow_observation();
    REAL_MEALS.with(|p|*p.borrow_mut()=Some([0;6]));
    INDIVIDUAL.with(|p|*p.borrow_mut()=Some(BTreeMap::new()));
    let mut snapshots=Vec::new();
    let mut previous=0;
    for dt in [0,DAY/8,DAY/4,DAY/2,DAY,2*DAY,3*DAY,4*DAY,5*DAY,6*DAY,7*DAY]{
        s.run(dt-previous);previous=dt;
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();
        t.audit(u);
        assert!(!t.no_expiry&&u.simulation_ticks==start+dt);
        let q=u.ecology_stats();let water=u.ecology_water_ledger();let mineral=u.ecology_mineral_ledger();
        assert_eq!(&q[25..=26],budget.as_slice());
        assert_eq!([water.iter().sum::<u32>(),mineral.iter().sum::<u32>()],[budget[0],budget[1]]);
        let flow=u.water_flow_observation();
        assert_eq!(flow.len(),9);assert_eq!(&flow[..2],&[start,start+dt]);
        let pool=actual_pool(&s,box_bounds);
        let (rooted,edible,foliage)=rooted_food(&s);
        let opening_parents:BTreeSet<_>=t.records.iter().enumerate().filter_map(|(i,r)|
            (r.species==Plant&&!r.arrival&&r.parent.is_some_and(|p|roster.contains(&p))).then_some(i)).collect();
        let actual_new=t.records.iter().filter(|r|r.species==Seed&&!r.arrival&&
            r.parent.is_some_and(|p|opening_parents.contains(&p))).count();
        let actual_mite=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&
            r.parent.is_some_and(|p|t.records[p].species==Mite)).count();
        let counts=json!({"openingPaidGerminated":opening_parents.len(),"rootedOpeningFamilies":rooted.intersection(&opening_parents).count(),
            "edibleOpeningFamilies":edible.intersection(&opening_parents).count(),"actualOpeningGrassNewSeeds":actual_new,
            "actualMiteOffspring":actual_mite,"fungi":q[Fungus as usize],"mites":q[Mite as usize],
            "exposedRootedFoliage":foliage,"actualMeals":REAL_MEALS.with(|p|(*p.borrow()).unwrap())});
        snapshots.push(json!({"offset":dt,"tick":start+dt,"state":physical(u),"budget":budget,
            "water":water,"mineral":mineral,"largestPool":pool.1,"regionWater":pool.0,"realWaterFlows":flow,
            "animalsAndPlants":counts,"naturalArrivalsNotBirths":u.natural_colony_arrivals()}));
    }
    let trial=s.u.life_trial.as_ref().unwrap();
    let intakes=INDIVIDUAL.with(|p|p.borrow_mut().take().unwrap());
    let mites:Vec<_>=trial.records.iter().enumerate().filter_map(|(i,r)|{
        if r.species!=Mite {return None;}
        let intake=intakes.get(&i).cloned().unwrap_or_default();
        assert!(intake.first.is_none_or(|first|first>=r.birth));
        assert!(intake.last.is_none_or(|last|last<=r.finish.map_or(s.u.simulation_ticks,|(end,_)|end)));
        if r.arrival {assert!(r.parent.is_none());}
        else {assert!(r.parent.is_some_and(|p|trial.records[p].species==Mite));}
        let terminal=r.endpoint.map(|(site,cell,temp)|
            [site as i32,cell.ra as i32,crate::botany::water(cell.rb) as i32,
             crate::botany::nutrient(cell.rb) as i32,temp as i32]);
        Some(json!({"id":i,"parent":r.parent,"arrival":r.arrival,"born":r.birth,"finish":r.finish,
                    "terminalBeforeRemoval":terminal,"realMeal":intake}))
    }).collect();
    assert!(intakes.keys().all(|&p|trial.records[p].species==Mite));
    fs::write(env::var("R213_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":m,
        "normalAge":true,"runtimeStockRules":true,"openingSeeds":roster,"snapshots":snapshots,"individualMites":mites})).unwrap()).unwrap();
}
