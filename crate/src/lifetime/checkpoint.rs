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
        Self::capture_reference_profile(u, None)
    }
    // A live-only diagnostic may check a specifically named profile. It
    // does not write checkpoints and can never use the segmented restore path.
    fn capture_reference_profile(u:&Universe, retained_water:Option<[bool;2]>)->Self {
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
        assert_eq!(u.habitat.retain_water, retained_water);
        assert!(u.habitat.winter.is_none());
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

// Paired reference-habitat observation, separate from closed intervention
// basins. This is not a LIFE-120 acceptance run or a gameplay option.
#[test]
#[ignore]
fn lifetime_reference_founder_hunger() {
    // Include early exhaustion with a persistent prey population, as well
    // as depletion contrasts. Absolute world ticks include a seasonal offset.
    for (season, seed) in [
        (0, 16), (0, 73), (0, 191),
        (1, 3), (1, 4), (1, 6),
        (2, 8), (2, 9), (2, 10), (2, 11),
        (3, 14),
    ] {
        for placement in ["baseline", "near", "far"] {
            observe_reference_founder_arm(season, seed, placement);
        }
    }
}

// At equal displacement, move one prey across the same grass-row pattern
// toward or away from the founder. Leave all model rules unmodified.
// This test can separate initial encounters from initial resource supply;
// different downstream paths are expected and are not model parity failures.
fn reference_prey_placement(u: &mut Universe, placement: &str) -> String {
    use super::super::Species::{Empty, Mite, Plant, Predator};
    let original = digest(&bytes(&State::capture(u)));
    let x = match placement {
        "baseline" => return original,
        "near" => 35,
        "far" => 27,
        _ => panic!("unknown reference placement"),
    };
    assert_eq!((u.width, u.height), (40, 26));
    let idx = |x: usize, y: usize| x * 26 + y; // column-major, as in Scenario::idx
    let src = idx(31, 17);
    let dest = idx(x, 17);
    let predator = idx(37, 18);
    assert_eq!(u.cells[src].species, Mite);
    assert_eq!(u.cells[dest].species, Empty);
    assert_eq!(u.cells[predator].species, Predator);
    assert_eq!(u.cells[idx(31, 18)].species, Plant);
    assert_eq!(u.cells[idx(x, 18)].species, Plant);
    assert_eq!(u.temperatures[src], u.temperatures[dest]);
    let before = ledger(u);
    u.cells.swap(src, dest);
    u.birth.swap(src, dest);
    u.life_trial.as_mut().unwrap().transfer(src, dest, false);
    assert_eq!(ledger(u), before);
    let mut placed = State::capture(u);
    let result = digest(&bytes(&placed));
    assert_ne!(original, result);
    // Inverting the single relocation must restore every measured world
    // field, including identities, time, RNG and both tissue ages.
    placed.cells.swap(src, dest);
    placed.birth.swap(src, dest);
    placed.trial.positions.swap(src, dest);
    assert_eq!(digest(&bytes(&placed)), original);
    result
}

fn observe_reference_founder_arm(season: usize, seed: u32, placement: &str) {
    use super::super::Species::{Mite, Predator};
    let start = season as u32 * 10 * DAY_TICKS;
    let mut control = seasonal_basin(seed, true, start);
    let mut observed = seasonal_basin(seed, true, start);
    let ledger_start = ledger(&control.u);
    let initial = State::capture(&control.u);
    let initial_sha = digest(&bytes(&initial));
    assert_eq!(initial_sha, digest(&bytes(&State::capture(&observed.u))));
    let placed_sha = reference_prey_placement(&mut control.u, placement);
    assert_eq!(placed_sha, reference_prey_placement(&mut observed.u, placement));
    let founder = initial.trial.records.iter().enumerate().filter_map(|(id, r)|
        (r.species == Predator && r.parent.is_none() && !r.arrival).then_some(id)
    ).collect::<Vec<_>>();
    assert_eq!(founder.len(), 1);
    let founder = founder[0];
    let mut attributed = true;
    let mut cumulative = [0u32; 5];
    let mut previous_meals = 0;
    let mut first_founder_meal = None;
    loop {
        let t = control.u.simulation_ticks;
        if t >= start + 20 * DAY_TICKS { break; }
        let steps = 120.min(start + 20 * DAY_TICKS - t);
        // Existing test-only observers do not modify the simulated world.
        control.run(steps);
        observed.u.habitat.measure_hunger = true;
        observed.run(steps);
        observed.u.habitat.measure_hunger = false;
        let trial = observed.u.life_trial.as_ref().unwrap();
        let record = &trial.records[founder];
        if trial.records.iter().filter(|r| r.species == Predator).count() != 1 {
            attributed = false;
        }
        // Before another predator ever appears any recorded meal belongs
        // to the tracked founder. If a window first has both, omit it.
        if attributed && first_founder_meal.is_none() {
            first_founder_meal = observed.u.habitat.meals.first().map(|m| m.0 - start);
        }
        assert_eq!(ledger(&observed.u), ledger_start);
        let alive = record.finish.is_none();
        let tick = observed.u.simulation_ticks;
        if !alive || (tick - start) % DAY_TICKS == 0 {
            let a = State::capture(&control.u);
            let b = State::capture(&observed.u);
            // Includes full cells, temperature, wind, RNG, time,
            // resources, founder identity, births and death endpoints.
            assert_eq!(digest(&bytes(&a)), digest(&bytes(&b)),
                "observer changed state at season {season} seed {seed} tick {tick}");
            let hunger = observed.u.habitat.hunger_steps;
            let window: Vec<_> = hunger.iter().zip(cumulative)
                .map(|(&after, before)| after.checked_sub(before).unwrap()).collect();
            cumulative = hunger;
            let state = trial.positions.iter().position(|&id| id == Some(founder))
                .map(|i| (observed.u.cells[i].ra, observed.u.temperatures[i]));
            println!("FOUNDER_HUNGER {}", serde_json::json!({
                "season": season, "seed": seed, "elapsed": tick - start,
                "retainPredatorWater": false, "initialSha": initial_sha,
                "placement": placement, "initialPlacedSha": placed_sha,
                "firstFounderMealElapsed": first_founder_meal,
                // Hungry steps only: absent, distant, visible/unreached,
                // reachable under current route budget, adjacent.
                "categories": window, "attributedToFounder": attributed,
                "basinMites": observed.u.cells.iter().filter(|c| c.species == Mite).count(),
                "aliveEnergyTemperature": state, "finish": record.finish,
                "meals": &observed.u.habitat.meals[previous_meals..],
                "deathsWithVisibleReachablePrey": observed.u.habitat.last_routes,
                "cumulativePredatorWaterAndMaintenance": observed.u.habitat.water_flux[1],
            }));
            previous_meals = observed.u.habitat.meals.len();
        }
        if !alive { break; }
    }
}
