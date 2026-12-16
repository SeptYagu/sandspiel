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


// Observation only: standard mixed basin, immutable local substrate sampling.
// Classification is a snapshot of eligibility, not a feed or a water uptake.
fn soil_contact(i:usize,w:usize,h:usize)->[Option<usize>;4] {
    let (x,y)=(i/h,i%h);
    [
        (y>0).then(||i-1),
        (y+1<h).then(||i+1),
        (x>0).then(||i-h),
        (x+1<w).then(||i+h),
    ]
}
fn food_water_flags(u:&Universe,i:usize)->[bool;5] {
    use super::super::Species::{Organic,Soil,Water,Wood};
    let (w,h)=(u.width as usize,u.height as usize);
    let near=soil_contact(i,w,h);
    let wet=|j:usize|match u.cells[j].species {
        Soil=>u.temperatures[j]>0&&u.cells[j].rb>0,
        Organic=>u.temperatures[j]>0&&super::botany::water(u.cells[j].ra)>0,
        Water=>true,
        _=>false,
    };
    let reser=super::botany::water(u.cells[i].rb)>0;
    let edible=near.iter().flatten().copied().any(|j|u.cells[j].species==Wood ||
        (u.cells[j].species==Organic&&u.temperatures[j]>0&&u.cells[j].rb<super::super::soil::DECAY_DONE));
    let adjacent=near.iter().flatten().copied().any(wet);
    // One warm face-connected soil cell may separate a real water unit
    // from the colony. No air, frozen cell or wall is an admissible bridge.
    let soil_water_two=near.iter().flatten().copied()
        .filter(|&j|u.cells[j].species==Soil&&u.temperatures[j]>0)
        .any(|j|soil_contact(j,w,h).iter().flatten().copied()
            .any(|k|k!=i&&u.cells[k].species==Soil&&wet(k)));
    let t=u.temperatures[i];
    let cold_eligible=near.iter().flatten().copied().any(|j|u.cells[j].species==Wood ||
        (u.cells[j].species==Organic&&u.temperatures[j]>0&&
         (u.cells[j].rb<super::super::soil::DECAY_DONE||super::botany::nutrient(u.cells[j].ra)>0)));
    let temp=(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t)
        || ((1..super::botany::TEMP_MIN).contains(&t)&&(reser||adjacent)&&cold_eligible);
    [temp,reser,adjacent,edible,soil_water_two]
}
#[test]
fn lifetest_fungus_food_water_flags() {
    use super::super::Species::{Fungus,Soil,Wall,Wood};
    let mut s=Scenario::new(5,5);
    let i=s.idx(2,2);
    let j=s.idx(2,3);
    let k=s.idx(2,4);
    s.set(2,2,Fungus);
    s.set(1,2,Wood);
    s.set_with(2,3,Soil,0,0);
    s.set_with(2,4,Soil,0,2);
    s.u.temperatures[i]=12;s.u.temperatures[j]=12;s.u.temperatures[k]=12;
    assert_eq!(food_water_flags(&s.u,i),[true,false,false,true,true]);
    s.u.temperatures[j]=0;
    assert_eq!(food_water_flags(&s.u,i),[true,false,false,true,false]);
    s.set(2,3,Wall);
    assert_eq!(food_water_flags(&s.u,i),[true,false,false,true,false]);
}

#[test]
#[ignore]
fn lifetest_basin_founder_early_joint_access() {
    use super::super::Species::{Empty,Fungus};
    use serde_json::json;
    const S:[u32;6]=[257,263,269,271,277,281];
    const STEP:u32=120;
    const HORIZON:u32=5;
    let selection=std::env::var("LIFE_BASIN_SEASON").ok()
        .map(|s|s.parse::<usize>().expect("numeric season"));
    assert!(selection.map_or(true,|s|s<4));
    for season in (0..4).filter(|s|selection.map_or(true,|v|*s==v)) {
        let start=season as u32*10*DAY_TICKS;
        for seed in S {
            let make=|| {
                let mut s=seasonal_basin(seed,true,start);
                s.u.life_trial=None;
                for x in [6,14,22,30] {
                    let i=s.idx(x,17);
                    assert_eq!(s.u.cells[i].species,Empty);
                    s.set(x,17,Fungus);
                }
                Trial::start(&mut s.u,true);
                s
            };
            let (mut control,mut measured)=(make(),make());
            let expected=ledger(&control.u);
            assert_eq!(digest(&bytes(&State::capture(&control.u))),digest(&bytes(&State::capture(&measured.u))));
            let ids:Vec<_>=measured.u.life_trial.as_ref().unwrap().records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            assert_eq!(ids.len(),4);
            let mut buckets=vec![[[0u32;11];HORIZON as usize];ids.len()];
            for elapsed in (0..HORIZON*DAY_TICKS).step_by(STEP as usize) {
                if elapsed%DAY_TICKS==0 && elapsed>0 {
                    advance(&mut control,start+elapsed,&expected);
                    assert_eq!(digest(&bytes(&State::capture(&control.u))),digest(&bytes(&State::capture(&measured.u))));
                }
                let day=(elapsed/DAY_TICKS) as usize;
                let world=&measured.u;
                let trial=world.life_trial.as_ref().unwrap();
                for (j,id) in ids.iter().copied().enumerate() {
                    let rec=&trial.records[id];
                    if rec.finish.is_some() {continue;}
                    let b=&mut buckets[j][day];
                    let mut all_flags=[false;8];
                    let mut fragments=0;
                    for (i,owner) in trial.positions.iter().enumerate().filter(|(_,p)|**p==Some(id)) {
                        assert_eq!(*owner,Some(id));
                        assert_eq!(world.cells[i].species,Fungus);
                        let [suitable,reserve,adjacent,food,bridge]=food_water_flags(world,i);
                        fragments+=1;
                        all_flags[0]|=suitable;
                        all_flags[1]|=suitable&&(reserve||adjacent);
                        all_flags[2]|=suitable&&food;
                        all_flags[3]|=suitable&&(reserve||adjacent)&&food;
                        all_flags[4]|=food;
                        all_flags[5]|=!reserve&&!adjacent&&food&&bridge&&
                            (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&world.temperatures[i]);
                        all_flags[6]|=suitable&&adjacent&&food;
                        all_flags[7]|=suitable&&reserve&&food;
                    }
                    assert!(fragments>0);
                    b[0]+=1;
                    // [alive, no suitable fragments, suitable neither,
                    // suitable water only, suitable food only, separately
                    // suitable wet/food, joint, food even if cold,
                    // strict dry but has warm soil bridge + food,
                    // joint with adjacent water, joint with stored water].
                    if !all_flags[0] {b[1]+=1;}
                    else if all_flags[3] {b[6]+=1;}
                    else if all_flags[1]&&all_flags[2] {b[5]+=1;}
                    else if all_flags[2] {b[4]+=1;}
                    else if all_flags[1] {b[3]+=1;}
                    else {b[2]+=1;}
                    for k in 4..8 {b[k+3]+=u32::from(all_flags[k]);}
                }
                measured.run(STEP);
                assert_eq!(ledger(&measured.u),expected);
            }
            advance(&mut control,start+HORIZON*DAY_TICKS,&expected);
            let coupled=digest(&bytes(&State::capture(&control.u)));
            assert_eq!(coupled,digest(&bytes(&State::capture(&measured.u))));
            let measured=measured.u.life_trial.as_ref().unwrap();
            for (ordinal,id) in ids.into_iter().enumerate(){
                let rec=&measured.records[id];
                let (ticks,outcome)=rec.finish.map_or((HORIZON*DAY_TICKS,"censored".to_string()),
                    |(tick,why)|(tick-start,format!("{why:?}")));
                assert_ne!(outcome,"Expired");
                println!("BASIN_JOINT_ACCESS {}",json!({"seed":seed,"season":season,"id":id,
                    "ordinal":ordinal,"ticks":ticks,"outcome":outcome,"paired_state":coupled,
                    "days":buckets[ordinal]}));
            }
        }
    }
}
