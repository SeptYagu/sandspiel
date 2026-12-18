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

// Observation only: sample original mites every 120 ticks and reconcile
// with the formal unsegmented day 10 snapshot. Geometric exposure is not
// traversability and does not infer a drink, bite, or failed flee.
#[test]
#[ignore]
fn observe_mite_terminal_forage() {
    use crate::Species;
    use std::collections::{BTreeMap,VecDeque};
    let season:usize=env::var("FORAGE_SEASON").unwrap().parse().unwrap();
    let off=env::var("FORAGE_AGE_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    let end=start+10*DAY_TICKS;
    let edible=|sp|matches!(sp,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf);
    for seed in SEEDS[season] {
        let mut s=seasonal_basin(seed,off,start);
        let resources=ledger(&s.u);
        let t=s.u.life_trial.as_ref().unwrap();
        let mut traces:BTreeMap<usize,VecDeque<[u32;12]>>=t.records.iter().enumerate().filter_map(|(i,r)|
            (r.species==Species::Mite&&r.parent.is_none()&&!r.arrival).then_some((i,VecDeque::new()))
        ).collect();
        assert_eq!(traces.len(),4);
        let mut scan=|u:&Universe| {
            let t=u.life_trial.as_ref().unwrap();
            for (i,id) in t.positions.iter().enumerate() {
                if let Some(q)=id.and_then(|id|traces.get_mut(&id)) {
                    let a=u.cells[i];
                    assert_eq!(a.species,Species::Mite);
                    let (x,y)=(i as i32/u.height,i as i32%u.height);
                    let mut mins=[99u32;2];
                    let(mut adjacent_food,mut adjacent_water,mut seen_pred,mut local_mites)=(0,0,0,0);
                    for dx in -4i32..=4 {
                        for dy in -4i32..=4 {
                            let (xx,yy)=(x+dx,y+dy);
                            if (dx==0&&dy==0)||xx<0||xx>=u.width||yy<0||yy>=u.height {continue;}
                            let near=dx.abs()<=1&&dy.abs()<=1;
                            let j=u.get_index(xx,yy);
                            let c=u.cells[j];
                            let d=(dx.abs()+dy.abs()) as u32;
                            if edible(c.species){mins[0]=mins[0].min(d);adjacent_food+=u32::from(near);}
                            if c.species==Species::Predator {
                                mins[1]=mins[1].min(d);seen_pred+=u32::from(d<=4);
                            }
                            if c.species==Species::Mite && d<=4{local_mites+=1;}
                            if near&&(c.species==Species::Water||
                                (c.species==Species::Soil&&c.rb>0&&u.temperatures[j]>0)) {adjacent_water+=1;}
                        }
                    }
                    if q.len()>=81{q.pop_front();}
                    q.push_back([u.simulation_ticks-start,a.ra as u32,crate::botany::water(a.rb) as u32,
                        crate::botany::nutrient(a.rb) as u32,u.temperatures[i] as i32 as u32,x as u32,y as u32,
                        adjacent_food,adjacent_water,mins[0],seen_pred,local_mites]);
                }
            }
        };
        advance(&mut s,start+137,&resources);
        let initial=digest(&bytes(&State::capture(&s.u)));
        scan(&s.u);
        while s.u.simulation_ticks<end {
            let next=(s.u.simulation_ticks+120).min(end);
            advance(&mut s,next,&resources);scan(&s.u);
        }
        let state=State::capture(&s.u);let final_hash=digest(&bytes(&state));
        let t=&state.trial;
        let out:Vec<_>=traces.iter().map(|(id,samples)|{
            let r=&t.records[*id];
            serde_json::json!({"id":id,"age":r.finish.map_or(end,|f|f.0)-r.birth,
                "cause":r.finish.map(|f|f.1),"endpoint":r.endpoint,"last":samples})
        }).collect();
        println!("MITE_FORAGE {}",serde_json::json!({"seed":seed,"season":season,"off":off,
            "initial":initial,"final":final_hash,"founders":out,"ledger":resources}));
    }
}
