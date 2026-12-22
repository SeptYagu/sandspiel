//! Native stock-only observations of real paid growth gates and geometry.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Wall,Water,Stone,Plant,Seed,Soil,Organic,Mite,Predator,Fungus,Wood,Steam,Cloud,Gas};
use std::{cell::RefCell,collections::BTreeMap,env,fs,path::PathBuf};
use serde::Serialize;
use serde_json::{json,Value};

#[derive(Clone,Copy)]
enum Start { Founder(u32), Meadow(u32) }
include!("grass_vapor_r65_fixtures.rs");

#[derive(Default,Serialize)]
struct Owner { count:u32, rooted_count:u32, initial_plant:bool, first_tick:u32, last_tick:u32 }
#[derive(Default,Serialize)]
struct Scout {
    attempt:u64, ordinary_success:u64, no_target:u64, no_air_tile:u64,
    sealed_beyond:u64, hidden_claim:u64, true_geometry:u64, eligible_rooted:u64,
    eligible_young:u64, eligible_mature:u64, eligible_old:u64,
    own_vapor_on_paid_gate:u64, own_vapor_true_geometry:u64, own_vapor_rooted:u64,
    exact_stage_gas:[u64;3], exact_day:BTreeMap<u32,u64>,
    owners:BTreeMap<usize,Owner>, samples:Vec<Value>,
}

thread_local! {
    static OBSERVE:RefCell<Option<Scout>>=RefCell::new(None);
}

pub(crate) fn stock_offer(u:&Universe,i:usize,target:Option<usize>,stage:&lifecycle::Stage,e:u8,w:u8,n:u8,light:u8,own_upper_vapor:bool) {
    OBSERVE.with(|s|{
        let mut gate=s.borrow_mut();
        let Some(g)=gate.as_mut()else{return;};
        g.attempt+=1;
        if own_upper_vapor {g.own_vapor_on_paid_gate+=1;}
        if target.is_some(){g.ordinary_success+=1;return;}
        g.no_target+=1;
        let h=u.height as usize;
        let y=i%h;
        if y==0 {g.no_air_tile+=1;return;}
        let at=i-1;let cloud=u.cells[at];
        let kind=match cloud.species{Steam=>0,Cloud=>1,Gas=>2,_=>{g.no_air_tile+=1;return;}};
        if y<2 || u.cells[i-2].species!=Empty {g.sealed_beyond+=1;return;}
        let dst=i-2;
        if [i,at,dst].iter().any(|&j|u.shared_bed.vapor_scout_claim(j)){g.hidden_claim+=1;return;}
        g.true_geometry+=1;
        let rooted=u.rooted_plants.get(i).copied().unwrap_or(false);
        if rooted {g.eligible_rooted+=1;}
        if own_upper_vapor {
            assert_eq!(cloud.species,Steam);
            g.own_vapor_true_geometry+=1;
            if rooted {g.own_vapor_rooted+=1;}
        }
        match stage {
            lifecycle::Stage::Young=>g.eligible_young+=1,
            lifecycle::Stage::Mature=>g.eligible_mature+=1,
            lifecycle::Stage::Old=>g.eligible_old+=1,
            lifecycle::Stage::Expired=>panic!("expired plant after stock branch gate"),
        }
        g.exact_stage_gas[kind]+=1;
        *g.exact_day.entry(u.simulation_ticks/DAY_TICKS).or_default()+=1;
        let trial=u.life_trial.as_ref().expect("ordinary native identity fixture required");
        let id=trial.positions[i].expect("branch parent identity missing");
        let tr=&trial.records[id];
        assert_eq!(tr.species,Plant);
        assert!(tr.finish.is_none());
        let t=u.simulation_ticks;
        let row=g.owners.entry(id).or_insert_with(||Owner{count:0,rooted_count:0,initial_plant:tr.parent.is_none()&&!tr.arrival,first_tick:t,last_tick:t});
        row.count+=1;row.rooted_count+=u32::from(rooted);row.last_tick=t;
        if g.samples.len()<40 {
            g.samples.push(json!({"tick":t,"index":i,"owner":id,"x":i/h,"y":y,"rooted":rooted,
                "energy":e,"water":w,"reserve_n":n,"light":light,"gas":[cloud.species as u8,cloud.ra,cloud.rb,cloud.clock],
                "current_parent_vent":own_upper_vapor,"gas_heat":u.temperatures[at],"empty_heat":u.temperatures[dst],"parent_heat":u.temperatures[i],
                "below":if y+1<h{Some(u.cells[i+1].species as u8)}else{None}}));
        }
    });
}

fn state(s:&Scenario,filename:PathBuf){
    let mut out=Vec::<u8>::with_capacity(8*s.w*s.h);
    for c in &s.u.cells{out.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);}
    for &v in &s.u.temperatures{out.extend_from_slice(&v.to_le_bytes());}
    for &v in &s.u.birth{out.extend_from_slice(&v.to_le_bytes());}
    out.extend(serde_json::to_vec(&json!({"clock":s.u.simulation_ticks(),"rng":s.u.simulation_random_state(),
         "weather":s.u.weather_checkpoint(),"bank":s.u.shared_bed_checkpoint(),"stats":s.u.ecology_stats(),
         "model_water":s.u.ecology_water_ledger(),"life":s.u.life_trial.as_ref().unwrap(),
         "grass":s.u.grass_germination_observation(),"grass_births": s.u.grass_seed_birth_observation(),
         "animal_births":s.u.animal_birth_observation(),"animal_deaths":s.u.animal_death_observation()})).unwrap());
    fs::write(filename,out).unwrap();
}

#[test]
#[ignore]
fn grass_r65_stock_scout(){
    let label=env::var("FATE_CASE").unwrap();
    let arm=env::var("SCOUT_ARM").unwrap();
    assert!(matches!(arm.as_str(),"off"|"on"));
    println!("R65_HEADER {} {}",label,arm);
    let (mut s,beg)=if label.starts_with("f0-") {
        controlled(label[3..].parse::<u32>().unwrap())
    }else{
        let size=label[1..4].parse::<usize>().unwrap();
        meadow(PathBuf::from(env::var("FATE_FIXTURE").unwrap()),size)
    };
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_generous_ecology&&s.u.test_root_contiguous_reach);
    let day0=s.u.simulation_ticks;
    assert_eq!(match beg {Start::Founder(k)|Start::Meadow(k)=>k},day0);
    OBSERVE.with(|s|*s.borrow_mut()=if arm=="on"{Some(Scout::default())}else{None});
    let dir=PathBuf::from(env::var("SCOUT_STATE_DIR").unwrap());
    fs::create_dir_all(&dir).unwrap();
    let opening=s.u.ecology_stats();
    let days=14;
    for day in 0..=days{
        if day>0{for _ in 0..DAY_TICKS{s.u.tick();}}
        assert_eq!(s.u.simulation_ticks,day0+day*DAY_TICKS);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let current=s.u.ecology_stats();
        assert_eq!(&current[25..=26],&opening[25..=26]);
        assert_eq!(s.u.ecology_water_ledger().iter().sum::<u32>(),current[25]);
        state(&s,dir.join(format!("day-{day:02}.raw")));
        println!("R65_STOCK_DAY {}",json!([day,s.u.simulation_ticks,current[25],current[26],current[Plant as usize],current[Seed as usize]]));
    }
    let initial = match beg {Start::Founder(_)=>100,Start::Meadow(_)=>0};
    let receipts=OBSERVE.with(|s|s.borrow_mut().take());
    assert_eq!(receipts.is_some(),arm=="on");
    let owner_count=receipts.as_ref().map_or(0,|g|g.owners.len());
    if let Some(g)=&receipts{
        assert_eq!(g.attempt,g.ordinary_success+g.no_target);
        assert_eq!(g.no_target,g.no_air_tile+g.sealed_beyond+g.hidden_claim+g.true_geometry);
        assert_eq!(g.true_geometry,g.eligible_young+g.eligible_mature+g.eligible_old);
        assert!(g.own_vapor_rooted<=g.eligible_rooted);
        assert!(g.own_vapor_true_geometry<=g.true_geometry&&g.own_vapor_true_geometry<=g.own_vapor_on_paid_gate);
        assert_eq!(g.true_geometry,g.exact_stage_gas.iter().sum::<u64>());
        assert_eq!(g.true_geometry,g.owners.values().map(|o|o.count as u64).sum::<u64>());
    }
    println!("R65_STOCK_SCOUT {}",json!({"label":label,"arm":arm,"day0":day0,"days":days,"initial_founders":initial,
      "eligible_owner_count":owner_count,"observed":receipts}));
}
