use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
thread_local!{static REAL_MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn meal(a:Species,b:Species){
 use Species::*;
 let k=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,
   (Predator,Mite)=>5,_=>return};
 REAL_MEALS.with(|p|{if let Some(t)=p.borrow_mut().as_mut(){t[k]+=1;}});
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
fn full_field_state(u:&Universe)->String{
    let data=json!({"seedBirth":u.grass_seed_birth_observation(),"grassGermination":u.grass_germination_observation(),"physical":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "weather":u.weather_checkpoint(),"parkedPhysical":crate::shared_bed::collision_checkpoint(u),"rng":u.simulation_random_state(),
       "actualLineage":u.life_trial.as_ref().unwrap(),"waterFlow":u.water_flow_observation(),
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
fn open_and_plant(label:&str,arm:&str)->(Scenario,Value,Vec<usize>,String) {
    use Species::*;
    let p=PathBuf::from(env::var("R210_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!((m["label"].as_str(),m["arm"].as_str()),(Some(label),Some(arm)));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!(n,450);
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,22=>Soil,
            _=>panic!("unexpected material in untouched seed-free stock field")};
        assert_eq!(c[3],0);
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true; // Match the actual non-test production gate.
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    assert!(s.u.life_trial.as_ref().unwrap().records.is_empty());
    let pre=s.u.ecology_stats();
    assert_eq!([pre[25],pre[26],pre[Seed as usize],pre[Water as usize]].map(u64::from),
        [m["W"].as_u64().unwrap(),m["N"].as_u64().unwrap(),0,m["Water"].as_u64().unwrap()]);
    let rng=s.u.simulation_random_state();
    let mut sites=BTreeSet::new();
    let mut roster=Vec::new();
    let mut previous=None;
    for xy in m["slots"].as_array().unwrap(){
        let x=xy[0].as_i64().unwrap() as i32;let y=xy[1].as_i64().unwrap() as i32;
        assert!(x>0&&x<(n as i32)-1&&y>0&&y<(n as i32)-1);
        if let Some(old)=previous {assert!(x-old>=3);}
        previous=Some(x);
        let i=s.u.get_index(x,y);
        assert!(sites.insert(i));
        assert_eq!(s.u.cells[i].species,Empty);
        assert_eq!(s.u.cells[i+1].species,Soil);
        assert!(s.u.cells[i+1].ra>0&&s.u.cells[i+1].rb>0);
        s.u.paint(x,y,1,Seed);
        let t=s.u.life_trial.as_ref().unwrap();
        let id=t.positions[i].unwrap();let new=&t.records[id];
        assert_eq!(id,roster.len());
        assert!(!new.arrival&&new.parent.is_none()&&new.species==Seed&&new.birth==s.u.simulation_ticks);
        roster.push(id);
    }
    assert_eq!(roster.len(),100);
    assert_eq!(s.u.simulation_random_state(),rng);
    let after=s.u.ecology_stats();
    assert_eq!([after[25],after[26],after[Seed as usize],after[Water as usize]],
        [pre[25],pre[26]+100,100,pre[Water as usize]]);
    let ready=s.u.grass_seed_condition_map();
    let mut same_brush=Vec::new();
    for (i,c) in s.u.cells.iter().enumerate(){
        let q=4*i;
        if sites.contains(&i){
            assert_eq!(ready[i],1);
            assert_eq!((c.species,c.ra,c.rb,c.clock),(Seed,30,0,s.u.generation));
            same_brush.push([i as i32,s.u.temperatures[i] as i32,i32::from(s.u.birth[i])]);
        }else{
            assert_eq!([c.species as u8,c.ra,c.rb,c.clock],b[q..q+4]);
            assert_eq!(s.u.temperatures[i],i16::from_le_bytes([heat[2*i],heat[2*i+1]]));
            assert_eq!(s.u.birth[i],0);
            assert_eq!(ready[i],0);
        }
    }
    let placement=format!("{:x}",Sha256::digest(serde_json::to_vec(&same_brush).unwrap()));
    (s,m,roster,placement)
}

#[test]
#[ignore]
fn r210_stock_hundred_painted_seeds() {
    use Species::*;
    let label=env::var("R210_CASE").unwrap();let arm=env::var("R210_ARM").unwrap();
    assert!(matches!(label.as_str(),"lake-s"|"grass-u")&&matches!(arm.as_str(),"replicate-a"|"replicate-b"));
    let (mut s,m,roster,placement)=open_and_plant(&label,&arm);
    let packed=match env::var("R316_MODE").unwrap().as_str(){"one"=>false,"four"=>true,_=>panic!("unknown actual pocket count")};
    crate::shared_bed::collision_begin(&mut s.u,packed);
    let start=s.u.simulation_ticks;
    let planted:BTreeSet<_>=roster.iter().copied().collect();
    REAL_MEALS.with(|p|*p.borrow_mut()=Some([0;6]));
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let mut days=Vec::new();
    let mut own_age7=BTreeMap::new();
    for day in 0..=56 {
        if day>0 {s.run(DAY);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);assert!(!t.no_expiry);
        let tick=u.simulation_ticks;
        let q=u.ecology_stats();let w=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
        assert_eq!(start+DAY*day,tick);assert_eq!(&q[25..=26],budget.as_slice());
        assert_eq!([w.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
        let (rooted,food,foliage)=rooted_food(&s);
        let direct=|id:usize| {
            let r=&t.records[id];
            r.species==Seed&&!r.arrival&&r.parent.is_some_and(|pid| {
                let p=&t.records[pid];
                p.species==Plant&&!p.arrival&&p.parent.is_some_and(|sid|planted.contains(&sid))
            })
        };
        for (i,r) in t.records.iter().enumerate(){
            if r.species==Plant && !r.arrival && r.finish.is_none() &&
                r.parent.is_some_and(|p|direct(p)) &&
                (7*DAY..8*DAY).contains(&(tick-r.birth)) {
                assert!(own_age7.insert(i,(rooted.contains(&i),food.contains(&i),tick)).is_none());
            }
        }
        let actual_animal=|k:Species|t.records.iter().filter(|r|r.species==k&&!r.arrival&&
            r.parent.is_some_and(|pid|t.records[pid].species==k)).count();
        let parents=t.records.iter().filter(|r|r.species==Plant&&!r.arrival&&
            r.parent.is_some_and(|p|planted.contains(&p))&&r.finish.is_none()).count();
        days.push(json!({"day":day,"tick":tick,"state":full_field_state(u),"budget":budget,
            "livingOriginalParents":parents,"foliage":foliage,"mites":q[Mite as usize],"fungi":q[Fungus as usize],
            "predators":q[Predator as usize],"miteBirths":actual_animal(Mite),"fungusBirths":actual_animal(Fungus),
            "predatorBirths":actual_animal(Predator),"typedMeals":REAL_MEALS.with(|p|(*p.borrow()).unwrap()),
            "water":w,"minerals":n,"wetFertileSurface":active_surface(&s),"arrivalsNotBirths":u.natural_colony_arrivals()}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let initial:Vec<_>=roster.iter().map(|&i| {
        let r=&t.records[i];assert_eq!(r.species,Seed);assert!(!r.arrival&&r.parent.is_none());
        json!([i,r.birth,r.finish])
    }).collect();
    let mut seen=BTreeSet::new();
    let parents:Vec<_>=t.records.iter().enumerate().filter_map(|(i,r)|{
        if r.species!=Plant||r.arrival||!r.parent.is_some_and(|p|planted.contains(&p)){return None;}
        let p=r.parent.unwrap();
        assert!(seen.insert(p));
        assert_eq!(t.records[p].finish,Some((r.birth,Outcome::Germinated)));
        Some(json!([i,p,r.birth,r.finish]))
    }).collect();
    let parent_ids:BTreeSet<_>=parents.iter().map(|r|r[0].as_u64().unwrap() as usize).collect();
    let mut true_seeds=BTreeSet::new();
    let births:Vec<_>=t.records.iter().enumerate().filter_map(|(i,r)|{
        if r.species!=Seed||r.arrival||!r.parent.is_some_and(|p|parent_ids.contains(&p)){return None;}
        let p=r.parent.unwrap();let mom=&t.records[p];
        assert!(r.birth>=mom.birth&&mom.finish.is_none_or(|(tick,_)|r.birth<=tick)&&!planted.contains(&i));
        assert!(true_seeds.insert(i));
        Some(json!([i,p,r.birth,r.finish]))
    }).collect();
    let children:Vec<_>=t.records.iter().enumerate().filter_map(|(i,r)|{
        if r.species!=Plant||r.arrival||!r.parent.is_some_and(|p|true_seeds.contains(&p)){return None;}
        let p=r.parent.unwrap();
        assert_eq!(t.records[p].finish,Some((r.birth,Outcome::Germinated)));
        Some(json!([i,p,r.birth,r.finish,own_age7.get(&i)]))
    }).collect();
    let report=json!({"case":label,"arm":arm,"opening":m,"normalAge":true,"untreated":!packed,"r316":crate::shared_bed::collision_report(&s.u),
        "identicalBrushPlacementSHA":placement,"budget":budget,"days":days,"initialSeeds":initial,
        "originalParents":parents,"newRealDirectSeeds":births,"realGerminatedDirectChildren":children});
    fs::write(env::var("R210_RESULT").unwrap(),serde_json::to_vec(&report).unwrap()).unwrap();
}
