//! CI-only exact final source physical trajectories against original measured candidate.
use super::*;
use serde::Deserialize;
use sha2::{Digest,Sha256};
use std::{env,fs};

#[derive(Deserialize)]
struct World { size:usize, seed:String, environment:String, simulation_seed:u32, cells:Vec<u8>, heat:Vec<i16>, recipe:String, terrain_version:u32, opening_ticks:u32 }
fn from_world(w:&World)->Scenario {
    assert_eq!(w.size,300);
    assert!(matches!((w.environment.as_str(),w.seed.as_str()),("grassland","f0-meadow-01")|("wetland","f0-meadow-02")));
    assert_eq!(w.heat.len(),w.size*w.size);assert_eq!(w.cells.len(),4*w.heat.len());assert_eq!(w.opening_ticks,0);
    let seeds=w.cells.chunks_exact(4).filter(|p|p[0]==19).count();assert!((w.recipe=="default"&&w.terrain_version==1&&seeds>0)||(w.recipe=="seed-free"&&w.terrain_version==3&&seeds==0));
    let mut s=Scenario::new(w.size,w.size);
    s.u.test_shared_bed=true;
    assert!(s.u.test_generous_ecology&&s.u.test_dry_cost_grace&&s.u.test_partial_leaf_grazing&&s.u.test_root_contiguous_reach&&s.u.test_predator_route&&s.u.habitat.part_grass);
    assert_eq!((s.u.test_plant_day_cost_stride,s.u.test_animal_cost_stride),(1usize,0u32));
    assert_eq!(s.u.test_predator_sight,fauna::SIGHT);assert_eq!(s.u.habitat.budget,fauna::SEARCH_LIMIT);
    assert!(!s.u.habitat.closed&&!s.u.habitat.early_kill&&!s.u.habitat.unpaced&&!s.u.habitat.growth&&!s.u.habitat.brood&&!s.u.habitat.prey_brood);
    assert!(s.u.habitat.retain_water.is_none()&&s.u.habitat.winter.is_none());
    for(i,p)in w.cells.chunks_exact(4).enumerate(){
        let kind=match p[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,19=>Seed,22=>Species::Soil,_=>panic!("unexpected generated cell")};
        s.u.cells[i]=Cell{species:kind,ra:p[1],rb:p[2],clock:p[3]};
    }
    s.u.temperatures=w.heat.clone();s.u.seed_initial_simulation(w.simulation_seed);
    s
}
fn actual_digest(u:&Universe)->String{
    let packet=(u.simulation_ticks,u.generation,u.thermal_tick,&u.cells,&u.temperatures,&u.birth,&u.winds,&u.burns,u.weather_checkpoint(),u.shared_bed_checkpoint(),u.simulation_random_state(),u.life_trial.as_ref().unwrap(),u.fluid_source,u.calm_gpu,u.natural_colony_arrivals());
    format!("{:x}",Sha256::digest(&serde_json::to_vec(&packet).unwrap()))
}

#[test]
#[ignore]
fn r357_confirm_exact_default_physical_trajectory(){
    let input=fs::read(env::var("R357_WORLD").unwrap()).unwrap();
    let w:World=serde_json::from_slice(&input).unwrap();
    let expected:serde_json::Value=serde_json::from_slice(&fs::read(env::var("R357_EXPECTED").unwrap()).unwrap()).unwrap();
    assert_eq!(expected["actualExactOpeningSHA256"],format!("{:x}",Sha256::digest(&input)));
    assert!(expected["actualNoPaintedFoundersOrSyntheticFood"].as_bool().unwrap());
    let mut s=from_world(&w);Trial::start(&mut s.u,false);
    let ledger=s.u.ecology_stats()[25..=26].to_vec();let mut actual=Vec::new();
    let target=expected["fertileSeedArrival"]["actualDaily"].as_array().unwrap();assert_eq!(target.len(),9);
    for day in 0..=8{
        if day>0{for _ in 0..4{s.run(DAY_TICKS/4);assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[..]);}}
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);let digest=actual_digest(&s.u);
        assert_eq!(target[day]["actualCompletePhysicalIdentitySHA"],digest,"exact final default actual physical day {day}");
        assert_eq!(target[day]["actualMaterialLedger"],serde_json::json!(ledger));
        assert_eq!(target[day]["actualNaturalArrivals"],serde_json::json!(s.u.natural_colony_arrivals()));
        actual.push(serde_json::json!({"day":day,"tick":s.u.simulation_ticks,"actualCompletePhysicalIdentitySHA":digest,"actualMaterialLedger":ledger,"actualNaturalArrivals":s.u.natural_colony_arrivals()}));
    }
    fs::write(env::var("R357_FINAL_RESULT").unwrap(),serde_json::to_vec(&serde_json::json!({"actualEightDayExactFinalDefaultPhysicalTrajectory":actual,"actualOriginalCandidateOpeningSHA":expected["actualExactOpeningSHA256"],"actualEnvironment":w.environment,"actualRecipe":w.recipe,"samePhysicalAndLineageStateAsOriginalCandidateAll9":true,"noOldBaselineRerun":true})).unwrap()).unwrap();
    println!("R357_FINAL_DEFAULT exact nine day snapshots same source physics and true lineage as original measured candidate");
}
