//! Test-only scope; one paid structural consequence, not a native ecology panel.
use super::{Outcome,Trial};
use crate::{botany,climate,lifecycle,scenarios::Scenario,species,SandApi,Species};
use Species::{Empty,Fire,Fungus,Gas,Lava,Organic,Plant,Seed,Soil,TreeSeed,Wall};
use std::cell::Cell;
thread_local! { static ARM:Cell<bool>=Cell::new(false); }
pub(crate) fn armed()->bool{ARM.with(Cell::get)}
fn set_armed(on:bool){ARM.with(|v|v.set(on));}
fn ledger(s:&Scenario)->[u32;2]{
    let a=s.u.ecology_stats();[a[25],a[26]]
}
fn litter(s:&mut Scenario,x:usize,y:usize){
    let i=s.idx(x,y);let c=s.u.cells[i];
    assert_eq!(c.species,Organic);
    species::update_organic(c,SandApi{universe:&mut s.u,x:x as i32,y:y as i32});
}
fn ecology(s:&mut Scenario,x:usize,y:usize){
    s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(1);
    s.u.marks.clear();
    botany::step_cell(&mut s.u,x,y,64);
}
fn fixture(case:&str)->Scenario{
    set_armed(false);
    let mut s=Scenario::new(9,10);
    s.u.seed_initial_simulation(7719887);
    // A real seed normally germinates onto moist Organic; gas above is not
    // burial and allows the ordinary branch preference to reach the side.
    s.set(4,1,Gas);
    s.set_with(4,2,if case=="tree" {TreeSeed}else{Seed},30,botany::pack(1,1));
    s.set_with(4,3,Organic,botany::pack(3,6),0);
    if case=="fungus" {s.set_with(4,4,Fungus,32,botany::pack(1,1));}
    else {s.set_with(4,4,Organic,botany::pack(2,3),0);}
    s.set(4,5,Wall);
    s.soil(3,3,4,6,4,6);
    s.set(3,6,Wall);
    s.set(5,2,Wall); // no competing side location in this controlled guard
    s.u.temperatures.fill(18);
    Trial::start(&mut s.u,false);
    let at=s.idx(4,2);
    let seed=s.u.life_trial.as_ref().unwrap().positions[at].unwrap();
    let pre=ledger(&s);
    if case!="tree" {
        for _ in 0..64{
            ecology(&mut s,4,2);
            if s.u.cells[at].species==Plant{break;}
        }
        assert_eq!(s.u.cells[at].species,Plant,"ordinary moist Organic seed");
        let t=s.u.life_trial.as_ref().unwrap();
        let real=t.positions[at].unwrap();
        assert_ne!(real,seed);
        assert_eq!(t.records[real].parent,Some(seed));
        assert!(s.u.birth[at]!=0);
        assert_eq!(ledger(&s),pre);
        botany::transport(&mut s.u);
        assert!(s.u.rooted_plants[at]);
    } else {
        lifecycle::born(&mut s.u,at);
    }
    match case {
        "dry_bank"=>s.set_with(3,3,Soil,6,0),
        "dry_bed"=>s.set_with(4,3,Organic,botany::pack(0,5),0),
        "unsupported_bank"=>s.set(3,5,Empty),
        "occupied_shoot"=>s.set(3,2,Wall),
        "frozen_bank"=>{let i=s.idx(3,3);s.u.temperatures[i]=-3;},
        "heat"=>s.u.temperatures[at]=56,
        "mature"=>s.u.simulation_ticks+=climate::DAY_TICKS/2+8,
        "fire"=>s.set(4,1,Fire),
        "lava"=>s.set(4,1,Lava),
        "banked"=>{
            // Exact ordinary saved slot encoding, synthetic guard only.
            let bits=u32::from_le_bytes([Seed as u8,30,botany::pack(1,1),0]);
            let stamp=lifecycle::stamp(s.u.simulation_ticks);
            assert!(s.u.restore_shared_bed_checkpoint(vec![at as u32,bits,(stamp as u32)<<16|18]));
        },
        "valid"|"fungus"|"tree"=>{},
        _=>panic!("unexpected case {}",case),
    }
    if case!="fungus" {s.set(4,5,Empty);} // identical fixture disturbance
    s
}
fn first_loss(s:&mut Scenario,on:bool,case:&str){
    set_armed(on);
    if case!="fungus" {
        litter(s,4,4);
        assert_eq!(s.u.cells[s.idx(4,4)].species,Empty);
        assert_eq!(s.u.cells[s.idx(4,5)].species,Organic);
    }
    litter(s,4,3);
}
#[test]
fn grass_bank_footing_2120_guard(){
    let mut stock=fixture("valid");
    let mut candidate=fixture("valid");
    let (tip,bed,new_root)=(stock.idx(4,2),stock.idx(4,3),stock.idx(3,2));
    let before=ledger(&stock);
    let rng=stock.u.simulation_random_state();
    let oldbed=stock.u.cells[bed];
    let origin=stock.u.birth[tip];
    let mother=stock.u.life_trial.as_ref().unwrap().positions[tip].unwrap();
    assert_eq!(candidate.u.simulation_random_state(),rng);
    first_loss(&mut stock,false,"valid");
    first_loss(&mut candidate,true,"valid");
    assert_eq!(stock.u.cells[bed].species,Empty);
    assert_eq!(candidate.u.cells[bed],oldbed);
    assert_eq!(candidate.u.cells[bed+1].species,Empty);
    assert_eq!(stock.u.simulation_random_state(),rng);
    assert_eq!(candidate.u.simulation_random_state(),rng);
    botany::transport(&mut stock.u);
    botany::transport(&mut candidate.u);
    let st=stock.u.life_trial.as_ref().unwrap();
    assert!(matches!(st.records[mother].finish,Some((_,Outcome::Detached))));
    assert_eq!(stock.u.cells[tip].species,Organic);
    assert!(candidate.u.rooted_plants[tip]);
    assert_eq!(candidate.u.life_trial.as_ref().unwrap().positions[tip],Some(mother));
    assert_eq!(ledger(&stock),before);assert_eq!(ledger(&candidate),before);

    // The candidate must live to invest its ordinary sweat/resource budget
    // in an actual new rooted tissue cell, not just wait out disappearance.
    let mut committed=None;
    for _ in 0..128{
        let mother0=candidate.u.cells[tip];
        ecology(&mut candidate,4,2);
        if candidate.u.cells[new_root].species==Plant{
            committed=Some(mother0);
            break;
        }
    }
    let paid=committed.expect("must establish actual new same-owner bank-bound tissue");
    let index=candidate.idx(3,3);
    let mineral=candidate.u.cells[index].ra;
    let prior_n=botany::nutrient(paid.rb);
    assert_eq!(botany::nutrient(candidate.u.cells[tip].rb)+1,prior_n);
    assert_eq!(candidate.u.life_trial.as_ref().unwrap().positions[new_root],Some(mother));
    assert_eq!(candidate.u.birth[new_root],origin);
    assert_eq!(candidate.u.cells[new_root].ra,30);
    // When real tissue occupies the landing spot, ordinary falling resumes.
    litter(&mut candidate,4,3);
    assert_eq!(candidate.u.cells[bed].species,Empty);
    assert_eq!(candidate.u.cells[bed+1].species,Organic);
    botany::transport(&mut candidate.u);
    assert!(candidate.u.rooted_plants[tip]&&candidate.u.rooted_plants[new_root]);
    assert!(candidate.u.cells[index].ra<mineral,"real bank mineral reached the new root");
    assert_eq!(candidate.u.cells[tip].species,Plant);
    assert_eq!(ledger(&candidate),before);
    println!("GRASS_FOOTING_GUARD paid_real_seed_same_id_then_stock_branch_then_litter_falls_and_true_soil_uptake");

    for case in ["dry_bank","dry_bed","unsupported_bank","occupied_shoot","frozen_bank",
        "heat","mature","fire","lava","banked","fungus","tree"] {
        let mut stock=fixture(case);
        let mut c=fixture(case);
        let b=ledger(&stock);
        let direct=stock.idx(4,3);
        let old=stock.u.cells[direct+1].species;
        first_loss(&mut stock,false,case); first_loss(&mut c,true,case);
        assert_eq!(stock.u.cells[direct].species,if case=="fungus"{old}else{Empty}, "{case}");
        assert_eq!(stock.u.cells,c.u.cells,"{case}");
        assert_eq!(stock.u.birth,c.u.birth,"{case}");
        assert_eq!(stock.u.temperatures,c.u.temperatures,"{case}");
        assert_eq!(stock.u.simulation_random_state(),c.u.simulation_random_state(),"{case}");
        assert_eq!(stock.u.shared_bed_checkpoint(),c.u.shared_bed_checkpoint(),"{case}");
        assert_eq!(ledger(&stock),b);
        assert_eq!(ledger(&c),b);
        println!("GRASS_FOOTING_NEGATIVE {} exact_stock",case);
    }
    set_armed(false);
}
