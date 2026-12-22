use crate::{botany,lifecycle,scenarios::Scenario,Species,Universe};
use serde_json::json;
use sha2::{Digest,Sha256};
use std::cell::{Cell,RefCell};
use std::time::Instant;
thread_local! {
    static OLD:Cell<bool>=Cell::new(false);
    static LOG:RefCell<Option<[u64;5]>>=RefCell::new(None);
}
pub(super) fn use_original_path()->bool {OLD.with(Cell::get)}
pub(super) fn note_path(before:usize,after:usize,indexed:bool,dense:bool) {
    LOG.with(|c|if let Some(v)=c.borrow_mut().as_mut() {
        v[0]+=before as u64;v[1]+=after as u64;v[2]+=u64::from(indexed);
        v[3]+=u64::from(dense);v[4]+=1;
    });
}
fn mark_old(value:bool) {OLD.with(|c|c.set(value));}
fn build(size:usize,pattern:&str,seed:u32)->Scenario {
    use Species::*;
    let mut a=Scenario::new(size,size);
    a.u.seed_initial_simulation(seed);
    a.u.restore_simulation_ticks(3*crate::climate::DAY_TICKS);
    if pattern=="empty" {return a;}
    let y=size-11;
    a.soil(0,y+2,size,size-1,4,4);
    for x in 0..size {a.set(x,size-1,Wall);}
    if pattern!="empty" {for j in (3..size-3).step_by(5) {
        a.set_with(j,y+1,Plant,55,botany::pack(2,1));
        if j%3==0 {a.set_with(j,y,Seed,30,botany::pack(1,0));}
        if j%17==0 {a.set_with(j+1,y+1,Organic,botany::pack(2,4),0);}
    }
    }
    let mut add=|x:usize,y:usize,s:Species| {
        a.set_with(x,y,s,94,botany::pack(2,4));
        let i=a.idx(x,y);a.u.birth[i]=lifecycle::stamp(0);
        a.set_with(x+1,y,Species::Fungus,52,botany::pack(2,4));
        a.set_with(x,y+1,Species::Soil,4,4);
    };
    if pattern=="sparse" {
        for k in 0..16 {
            let x=3+11*k;let y=5+((k*21)%(size-40));
            add(x,y,if k%5==0{Predator}else{Mite});
            if k%5==0{add(x+3,y,Mite);}
        }
    }else if pattern=="dense"{
        for k in 0..220 {
            add(3+5*(k%70),6+7*(k/70),if k%17==0{Predator}else{Mite});
        }
    }else{assert_eq!(pattern,"empty");}
    a
}
fn same(a:&Universe,b:&Universe) {
    assert_eq!(a.simulation_ticks(),b.simulation_ticks());
    assert_eq!(a.generation,b.generation);
    assert_eq!(a.thermal_tick,b.thermal_tick);
    assert!(a.cells==b.cells,"cell material/energy/clock mismatch");
    assert!(a.birth==b.birth,"original birth/checkpoint mismatch");
    assert!(a.temperatures==b.temperatures,"temperature mismatch");
    assert!(a.winds==b.winds&&a.burns==b.burns,"fluid swizzle mismatch");
    assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
    assert_eq!(a.simulation_random_state(),b.simulation_random_state());
    assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint());
    assert_eq!(a.grass_seed_birth_observation(),b.grass_seed_birth_observation());
    assert_eq!(a.grass_germination_observation(),b.grass_germination_observation());
    assert_eq!(a.animal_birth_observation(),b.animal_birth_observation());
    assert_eq!(a.animal_death_observation(),b.animal_death_observation());
    assert_eq!(a.ecology_stats(),b.ecology_stats());
}
fn count() -> [u64;5] {
    LOG.with(|c|c.replace(None).expect("real path count"))
}
fn run_proof(size:usize,p:&str,seed:u32)->serde_json::Value {
    let mut a=build(size,p,seed);let mut b=build(size,p,seed);same(&a.u,&b.u);
    let mut old=[0u64;5];let mut new=[0u64;5];
    for t in 1..=1200 {
        // Wake/touch equivalents: existing hot/cold and ordinary water
        // brush paths operate identically without retaining a stale index.
        if t==611 {
            for sc in [&mut a,&mut b] {sc.u.paint(61,20,3,Species::Water);}
        }
        for (s,force,acc) in [(&mut a,true,&mut old),(&mut b,false,&mut new)] {
            mark_old(force);LOG.with(|c|c.replace(Some([0;5])));
            s.u.tick();
            for (x,y) in acc.iter_mut().zip(count().iter()){*x+=*y;}
        }
        same(&a.u,&b.u);
    }
    mark_old(false);
    assert_eq!(old[0],old[1]);
    assert_eq!(old[0],new[0]);
    assert_eq!(old[4],new[4]);
    if p=="sparse" {assert!(new[2]>0&&new[1]<new[0]);}
    if p=="dense" {assert!(new[3]>0);}
    if p=="empty" {assert_eq!([new[2],new[3]],[0,0]);}
    let state=json!({"weather":b.u.weather_checkpoint(),"rng":b.u.simulation_random_state(),
       "cells":b.u.cells,"temperatures":b.u.temperatures,"birth":b.u.birth,"winds":b.u.winds,"burns":b.u.burns,
       "bed":b.u.shared_bed_checkpoint(),"births":b.u.animal_birth_observation(),"deaths":b.u.animal_death_observation()});
    let hash=format!("{:x}",Sha256::digest(serde_json::to_vec(&state).unwrap()));
    json!({"size":size,"pattern":p,"seed":seed,"stepDiffs":0,"ticks":1200,"baseline":old,"candidate":new,"stateSha256":hash})
}
fn timing(size:usize,p:&str,seed:u32,steps:u32,original:bool)->u64 {
    let mut a=build(size,p,seed);
    mark_old(original);
    // Warm complete native ticks on the same real workload, without
    // equality/hash, DTO encoding, dispatch observers or build time.
    for _ in 0..96 {a.u.tick();}
    let t=Instant::now();
    for _ in 0..steps {a.u.tick();}
    let n=t.elapsed().as_nanos() as u64;
    std::hint::black_box(&a.u.cells);
    std::hint::black_box(a.u.simulation_random_state());
    mark_old(false);
    n
}
#[test]
fn r101_sparse_actual_dispatch_is_identical_and_measured() {
    let specs=[(300,"sparse",202619),(450,"sparse",617195),(450,"dense",910971),(300,"empty",64211)];
    let values:Vec<_>=specs.iter().map(|&(size,p,r)|run_proof(size,p,r)).collect();
    let timing:Vec<_>=specs.iter().map(|&(size,p,r)|{
        let mut periods=Vec::new();
        for j in 0..9 {
            let seed=r+j as u32;
            let [a,b]=if j%2==0{[timing(size,p,seed,400,true),timing(size,p,seed,400,false)]}
                else{let b=timing(size,p,seed,400,false);let a=timing(size,p,seed,400,true);[a,b]};
            periods.push([a,b]);
        }
        json!({"size":size,"pattern":p,"pairsNs":periods,"ticksEach":400})
    }).collect();
    println!("R101_NATIVE {}",json!({"actualParity":values,"linuxSoftwareTiming":timing,
       "noUserDevice":true,"notWasmBrowserTpsOrRealHardwareAcceptance":true}));
}

