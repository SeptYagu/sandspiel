//! Native test-runner only. One process per segment. Files are not game saves.
use super::{seasonal_basin, Trial, Scenario, DAY_TICKS, lifecycle};
use super::super::{Cell, Wind, Universe};
use serde::{Deserialize, Serialize};
use sha2::{Digest,Sha256};
use std::{env,fs,path::Path};

const RULES:&str="basin-v5";
const ENDS:[u32;7]=[137, DAY_TICKS+137, 10*DAY_TICKS, 20*DAY_TICKS,
    30*DAY_TICKS, 40*DAY_TICKS, 50*DAY_TICKS];
pub(super) const SEEDS:[[u32;5];4]=[[16,73,191,1,2],[3,4,5,6,7],[8,9,10,11,12],[13,14,15,17,18]];

#[derive(Serialize,Deserialize)]
struct State {
    ticks:u32,
    rng:Vec<u32>,
    weather:Vec<i32>,
    cells:Vec<Cell>,
    temperatures:Vec<i16>,
    birth:Vec<u16>,
    winds:Vec<Wind>,
    burns:Vec<Wind>,
    fluid_source:bool,
    calm_gpu:bool,
    events:[u32;6],
    routed:u32,
    parted:u32,
    trial:Trial,
}

impl State {
    fn capture(u:&Universe)->Self {
        let trial=u.life_trial.as_ref().unwrap();
        trial.audit(u);
        assert_eq!(u.thermal_tick,u.simulation_ticks as u8);
        // Only standard rules are resumable here. Never silently reset an
        // intervention arm to production rules half way through a trial.
        assert!(u.test_generous_ecology && u.test_root_contiguous_reach && u.test_predator_route);
        assert!(u.test_partial_leaf_grazing && u.test_animal_cost_stride==0 &&
            u.test_plant_day_cost_stride==1 && u.test_predator_sight==super::fauna::SIGHT);
        assert!(!trial.rest && trial.cooldown==0);
        assert!(!u.habitat.roam_grass && !u.habitat.prey_brood && !u.habitat.closed);
        assert!(u.habitat.retain_water.is_none() && u.habitat.winter.is_none());
        assert!(!u.habitat.early_kill && !u.habitat.pause_pursuit && !u.habitat.measure_hunger);
        assert!(!u.habitat.unpaced && !u.habitat.growth && !u.habitat.brood && u.habitat.transmission.is_none() && !u.habitat.uptake &&
            u.habitat.part_grass && u.habitat.budget==super::fauna::SEARCH_LIMIT);
        Self {
            ticks:u.simulation_ticks,rng:u.simulation_random_state(),weather:u.weather_checkpoint(),
            cells:u.cells.clone(),temperatures:u.temperatures.clone(),birth:u.birth.clone(),
            winds:u.winds.clone(),burns:u.burns.clone(),fluid_source:u.has_fluid_source(),
            calm_gpu:u.calm_gpu,events:u.test_fauna_tally,routed:u.habitat.routed,
            parted:u.habitat.parted,trial:trial.clone(),
        }
    }
    fn restore(self)->Scenario {
        let mut s=Scenario::new(40,26);
        let u=&mut s.u;
        let n=u.cells.len();
        assert_eq!([self.cells.len(),self.temperatures.len(),self.birth.len(),
            self.winds.len(),self.burns.len(),self.trial.positions.len()],[n;6]);
        assert_eq!(self.rng.len(),3);
        assert!(self.rng[2]<=254 && self.rng[2]%2==0);
        u.restore_simulation_ticks(self.ticks);
        u.restore_simulation_random_state(self.rng[0],self.rng[1],self.rng[2] as u8);
        assert!(u.restore_weather_checkpoint(self.weather));
        u.cells=self.cells;
        u.birth=self.birth;
        u.temperatures=self.temperatures;
        u.winds=self.winds;
        u.burns=self.burns;
        // Legacy trial checkpoints store only presence. Conservatively
        // clear the whole restored field once, without changing the file.
        u.fluid_source=self.fluid_source.then_some([0,0,u.height as u32,u.width as u32]);
        u.calm_gpu=self.calm_gpu;
        u.test_fauna_tally=self.events;
        u.habitat.routed=self.routed;
        u.habitat.parted=self.parted;
        u.life_trial=Some(self.trial);
        u.life_trial.as_ref().unwrap().audit(u);
        s
    }
}

#[derive(Serialize,Deserialize,PartialEq,Debug)]
struct Run {
    sha:String, rules:String, seed:u32, season:usize, start:u32, no_expiry:bool,
    initial:String, ledger:Vec<u32>,
}
#[derive(Serialize,Deserialize)]
struct Segment {
    run:Run, index:usize, previous:String, state:State,
}
fn digest(bytes:&[u8])->String {format!("{:x}",Sha256::digest(bytes))}
fn bytes<T:Serialize>(x:&T)->Vec<u8> {serde_json::to_vec(x).unwrap()}
fn ledger(u:&Universe)->Vec<u32> {u.ecology_stats()[25..=26].to_vec()}

fn checked(data:&[u8],expected:&Run,index:usize,previous:&str)->Segment {
    let item:Segment=serde_json::from_slice(data).expect("invalid segment");
    assert_eq!(&item.run,expected);
    assert_eq!(item.index,index);
    assert_eq!(item.previous,previous);
    assert_eq!(item.state.ticks,expected.start+ENDS[index]);
    assert_eq!(item.state.trial.no_expiry,expected.no_expiry);
    item
}

fn advance(s:&mut Scenario,end:u32,resources:&[u32]) {
    while s.u.simulation_ticks<end {
        s.run(120.min(end-s.u.simulation_ticks));
        assert_eq!(ledger(&s.u),resources);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }
    assert_eq!(s.u.simulation_ticks,end);
}

fn run_one(root:&Path,sha:&str,seed:u32,season:usize,no_expiry:bool,index:usize) {
    let start=season as u32*10*DAY_TICKS;
    let mut initial=seasonal_basin(seed,no_expiry,start);
    let run=Run{sha:sha.into(),rules:RULES.into(),seed,season,start,no_expiry,
        initial:digest(&bytes(&State::capture(&initial.u))),ledger:ledger(&initial.u)};
    let dir=root.join(format!("{season}-{seed}-{}",u8::from(no_expiry)));
    fs::create_dir_all(&dir).unwrap();
    let mut previous=run.initial.clone();
    let mut restored=None;
    for n in 0..index {
        let data=fs::read(dir.join(format!("{n}.json"))).unwrap();
        let hash=digest(&data);
        assert_eq!(hash,fs::read_to_string(dir.join(format!("{n}.sha256"))).unwrap());
        let item=checked(&data,&run,n,&previous);
        previous=hash;
        if n+1==index {
            let state_hash=digest(&bytes(&item.state));
            let s=item.state.restore();
            assert_eq!(state_hash,digest(&bytes(&State::capture(&s.u))));
            assert_eq!(ledger(&s.u),run.ledger);
            restored=Some(s);
        }
    }
    let end=start+ENDS[index];
    let mut world=restored.unwrap_or_else(||seasonal_basin(seed,no_expiry,start));
    advance(&mut world,end,&run.ledger);
    let state=State::capture(&world.u);
    if seed==73 && index>0 {
        advance(&mut initial,end,&run.ledger);
        assert_eq!(digest(&bytes(&state)),digest(&bytes(&State::capture(&initial.u))),
            "resumed branch diverged from uninterrupted run");
    }
    if index+1==ENDS.len() {
        let limits:Vec<_>=state.trial.records.iter().map(|r|
            (lifecycle::design_mean_ticks(r.species),lifecycle::assigned_limit_ticks(r.species,r.birth))
        ).collect();
        fs::write(dir.join("limits.json"),bytes(&limits)).unwrap();
    }
    let data=bytes(&Segment{run,index,previous,state});
    fs::write(dir.join(format!("{index}.json")),&data).unwrap();
    fs::write(dir.join(format!("{index}.sha256")),digest(&data)).unwrap();
}

#[test]
#[ignore]
fn lifetime_checkpoint_worker() {
    let index:usize=env::var("LIFE_SEGMENT").unwrap().parse().unwrap();
    let dir=env::var("LIFE_DIR").unwrap();
    let sha=env::var("GITHUB_SHA").unwrap();
    assert!(index<ENDS.len() && sha.len()==40);
    for (season,seeds) in SEEDS.iter().enumerate() {
        for &seed in seeds {
            for no_expiry in [false,true] {
                run_one(Path::new(&dir),&sha,seed,season,no_expiry,index);
            }
        }
    }
    println!("LIFE_CHECKPOINT segment={} elapsed={} worlds=40",index,ENDS[index]);
}

#[test]
fn segments_reject_wrong_lineage_and_wrong_arm() {
    let mut world=seasonal_basin(16,true,0);
    world.run(ENDS[0]);
    let run=Run{sha:"test".into(),rules:RULES.into(),seed:16,season:0,start:0,no_expiry:true,
        initial:"parent".into(),ledger:ledger(&world.u)};
    let mut segment=Segment{run,index:0,previous:"parent".into(),state:State::capture(&world.u)};
    let data=bytes(&segment);
    checked(&data,&segment.run,0,"parent");
    assert!(std::panic::catch_unwind(||checked(&data,&segment.run,0,"wrong")).is_err());
    assert!(std::panic::catch_unwind(||checked(&data,&segment.run,1,"parent")).is_err());
    segment.run.no_expiry=false;
    assert!(std::panic::catch_unwind(||checked(&data,&segment.run,0,"parent")).is_err());
}

#[test]
#[ignore]
fn r385_actual_ready_seed_wait_winter_from_sealed_cold_opening(){
    let prior=std::path::PathBuf::from(env::var("R385_PRIOR_WORLD").unwrap());
    let out=std::path::PathBuf::from(env::var("R385_RESULT").unwrap());
    fs::create_dir_all(&out).unwrap();
    let head=env::var("GITHUB_SHA").unwrap();assert_eq!(head.len(),40);
    let original_bytes=fs::read(prior.join("0.json")).unwrap();
    let opening_hash=digest(&original_bytes);
    assert_eq!(opening_hash,fs::read_to_string(prior.join("0.sha256")).unwrap());
    let old:Segment=serde_json::from_slice(&original_bytes).unwrap();
    assert_eq!(old.run.sha,"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d");
    assert_eq!(old.run.rules,RULES);assert_eq!(old.run.season,3);assert!(!old.run.no_expiry);assert_eq!(old.index,0);
    assert_eq!(old.previous,old.run.initial);assert_eq!(old.state.ticks,old.run.start+ENDS[0]);
    assert!(SEEDS[3].contains(&old.run.seed));
    let first=bytes(&old.state);let opening_state_sha=digest(&first);
    let start=old.run.start;let resources=old.run.ledger.clone();let seed=old.run.seed;
    let mut world=old.state.restore();
    assert_eq!(bytes(&State::capture(&world.u)),first);assert_eq!(ledger(&world.u),resources);
    {
        let t=world.u.life_trial.as_ref().unwrap();
        assert_eq!(t.records.len(),30);
        for (s,n) in [(crate::Species::Plant,25),(crate::Species::Mite,4),(crate::Species::Predator,1)]{
            assert_eq!(t.surviving_founders(s),n);
        }
        assert!(t.records.iter().all(|r|r.finish.is_none()&&r.ordinary_founder()));
    }
    // This experiment starts at the exact sealed actual 137-tick state:
    // no seed or birth has occurred, no original world is rerun.
    world.u.test_quarters.r385_mite_ready_seed_wait=true;
    world.u.test_quarters.r385_measure_seed_appetite=true;
    let mut previous=opening_state_sha.clone();
    let mut rows=Vec::new();
    let mut daily=Vec::new();
    for j in 0..ENDS.len() {
        // Extra actual day samples around the user generation turnover.
        // No new reset or reexecution: continue the same live world.
        let extra:Vec<u32>=match j{5=>(31..40).collect(),6=>(41..=42).collect(),_=>vec![]};
        for day in extra{
            advance(&mut world,start+day*DAY_TICKS,&resources);
            let state=State::capture(&world.u);let data=bytes(&state);
            let name=format!("day-{day}.json");fs::write(out.join(&name),&data).unwrap();
            daily.push(serde_json::json!({"day":day,"actualTick":state.ticks,"file":name,"sha256":digest(&data)}));
        }
        if j>0{advance(&mut world,start+ENDS[j],&resources);}
        let state=State::capture(&world.u);
        let state_bytes=bytes(&state);let state_sha=digest(&state_bytes);
        let data=bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
            "actualOriginalOpeningSegmentSHA":opening_hash,"actualOriginalStart":start,"actualSeed":seed,"actualNewSingleFactor":"ready-mite-defer-actual-seed",
            "actualLedger":resources,"index":j,"previous":previous,"state":state}));
        let name=format!("{j}.json");fs::write(out.join(&name),&data).unwrap();
        let hash=digest(&data);fs::write(out.join(format!("{j}.sha256")),&hash).unwrap();
        rows.push(serde_json::json!({"index":j,"actualTick":start+ENDS[j],"file":name,"sha256":hash,"actualStateSHA":state_sha}));
        previous=hash;
        if j+1<ENDS.len() && j>0{
            // Match every original official process/checkpoint boundary and
            // exact State restore, preserve only research receipt/flag state.
            let keep=std::mem::take(&mut world.u.test_quarters);
            let restore:State=serde_json::from_slice(&state_bytes).unwrap();
            world=restore.restore();
            assert_eq!(bytes(&State::capture(&world.u)),state_bytes);assert_eq!(ledger(&world.u),resources);
            world.u.test_quarters=keep;
        }
    }
    let final_state=State::capture(&world.u);
    let limits:Vec<_>=final_state.trial.records.iter().map(|r|
        (lifecycle::design_mean_ticks(r.species),lifecycle::assigned_limit_ticks(r.species,r.birth))).collect();
    fs::write(out.join("limits.json"),bytes(&limits)).unwrap();
    let appetite=super::botany::quarter_bridge::r385_seed_appetite_receipts(&world.u);
    fs::write(out.join("appetite.json"),bytes(&appetite)).unwrap();
    fs::write(out.join("experiment.json"),bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
        "actualOriginalOpeningSegmentSHA":opening_hash,"actualOpeningStateSHA":opening_state_sha,"actualOriginalStart":start,"actualSeed":seed,
        "actualSingleReadySeedAppetiteFactor":true,"actualInitialWorldWasRestoredNotRerun":true,"actualOriginalProcessBoundariesPreserved":true,
        "actualNoExpiry":false,"actualQuarterMode":world.u.test_quarters.mode,"actualSharedBedTestFlag":world.u.test_shared_bed,"actualLedger":resources,
        "actualSevenNewChainStates":rows,"actualExtraDailySnapshots":daily,"actualFinalHead":previous}))).unwrap();
    println!("R385_ACTUAL_WINTER_FIELD seed={seed} exact137OpeningRestoredAndSevenActualStates=true realDailySamples=11 originalCheckpointsPreserved=true");
}

#[test]
#[ignore]
fn r388_actual_mild_sheltered_paid_brood_winter_from_sealed_cold_opening(){
    let prior=std::path::PathBuf::from(env::var("R388_PRIOR_WORLD").unwrap());
    let out=std::path::PathBuf::from(env::var("R388_RESULT").unwrap());
    fs::create_dir_all(&out).unwrap();
    let head=env::var("GITHUB_SHA").unwrap();assert_eq!(head.len(),40);
    let original_bytes=fs::read(prior.join("0.json")).unwrap();
    let opening_hash=digest(&original_bytes);
    assert_eq!(opening_hash,fs::read_to_string(prior.join("0.sha256")).unwrap());
    let old:Segment=serde_json::from_slice(&original_bytes).unwrap();
    assert_eq!(old.run.sha,"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d");
    assert_eq!(old.run.rules,RULES);assert_eq!(old.run.season,3);assert!(!old.run.no_expiry);assert_eq!(old.index,0);
    assert_eq!(old.previous,old.run.initial);assert_eq!(old.state.ticks,old.run.start+ENDS[0]);
    assert!(SEEDS[3].contains(&old.run.seed));
    let first=bytes(&old.state);let opening_state_sha=digest(&first);
    let start=old.run.start;let resources=old.run.ledger.clone();let seed=old.run.seed;
    let mut world=old.state.restore();
    assert_eq!(bytes(&State::capture(&world.u)),first);assert_eq!(ledger(&world.u),resources);
    {
        let t=world.u.life_trial.as_ref().unwrap();
        assert_eq!(t.records.len(),30);
        for (s,n) in [(crate::Species::Plant,25),(crate::Species::Mite,4),(crate::Species::Predator,1)]{
            assert_eq!(t.surviving_founders(s),n);
        }
        assert!(t.records.iter().all(|r|r.finish.is_none()&&r.ordinary_founder()));
    }
    // This experiment starts at the exact sealed actual 137-tick state:
    // no seed or birth has occurred, no original world is rerun.
    world.u.test_quarters.r385_mite_ready_seed_wait=true;
    world.u.test_quarters.r385_measure_seed_appetite=true;
    world.u.test_quarters.r388_mild_sheltered_mite_brood=true;
    let mut previous=opening_state_sha.clone();
    let mut rows=Vec::new();
    let mut daily=Vec::new();
    for j in 0..ENDS.len() {
        // Extra actual day samples around the user generation turnover.
        // No new reset or reexecution: continue the same live world.
        let extra:Vec<u32>=match j{2=>(2..=7).collect(),5=>(31..40).collect(),6=>(41..=42).collect(),_=>vec![]};
        for day in extra{
            advance(&mut world,start+day*DAY_TICKS,&resources);
            let state=State::capture(&world.u);let data=bytes(&state);
            let name=format!("day-{day}.json");fs::write(out.join(&name),&data).unwrap();
            daily.push(serde_json::json!({"day":day,"actualTick":state.ticks,"file":name,"sha256":digest(&data)}));
        }
        if j>0{advance(&mut world,start+ENDS[j],&resources);}
        let state=State::capture(&world.u);
        let state_bytes=bytes(&state);let state_sha=digest(&state_bytes);
        let data=bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
            "actualOriginalOpeningSegmentSHA":opening_hash,"actualOriginalStart":start,"actualSeed":seed,"actualNewSingleFactor":"ready-mite-defer-actual-seed-with-mild-sheltered-normal-paid-brood",
            "actualLedger":resources,"index":j,"previous":previous,"state":state}));
        let name=format!("{j}.json");fs::write(out.join(&name),&data).unwrap();
        let hash=digest(&data);fs::write(out.join(format!("{j}.sha256")),&hash).unwrap();
        rows.push(serde_json::json!({"index":j,"actualTick":start+ENDS[j],"file":name,"sha256":hash,"actualStateSHA":state_sha}));
        previous=hash;
        if j+1<ENDS.len() && j>0{
            // Match every original official process/checkpoint boundary and
            // exact State restore, preserve only research receipt/flag state.
            let keep=std::mem::take(&mut world.u.test_quarters);
            let restore:State=serde_json::from_slice(&state_bytes).unwrap();
            world=restore.restore();
            assert_eq!(bytes(&State::capture(&world.u)),state_bytes);assert_eq!(ledger(&world.u),resources);
            world.u.test_quarters=keep;
        }
    }
    let final_state=State::capture(&world.u);
    let limits:Vec<_>=final_state.trial.records.iter().map(|r|
        (lifecycle::design_mean_ticks(r.species),lifecycle::assigned_limit_ticks(r.species,r.birth))).collect();
    fs::write(out.join("limits.json"),bytes(&limits)).unwrap();
    let appetite=super::botany::quarter_bridge::r385_seed_appetite_receipts(&world.u);
    fs::write(out.join("appetite.json"),bytes(&appetite)).unwrap();
    let cold=super::botany::quarter_bridge::r388_cold_brood_receipts(&world.u);
    fs::write(out.join("cold-brood.json"),bytes(&cold)).unwrap();
    fs::write(out.join("experiment.json"),bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
        "actualOriginalOpeningSegmentSHA":opening_hash,"actualOpeningStateSHA":opening_state_sha,"actualOriginalStart":start,"actualSeed":seed,
        "actualSingleReadySeedAppetiteFactor":true,"actualSingleNewMildShelteredPaidBroodFactor":true,"actualPreviousR385ResearchHead":"c2d006ec924a343523d65a486b6650b49e78e0ea","actualInitialWorldWasRestoredNotRerun":true,"actualOriginalProcessBoundariesPreserved":true,
        "actualNoExpiry":false,"actualQuarterMode":world.u.test_quarters.mode,"actualSharedBedTestFlag":world.u.test_shared_bed,"actualLedger":resources,
        "actualSevenNewChainStates":rows,"actualExtraDailySnapshots":daily,"actualFinalHead":previous}))).unwrap();
    println!("R388_ACTUAL_MILD_SHELTERED_BROOD_WINTER_FIELD seed={seed} exact137OpeningRestoredAndSevenActualStates=true realDailySamples=17 originalCheckpointsPreserved=true");
}

#[test]
#[ignore]
fn r390_actual_ordinary_supported_paid_brood_winter_from_sealed_cold_opening(){
    let prior=std::path::PathBuf::from(env::var("R390_PRIOR_WORLD").unwrap());
    let out=std::path::PathBuf::from(env::var("R390_RESULT").unwrap());
    fs::create_dir_all(&out).unwrap();
    let head=env::var("GITHUB_SHA").unwrap();assert_eq!(head.len(),40);
    let original_bytes=fs::read(prior.join("0.json")).unwrap();
    let opening_hash=digest(&original_bytes);
    assert_eq!(opening_hash,fs::read_to_string(prior.join("0.sha256")).unwrap());
    let old:Segment=serde_json::from_slice(&original_bytes).unwrap();
    assert_eq!(old.run.sha,"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d");
    assert_eq!(old.run.rules,RULES);assert_eq!(old.run.season,3);assert!(!old.run.no_expiry);assert_eq!(old.index,0);
    assert_eq!(old.previous,old.run.initial);assert_eq!(old.state.ticks,old.run.start+ENDS[0]);
    assert!(SEEDS[3].contains(&old.run.seed));
    let first=bytes(&old.state);let opening_state_sha=digest(&first);
    let start=old.run.start;let resources=old.run.ledger.clone();let seed=old.run.seed;
    let mut world=old.state.restore();
    assert_eq!(bytes(&State::capture(&world.u)),first);assert_eq!(ledger(&world.u),resources);
    {
        let t=world.u.life_trial.as_ref().unwrap();
        assert_eq!(t.records.len(),30);
        for (s,n) in [(crate::Species::Plant,25),(crate::Species::Mite,4),(crate::Species::Predator,1)]{
            assert_eq!(t.surviving_founders(s),n);
        }
        assert!(t.records.iter().all(|r|r.finish.is_none()&&r.ordinary_founder()));
    }
    // This experiment starts at the exact sealed actual 137-tick state:
    // no seed or birth has occurred, no original world is rerun.
    world.u.test_quarters.r385_mite_ready_seed_wait=true;
    world.u.test_quarters.r385_measure_seed_appetite=true;
    world.u.test_quarters.r388_mild_sheltered_mite_brood=true;
    world.u.test_quarters.r390_ordinary_support_fallback=true;
    let mut previous=opening_state_sha.clone();
    let mut rows=Vec::new();
    let mut daily=Vec::new();
    for j in 0..ENDS.len() {
        // Extra actual day samples around the user generation turnover.
        // No new reset or reexecution: continue the same live world.
        let extra:Vec<u32>=match j{2=>(2..=7).collect(),5=>(31..40).collect(),6=>(41..=42).collect(),_=>vec![]};
        for day in extra{
            advance(&mut world,start+day*DAY_TICKS,&resources);
            let state=State::capture(&world.u);let data=bytes(&state);
            let name=format!("day-{day}.json");fs::write(out.join(&name),&data).unwrap();
            daily.push(serde_json::json!({"day":day,"actualTick":state.ticks,"file":name,"sha256":digest(&data)}));
        }
        if j>0{advance(&mut world,start+ENDS[j],&resources);}
        let state=State::capture(&world.u);
        let state_bytes=bytes(&state);let state_sha=digest(&state_bytes);
        let data=bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
            "actualOriginalOpeningSegmentSHA":opening_hash,"actualOriginalStart":start,"actualSeed":seed,"actualNewSingleFactor":"ready-mite-mild-sheltered-paid-brood-with-ordinary-support-fallback",
            "actualLedger":resources,"index":j,"previous":previous,"state":state}));
        let name=format!("{j}.json");fs::write(out.join(&name),&data).unwrap();
        let hash=digest(&data);fs::write(out.join(format!("{j}.sha256")),&hash).unwrap();
        rows.push(serde_json::json!({"index":j,"actualTick":start+ENDS[j],"file":name,"sha256":hash,"actualStateSHA":state_sha}));
        previous=hash;
        if j+1<ENDS.len() && j>0{
            // Match every original official process/checkpoint boundary and
            // exact State restore, preserve only research receipt/flag state.
            let keep=std::mem::take(&mut world.u.test_quarters);
            let restore:State=serde_json::from_slice(&state_bytes).unwrap();
            world=restore.restore();
            assert_eq!(bytes(&State::capture(&world.u)),state_bytes);assert_eq!(ledger(&world.u),resources);
            world.u.test_quarters=keep;
        }
    }
    let final_state=State::capture(&world.u);
    let limits:Vec<_>=final_state.trial.records.iter().map(|r|
        (lifecycle::design_mean_ticks(r.species),lifecycle::assigned_limit_ticks(r.species,r.birth))).collect();
    fs::write(out.join("limits.json"),bytes(&limits)).unwrap();
    let appetite=super::botany::quarter_bridge::r385_seed_appetite_receipts(&world.u);
    fs::write(out.join("appetite.json"),bytes(&appetite)).unwrap();
    let cold=super::botany::quarter_bridge::r388_cold_brood_receipts(&world.u);
    fs::write(out.join("cold-brood.json"),bytes(&cold)).unwrap();
    fs::write(out.join("experiment.json"),bytes(&serde_json::json!({"actualResearchHead":head,"actualBaseColdSource":"5548cfa0c9e2468d8f2d7223b7e242eab40bb03d",
        "actualOriginalOpeningSegmentSHA":opening_hash,"actualOpeningStateSHA":opening_state_sha,"actualOriginalStart":start,"actualSeed":seed,
        "actualSingleReadySeedAppetiteFactor":true,"actualSingleNewMildShelteredPaidBroodFactor":true,"actualSingleNewOrdinarySupportFallback":true,"actualPreviousR388ResearchHead":"2afd34b652fba5cdd6a474a9c5e18b61174a5511","actualPreviousR385ResearchHead":"c2d006ec924a343523d65a486b6650b49e78e0ea","actualInitialWorldWasRestoredNotRerun":true,"actualOriginalProcessBoundariesPreserved":true,
        "actualNoExpiry":false,"actualQuarterMode":world.u.test_quarters.mode,"actualSharedBedTestFlag":world.u.test_shared_bed,"actualLedger":resources,
        "actualSevenNewChainStates":rows,"actualExtraDailySnapshots":daily,"actualFinalHead":previous}))).unwrap();
    println!("R390_ACTUAL_ORDINARY_SUPPORTED_BROOD_WINTER_FIELD seed={seed} exact137OpeningRestoredAndSevenActualStates=true realDailySamples=17 originalCheckpointsPreserved=true");
}
