//! R81 exact physical soil contact and already successful bite observer; no treatment.
use super::*;
use super::super::{soil,climate};
use serde_json::{json,Value};
use std::cell::RefCell;
use std::{env,fs,path::PathBuf};

const DAY:u32=climate::DAY_TICKS;
thread_local!{static MEALS:RefCell<[u64;4]>=RefCell::new([0;4]);}
pub(crate) fn standard_meal(mite:Species,edible:Species) {
    if mite!=Species::Mite{return;}
    let k=match edible {Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,_=>3};
    MEALS.with(|m|m.borrow_mut()[k]+=1);
}
fn food_totals()->[u64;4] {MEALS.with(|m|*m.borrow())}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{"f0-spring"=>(3401052631,1,false),_=>panic!("unexpected founding case")};
        let mut s=Scenario::new(301,17);let y=9;
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.soil(0,y+1,301,16,4,soil::INITIAL_FERTILITY);
        for x in 0..301{s.set(x,16,Wall);}
        for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
        if web {
            for patch in 0..10{
                let x=3+30*patch;s.set(x,y,Wood);
                s.set_with(x+6,y,Organic,botany::pack(2,4),0);
                s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
            }
            for x in [35,185]{s.set(x,y-1,Predator);}
        }
        s.u.restore_simulation_ticks(season*DAY);Trial::start(&mut s.u,false);
        for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let dir=PathBuf::from(env::var("R81_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"].as_str(),Some(label));
        let n=m["size"].as_u64().unwrap() as usize;
        let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
        assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
        use sha2::{Digest,Sha256};
        assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
        assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
        let mut s=Scenario::new(n,n);
        for (i,c) in raw.chunks_exact(4).enumerate(){
            let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown pinned opening material")};
            s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
            s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
        }
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
        s.u.restore_simulation_ticks((m["absoluteDay"].as_u64().unwrap() as u32)*DAY);
        let stats=s.u.ecology_stats();
        assert_eq!((stats[25],stats[26],stats[Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
        Trial::start(&mut s.u,false);
        (s,false)
    }
}
fn keyed(s:&Scenario)->String {
    use sha2::{Digest,Sha256};
    let u=&s.u;
    let b=serde_json::to_vec(&json!({"cells":u.cells,"temps":u.temperatures,"birth":u.birth,
       "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
       "bed":u.shared_bed_checkpoint(),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}

#[test]
#[ignore]
fn r81_true_tiny_soil_bite_order(){
    use sha2::{Digest,Sha256};
    let case=env::var("R81_CASE").unwrap();let mode=env::var("R81_MODE").unwrap();
    assert!(matches!(mode.as_str(),"off"|"on"));
    let (mut s,controlled)=open(&case);
    let start=s.u.simulation_ticks;let initial=keyed(&s);
    let mut checkpoints=Vec::new();
    let old=s.u.ecology_stats();
    s.u.test_grains.enabled=true;
    s.u.test_grains.compact_terminal=true;
    s.u.test_grains.observe_tiny_soil=mode=="on";
    MEALS.with(|m|*m.borrow_mut()=[0;4]);
    for day in 0..=18u32{
        if day>0{s.run(DAY);}
        let u=&s.u;
        let wq=crate::lifetime::seed_grains_r70::stock_plus_small(u);
        assert_eq!(wq,(u64::from(old[25]),4*u64::from(old[26])));
        u.life_trial.as_ref().unwrap().audit(u);
        assert_eq!(u.simulation_ticks,start+day*DAY);
        let small=crate::lifetime::seed_grains_r70::physical_key(u);
        let date=serde_json::to_vec(&small).unwrap();
        checkpoints.push(json!({"day":day,"clock":u.simulation_ticks,
           "whole":keyed(&s),"quarterBodies":format!("{:x}",Sha256::digest(&date)),
           "meals":food_totals(),"budget":wq}));
    }
    let body=crate::lifetime::seed_grains_r70::tiny_soil_logs(&s.u);
    let raw=serde_json::to_vec(&body).unwrap();
    fs::write(PathBuf::from(env::var("R81_TRACE").unwrap()),&raw).unwrap();
    println!("R81_WORLD {}",json!({"case":case,"mode":mode,"initial":initial,"founders":if controlled{100}else{0},
        "initialWholeWN":[old[25],old[26]],"checkpoints":checkpoints,
        "traceSha":format!("{:x}",Sha256::digest(&raw))}));
}
