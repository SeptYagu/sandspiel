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
fn lifetime_local_explore_screen() {
    use super::super::{fauna::preview_explore,Species::{Mite,Predator}};
    const BASELINE:[(u32,u32);20] = [(1, 89376), (2, 81312), (3, 63936), (4, 24960), (5, 24960), (6, 23616), (7, 24288), (8, 170880), (9, 25056), (10, 23712), (11, 90912), (12, 33792), (13, 112512), (14, 112512), (15, 111840), (16, 127008), (17, 103776), (18, 117888), (73, 34944), (191, 35616)];
    let horizon=20*DAY_TICKS;
    for (season,seeds) in SEEDS.iter().enumerate() {
        for &seed in seeds {
            let start=season as u32*10*DAY_TICKS;
            let a=seasonal_basin(seed,true,start);
            let initial=State::capture(&a.u);
            let digest0=digest(&bytes(&initial));
            let stock=ledger(&a.u);
            for explore in [false,true] {
                let mut s=seasonal_basin(seed,true,start);
                assert_eq!(digest(&bytes(&State::capture(&s.u))),digest0);
                assert_eq!(ledger(&s.u), stock);
                for day in 1..=20 {
                    preview_explore(if explore {Some(seed&1)}else{None});
                    s.u.habitat.measure_hunger=true;
                    s.run(DAY_TICKS);
                    s.u.habitat.measure_hunger=false;
                    preview_explore(None);
                    assert_eq!(s.u.simulation_ticks,start+day*DAY_TICKS);
                    assert_eq!(ledger(&s.u),stock);
                }
                let state=State::capture(&s.u);
                let rows=&state.trial.records;
                let founders:Vec<_>=rows.iter().filter(|r|r.parent.is_none()&&!r.arrival).collect();
                let pred:Vec<_>=founders.iter().copied().filter(|r|r.species==Predator).collect();
                let prey:Vec<_>=founders.iter().copied().filter(|r|r.species==Mite).collect();
                assert_eq!((pred.len(),prey.len()),(1,4));
                let p=pred[0];
                let age=|r:&super::Individual|r.finish.map(|(at,_)|at-r.birth).unwrap_or(horizon);
                let end=p.finish.map(|(_,why)|why);
                if !explore {
                    let expected=BASELINE.iter().find(|(key,_)|*key==seed).unwrap().1;
                    assert_eq!(age(p),expected);
                    assert_eq!(end,Some(super::Outcome::Exhausted));
                }
                println!("EXPLORE_SCREEN {}",serde_json::json!({"season":season,"seed":seed,
                    "explore":explore,"initial":digest0,"resources":stock,"predatorTicks":age(p),"predatorEnd":end,
                    "mitesTicks":prey.iter().map(|r|age(r)).collect::<Vec<_>>(),
                    "predatorsEver":rows.iter().filter(|r|r.species==Predator).count(),
                    "allPredatorMeals":s.u.habitat.meals.len(),
                    "sha":digest(&bytes(&state))}));
            }
        }
    }
}
