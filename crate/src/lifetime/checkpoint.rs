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
fn reference_founder_hydration_observer() {
    use super::super::{fauna,Species};
    let group:u8=env::var("HYDRATION_GROUP").unwrap().parse().unwrap();
    let no_expiry=env::var("HYDRATION_AGE_OFF").unwrap()=="1";
    let cases:[(u32,u32);5]=match group{
        0=>[(1,3),(1,4),(1,5),(1,6),(1,7)],
        1=>[(1,103),(1,107),(1,109),(1,113),(3,14)],
        _=>panic!("unknown hydration group"),
    };
    for (season,seed) in cases {
        let start=season*10*DAY_TICKS;
        let mut control=seasonal_basin(seed,no_expiry,start);
        let mut probe=seasonal_basin(seed,no_expiry,start);
        let stock=ledger(&control.u);
        assert_eq!(digest(&bytes(&State::capture(&control.u))),digest(&bytes(&State::capture(&probe.u))));
        let id={
            let t=probe.u.life_trial.as_ref().unwrap();
            let ids:Vec<_>=t.records.iter().enumerate().filter_map(|(i,x)|
                (x.species==Species::Predator&&x.parent.is_none()&&!x.arrival).then_some(i)).collect();
            assert_eq!(ids.len(),1);
            ids[0]
        };
        let (mut count,mut dry,mut critical,mut nearby,mut reachable,mut adjacent,mut potable,mut prey,mut new_window)=(0u32,0u32,0u32,0u32,0u32,0u32,0u32,0u32,0u32);
        let (mut first,mut last)=(None,None);
        loop {
            let elapsed=probe.u.simulation_ticks-start;
            let t=probe.u.life_trial.as_ref().unwrap();
            let finish=t.records[id].finish;
            if elapsed%DAY_TICKS==0||finish.is_some(){
                assert_eq!(stock,ledger(&probe.u));
                assert_eq!(digest(&bytes(&State::capture(&control.u))),digest(&bytes(&State::capture(&probe.u))),
                    "observer changed state: {season} {seed} {elapsed}");
            }
            if finish.is_some() || elapsed>=4*DAY_TICKS {
                println!("FOUNDER_HYDRATION {}",serde_json::json!({
                    "season":season,"seed":seed,"noExpiry":no_expiry,"finish":finish,"elapsed":elapsed,
                    "samples":count,"dry":dry,"criticallyDry":critical,"heuristicPuddleNearby":nearby,
                    "legalPathToPuddle":reachable,"puddleAlreadyAdjacent":adjacent,
                    "anyLegalDrink":potable,"currentPreyPath":prey,"newWindowWithoutPrey":new_window,
                    "firstNewWindow":first,"lastNewWindow":last
                }));
                break;
            }
            let here=t.positions.iter().position(|&p|p==Some(id)).expect("living founder position");
            count+=1;
            if probe.u.cells[here].rb&15==0 {
                dry+=1;
                if (1..=25).contains(&probe.u.cells[here].ra) {
                    critical+=1;
                    let (_,_,sensed,puddle,drink,prey_path)=fauna::founder_hydration_geometry(&probe.u,here);
                    nearby+=u32::from(sensed);
                    reachable+=u32::from(puddle.is_some());
                    adjacent+=u32::from(puddle==Some(0));
                    potable+=u32::from(drink.is_some());
                    prey+=u32::from(prey_path);
                    if let Some(d @ 1..=4)=puddle {
                        if sensed && !prey_path {
                            new_window+=1;
                            first.get_or_insert((elapsed,d));
                            last=Some((elapsed,d));
                        }
                    }
                }
            }
            let steps=120.min(4*DAY_TICKS-elapsed);
            control.run(steps);
            probe.run(steps);
        }
    }
}
