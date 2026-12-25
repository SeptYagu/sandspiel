//! CI-only, direct F0 offspring on a public-generator 300x300 world. No user saves.
use super::*;
use serde::Deserialize;
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,env,fs};

#[derive(Deserialize)]
struct World { size:usize, seed:String, environment:String, simulation_seed:u32, cells:Vec<u8>, heat:Vec<i16> }

fn load_world()->(String,String,Scenario) {
    let p=env::var("MITE_F0_WORLD").expect("supply the official generator fixture");
    let w:World=serde_json::from_slice(&fs::read(p).unwrap()).unwrap();
    assert_eq!(w.size,300);
    assert!(matches!((w.environment.as_str(),w.seed.as_str()),
        ("grassland","f0-meadow-01")|("wetland","f0-meadow-02")));
    let mut s=Scenario::new(w.size,w.size);
    // Native constructor defaults differ from production for shared beds.
    s.u.test_shared_bed=true;
    assert!(s.u.test_generous_ecology && s.u.test_dry_cost_grace && s.u.test_partial_leaf_grazing &&
        s.u.test_root_contiguous_reach && s.u.test_predator_route && s.u.habitat.part_grass);
    assert_eq!((s.u.test_plant_day_cost_stride,s.u.test_animal_cost_stride),(1usize,0u32));
    assert_eq!(s.u.test_predator_sight,fauna::SIGHT);
    assert_eq!(s.u.habitat.budget,fauna::SEARCH_LIMIT);
    assert!(!s.u.habitat.closed && !s.u.habitat.early_kill && !s.u.habitat.unpaced &&
        s.u.habitat.mite_window_observer.is_none() &&
        !s.u.habitat.growth && !s.u.habitat.brood && !s.u.habitat.prey_brood && !s.u.habitat.f0_crown && !s.u.habitat.f0_wet);
    assert!(s.u.habitat.retain_water.is_none() && s.u.habitat.winter.is_none());
    assert_eq!(w.heat.len(),w.size*w.size);
    assert_eq!(w.cells.len(),4*w.heat.len());
    for (i,p) in w.cells.chunks_exact(4).enumerate() {
        let kind=match p[0] {
            0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,
            13=>Species::Stone,19=>Seed,22=>Species::Soil,_=>panic!("unexpected generated cell")
        };
        s.u.cells[i]=Cell{species:kind,ra:p[1],rb:p[2],clock:p[3]};
    }
    s.u.temperatures=w.heat;
    s.u.seed_initial_simulation(w.simulation_seed);
    (w.environment,w.seed,s)
}

fn digest<T: serde::Serialize>(x:&T)->String {
    format!("{:x}",Sha256::digest(&serde_json::to_vec(x).unwrap()))
}

// All input arms warm up unchanged, then place the SAME 100 new normal-resource
// mites evenly across vacant, supported, terrestrial top cells. No deletion,
// fertility injection, full-reserve parents, food placement or post-hoc retries.
fn tag_founders(s:&mut Scenario)->Vec<usize> {
    let mut sites=Vec::new();
    for x in 0..s.w {
        for y in 1..s.h-1 {
            let j=s.idx(x,y); let below=s.u.cells[j+1].species;
            if s.u.cells[j].species==Species::Empty && matches!(below,Species::Soil|
                Species::Organic|Species::Plant|Species::Wood|Species::Fungus|
                Species::TreeLeaf|Species::TreeStem) {sites.push(j);break;}
        }
    }
    assert!(sites.len()>=100,"not enough natural sites; report this world, do not substitute another");
    let start=s.u.simulation_ticks;
    let mut ids=Vec::new();
    let before=s.u.ecology_stats();
    for k in 0..100 {
        let j=sites[((k*2+1)*sites.len())/200];
        assert_eq!(s.u.cells[j].species,Species::Empty);
        let id=s.u.life_trial.as_ref().unwrap().records.len();
        // Exercise public one-cell paint semantics, zero stored water/minerals.
        s.u.paint((j/s.h) as i32,(j%s.h) as i32,1,Mite);
        let t=s.u.life_trial.as_ref().unwrap();
        assert_eq!(t.positions[j],Some(id));
        assert_eq!(t.records[id].birth,start);
        assert_eq!(s.u.cells[j].rb,0);
        println!("MITE_F0_PLACED id={id} x={} y={}",j/s.h,j%s.h);
        ids.push(id);
    }
    let after=s.u.ecology_stats();
    assert_eq!(after[25],before[25]); assert_eq!(after[26],before[26]+100);
    assert_eq!(ids.iter().copied().collect::<BTreeSet<_>>().len(),100);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    ids
}

fn inspect(s:&Scenario,founders:&BTreeSet<usize>,start:u32,day:usize)->usize {
    let t=s.u.life_trial.as_ref().unwrap();
    t.audit(&s.u);
    let mut yields=std::collections::BTreeMap::new();
    for &id in founders {yields.insert(id,0usize);}
    let mut f1=0; let mut f1_live=0;let mut f1_mature=0;let mut next_or_other=0;let mut arrivals=0;
    let mut f1_day=0;let mut f2=0;
    let mut all_broods=0;
    let mut plant_seeds=0; let mut germinated=0;
    for (id,v) in t.records.iter().enumerate() {
        if v.species==Mite && v.parent.is_some(){all_broods+=1;}
        if v.birth<=start || founders.contains(&id) {continue;}
        if v.species==Mite {
            if v.arrival {assert!(v.parent.is_none());arrivals+=1;continue;}
            if let Some(p)=v.parent {
                if let Some(count)=yields.get_mut(&p){
                    assert_eq!(t.records[p].species,Mite);
                    *count+=1;f1+=1; f1_live+=usize::from(v.living()); f1_mature+=usize::from(v.matured);
                    f1_day+=usize::from(v.finish.map_or(s.u.simulation_ticks,|end|end.0)-v.birth>=DAY_TICKS);
                } else {
                    next_or_other+=1;
                    f2+=usize::from(t.records[p].parent.is_some_and(|g| founders.contains(&g)));
                }
            }
        } else if v.species==Seed && v.parent.map_or(false,|p|t.records[p].species==Plant) {
            plant_seeds+=1;
            germinated+=usize::from(matches!(v.finish,Some((_,Outcome::Germinated))));
        }
    }
    let f0_live=founders.iter().filter(|&&p|t.records[p].living()).count();
    let f0_ticks:u64=founders.iter().map(|&p|u64::from(t.records[p].finish.map_or(s.u.simulation_ticks,|v|v.0)-start)).sum();
    let zero=yields.values().filter(|&&c|c==0).count();
    let edible_grass=s.u.cells.iter().filter(|c|c.species==Plant && c.ra>=46).count();
    let ledger=s.u.ecology_stats();
    let histogram=s.u.animal_birth_observation();
    // Entire 12-day window fits in the public 28-day ring; no immigrant or paint enters it.
    assert_eq!(histogram[0],0);
    assert_eq!(histogram[1..].chunks_exact(3).map(|r|r[1]).sum::<u32>(),all_broods);
    println!("MITE_F0_DAY d={day} f0=100 f0live={f0_live} f0ticks={f0_ticks} f0zero={zero} f1={f1} f1live={f1_live} f1mature={f1_mature} f1day={f1_day} f2={f2} all_broods={all_broods} mites={} other_broods={next_or_other} immigrants={arrivals} grass={} edible={edible_grass} grass_seeds={plant_seeds} germinated={germinated} predators={} fungi={} water={} mineral={}",s.count(Mite),s.count(Plant),s.count(Predator),s.count(Fungus),ledger[25],ledger[26]);
    if day==8 {
        assert_eq!(f0_live,0,"censored founders: lifetime not complete");
        for (id,n) in yields{
            let r=&t.records[id];
            let (end,cause)=r.finish.unwrap();
            println!("MITE_F0_PARENT id={id} direct={n} lived={} cause={cause:?}",end-start);
        }
    }
    f1
}

fn public_digest(u:&Universe)->String {
    digest(&(&u.cells,&u.temperatures,&u.birth,&u.winds,&u.burns,u.weather_checkpoint(),
        u.simulation_random_state(),u.shared_bed_checkpoint(),u.animal_birth_observation(),
        u.animal_death_observation(),u.grass_germination_observation()))
}

#[test]
#[ignore]
fn actual_founder_window_observation_is_neutral() {
    let (_,_,mut baseline)=load_world();let (_,_,mut traced)=load_world();
    Trial::start(&mut baseline.u,false);Trial::start(&mut traced.u,false);
    for ticks in [0,767,1536,4096] {
        let more=ticks-baseline.u.simulation_ticks;baseline.run(more);traced.run(more);
        assert_eq!(public_digest(&baseline.u),public_digest(&traced.u));
    }
    let a=tag_founders(&mut baseline);let b=tag_founders(&mut traced);assert_eq!(a,b);
    traced.u.habitat.mite_window_observer=Some(fauna::mite_window_observation::Screen::new(&traced.u,&b));
    assert_eq!(public_digest(&baseline.u),public_digest(&traced.u));
    for _ in 0..4 {
        baseline.run(1024);traced.run(1024);
        assert_eq!(public_digest(&baseline.u),public_digest(&traced.u));
        assert_eq!(baseline.u.life_trial,traced.u.life_trial);
        traced.u.life_trial.as_ref().unwrap().audit(&traced.u);
    }
    let rows=&traced.u.habitat.mite_window_observer.as_ref().unwrap().rows;
    assert!(!rows.is_empty());assert!(rows.iter().all(|r|r["outcome"]!="entered"));
    println!("MITE_WINDOW_NEUTRAL {} real_windows={}",public_digest(&traced.u),rows.len());
}
#[test]
#[ignore]
fn measure_real_founder_brood_windows() {
    let (environment,seed,mut s)=load_world();
    Trial::start(&mut s.u,false);let warm=s.u.ecology_stats()[25..=26].to_vec();
    for _ in 0..4{s.run(DAY_TICKS);assert_eq!(&s.u.ecology_stats()[25..=26],&warm[..]);s.u.life_trial.as_ref().unwrap().audit(&s.u);}
    let ids=tag_founders(&mut s);let start=s.u.simulation_ticks;
    assert!(!s.u.life_trial.as_ref().unwrap().no_expiry);
    println!("MITE_F0_START terrain={environment} seed={seed} tick={start} state={} ids={}",public_digest(&s.u),digest(&(&ids,&s.u.life_trial)));
    s.u.habitat.mite_window_observer=Some(fauna::mite_window_observation::Screen::new(&s.u,&ids));
    // Only now, after exact ordinary warmup and actual founder opening,
    // activate one predeclared real behavior. All arms used stock physics so far.
    let arm=env::var("MITE_F0_ARM").unwrap();
    match arm.as_str(){"control"=>(),"crown"=>s.u.habitat.f0_crown=true,"crown-wet"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;},_=>panic!("unknown arm")}
    let founders=ids.iter().copied().collect::<BTreeSet<_>>();
    let ledger=s.u.ecology_stats()[25..=26].to_vec();
    inspect(&s,&founders,start,0);
    let mut n=0;
    for day in 1..=8 {
        for _ in 0..4{s.run(DAY_TICKS/4);assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[..]);}
        n=inspect(&s,&founders,start,day);
    }
    let screen=s.u.habitat.mite_window_observer.as_ref().unwrap();
    assert!(screen.rows.iter().all(|r|r["outcome"]!="entered"));
    let actual_births=screen.rows.iter().filter(|r|r["outcome"]=="actual-birth").map(|r|r["actualBirth"]["child"].as_u64().unwrap()as usize).collect::<BTreeSet<_>>();
    let t=s.u.life_trial.as_ref().unwrap();
    let direct=t.records.iter().enumerate().filter(|(_,r)|r.species==Mite&&r.parent.is_some_and(|p|founders.contains(&p))).map(|(id,_)|id).collect::<BTreeSet<_>>();
    assert_eq!(actual_births,direct,"actual direct births differ from observed window births");
    assert_eq!(direct.len(),n);
    assert_eq!(screen.accounts.len(),100);
    let parents=ids.iter().map(|&id|{
       let r=&t.records[id];let (end,cause)=r.finish.unwrap();
       let account=&screen.accounts[&id];let endpoint=r.endpoint.expect("real terminal founder cell").1;
       let (actual,expected)=fauna::mite_window_observation::close_account(account,endpoint);
       let count=direct.iter().filter(|&&c|t.records[c].parent==Some(id)).count();
       assert_eq!(account.actual_births,count as u64);
       serde_json::json!({"id":id,"birth":r.birth,"end":end,"death":cause,"direct":count,"actualLifeAccount":account,"actualEndpointReserves":actual,"expectedFromRealTransactions":expected})
    }).collect::<Vec<_>>();
    println!("MITE_F0_RESULT arm={arm} terrain={environment} seed={seed} founders={} direct={n} pass10x={}",founders.len(),n>=1000);
    let out=serde_json::json!({"environment":environment,"seed":seed,"normalAge":true,"openingTick":start,"founders":parents,"direct":n,"actualWindowRows":screen.rows,"finalLedger":ledger,"arm":arm,"actualCrownReleases":screen.crown_releases,"actualWetTargetsSuppressedNotMeals":screen.wet_targets_suppressed});
    fs::write(env::var("MITE_F0_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
