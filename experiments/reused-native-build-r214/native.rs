use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::VecDeque,env,fs,path::PathBuf};
const STEP:u32=crate::climate::DAY_TICKS/8;

fn opening(m:&Value,b:&[u8],heat:&[u8])->Scenario {
    use Species::*;
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!(n,450);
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
       "animalDeath":u.animal_death_observation(),"actualArrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}

#[test]
#[ignore]
fn r211_stock_pond_first_two_days() {
    let label=env::var("R211_CASE").unwrap();let arm=env::var("R211_ARM").unwrap();
    assert!(matches!(label.as_str(),"grass-a"|"grass-b")&&matches!(arm.as_str(),"seeded"|"bare"));
    let p=PathBuf::from(env::var("R211_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!((m["label"].as_str(),m["arm"].as_str()),(Some(label.as_str()),Some(arm.as_str())));
    let (b,h)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let mut on=opening(&m,&b,&h);let mut off=opening(&m,&b,&h);
    let start=on.u.simulation_ticks;
    assert_eq!(start,96000);
    let box_bounds=[0,1,2,3].map(|i|m["box"][i].as_u64().unwrap() as usize);
    let opening_liquid=m["liquid"].as_u64().unwrap() as usize;
    assert_eq!(actual_pool(&on,box_bounds),(opening_liquid,opening_liquid));
    let budget=on.u.ecology_stats()[25..=26].to_vec();
    on.u.start_water_flow_observation();
    let mut snapshots=Vec::new();
    for block in 0..=16 {
        if block>0 {on.run(STEP);off.run(STEP);}
        let u=&on.u;
        let tick=u.simulation_ticks;
        assert_eq!(tick,start+block*STEP);
        assert_eq!(tick,off.u.simulation_ticks);
        let t=u.life_trial.as_ref().unwrap();
        t.audit(u);off.u.life_trial.as_ref().unwrap().audit(&off.u);
        assert!(!t.no_expiry&&!off.u.life_trial.as_ref().unwrap().no_expiry);
        let s=physical(u);assert_eq!(s,physical(&off.u));
        let stats=u.ecology_stats();let water=u.ecology_water_ledger();let mineral=u.ecology_mineral_ledger();
        assert_eq!(water,off.u.ecology_water_ledger());assert_eq!(mineral,off.u.ecology_mineral_ledger());
        assert_eq!(&stats[25..=26],budget.as_slice());
        assert_eq!([water.iter().sum::<u32>(),mineral.iter().sum::<u32>()],[budget[0],budget[1]]);
        let flow=u.water_flow_observation();assert_eq!(flow.len(),9);assert_eq!(&flow[..2],&[start,tick]);
        assert!(off.u.water_flow_observation().is_empty());
        let pool=actual_pool(&on,box_bounds);assert_eq!(pool,actual_pool(&off,box_bounds));
        let living=[Species::Plant,Species::Fungus,Species::Mite,Species::Predator,Species::Seed,
          Species::TreeSeed,Species::TreeRoot,Species::TreeStem,Species::TreeLeaf].map(|kind|{
                let k=kind as usize;stats[if k<25{k}else{k+2}]
            });
        snapshots.push(json!({"block":block,"tick":tick,"state":s,"budget":budget,"water":water,
            "mineral":mineral,"regionWater":pool.0,"largestPool":pool.1,"actualWaterFlow":flow,
            "everRegisteredBiology":t.records.len(),"livingCells":living}));
    }
    fs::write(env::var("R211_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,
        "opening":m,"normalAge":true,"sameStateObserverOnOff":true,"snapshots":snapshots})).unwrap()).unwrap();
}
