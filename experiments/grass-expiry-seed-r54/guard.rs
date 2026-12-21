// Native exact expiry receipt; projected opportunities stay separate from births.
use super::{botany,lifecycle,Outcome,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Fire,Organic,Plant,Seed,Soil,Stone,Wall};
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default)]
struct Audit{
    on:bool,t0:u32,expired_parts:u64,eligible_parts:u64,meals:[u64;6],
    original_material:[u64;2],pending:BTreeMap<usize,Opening>,born:BTreeMap<usize,Receipt>,
}
#[derive(Clone,Copy)]
struct Opening{parent:usize,tick:u32,stack:usize,cell:Cell,temp:i16,all_same_owner:bool}
struct Receipt{before:Opening,where_:usize,seed:usize}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub fn configure(on:bool,t0:u32){A.with(|a|*a.borrow_mut()=Audit{on,t0,..Default::default()});}
pub fn enabled()->bool{A.with(|a|a.borrow().on)}
pub fn observe_expiry(u:&Universe,i:usize,bed:Option<(usize,usize)>){
    let Some(t)=&u.life_trial else {return;};
    A.with(|a|{
        let mut q=a.borrow_mut();
        q.expired_parts+=1;
        let Some((k,span))=bed else {return;};
        assert_eq!(k,i+span);
        assert!(span>=2&&span<=6&&u.rooted_plants[i]);
        assert!(matches!(u.cells[k].species,Soil|Organic));
        assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Expired));
        let parent=t.positions[i].expect("ordinary expired tissue owner");
        assert_eq!(t.records[parent].species,Plant);
        let cell=u.cells[i];
        q.eligible_parts+=1;
        if q.on {
            let all_same_owner=(i+1..k).all(|j|t.positions[j]==Some(parent));
            let rec=Opening{parent,tick:u.simulation_ticks,stack:span,cell,temp:u.temperatures[i],all_same_owner};
            assert!(q.pending.insert(i,rec).is_none());
        }
    });
}
pub fn commit(u:&Universe,i:usize){
    let Some(t)=&u.life_trial else {return;};
    A.with(|a|{
        let mut q=a.borrow_mut();
        assert!(q.on);
        let before=q.pending.remove(&i).expect("unpaid expiry conversion");
        assert_eq!(before.tick,u.simulation_ticks);
        let seed=t.positions[i].unwrap();
        assert_eq!((t.records[seed].species,t.records[seed].parent,t.records[seed].birth),(Seed,Some(before.parent),before.tick));
        assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb,u.temperatures[i]),
            (Seed,before.cell.ra.min(30),before.cell.rb,before.temp));
        assert_eq!(u.birth[i],lifecycle::stamp(before.tick));
        q.original_material[0]+=botany::water(before.cell.rb)as u64;
        q.original_material[1]+=1+botany::nutrient(before.cell.rb)as u64;
        assert!(q.born.insert(seed,Receipt{before,where_:i,seed}).is_none());
    });
}
pub fn bite(s:Species){
    use self::Species::{Fungus,TreeLeaf,TreeSeed};
    let k=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    A.with(|a|a.borrow_mut().meals[k]+=1);
}
pub fn meal_types()->[u64;6]{A.with(|a|a.borrow().meals)}
pub fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    A.with(|a|{
        let q=a.borrow();
        assert!(q.pending.is_empty());
        let same=q.born.values().filter(|r|r.before.all_same_owner).count();
        println!("EXPIRY_TOTAL {}",json!({"enabled":q.on,"start":q.t0,"end":u.simulation_ticks,
           "expired":q.expired_parts,"eligible":q.eligible_parts,"commits":q.born.len(),"same_owner":same,
           "water":q.original_material[0],"mineral":q.original_material[1]}));
        for r in q.born.values(){
            let b=r.before;let prev=&t.records[b.parent];let sd=&t.records[r.seed];
            assert_eq!(sd.species,Seed);assert_eq!(sd.birth,b.tick);assert_eq!(sd.parent,Some(b.parent));
            println!("EXPIRY_SEED {}",json!({"id":r.seed,"parent":b.parent,"at":r.where_,"tick":b.tick,
                "soil_span":b.stack,"same_owner":b.all_same_owner,"water":botany::water(b.cell.rb),
                "mineral":1+botany::nutrient(b.cell.rb),"normal_parent_birth":prev.birth,"normal_parent_end":prev.finish}));
        }
    });
}

const X:usize=4;
const TOP:usize=4;
const BASE:usize=6;
fn fixture(on:bool,negative:u8)->(Scenario,usize,u32,u32){
    let mut s=Scenario::new(9,10);
    let start=DAY_TICKS;
    s.u.restore_simulation_ticks(start);
    s.u.seed_initial_simulation(7419);
    s.u.test_generous_ecology=true;
    let only=negative==8;
    let foot=if only{TOP}else{BASE};
    let anchor=s.idx(X,foot);
    s.set_with(X,foot,Plant,57,botany::pack(2,3));
    s.set_with(X,foot+1,if negative==4{Stone}else{Soil},4,3);
    if negative==2{s.set(X,TOP-1,Wall);}
    if negative==10{s.set_with(X,TOP,Plant,58,botany::pack(2,3));}
    if negative==5{s.set(X-1,TOP,Fire);}
    Trial::start(&mut s.u,negative==9);
    lifecycle::born(&mut s.u,anchor);
    for y in TOP..foot {
        let at=s.idx(X,y);
        if !(negative==10&&y==TOP){super::grow(&mut s.u,anchor,at,Plant,false);}
        s.set_with(X,y,Plant,58,botany::pack(2,3));
        lifecycle::born(&mut s.u,at);
    }
    s.u.temperatures.fill(21);
    let i=s.idx(X,TOP);
    if negative==6{s.u.temperatures[i]=0;}
    if negative==7{s.u.birth[i+1]+=1;}
    let limit=start+lifecycle::assigned_limit_ticks(Plant,start);
    let tick=if negative==3{limit-8}else{limit};
    s.u.simulation_ticks=tick;
    botany::transport(&mut s.u);
    if negative==1{s.u.cells[i].ra=6;}
    configure(on,tick);
    (s,i,tick,start)
}
fn expire(s:&mut Scenario){
    for y in TOP..=BASE {botany::step_cell(&mut s.u,X,y,80);}
}
#[test]
fn grass_expiry_seed_r54_guard(){
    let (mut off,i,tick,start)=fixture(false,0);
    let (mut on,j,act,start1)=fixture(true,0);
    assert_eq!((j,act,start1),(i,tick,start));
    let prev=off.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    let before=off.u.cells[i];
    let ledger=off.u.ecology_stats();
    let rng=off.u.simulation_random_state();
    let obs_before=off.u.grass_seed_birth_observation();
    let germ_before=off.u.grass_germination_observation();
    let ordinary=off.u.rooted_plants[i];
    assert!(ordinary);
    configure(false,tick);
    expire(&mut off);
    assert_eq!(off.u.cells[i].species,Organic);
    assert_eq!(off.u.life_trial.as_ref().unwrap().records[prev].finish,Some((tick,Outcome::Expired)));
    assert_eq!(A.with(|a|a.borrow().eligible_parts),1);
    configure(true,tick);
    expire(&mut on);
    let t=on.u.life_trial.as_ref().unwrap();
    let new=t.positions[i].unwrap();
    assert_eq!(on.u.cells[i].species,Seed);
    assert_eq!(on.u.cells[i].rb,before.rb);
    assert_eq!(t.records[new].parent,Some(prev));
    assert_eq!(t.records[prev].finish,Some((tick,Outcome::Expired)));
    assert_eq!(&on.u.cells[i+1..=i+3],&off.u.cells[i+1..=i+3]);
    assert_eq!(&on.u.ecology_stats()[25..=26],&ledger[25..=26]);
    assert_eq!(&off.u.ecology_stats()[25..=26],&ledger[25..=26]);
    assert_eq!(rng,on.u.simulation_random_state());
    assert_eq!(rng,off.u.simulation_random_state());
    t.audit(&on.u);
    assert_eq!(A.with(|a|a.borrow().born.len()),1);
    assert_eq!(off.u.grass_seed_birth_observation(),obs_before);
    let mut audit=obs_before.clone();
    let k=audit.len()-2;audit[k]+=1;
    assert_eq!(on.u.grass_seed_birth_observation(),audit);
    assert_eq!(on.u.grass_germination_observation(),germ_before);
    assert_eq!(off.u.grass_germination_observation(),germ_before);
    for n in 1..=9 {
        let (mut a,_,_,_)=fixture(false,n);expire(&mut a);
        let (mut b,_,_,_)=fixture(true,n);expire(&mut b);
        assert_eq!(a.u.cells,b.u.cells,"negative cells {n}");
        assert_eq!(a.u.birth,b.u.birth,"negative age {n}");
        assert_eq!(a.u.temperatures,b.u.temperatures,"negative heat {n}");
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"negative RNG {n}");
        assert_eq!(a.u.grass_seed_birth_observation(),b.u.grass_seed_birth_observation());
        assert_eq!(A.with(|q|q.borrow().born.len()),0,"negative commits {n}");
    }
    // The real tracker must detect indistinguishable same-stamp neighbors with
    // different owners; ordinary production has no persistent owner field.
    let (mut joining,_,_,_)=fixture(true,10);
    expire(&mut joining);
    A.with(|a|{
        let q=a.borrow();assert_eq!(q.born.len(),1);
        assert!(!q.born.values().next().unwrap().before.all_same_owner);
    });
    println!("EXPIRY_GUARD {}",json!({"positive":1,"negatives":9,"real_normal_expiry_same_tick":true,
       "same_owner":true,"false_same_stamp_detected":true,"seed_observer_exact":true,"stock_stem_unchanged":true,"water_mineral_rng_exact":true}));
}
