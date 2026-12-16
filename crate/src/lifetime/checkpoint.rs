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


// Test-only factorial arrangement. Existing cells and attached reservoirs
// are swapped, never split, topped up, or converted.
const LAYOUT_SEEDS:[u32;6]=[257,263,269,271,277,281];
const FRONT_X:[usize;4]=[6,14,22,30];
const MOIST_X:[usize;4]=[7,15,23,29];
const LAYOUT_DAYS:u32=18;
fn inventory(s:&Scenario)->Vec<[i16;5]> {
    let mut inv:Vec<_>=s.u.cells.iter().zip(&s.u.temperatures).map(|(c,&t)|
        [c.species as i16,c.ra as i16,c.rb as i16,c.clock as i16,t]).collect();
    inv.sort_unstable();inv
}
fn layout_fixture(seed:u32,off:bool,start:u32,layout:usize)->Scenario {
    use super::super::Species::{Empty,Fungus,Mite,Plant,Predator,Soil,Wood};
    let mut s=seasonal_basin(seed,off,start);
    s.u.life_trial=None;
    for x in FRONT_X {
        let i=s.idx(x,17);
        assert_eq!(s.u.cells[i].species,Empty);
        s.set(x,17,Fungus);
    }
    let before=inventory(&s);
    let budget=ledger(&s.u);
    let rng=s.u.simulation_random_state();
    let weather=s.u.weather_checkpoint();
    let apply=|s:&mut Scenario,from:usize,to:usize,a:super::super::Species,b:super::super::Species|{
        assert_eq!(s.u.cells[from].species,a);
        assert_eq!(s.u.cells[to].species,b);
        s.u.cells.swap(from,to);
        s.u.temperatures.swap(from,to);
    };
    for (i,x) in FRONT_X.iter().copied().enumerate() {
        if layout&1!=0 {
            let (from,to)=(s.idx(x-2,18),s.idx(x,18));
            apply(&mut s,from,to,Wood,Plant);
        }
        if layout&2!=0 {
            let (from,to)=(s.idx(x+2,19),s.idx(MOIST_X[i],17));
            assert!(s.u.cells[from].rb>0&&s.u.temperatures[from]>0);
            apply(&mut s,from,to,Soil,Empty);
        }
    }
    for x in [13,19,25,31] {assert_eq!(s.u.cells[s.idx(x,17)].species,Mite);}
    assert_eq!(s.u.cells[s.idx(37,18)].species,Predator);
    assert_eq!(inventory(&s),before);
    assert_eq!(ledger(&s.u),budget);
    assert_eq!(s.u.simulation_random_state(),rng);
    assert_eq!(s.u.weather_checkpoint(),weather);
    assert!(s.u.birth.iter().all(|&v|v==0));
    for x in FRONT_X {
        let [_,reserve,adjacent,edible,_]=food_water_flags(&s.u,s.idx(x,17));
        assert!(!reserve);
        assert_eq!(edible,layout&1!=0);
        assert_eq!(adjacent,layout&2!=0);
    }
    Trial::start(&mut s.u,off);
    assert!(s.u.life_trial.as_ref().unwrap().no_expiry==off);
    s
}

#[test]
fn lifetest_food_water_layout_preserves_stock_and_initial_contact() {
    for off in [false,true] {
        for layout in 0..4 {
            let _=layout_fixture(257,off,0,layout);
        }
    }
}

#[test]
#[ignore]
fn lifetest_basin_matched_food_and_water_layout() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=std::env::var("LIFE_BASIN_SEASON").expect("matrix season").parse::<usize>().unwrap();
    let off=match std::env::var("LIFE_BASIN_OFF").expect("matrix expiry").as_str() {
        "0"=>false,"1"=>true,_=>panic!("invalid expiry mode"),
    };
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        for layout in 0..4 {
            let mut s=layout_fixture(seed,off,start,layout);
            let budget=ledger(&s.u);
            let initial=s.u.life_trial.as_ref().unwrap();
            let ids:Vec<_>=initial.records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            assert_eq!(ids.len(),4);
            let mut observe=[[0u32;5];4]; // alive; suitable; hydrated; edible; food + water on same suitable fragment
            let mut coexist=[false;4];
            let update_coexist=|s:&Scenario|[Fungus,Mite,Predator].iter()
                .all(|&spec|s.u.cells.iter().any(|c|c.species==spec));
            for elapsed in (0..5*DAY_TICKS).step_by(120) {
                let world=&s.u;
                let trial=world.life_trial.as_ref().unwrap();
                let mut current=[[false;4];4];
                for (i,o) in trial.positions.iter().enumerate() {
                    let Some(owner)=o else {continue;};
                    let Some(k)=ids.iter().position(|id|id==owner) else {continue;};
                    let [suitable,stored,water,food,_]=food_water_flags(world,i);
                    let wet=stored||water;
                    current[k][0]|=suitable;current[k][1]|=suitable&&wet;
                    current[k][2]|=suitable&&food;current[k][3]|=suitable&&wet&&food;
                }
                for (k,id) in ids.iter().copied().enumerate() {
                    if trial.records[id].finish.is_some(){continue;}
                    observe[k][0]+=1;
                    for j in 0..4{observe[k][j+1]+=u32::from(current[k][j]);}
                }
                s.run(120);
                assert_eq!(ledger(&s.u),budget);
                if elapsed+120==2*DAY_TICKS {coexist[0]=update_coexist(&s);}
            }
            coexist[1]=update_coexist(&s);
            for day in 5..LAYOUT_DAYS {
                for _ in 0..4 {
                    s.run(DAY_TICKS/4);
                    assert_eq!(ledger(&s.u),budget);
                    s.u.life_trial.as_ref().unwrap().audit(&s.u);
                }
                if day+1==10 {coexist[2]=update_coexist(&s);}
            }
            coexist[3]=update_coexist(&s);
            assert_eq!(s.u.simulation_ticks,start+LAYOUT_DAYS*DAY_TICKS);
            let trial=s.u.life_trial.as_ref().unwrap();
            let out=|i:usize,ordinal:usize,early:Option<[u32;5]>|{
                let r=&trial.records[i];
                let (end,cause)=r.finish.map_or((s.u.simulation_ticks,"censored".to_string()),
                    |(t,why)|(t,format!("{why:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"ord":ordinal,"species":format!("{:?}",r.species),
                       "ticks":end-r.birth,"cause":cause,"early":early})
            };
            let fungi:Vec<_>=ids.into_iter().enumerate().map(|(k,i)|out(i,k,Some(observe[k]))).collect();
            let animals:Vec<_>=trial.records.iter().enumerate()
                .filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival)
                .map(|(i,_)|out(i,0,None)).collect();
            assert_eq!(animals.len(),5);
            let offspring=trial.records.iter().filter(|r|r.species==Fungus&&r.parent.is_some()).count();
            let natural=trial.records.iter().filter(|r|r.species==Fungus&&r.arrival).count();
            println!("BASIN_LAYOUT {}",json!({"season":season,"seed":seed,"off":off,"layout":layout,
                "fungus":fungi,"animals":animals,"offspring":offspring,"arrivals":natural,"coexist":coexist}));
        }
    }
}


#[test]
#[ignore]
fn lifetest_basin_food_water_flux_on_old_and_matched_contact() {
    use super::super::Species::Fungus;
    use serde_json::json;
    let season=std::env::var("LIFE_FLUX_SEASON").expect("matrix season").parse::<usize>().unwrap();
    let off=match std::env::var("LIFE_FLUX_OFF").expect("matrix age mode").as_str(){
        "0"=>false, "1"=>true, _=>panic!("invalid age flag"),
    };
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        for layout in [0,3] {
            let mut ctrl=layout_fixture(seed,off,start,layout);
            let mut witness=layout_fixture(seed,off,start,layout);
            let ids:Vec<_>=witness.u.life_trial.as_ref().unwrap().records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            let expected=ledger(&ctrl.u);
            witness.u.life_trial.as_mut().unwrap().fungus_flux=Some(super::FoundersFlux::new(start,ids.clone(),LAYOUT_DAYS as usize));
            for d in 0..=LAYOUT_DAYS {
                let target=start+d*DAY_TICKS;
                advance(&mut ctrl,target,&expected);
                advance(&mut witness,target,&expected);
                assert_eq!(digest(&bytes(&State::capture(&ctrl.u))),
                           digest(&bytes(&State::capture(&witness.u))),"observer parity {season} {seed} {layout} {d}");
            }
            let preserved=digest(&bytes(&State::capture(&ctrl.u)));
            let trial=witness.u.life_trial.as_ref().unwrap();
            let history=trial.fungus_flux.as_ref().unwrap();
            for (x,id) in ids.into_iter().enumerate() {
                let r=&trial.records[id];
                let (end,cause)=r.finish.map_or((witness.u.simulation_ticks,"censored".to_string()),
                    |(t,why)|(t,format!("{why:?}")));
                assert!(!off||cause!="Expired");
                println!("BASIN_FUNGUS_FLUX {}",json!({"season":season,"seed":seed,"off":off,"layout":layout,
                    "ord":x,"id":id,"ticks":end-r.birth,"cause":cause,"state":preserved,
                    "first_last_feed":history.first_last_feed[x],"days":history.days[x]}));
            }
        }
    }
}


#[test]
#[ignore]
fn lifetest_basin_fungus_cold_food_factorial() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=std::env::var("LIFE_FLUX_OFF").unwrap()=="1";
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        let baseline=layout_fixture(seed,off,start,3);
        let initial=digest(&bytes(&State::capture(&baseline.u)));
        let ledger0=ledger(&baseline.u);
        for arm in [0u8,1,2,3] {
            let mut w=layout_fixture(seed,off,start,3);
            assert_eq!(digest(&bytes(&State::capture(&w.u))),initial);
            assert_eq!(ledger(&w.u),ledger0);
            let t=w.u.life_trial.as_mut().unwrap();
            t.fungus_cold_food_arm=arm;
            let fungal_ids:Vec<_>=t.records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            t.fungus_flux=Some(super::FoundersFlux::new(start,fungal_ids.clone(),LAYOUT_DAYS as usize));
            let mut coexist=Vec::new();
            for d in 1..=LAYOUT_DAYS {
                advance(&mut w,start+d*DAY_TICKS,&ledger0);
                if [5,10,18].contains(&d) {
                    coexist.push([Fungus,Mite,Predator].iter().all(|&spec|w.u.cells.iter().any(|c|c.species==spec)));
                }
            }
            let t=w.u.life_trial.as_ref().unwrap();
            let obs=t.fungus_flux.as_ref().unwrap();
            let sample=|i:usize| {
                let r=&t.records[i];
                let (end,cause)=r.finish.map_or((w.u.simulation_ticks,"censored".to_string()),|(t,c)|(t,format!("{c:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"species":format!("{:?}",r.species),"ticks":end-r.birth,"cause":cause})
            };
            let fungi:Vec<_>=fungal_ids.iter().copied().map(|i|sample(i)).collect();
            let animals:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival).map(|(i,_)|sample(i)).collect();
            assert_eq!(animals.len(),5);
            println!("BASIN_COLD_FOOD {}",json!({"season":season,"seed":seed,"off":off,"arm":arm,
                "initial":initial,"fungi":fungi,"animals":animals,"coexist":coexist,
                "days":obs.days,"first_last_feed":obs.first_last_feed,
                "contact":obs.contact,
                "peak_gap_with_tail":obs.contact.iter().zip(&fungi).map(|(c,f)|c.gap_including_tail(f["ticks"].as_u64().unwrap() as u32)).collect::<Vec<_>>() }));
        }
    }
}


#[test]
#[ignore]
fn lifetest_basin_fungus_second_wood() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=std::env::var("LIFE_FLUX_OFF").unwrap()=="1";
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        let baseline=layout_fixture(seed,off,start,3);
        let initial=digest(&bytes(&State::capture(&baseline.u)));
        let ledger0=ledger(&baseline.u);
        for arm in [0u8,1] {
            let mut w=layout_fixture(seed,off,start,3);
            assert_eq!(digest(&bytes(&State::capture(&w.u))),initial);
            assert_eq!(ledger(&w.u),ledger0);
            if arm==1 {
                let stock_before=inventory(&w);
                let rng_before=w.u.simulation_random_state();
                let weather_before=w.u.weather_checkpoint();
                for x in FRONT_X {
                    let from=w.idx(x+2,18);
                    let to=w.idx(x,16);
                    use super::super::Species::{Empty,Wood};
                    assert_eq!(w.u.cells[from].species,Wood);
                    assert_eq!(w.u.cells[to].species,Empty);
                    let labels=&w.u.life_trial.as_ref().unwrap().positions;
                    assert!(labels[from].is_none()&&labels[to].is_none());
                    w.u.cells.swap(from,to);
                    w.u.temperatures.swap(from,to);
                    assert!(food_water_flags(&w.u,w.idx(x,17))[3]);
                }
                assert_eq!(inventory(&w),stock_before);
                assert_eq!(ledger(&w.u),ledger0);
                assert_eq!(w.u.simulation_random_state(),rng_before);
                assert_eq!(w.u.weather_checkpoint(),weather_before);
                w.u.life_trial.as_ref().unwrap().audit(&w.u);
            }
            let initial=digest(&bytes(&State::capture(&w.u)));
            let t=w.u.life_trial.as_mut().unwrap();
            let fungal_ids:Vec<_>=t.records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            t.fungus_flux=Some(super::FoundersFlux::new(start,fungal_ids.clone(),LAYOUT_DAYS as usize));
            let mut coexist=Vec::new();
            for d in 1..=LAYOUT_DAYS {
                advance(&mut w,start+d*DAY_TICKS,&ledger0);
                if [5,10,18].contains(&d) {
                    coexist.push([Fungus,Mite,Predator].iter().all(|&spec|w.u.cells.iter().any(|c|c.species==spec)));
                }
            }
            let t=w.u.life_trial.as_ref().unwrap();
            let obs=t.fungus_flux.as_ref().unwrap();
            let sample=|i:usize| {
                let r=&t.records[i];
                let (end,cause)=r.finish.map_or((w.u.simulation_ticks,"censored".to_string()),|(t,c)|(t,format!("{c:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"species":format!("{:?}",r.species),"ticks":end-r.birth,"cause":cause})
            };
            let fungi:Vec<_>=fungal_ids.iter().copied().map(|i|sample(i)).collect();
            let animals:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival).map(|(i,_)|sample(i)).collect();
            assert_eq!(animals.len(),5);
            println!("BASIN_SECOND_WOOD {}",json!({"season":season,"seed":seed,"off":off,"arm":arm,
                "initial":initial,"fungi":fungi,"animals":animals,"coexist":coexist,
                "days":obs.days,"first_last_feed":obs.first_last_feed,
                "contact":obs.contact,
                "peak_gap_with_tail":obs.contact.iter().zip(&fungi).map(|(c,f)|c.gap_including_tail(f["ticks"].as_u64().unwrap() as u32)).collect::<Vec<_>>() }));
        }
    }
}


// A scheduled transfer cannot add inventory or displace living game cells.
// Unavailable donors/receivers are logged, not resampled or excluded from survival.
fn timing_move_wood(w:&mut Scenario)->Vec<&'static str> {
    use super::super::Species::{Empty,Fungus,Wood};
    let stock=inventory(w);
    let budget=ledger(&w.u);
    let rng=w.u.simulation_random_state();
    let weather=w.u.weather_checkpoint();
    let mut outcomes=vec![];
    for x in FRONT_X {
        let (from,to,founder)=(w.idx(x+2,18),w.idx(x,16),w.idx(x,17));
        let trial=w.u.life_trial.as_ref().unwrap();
        let founder_present=trial.positions[founder].is_some_and(|i| {
            let r=&trial.records[i];
            r.species==Fungus && r.parent.is_none() && !r.arrival && r.finish.is_none()
        });
        if !founder_present {outcomes.push("no_founder");continue;}
        if w.u.cells[from].species!=Wood || trial.positions[from].is_some() {
            outcomes.push("donor_gone");continue;
        }
        if w.u.cells[to].species!=Empty || trial.positions[to].is_some() {
            outcomes.push("target_filled");continue;
        }
        w.u.cells.swap(from,to);
        w.u.temperatures.swap(from,to);
        assert!(food_water_flags(&w.u,founder)[3]);
        outcomes.push("moved");
    }
    assert_eq!(inventory(w),stock);
    assert_eq!(ledger(&w.u),budget);
    assert_eq!(w.u.simulation_random_state(),rng);
    assert_eq!(w.u.weather_checkpoint(),weather);
    w.u.life_trial.as_ref().unwrap().audit(&w.u);
    outcomes
}

#[test]
#[ignore]
fn lifetest_basin_fungus_wood_timing() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=std::env::var("LIFE_FLUX_OFF").unwrap()=="1";
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        let baseline=layout_fixture(seed,off,start,3);
        let initial=digest(&bytes(&State::capture(&baseline.u)));
        let ledger0=ledger(&baseline.u);
        for arm in [0u8,1,2,3] {
            let mut w=layout_fixture(seed,off,start,3);
            assert_eq!(digest(&bytes(&State::capture(&w.u))),initial);
            assert_eq!(ledger(&w.u),ledger0);
            let mut transfer=vec![];
            let mut pre_transfer=None;
            if arm==1 {
                pre_transfer=Some(digest(&bytes(&State::capture(&w.u))));
                transfer=timing_move_wood(&mut w);
                assert_eq!(transfer,["moved";4]);
            }
            let initial=digest(&bytes(&State::capture(&w.u)));
            let t=w.u.life_trial.as_mut().unwrap();
            let fungal_ids:Vec<_>=t.records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            t.fungus_flux=Some(super::FoundersFlux::new(start,fungal_ids.clone(),LAYOUT_DAYS as usize));
            let mut coexist=Vec::new();
            let checkpoint=|w:&Scenario|digest(&bytes(&State::capture(&w.u)));
            advance(&mut w,start+DAY_TICKS/2,&ledger0);
            let half=checkpoint(&w);
            if arm==2 {
                pre_transfer=Some(half.clone());
                transfer=timing_move_wood(&mut w);
            }
            advance(&mut w,start+DAY_TICKS,&ledger0);
            let one=checkpoint(&w);
            if arm==3 {
                pre_transfer=Some(one.clone());
                transfer=timing_move_wood(&mut w);
            }
            for d in 1..=LAYOUT_DAYS {
                advance(&mut w,start+d*DAY_TICKS,&ledger0);
                if [5,10,18].contains(&d) {
                    coexist.push([Fungus,Mite,Predator].iter().all(|&spec|w.u.cells.iter().any(|c|c.species==spec)));
                }
            }
            let t=w.u.life_trial.as_ref().unwrap();
            let obs=t.fungus_flux.as_ref().unwrap();
            let sample=|i:usize| {
                let r=&t.records[i];
                let (end,cause)=r.finish.map_or((w.u.simulation_ticks,"censored".to_string()),|(t,c)|(t,format!("{c:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"species":format!("{:?}",r.species),"ticks":end-r.birth,"cause":cause})
            };
            let fungi:Vec<_>=fungal_ids.iter().copied().map(|i|sample(i)).collect();
            let animals:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival).map(|(i,_)|sample(i)).collect();
            assert_eq!(animals.len(),5);
            println!("BASIN_WOOD_TIMING {}",json!({"season":season,"seed":seed,"off":off,"arm":arm,
                "initial":initial,"half":half,"one":one,"pre_transfer":pre_transfer,"transfer":transfer,"fungi":fungi,"animals":animals,"coexist":coexist,
                "days":obs.days,"first_last_feed":obs.first_last_feed,
                "contact":obs.contact,
                "peak_gap_with_tail":obs.contact.iter().zip(&fungi).map(|(c,f)|c.gap_including_tail(f["ticks"].as_u64().unwrap() as u32)).collect::<Vec<_>>() }));
        }
    }
}


// Test-only: target a face-adjacent empty site that the same living founder
// can actually use. No reroll, no offspring target, no creation or displacement.
// Prefer a wet contact without other edible stock, then the fixed coordinate order.
fn reachable_move_wood(w:&mut Scenario,initial:&[usize;4])->Vec<&'static str> {
    use super::super::Species::{Empty,Fungus,Wood};
    let stock=inventory(w);
    let budget=ledger(&w.u);
    let rng=w.u.simulation_random_state();
    let weather=w.u.weather_checkpoint();
    let (width,height)=(w.u.width as usize,w.u.height as usize);
    let mut outcomes=vec![];
    for (n,x) in FRONT_X.iter().copied().enumerate() {
        let id=initial[n];
        let from=w.idx(x+2,18);
        let anchor=w.idx(x,17);
        let trial=w.u.life_trial.as_ref().unwrap();
        let founder=&trial.records[id];
        assert!(founder.species==Fungus && founder.parent.is_none() && !founder.arrival);
        if founder.finish.is_some() {outcomes.push("no_founder");continue;}
        if w.u.cells[from].species!=Wood || trial.positions[from].is_some() {
            outcomes.push("donor_gone");continue;
        }
        let mut best=None;
        for (i,label) in trial.positions.iter().enumerate() {
            if *label!=Some(id)||w.u.cells[i].species!=Fungus{continue;}
            let [_,reserve,water,edible,_]=food_water_flags(&w.u,i);
            for to in soil_contact(i,width,height).iter().flatten().copied() {
                if w.u.cells[to].species!=Empty || trial.positions[to].is_some(){continue;}
                let distance=(i/height).abs_diff(anchor/height)+(i%height).abs_diff(anchor%height);
                let score=(!(reserve||water),edible,distance,i,to);
                if best.is_none_or(|current|score<current){best=Some(score);}
            }
        }
        let Some((_,_,_,i,to))=best else {outcomes.push("target_filled");continue;};
        let trial=w.u.life_trial.as_ref().unwrap();
        assert_eq!(trial.positions[i],Some(id));
        assert!(soil_contact(i,width,height).contains(&Some(to)));
        w.u.cells.swap(from,to);
        w.u.temperatures.swap(from,to);
        assert!(food_water_flags(&w.u,i)[3]);
        outcomes.push("moved");
    }
    assert_eq!(inventory(w),stock);
    assert_eq!(ledger(&w.u),budget);
    assert_eq!(w.u.simulation_random_state(),rng);
    assert_eq!(w.u.weather_checkpoint(),weather);
    w.u.life_trial.as_ref().unwrap().audit(&w.u);
    outcomes
}

#[test]
#[ignore]
fn lifetest_basin_fungus_winter_local_litter() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=std::env::var("LIFE_FLUX_OFF").unwrap()=="1";
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        let baseline=layout_fixture(seed,off,start,3);
        let initial=digest(&bytes(&State::capture(&baseline.u)));
        let ledger0=ledger(&baseline.u);
        for arm in [0u8,2,4,6] {
            let cold_litter=arm&4!=0;
            let arm=arm&3;
            let mut w=layout_fixture(seed,off,start,3);
            assert_eq!(digest(&bytes(&State::capture(&w.u))),initial);
            assert_eq!(ledger(&w.u),ledger0);
            let mut transfer=vec![];
            let mut pre_transfer=None;
            let initial=digest(&bytes(&State::capture(&w.u)));
            let ids=FRONT_X.map(|x|w.u.life_trial.as_ref().unwrap().positions[w.idx(x,17)]
                .expect("initial founder position"));
            let t=w.u.life_trial.as_mut().unwrap();
            let fungal_ids:Vec<_>=t.records.iter().enumerate()
                .filter_map(|(i,r)|(r.species==Fungus&&r.parent.is_none()&&!r.arrival).then_some(i)).collect();
            t.fungus_flux=Some(super::FoundersFlux::new(start,fungal_ids.clone(),LAYOUT_DAYS as usize));
            let mut coexist=Vec::new();
            let checkpoint=|w:&Scenario|digest(&bytes(&State::capture(&w.u)));
            advance(&mut w,start+DAY_TICKS/2,&ledger0);
            let half=checkpoint(&w);
            if arm==2 {
                pre_transfer=Some(half.clone());
                transfer=reachable_move_wood(&mut w,&ids);
            }
            // Switch the test-only damp and supported cold-activity gate after
            // the common half-day and logged transfer. No change to food range,
            // maintenance schedule, baseline startup, or normal end-of-life.
            w.u.life_trial.as_mut().unwrap().fungus_cold_food_arm=if cold_litter {5}else{1};
            advance(&mut w,start+DAY_TICKS,&ledger0);
            let one=checkpoint(&w);
            for d in 1..=LAYOUT_DAYS {
                advance(&mut w,start+d*DAY_TICKS,&ledger0);
                if [5,10,18].contains(&d) {
                    coexist.push([Fungus,Mite,Predator].iter().all(|&spec|w.u.cells.iter().any(|c|c.species==spec)));
                }
            }
            let t=w.u.life_trial.as_ref().unwrap();
            let obs=t.fungus_flux.as_ref().unwrap();
            let sample=|i:usize| {
                let r=&t.records[i];
                let (end,cause)=r.finish.map_or((w.u.simulation_ticks,"censored".to_string()),|(t,c)|(t,format!("{c:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"species":format!("{:?}",r.species),"ticks":end-r.birth,"cause":cause})
            };
            let fungi:Vec<_>=fungal_ids.iter().copied().map(|i|sample(i)).collect();
            let animals:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival).map(|(i,_)|sample(i)).collect();
            assert_eq!(animals.len(),5);
            println!("BASIN_WINTER_LITTER {}",json!({"season":season,"seed":seed,"off":off,"arm":arm,"gate":cold_litter,
                "initial":initial,"half":half,"one":one,"pre_transfer":pre_transfer,"transfer":transfer,"fungi":fungi,"animals":animals,"coexist":coexist,
                "days":obs.days,"first_last_feed":obs.first_last_feed,
                "contact":obs.contact,
                "peak_gap_with_tail":obs.contact.iter().zip(&fungi).map(|(c,f)|c.gap_including_tail(f["ticks"].as_u64().unwrap() as u32)).collect::<Vec<_>>() }));
        }
    }
}

// This preflight does not move any cells. Count only geometrically available
// equal-stock relocations on an unmodified baseline, not simulated meals.
#[test]
#[ignore]
fn lifetest_late_stock_preflight() {
    use super::super::Species::{Acid,Cloud,Empty,Fungus,Gas,Oil,Organic,Steam,Stone,Wall,Water,Wood};
    use serde_json::json;
    let season=env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=match env::var("LIFE_FLUX_OFF").unwrap().as_str(){"0"=>false,"1"=>true,_=>panic!("expiry arm")};
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for seed in LAYOUT_SEEDS {
        let mut w=layout_fixture(seed,off,start,3);
        let budget=ledger(&w.u);
        let initial=digest(&bytes(&State::capture(&w.u)));
        let ids=FRONT_X.map(|x|w.u.life_trial.as_ref().unwrap().positions[w.idx(x,17)].unwrap());
        advance(&mut w,start+DAY_TICKS/2,&budget);
        // Same existing cool-litter baseline in every measured world.
        w.u.life_trial.as_mut().unwrap().fungus_cold_food_arm=5;
        for day in [2,3] {
            advance(&mut w,start+day*DAY_TICKS,&budget);
            let before=digest(&bytes(&State::capture(&w.u)));
            let u=&w.u;
            let life=u.life_trial.as_ref().unwrap();
            let (width,height)=(u.width as usize,u.height as usize);
            let candidates:Vec<_>=ids.iter().zip(FRONT_X).map(|(&id,x)|{
                let r=&life.records[id];
                assert!(r.species==Fungus&&r.parent.is_none()&&!r.arrival);
                let original=w.idx(x+2,18);
                if r.finish.is_some(){
                    return json!({"id":id,"alive":false,"site":false,"damp":0,"empty":0,"inert":0,"fixed":false,"donors":0,
                        "legacy":false,"expand_site":false,"expand_donor":false,"expand_both":false});
                }
                let mut local=false;
                let mut damp=0;
                let mut empty=std::collections::BTreeSet::new();
                let mut inert=std::collections::BTreeSet::new();
                for (i,owner) in life.positions.iter().enumerate(){
                    if *owner!=Some(id)||u.cells[i].species!=Fungus{continue;}
                    let [suitable,reserve,water,already_edible,_]=food_water_flags(u,i);
                    let (ix,iy)=(i/height,i%height);
                    if ix.abs_diff(x)>3||iy==0||iy+1>=height{continue;}
                    let local_cold=(-8..super::botany::TEMP_MIN).contains(&u.temperatures[i])&&
                        !matches!(u.cells[i+1].species,Empty|Water|Steam|Cloud|Gas|Oil|Acid);
                    if !(suitable||local_cold)||!(reserve||water){continue;}
                    damp+=1;
                    let cool_edible=!suitable&&local_cold&&soil_contact(i,width,height).iter().flatten().copied().any(|j|
                        u.cells[j].species==Organic&&(-8..=0).contains(&u.temperatures[j])&&
                        u.cells[j].rb<super::super::soil::DECAY_DONE);
                    if already_edible||cool_edible{local=true;continue;}
                    for target in soil_contact(i,width,height).iter().flatten().copied(){
                        let (tx,ty)=(target/height,target%height);
                        if tx.abs_diff(x)>3||ty==0||ty+1>=height||life.positions[target].is_some(){continue;}
                        let cell=u.cells[target];
                        if cell.species==Empty{empty.insert(target);}
                        if matches!(cell.species,Stone|Wall)&&
                            cell.ra==0&&cell.rb==0&&life.positions[target-1].is_none(){
                            // Same solid contact, outside boundary walls, with
                            // no living actor on the target or immediately above.
                            inert.insert(target);
                        }
                    }
                }
                let donor=|j:usize|u.cells[j].species==Wood&&life.positions[j].is_none()&&
                    !soil_contact(j,width,height).iter().flatten().copied().any(|q|life.positions[q].is_some());
                let fixed=donor(original);
                let donors=(x-3..=x+3).flat_map(|i|(16..=21).map(move |y|i*height+y))
                    .filter(|&j|donor(j)).count();
                let site=!empty.is_empty()||!inert.is_empty();
                json!({"id":id,"alive":true,"site":site,"damp":damp,"already_edible":local,"empty":empty.len(),
                    "inert":inert.len(),"fixed":fixed,"donors":donors,
                    "legacy":!empty.is_empty()&&fixed,"expand_site":site&&fixed,
                    "expand_donor":!empty.is_empty()&&donors>0,"expand_both":site&&donors>0})
            }).collect();
            assert_eq!(before,digest(&bytes(&State::capture(&w.u))));
            assert_eq!(ledger(&w.u),budget);
            println!("LATE_STOCK_PREFLIGHT {}",json!({"season":season,"off":off,"seed":seed,"day":day,
                "initial":initial,"checkpoint":before,"stock":budget,"founders":candidates}));
        }
    }
}


#[test]
#[ignore]
fn lifetest_basin_predator_follow() {
    use super::super::Species::{Fungus,Mite,Predator};
    use serde_json::json;
    let season=env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=match env::var("LIFE_FLUX_OFF").unwrap().as_str() {"0"=>false,"1"=>true,_=>panic!("expiry arm")};
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    let block=|w:&Scenario|digest(&bytes(&State::capture(&w.u)));
    for seed in LAYOUT_SEEDS {
        for arm in [0,1] {
            let mut w=layout_fixture(seed,off,start,3);
            let budget=ledger(&w.u);
            let initial=block(&w);
            let ids=FRONT_X.map(|x|w.u.life_trial.as_ref().unwrap().positions[w.idx(x,17)].unwrap());
            let t=w.u.life_trial.as_mut().unwrap();
            let predator=t.records.iter().position(|r|r.species==Predator&&r.parent.is_none()&&!r.arrival).unwrap();
            t.predator_trace=Some(super::PredatorTrace{start,id:predator,days:vec![[0;13];LAYOUT_DAYS as usize],scent:vec![[0;9];LAYOUT_DAYS as usize],geometry:vec![[0;7];LAYOUT_DAYS as usize],guided:vec![[0;5];LAYOUT_DAYS as usize]});
            w.u.life_trial.as_mut().unwrap().fungus_flux=Some(super::FoundersFlux::new(start,ids.to_vec(),LAYOUT_DAYS as usize));
            advance(&mut w,start+DAY_TICKS/2,&budget);
            let half=block(&w);
            w.u.life_trial.as_mut().unwrap().fungus_cold_food_arm=5;
            advance(&mut w,start+DAY_TICKS,&budget);
            let one=block(&w);
            advance(&mut w,start+2*DAY_TICKS,&budget);
            let two=block(&w);
            w.u.life_trial.as_mut().unwrap().fungus_cool_trial=Some(super::FungusCoolTrial{
                enabled:arm==1,counts:Default::default(),
            });
            let mut coexist=Vec::new();
            let mut at_three=None;
            for day in [3,5,10,18] {
                advance(&mut w,start+day*DAY_TICKS,&budget);
                if day==3 {at_three=Some(block(&w));}
                else {coexist.push([Fungus,Mite,Predator].iter().all(|&sp|w.u.cells.iter().any(|c|c.species==sp)));}
            }
            let t=w.u.life_trial.as_ref().unwrap();
            let rest=t.fungus_cool_trial.as_ref().unwrap();
            let obs=t.fungus_flux.as_ref().unwrap();
            let pred=t.predator_trace.as_ref().unwrap();
            assert!(pred.days.iter().all(|day|day[8]==day[9]),"hungry and adjacent but no actual bite");
            let sample=|i:usize| {
                let r=&t.records[i];
                let (end,cause)=r.finish.map_or((w.u.simulation_ticks,"censored".to_string()),|(t,c)|(t,format!("{c:?}")));
                assert!(!off||cause!="Expired");
                json!({"id":i,"species":format!("{:?}",r.species),"ticks":end-r.birth,"cause":cause})
            };
            let fungi:Vec<_>=ids.iter().copied().map(|i|sample(i)).collect();
            let animals:Vec<_>=t.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Mite|Predator)&&r.parent.is_none()&&!r.arrival).map(|(i,_)|sample(i)).collect();
            assert_eq!(animals.len(),5);
            let counts=ids.iter().map(|id|rest.counts.get(&Some(*id)).copied().unwrap_or_default()).collect::<Vec<_>>();
            let untracked=rest.counts.get(&None).copied().unwrap_or_default();
            assert!(counts.iter().chain(std::iter::once(&untracked)).all(|a|a[0]>=a[1]&&a[1]>=a[2]&&(arm==1||a[2]==0)));
            let offspring= [Fungus,Mite,Predator].map(|sp|t.records.iter().filter(|r|r.species==sp&&r.parent.is_some()).count());
            println!("BASIN_COOL_RESERVE {}",json!({"season":season,"seed":seed,"off":off,"arm":arm,
                "initial":initial,"half":half,"one":one,"two":two,"three":at_three,
                "fungi":fungi,"animals":animals,"coexist":coexist,"offspring":offspring,"days":obs.days,
                "counts":counts,"untracked":untracked,"ledger":ledger(&w.u),
                "predator":{"id":pred.id,"days":pred.days},"scent":pred.scent,"geometry":pred.geometry,"guided":pred.guided}));
        }
    }
}
// Fictional-grid preflight only. Nothing is placed or consumed by this probe.
#[test]
#[ignore]
fn lifetest_early_stock_sham_preflight() {
    use super::super::Species::{Acid,Cloud,Empty,Fungus,Gas,Oil,Organic,Steam,Soil,Stone,Wall,Water,Wood};
    use serde_json::json;
    let season=env::var("LIFE_FLUX_SEASON").unwrap().parse::<usize>().unwrap();
    let off=match env::var("LIFE_FLUX_OFF").unwrap().as_str(){"0"=>false,"1"=>true,_=>panic!("expiry arm")};
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    let solid=|s| !matches!(s,Empty|Water|Steam|Cloud|Gas|Oil|Acid);
    for seed in LAYOUT_SEEDS {
        let mut w=layout_fixture(seed,off,start,3);
        let stock=ledger(&w.u);
        let initial=digest(&bytes(&State::capture(&w.u)));
        let ids=FRONT_X.map(|x|w.u.life_trial.as_ref().unwrap().positions[w.idx(x,17)].unwrap());
        advance(&mut w,start+DAY_TICKS/2,&stock);
        let half=digest(&bytes(&State::capture(&w.u)));
        w.u.life_trial.as_mut().unwrap().fungus_cold_food_arm=5;
        for quarter in [4u32,5,6,7,8] {
            advance(&mut w,start+quarter*DAY_TICKS/4,&stock);
            let checkpoint=digest(&bytes(&State::capture(&w.u)));
            let u=&w.u;
            let life=u.life_trial.as_ref().unwrap();
            let (width,height)=(u.width as usize,u.height as usize);
            let dist=|a:usize,b:usize|(a/height).abs_diff(b/height)+(a%height).abs_diff(b%height);
            let interior=|j:usize|j/height>0&&j/height+1<width&&j%height>0&&j%height+1<height;
            let unclaimed=|j:usize|life.positions[j].is_none();
            let isolated=|j:usize|unclaimed(j)&&soil_contact(j,width,height).iter().flatten().copied().all(unclaimed);
            let valid_slot=|j:usize| {
                if !interior(j)||!unclaimed(j)||!unclaimed(j-1)||!unclaimed(j+1)||!solid(u.cells[j+1].species){return false;}
                let cell=u.cells[j];
                (cell.species==Empty||matches!(cell.species,Stone|Wall))&&cell.ra==0&&cell.rb==0
            };
            // One stock donor and geometrically comparable far slot; in a
            // later act both moves can keep the temperature grid unchanged.
            let materials=[Wood,Organic];
            let all_slots=(0..u.cells.len()).filter(|&j|valid_slot(j)).collect::<Vec<_>>();
            let donors=materials.map(|kind|(0..u.cells.len()).filter(|&j| {
                if !interior(j)||!isolated(j)||u.cells[j].species!=kind{return false;}
                kind==Wood||u.cells[j].rb<super::super::soil::DECAY_DONE
            }).collect::<Vec<_>>());
            let loose=materials.map(|kind|(0..u.cells.len()).filter(|&j|
                interior(j)&&u.cells[j].species==kind&&(kind==Wood||u.cells[j].rb<super::super::soil::DECAY_DONE)
            ).collect::<Vec<_>>());
            let stocks=[loose[0].len(),loose[1].len(),donors[0].len(),donors[1].len()];
            let restore_ids=if quarter==8 {Vec::new()} else {ids.iter().map(|&id|{
                let r=&life.records[id];
                assert!(r.species==Fungus&&r.parent.is_none()&&!r.arrival);
                let fragments=life.positions.iter().enumerate().filter_map(|(i,&owner)|
                    (owner==Some(id)&&u.cells[i].species==Fungus).then_some(i)).collect::<Vec<_>>();
                if r.finish.is_some(){assert!(fragments.is_empty());}
                let mut active=0;
                let mut needy=0;
                let mut near=[0u32;2];
                let mut paired=[0u32;2];
                let mut example=[None;2];
                let mut bottlenecks=Vec::new();
                for &i in &fragments {
                    let [suitable,reserve,water,_,_]=food_water_flags(u,i);
                    let relaxed=(!suitable)&&(-8..super::botany::TEMP_MIN).contains(&u.temperatures[i])&&
                        i%height+1<height&&solid(u.cells[i+1].species);
                    if !(suitable||relaxed)||!(reserve||water){continue;}
                    active+=1;
                    let ns=soil_contact(i,width,height);
                    let food_t=|j:usize|u.temperatures[j]>0||(relaxed&&u.temperatures[j]>=-8);
                    if ns.iter().flatten().copied().any(|j|u.cells[j].species==Wood||
                        (u.cells[j].species==Organic&&food_t(j)&&u.cells[j].rb<super::super::soil::DECAY_DONE)){continue;}
                    // A real empty stomach, not a full fragment with nothing near it.
                    if u.cells[i].ra>74 {continue;}
                    needy+=1;
                    let allowed=|to:usize| valid_slot(to)&&soil_contact(to,width,height).iter().flatten().copied()
                        .all(|j|unclaimed(j)||life.positions[j]==Some(id));
                    // Record these independently. A position is not a donor,
                    // and a nearby living-neighbour donor is not independent stock.
                    let neighbors=ns.iter().flatten().copied().filter(|&j|interior(j)).collect::<Vec<_>>();
                    let count=|pick:fn(super::super::Species)->bool|neighbors.iter().filter(|&&j|pick(u.cells[j].species)).count();
                    let eligible_earth=neighbors.iter().copied().filter(|&j|
                        u.cells[j].species==Soil&&food_t(j)&&unclaimed(j)).collect::<Vec<_>>();
                    let fixed_slots=neighbors.iter().copied().filter(|&j|allowed(j)).count();
                    let dist_any=loose.each_ref().map(|xs|xs.iter().copied().map(|j|dist(i,j)).min());
                    let dist_spare=donors.each_ref().map(|xs|xs.iter().copied().map(|j|dist(i,j)).min());
                    let earth_spare=eligible_earth.iter().any(|&j|donors[1].iter().any(|&d|dist(j,d)<=8));
                    let earth_water=|j:usize,d:usize|u.cells[j].rb==super::botany::water(u.cells[d].ra);
                    let earth_nutrients=|j:usize,d:usize|u.cells[j].ra==super::botany::nutrient(u.cells[d].ra);
                    let nearby_exchange=|both:bool|eligible_earth.iter().any(|&j|
                        donors[1].iter().any(|&d|dist(j,d)<=8&&earth_water(j,d)&&(!both||earth_nutrients(j,d))));
                    let unscreened=eligible_earth.iter().any(|&j|loose[1].iter().any(|&d|dist(j,d)<=8));
                    // Geometry only: no feeding, growth, movement or water edits.
                    // Four-neighbour graph; same-owner live tissue is zero cost,
                    // existing traversable Soil costs one, and all else is blocked.
                    let mut reaches=[[None::<u8>;2];2];
                    for wet_only in [true,false] {
                        let mut queue=std::collections::VecDeque::from([(i,0u8)]);
                        let mut seen=std::collections::BTreeMap::from([(i,0u8)]);
                        let outcome=&mut reaches[(!wet_only) as usize];
                        while let Some((a,cost))=queue.pop_front() {
                            if seen[&a]<cost {continue;}
                            for j in soil_contact(a,width,height).iter().flatten().copied().filter(|&j|interior(j)) {
                                let sp=u.cells[j].species;
                                if sp==Wood || (sp==Organic&&food_t(j)&&u.cells[j].rb<super::super::soil::DECAY_DONE) {
                                    let slot=&mut outcome[(sp==Organic) as usize];
                                    if slot.map_or(true,|x|cost<x) {*slot=Some(cost);}
                                }
                                let same=sp==Fungus&&life.positions[j]==Some(id);
                                let next=if same {cost} else if cost<2&&sp==Soil&&unclaimed(j)&&
                                    (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&u.temperatures[j])&&
                                    (!wet_only||u.cells[j].rb>0) {cost+1} else {continue;};
                                if seen.get(&j).map_or(false,|&prev|prev<=next) {continue;}
                                seen.insert(j,next);
                                if same {queue.push_front((j,next));} else {queue.push_back((j,next));}
                            }
                        }
                    }
                    let mut nearby_wood_masks=[0usize;8];
                    for w in loose[0].iter().copied().filter(|&j|dist(i,j)<=9) {
                        let mut mask=0;
                        for j in soil_contact(w,width,height).iter().flatten().copied() {
                            if let Some(owner)=life.positions[j] {
                                mask|=if u.cells[j].species==Fungus {if owner==id {1} else {2}} else {4};
                            }
                        }
                        nearby_wood_masks[mask]+=1;
                    }
                    bottlenecks.push(json!({"fragment":i,"air":count(|s|s==Empty),
                        "solidInert":count(|s|matches!(s,Stone|Wall)),"soil":count(|s|s==Soil),
                        "spentLitter":neighbors.iter().filter(|&&j|u.cells[j].species==Organic&&u.cells[j].rb>=super::super::soil::DECAY_DONE).count(),
                        "temperature":u.temperatures[i],"energy":u.cells[i].ra,"legalSlot":fixed_slots,"trace":reaches,"woodMasks":nearby_wood_masks,
                        "earthEligible":eligible_earth.len(),"earthDry":eligible_earth.iter().filter(|&&j|u.cells[j].rb==0).count(),
                        "earthWithSpare":earth_spare,"earthWithAny":unscreened,
                        "earthSameWater":nearby_exchange(false),"earthSameWaterAndMineral":nearby_exchange(true),
                        "anyDistance":dist_any,"spareDistance":dist_spare}));
                    for (k,&kind) in materials.iter().enumerate(){
                        let mut contact=false;
                        let mut sham_found=false;
                        for to in ns.iter().flatten().copied().filter(|&j|allowed(j)){
                            if kind==Organic&&!food_t(to){continue;}
                            for take in donors[k].iter().copied().filter(|&j|dist(j,to)<=8) {
                                contact=true;
                                let sham=all_slots.iter().copied().find(|&q|
                                    q!=to&&q%height==to%height&&dist(q,take)<=8&&
                                    dist(q,i)>=3&&isolated(q)&&u.temperatures[q]==u.temperatures[to]&&
                                    u.cells[q].species==u.cells[to].species&&u.cells[q+1].species==u.cells[to+1].species);
                                if let Some(sham)=sham {
                                    assert!(soil_contact(i,width,height).contains(&Some(to)));
                                    assert!(!soil_contact(i,width,height).contains(&Some(sham)));
                                    sham_found=true;
                                    example[k].get_or_insert([i,take,to,sham]);
                                    break;
                                }
                            }
                            if sham_found {break;}
                        }
                        near[k]+=u32::from(contact);
                        paired[k]+=u32::from(sham_found);
                    }
                }
                json!({"id":id,"alive":r.finish.is_none(),"fragments":fragments.len(),
                    "active":active,"needy":needy,"near":near,"paired":paired,"example":example,"bottlenecks":bottlenecks})
            }).collect::<Vec<_>>()};
            assert_eq!(checkpoint,digest(&bytes(&State::capture(&w.u))));
            assert_eq!(ledger(&w.u),stock);
            println!("EARLY_STOCK_PREFLIGHT {}",json!({"season":season,"off":off,"seed":seed,"quarter":quarter,
                "initial":initial,"half":half,"checkpoint":checkpoint,"stock":stock,"founders":restore_ids,"remaining":stocks}));
        }
    }
}
