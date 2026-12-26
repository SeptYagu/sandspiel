//! CI-only actual ordinary fresh natural ecology, exact published generator and no painted founders.
use super::*;
use serde::Deserialize;
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,env,fs};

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
fn descends(t:&Trial,mut id:usize,parents:&BTreeSet<usize>)->bool{
    while let Some(p)=t.records[id].parent{assert!(p<id);if parents.contains(&p){return true;}id=p;}
    false
}
fn facts(u:&Universe,day:usize)->serde_json::Value{
    let t=u.life_trial.as_ref().unwrap();t.audit(u);
    let marked=u.habitat.r357_paid_seed_arrivals.iter().map(|r|r["actualArrivalOwner"].as_u64().expect("actual independent immigrant identity")as usize).collect::<BTreeSet<_>>();
    assert_eq!(marked.len(),u.habitat.r357_paid_seed_arrivals.len());
    let mut direct_seed=0usize;let mut direct_tree_seed=0usize;let mut seed_immigrants=0usize;let mut germinated=0usize;let mut germ_marked=0usize;
    let mut direct_descendant_seed=0usize;let mut live_descendant_grass=0usize;let mut plant_owners=0usize;
    let mut mite_births=0usize;let mut predator_births=0usize;let mut live_seed_immigrants=0usize;
    for (id,r)in t.records.iter().enumerate(){
        if r.species==Seed{if r.arrival{seed_immigrants+=1;live_seed_immigrants+=usize::from(r.living());assert!(r.parent.is_none());}
            else if r.parent.is_some(){direct_seed+=1;direct_descendant_seed+=usize::from(descends(t,id,&marked));}
            if r.finish.is_some_and(|(_,cause)|cause==Outcome::Germinated){germinated+=1;germ_marked+=usize::from(marked.contains(&id));}
        }
        if r.species==TreeSeed&&!r.arrival&&r.parent.is_some(){direct_tree_seed+=1;}
        if r.species==Plant&&r.living(){plant_owners+=1;live_descendant_grass+=usize::from(descends(t,id,&marked));}
        if r.species==Mite&&r.parent.is_some()&&!r.arrival{mite_births+=1;}
        if r.species==Predator&&r.parent.is_some()&&!r.arrival{predator_births+=1;}
    }
    let grass=u.cells.iter().filter(|c|c.species==Plant).count();let edible=u.cells.iter().filter(|c|c.species==Plant&&c.ra>=46).count();
    let n=u.natural_colony_arrivals();assert_eq!(seed_immigrants,n[2]as usize);
    serde_json::json!({"actualDay":day,"actualTick":u.simulation_ticks,"actualCompletePhysicalIdentitySHA":actual_digest(u),"actualMaterialLedger":u.ecology_stats()[25..=26].to_vec(),"actualNaturalArrivals":n,"actualSeedImmigrants":seed_immigrants,"actualLivingSeedImmigrants":live_seed_immigrants,"actualNewPaidFertileRouteImmigrants":marked.len(),"actualAllTrueDirectGrassSeeds":direct_seed,"actualAllTrueDirectTreeSeeds":direct_tree_seed,"actualTrueGrassSeedChildrenOfNovelImmigrantLineage":direct_descendant_seed,"actualSeedGerminations":germinated,"actualNovelImmigrantGerminations":germ_marked,"actualLivingPlantOwners":plant_owners,"actualLivingGrassOwnersDescendedFromNovelImmigrants":live_descendant_grass,"actualLivingGrassCells":grass,"actualEdibleGrassCells":edible,"actualMiteTrueDirectBirths":mite_births,"actualPredatorTrueDirectBirths":predator_births,"actualAllSpeciesCounts":u.ecology_stats()[..25].to_vec()})
}
fn arm(w:&World,opt:bool)->serde_json::Value{
    let mut s=from_world(w);Trial::start(&mut s.u,false);s.u.habitat.r357_fertile_seed_arrival=opt;
    let ledger=s.u.ecology_stats()[25..=26].to_vec();let mut days=vec![facts(&s.u,0)];let initial_minerals=s.u.ecology_mineral_ledger();
    for day in 1..=8{for _ in 0..4{s.run(DAY_TICKS/4);assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[..]);}
        days.push(facts(&s.u,day));}
    let t=s.u.life_trial.as_ref().unwrap();let rows=&s.u.habitat.r357_paid_seed_arrivals;let mut fates=Vec::new();
    for r in rows{
        let id=r["actualArrivalOwner"].as_u64().expect("actual tracked arrival")as usize;let v=&t.records[id];
        assert_eq!(v.species,Seed);assert!(v.arrival&&v.parent.is_none()&&v.birth==r["actualTick"].as_u64().unwrap()as u32);
        fates.push(serde_json::json!({"actualArrivalOwner":id,"actualBirth":v.birth,"actualFinish":v.finish,"actualLiving":v.living(),"actualArrival":v.arrival,"actualParent":v.parent}));
    }
    serde_json::json!({"actualNewRouteEnabled":opt,"actualInitialMaterialLedger":ledger,"actualInitialMineralCompartments":initial_minerals,"actualFinalMineralCompartments":s.u.ecology_mineral_ledger(),"actualDaily":days,"actualNovelFertileSeedArrivalReceipts":rows,"actualExactNovelImmigrantFates":fates,"actualIndependentArrivalNotTrueBirth":true})
}
#[test]
#[ignore]
fn r357_measure_actual_fertile_seed_arrival_pair(){
    let input=fs::read(env::var("R357_WORLD").expect("actual current public generator opening")).unwrap();
    let w:World=serde_json::from_slice(&input).unwrap();
    let a=arm(&w,false);let b=arm(&w,true);
    assert_eq!(a["actualDaily"][0],b["actualDaily"][0]);
    assert_eq!(a["actualInitialMaterialLedger"],b["actualInitialMaterialLedger"]);
    let result=serde_json::json!({"actualEnvironment":w.environment,"actualSeed":w.seed,"actualRecipe":w.recipe,"actualTerrainVersion":w.terrain_version,"actualExactOpeningSHA256":format!("{:x}",Sha256::digest(&input)),"actualNoPaintedFoundersOrSyntheticFood":true,"actualNormalAge":true,"actualEightDays":8,"baseline":a,"fertileSeedArrival":b});
    fs::write(env::var("R357_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
    println!("R357_REAL_PAIRED_NATURAL_FIELD actual identical opening, baseline/real fertile seed arrival, no painted founders, eight ordinary days.");
}
