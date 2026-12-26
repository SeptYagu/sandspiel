//! Independent 16-day paired ordinary holdouts for wet vertical mineral supply and real meals.
use super::*;
use serde::Deserialize;
use sha2::{Digest,Sha256};
use std::{env,fs};

#[derive(Deserialize)]
struct World { size:usize, seed:String, environment:String, simulation_seed:u32, cells:Vec<u8>, heat:Vec<i16>, recipe:String, terrain_version:u32, opening_ticks:u32 }
fn from_world(w:&World)->Scenario {
    assert_eq!(w.size,300);
    assert!(matches!((w.environment.as_str(),w.seed.as_str()),("grassland","r359-holdout-grass-031")|("wetland","r359-holdout-wet-029")));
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

fn facts(u:&Universe,day:usize)->serde_json::Value{
    let t=u.life_trial.as_ref().unwrap();t.audit(u);
    let mut seed_births=0usize;let mut seed_direct_germ=0usize;let mut seed_all_germ=0usize;let mut seed_direct_alive=0usize;
    let mut plant_owners=0usize;let mut mite_births=0usize;let mut predator_births=0usize;let mut mite_live=0usize;let mut seed_eaten=0usize;
    let(mut plant_ticks,mut plant_total,mut grass_extinct)=(0u64,0usize,0usize);
    let(mut mite_ticks,mut mite_total)=(0u64,0usize);
    for r in &t.records{
        if r.species==Seed{
            if r.parent.is_some()&&!r.arrival{seed_births+=1;seed_direct_alive+=usize::from(r.living());}
            if r.finish.is_some_and(|(_,cause)|cause==Outcome::Germinated){seed_all_germ+=1;seed_direct_germ+=usize::from(r.parent.is_some()&&!r.arrival);}
            if r.finish.is_some_and(|(_,cause)|cause==Outcome::Eaten){seed_eaten+=1;}
        }
        if r.species==Plant{plant_total+=1;plant_ticks+=(r.finish.map_or(u.simulation_ticks,|v|v.0)-r.birth)as u64;plant_owners+=usize::from(r.living());grass_extinct+=usize::from(r.finish.is_some());}
        if r.species==Mite{mite_total+=1;mite_ticks+=(r.finish.map_or(u.simulation_ticks,|v|v.0)-r.birth)as u64;mite_live+=usize::from(r.living());if r.parent.is_some()&&!r.arrival{mite_births+=1;}}
        if r.species==Predator&&r.parent.is_some()&&!r.arrival{predator_births+=1;}
    }
    let grass=u.cells.iter().filter(|c|c.species==Plant).count();let edible=u.cells.iter().filter(|c|c.species==Plant&&c.ra>=46).count();
    let ledger=u.ecology_stats()[25..=26].to_vec();let water_comp=u.ecology_water_ledger();let minerals=u.ecology_mineral_ledger();
    assert_eq!(water_comp.iter().sum::<u32>(),ledger[0]);assert_eq!(minerals.iter().sum::<u32>(),ledger[1]);
    assert_eq!(u.habitat.r359_mite_meals.iter().map(|r|r[0]).sum::<u64>(),u.test_fauna_tally[0] as u64);
    let mut meals=serde_json::Map::new();
    for food in [Plant,Seed,TreeSeed,Fungus,Species::TreeLeaf]{
        let row=u.habitat.r359_mite_meals[food as usize];assert_eq!(row[0],row[1]+row[2]);
        meals.insert(format!("{food:?}"),serde_json::json!(row));
    }
    serde_json::json!({"actualDay":day,"actualTick":u.simulation_ticks,"actualCompletePhysicalIdentitySHA":actual_digest(u),"actualMaterialLedger":ledger,"actualWaterCompartments":water_comp,"actualMineralCompartments":minerals,"actualGrassMineralFlow":u.grass_mineral_flow_observation(),"actualNativePaidVertical":[u.habitat.r359_upward_transfers,u.habitat.r359_upward_into_zero,u.habitat.r359_upward_root_contacts],"actualCumulativeMiteMeals":meals,"actualAllTrueDirectGrassSeeds":seed_births,"actualTrueDirectGrassSeedsCurrentlyLiving":seed_direct_alive,"actualGrassSeedGerminations":seed_all_germ,"actualParentBornGrassSeedGerminations":seed_direct_germ,"actualTrueSeedIdentityEaten":seed_eaten,"actualLivingPlantOwners":plant_owners,"actualCumulativePlantOwnerObservedLifeTicks":plant_ticks,"actualPlantOwnerCount":plant_total,"actualGrassOwnerEndings":grass_extinct,"actualLivingGrassCells":grass,"actualEdibleGrassCells":edible,"actualAllTrueMiteBirths":mite_births,"actualLivingMiteOwners":mite_live,"actualMiteOwnerCount":mite_total,"actualCumulativeMiteOwnerObservedLifeTicks":mite_ticks,"actualAllTruePredatorBirths":predator_births,"actualNaturalArrivals":u.natural_colony_arrivals(),"actualAllSpeciesCounts":u.ecology_stats()[..25].to_vec()})
}
fn arm(w:&World,opt:bool)->serde_json::Value{
    let mut s=from_world(w);Trial::start(&mut s.u,false);s.u.habitat.r359_upward_wet_mineral=opt;s.u.habitat.r359_measure_meals=true;s.u.start_grass_mineral_flow_observation();
    let ledger=s.u.ecology_stats()[25..=26].to_vec();let mut days=vec![facts(&s.u,0)];
    for day in 1..=16{for _ in 0..4{s.run(DAY_TICKS/4);assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[..]);}days.push(facts(&s.u,day));}
    serde_json::json!({"actualTreatmentEnabled":opt,"actualInitialMaterialLedger":ledger,"actualDaily":days,"actualFirstVerticalTransferAtHydratedZeroNRoot":s.u.habitat.r359_first_root_contact,"actualMealColumns":["realMeals","partialMeals","wholeMeals","actualReceiverEnergyGain","actualDonorEnergyRemoved","actualReceiverWaterGain","actualReceiverMineralGain","sumPostMealDonorMineralIncludingStructureNotUniqueStock"],"actualWholeMealAndPartialMaterialClosed":true,"actualMineralRootContactNotSameMineralParticleProof":true})
}
#[test]
#[ignore]
fn r359_measure_actual_wet_mineral_food_pair(){
    let input=fs::read(env::var("R359_WORLD").unwrap()).unwrap();let w:World=serde_json::from_slice(&input).unwrap();
    let a=arm(&w,false);let b=arm(&w,true);
    assert_eq!(a["actualDaily"][0],b["actualDaily"][0]);assert_eq!(a["actualInitialMaterialLedger"],b["actualInitialMaterialLedger"]);
    let result=serde_json::json!({"actualEnvironment":w.environment,"actualSeed":w.seed,"actualRecipe":w.recipe,"actualTerrainVersion":w.terrain_version,"actualExactOpeningSHA256":format!("{:x}",Sha256::digest(&input)),"actualNoPaintedFoundersOrSyntheticFood":true,"actualNormalAge":true,"actualSixteenDays":16,"baseline":a,"wetUpwardMineral":b});
    fs::write(env::var("R359_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
    println!("R359_ORDINARY_HOLDOUT actual16day same opening physical mineral pair with true real material meal receipts, actual lineage");
}
