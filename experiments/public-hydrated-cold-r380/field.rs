//! R380 production-mode coarse same-opening 100-founder exact normal-life comparison. Quarter kernel is never enabled.
use super::*;
use serde::Deserialize;
use sha2::{Digest,Sha256};
use std::{collections::{BTreeSet,VecDeque},env,fs};
#[derive(Deserialize)]
struct EligibleCandidate {seed:String,#[serde(rename="eligibleSpacing3")]eligible:usize}
#[derive(Deserialize)]
struct World {size:usize,seed:String,environment:String,simulation_seed:u32,cells:Vec<u8>,heat:Vec<i16>,slots:Vec<[i32;2]>,recipe:String,terrain_version:u32,opening_ticks:u32,
 #[serde(rename="eligibleSpacing3")]eligible:usize,#[serde(rename="selectionCandidates")]selection:Vec<EligibleCandidate>,#[serde(rename="selectedCandidateIndex")]selected_index:usize}
fn from_world(w:&World)->(Scenario,Vec<usize>,Vec<u32>,Vec<u32>){
    assert_eq!(w.size,450);assert!(matches!((w.recipe.as_str(),w.terrain_version),("seed-free",3)|("wet-shore-seed-free",4)));assert_eq!(w.opening_ticks,0);
    assert_eq!(w.environment,"grassland");let profile=if w.recipe=="seed-free"{"grass"}else{"wet"};
    assert_eq!(w.selection.len(),w.selected_index+1);assert!(w.selected_index<16&&w.eligible>=100);
    assert!(w.selection.iter().enumerate().all(|(k,q)|q.seed==format!("r373-external-{profile}-{k:03}")&&(if k<w.selected_index{q.eligible<100}else{q.eligible==w.eligible&&q.seed==w.seed})));
    assert_eq!(w.heat.len(),w.size*w.size);assert_eq!(w.cells.len(),4*w.heat.len());
    let mut s=Scenario::new(w.size,w.size);s.u.test_shared_bed=true;
    assert!(s.u.test_generous_ecology&&s.u.test_dry_cost_grace&&s.u.test_partial_leaf_grazing&&s.u.test_root_contiguous_reach&&s.u.test_predator_route&&s.u.habitat.part_grass);
    assert!(!s.u.habitat.closed&&!s.u.habitat.early_kill&&!s.u.habitat.unpaced&&!s.u.habitat.growth&&!s.u.habitat.brood&&!s.u.habitat.prey_brood);
    for(i,p)in w.cells.chunks_exact(4).enumerate(){
        let kind=match p[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,22=>Species::Soil,_=>panic!("unmodified seed-free world")};
        s.u.cells[i]=Cell{species:kind,ra:p[1],rb:p[2],clock:p[3]};
    }
    s.u.temperatures=w.heat.clone();s.u.seed_initial_simulation(w.simulation_seed);
    Trial::start(&mut s.u,false);assert!(s.u.life_trial.as_ref().unwrap().records.is_empty());
    let before=s.u.ecology_stats()[25..=26].to_vec();let rng=s.u.simulation_random_state();
    let mut roster=Vec::new();let mut marked=BTreeSet::new();let mut previous=None;
    for &[x,y]in &w.slots{
        assert!(x>0&&y>0&&x<(w.size as i32)-1&&y<(w.size as i32)-1);
        if let Some(old)=previous{assert!(x-old>=3);}previous=Some(x);
        let i=s.u.get_index(x,y);assert!(marked.insert(i));
        assert_eq!(s.u.cells[i].species,Species::Empty);assert_eq!(s.u.cells[i+1].species,Species::Soil);
        assert!(s.u.cells[i+1].ra>0&&s.u.cells[i+1].rb>0&&s.u.temperatures[i+1]>0);
        s.u.paint(x,y,1,Plant);
        let t=s.u.life_trial.as_ref().unwrap();let id=t.positions[i].expect("real palette founder");let r=&t.records[id];
        assert_eq!(id,roster.len());assert!(r.ordinary_founder()&&r.species==Plant&&r.birth==0);
        assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,s.u.cells[i].rb),(Plant,55,0));
        roster.push(id);
    }
    assert_eq!(roster.len(),100);assert_eq!(s.u.simulation_random_state(),rng);
    let after=s.u.ecology_stats()[25..=26].to_vec();assert_eq!(after,[before[0],before[1]+100]);
    for(i,c)in s.u.cells.iter().enumerate(){if !marked.contains(&i){assert_eq!([c.species as u8,c.ra,c.rb,c.clock],w.cells[4*i..4*i+4]);assert_eq!(s.u.temperatures[i],w.heat[i]);}}
    let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);assert_eq!(t.surviving_founders(Plant),100);
    (s,roster,before,after)
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{[if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]}
fn rooted_food(s:&Scenario,founders:&BTreeSet<usize>,direct:&BTreeSet<usize>,generation:&[Option<usize>])->(BTreeSet<usize>,BTreeSet<usize>,usize,serde_json::Value){
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for(i,c)in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)){seen[i]=true;q.push_back(i);}
    }
    let(mut roots,mut food,mut cells)=(BTreeSet::new(),BTreeSet::new(),0usize);
    let mut edible_by_origin=[0usize;5]; // F0, timely true G1, other linked G1, true G2+, unlinked
    // Each observed rooted G1 tissue once, in the existing actual BFS. Counts
    // of adjacent substrate contacts are not distinct donors or resource flow.
    let mut g1=std::collections::BTreeMap::<usize,[u64;14]>::new();
    while let Some(i)=q.pop_front(){
        let owner=t.positions[i].expect("actual rooted plant identity");roots.insert(owner);let ns=faces(i,s.h,u.cells.len());
        let c=u.cells[i];let accessible=ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Mite|Fungus));
        let edible=c.ra>=46&&accessible;
        if edible{
            food.insert(owner);cells+=1;
            let group=if founders.contains(&owner){0}else if direct.contains(&owner){1}else{match generation[owner]{Some(1)=>2,Some(v) if v>=2=>3,_=>4}};
            edible_by_origin[group]+=1;
        }
        if direct.contains(&owner){
            let r=g1.entry(owner).or_insert([0;14]);
            r[0]+=1;r[1]+=u64::from(edible);r[2]+=u64::from(c.ra<46);r[3]+=u64::from(c.ra>=46&&!accessible);
            let w=botany::water(c.rb);let n=botany::nutrient(c.rb);r[4]+=u64::from(w==0);r[5]+=u64::from(n==0);r[6]+=u64::from(w==0&&n==0);
            r[7]+=u64::from(c.ra);r[8]+=u64::from(w);r[9]+=u64::from(n);r[10]+=u64::from(u.temperatures[i]<botany::TEMP_MIN);
            for j in ns[..3].iter().flatten().copied(){
                let v=u.cells[j];let(w,n)=match v.species{Species::Soil=>(v.rb,v.ra),Species::Organic=>(botany::water(v.ra),botany::nutrient(v.ra)),_=>continue};
                r[11]+=1;r[12]+=u64::from(w>0&&u.temperatures[j]>0);r[13]+=u64::from(n>0&&u.temperatures[j]>0);
            }
        }
        for j in ns.iter().flatten().copied(){if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}}
    }
    assert_eq!(edible_by_origin.iter().sum::<usize>(),cells);
    let direct_live=direct.iter().filter(|&&id|t.records[id].living()).count();
    let v=serde_json::json!({"actualRootedEdibleGrassCellsByOrigin":edible_by_origin,"originOrder":["F0","timelyDirectG1","otherLinkedG1","linkedG2Plus","notLinkedToOriginalF0"],"actualDirectG1LivingOwners":direct_live,
       "actualDirectG1RootedOwnerCellRows":g1.iter().map(|(&owner,values)|(owner,*values)).collect::<Vec<_>>(),
       "actualRootedG1OwnerRowFields":["rootedCells","edibleCells","Ebelow46","E46plusNotAccessible","Wzero","Nzero","bothWandNzero","storedEnergySum","storedWaterSum","storedMineralSum","coldBelowPlantMin","directSoilOrganicContacts","warmWetContacts","warmMineralContacts"],
       "actualContactCountsMayRepeatSameRealDonor":true,"notActualCaloriesOrResourceTransfer":true});
    (roots,food,cells,v)
}
fn actual_digest(u:&Universe)->String{
    let packet=(u.simulation_ticks,u.generation,u.thermal_tick,&u.cells,&u.temperatures,&u.birth,&u.winds,&u.burns,u.weather_checkpoint(),u.shared_bed_checkpoint(),u.simulation_random_state(),u.life_trial.as_ref().unwrap(),u.fluid_source,u.calm_gpu,u.natural_colony_arrivals());
    format!("{:x}",Sha256::digest(&serde_json::to_vec(&packet).unwrap()))
}
fn snapshot(s:&Scenario,ids:&[usize],day:usize)->serde_json::Value{
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);let founders=ids.iter().copied().collect::<BTreeSet<_>>();
    let mut seeds=BTreeSet::new();let mut late_seed_births=0usize;let mut total_founder_direct=0usize;let mut total_all_seed_births=0usize;let mut mite_births=0usize;let mut pred_births=0usize;
    let mut direct_by_parent=vec![0usize;ids.len()];let mut founder_ticks=0u64;let mut live=0usize;let mut life_causes=std::collections::BTreeMap::<String,usize>::new();
    for &id in ids{let r=&t.records[id];assert!(r.ordinary_founder()&&r.species==Plant&&r.birth==0);founder_ticks+=(r.finish.map_or(u.simulation_ticks,|v|v.0)-r.birth)as u64;live+=usize::from(r.living());if let Some((_,cause))=r.finish{*life_causes.entry(format!("{cause:?}")).or_default()+=1;}}
    for(id,r)in t.records.iter().enumerate(){
        if r.species==Seed&&!r.arrival {if let Some(p)=r.parent{total_all_seed_births+=1;if founders.contains(&p){total_founder_direct+=1;if r.birth<t.records[p].birth+lifecycle::assigned_limit_ticks(Plant,t.records[p].birth){seeds.insert(id);direct_by_parent[p]+=1;}else{late_seed_births+=1;}}}}
        if r.species==Mite&&r.parent.is_some()&&!r.arrival{mite_births+=1;}
        if r.species==Predator&&r.parent.is_some()&&!r.arrival{pred_births+=1;}
    }
    assert_eq!(direct_by_parent.iter().sum::<usize>(),seeds.len());assert_eq!(total_founder_direct,seeds.len()+late_seed_births);
    let(mut germ,mut direct_eaten,mut direct_seed_live,mut direct_plants)=(0usize,0usize,0usize,BTreeSet::new());
    for id in &seeds{let r=&t.records[*id];germ+=usize::from(r.finish.is_some_and(|(_,why)|why==Outcome::Germinated));direct_eaten+=usize::from(r.finish.is_some_and(|(_,why)|why==Outcome::Eaten));direct_seed_live+=usize::from(r.living());}
    for(id,r)in t.records.iter().enumerate(){if r.species==Plant&&r.parent.is_some_and(|p|seeds.contains(&p)){direct_plants.insert(id);}}
    // Existing exact identity records are ordered; true parent precedes child.
    let mut generation=vec![None::<usize>;t.records.len()];
    for (id,x) in t.records.iter().enumerate(){
        if founders.contains(&id){generation[id]=Some(0);}
        else if let Some(p)=x.parent{
            if x.species==Seed&&t.records[p].species==Plant{generation[id]=generation[p].map(|v|v+1);}
            else if x.species==Plant&&t.records[p].species==Seed{generation[id]=generation[p];}
        }
    }
    let(roots,edible,cells,continuity)=rooted_food(s,&founders,&direct_plants,&generation);let g1_roots=roots.intersection(&direct_plants).count();let g1_edible=edible.intersection(&direct_plants).count();
    let real_wm=u.ecology_stats()[25..=26].to_vec();
    serde_json::json!({"actualDay":day,"actualTick":u.simulation_ticks,"actualCoarseAndIdentitySHA":actual_digest(u),"actual100FounderObservedTicks":founder_ticks,"actualFounderLiving":live,"actualFounderEndCauses":life_causes,"actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife":seeds.len(),"actualFounderDirectSeedsAtOrAfterNormalAssignedLimit":late_seed_births,"actualFounderDirectAllSeeds":total_founder_direct,"actualTrueDirectSeedByFounder":direct_by_parent,"actualTrueDirectSeedsGerminated":germ,"actualTrueDirectSeedsEaten":direct_eaten,"actualTrueDirectSeedsCurrentlyLiving":direct_seed_live,"actualAllTrueParentGrassSeeds":total_all_seed_births,"actualDirectG1Plants":direct_plants.len(),"actualDirectG1Rooted":g1_roots,"actualDirectG1RootedEdible":g1_edible,"actualAllRootedMatureFoodCells":cells,"actualMiteTrueBirths":mite_births,"actualPredatorTrueBirths":pred_births,"actualNaturalArrivals":u.natural_colony_arrivals(),"actualCoarseMaterialLedger":real_wm,"actualContinuityResourceObservation":continuity,"actualSpeciesCounts":u.ecology_stats()[..25].to_vec(),"actualActualMiteMealCount":u.test_fauna_tally[0]})
}
#[test]
#[ignore]
fn r380_measure_direct100_production_coarse(){
    let input=fs::read(env::var("R380_WORLD").unwrap()).unwrap();let w:World=serde_json::from_slice(&input).unwrap();
    let(mut s,ids,pre,ledger)=from_world(&w);s.u.start_grass_mineral_flow_observation();
    assert!(s.u.test_generous_ecology&&s.u.test_quarters.mode==0);
    assert!(!cfg!(feature="mite-paid-detrital-energy")&&!cfg!(feature="mite-paid-detrital-spare-mineral"));
    let mode=env::var("R380_MODE").unwrap();assert!(matches!(mode.as_str(),"old"|"cold-rest"));
    let mut rows=vec![snapshot(&s,&ids,0)];
    let normal_limit=lifecycle::assigned_limit_ticks(Plant,0);
    for day in 1..=42 {for _ in 0..4{s.run(DAY_TICKS/4);assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());assert_eq!(s.u.test_quarters.mode,0);}rows.push(snapshot(&s,&ids,day));}
    let t=s.u.life_trial.as_ref().unwrap();let mut child_rows=Vec::new();
    for(id,r)in t.records.iter().enumerate(){
        if r.species!=Plant{continue;}let Some(seed)=r.parent else{continue;};
        if t.records[seed].species!=Seed{continue;}let Some(f0)=t.records[seed].parent else{continue;};
        if f0>=100||t.records[seed].birth>=normal_limit{continue;}
        child_rows.push(serde_json::json!({"owner":id,"actualSeed":seed,"actualInitialFounder":f0,"birth":r.birth,"finish":r.finish,"parts":r.parts,"finalLiving":r.living()}));
    }
    let actual=serde_json::json!({"actualMode":mode,"actualEnvironment":w.environment,"actualRecipe":w.recipe,"actualTerrainVersion":w.terrain_version,"actualSeed":w.seed,"actualExactOpeningSHA256":format!("{:x}",Sha256::digest(&input)),"actualFreshGeometrySelection":w.selection.iter().map(|x|serde_json::json!({"seed":x.seed.as_str(),"eligibleSpacing3":x.eligible})).collect::<Vec<_>>(),"actualSelectedCandidateIndex":w.selected_index,"actual100DirectPlantPaletteFounders":true,"actualNoFurtherPaintOrSyntheticNutrition":true,"actualNormalAge":true,"actualNormalF0AssignedLifeLimitTicks":normal_limit,"actualInitialBeforePaletteLedger":pre,"actualAfter100PaletteStructuralN1EachLedger":ledger,"actualProductionCoarseQuarterDisabled":true,"actualNoExternalExtraFeatures":true,"actualFinalTrueDirectG1BirthAndLifetimeRows":child_rows,"actualDaily":rows});
    fs::write(env::var("R380_RESULT").unwrap(),serde_json::to_vec(&actual).unwrap()).unwrap();
    println!("R380_REAL_PUBLIC_COARSE_100 exact sealed opening, actual100 F0, normal age, no quarter activation or added nutrition");
}
