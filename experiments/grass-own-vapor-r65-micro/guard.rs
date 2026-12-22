//! Real native mechanical guard; no treatment default or release.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species};
use self::Species::{Empty,Wall,Water,Ice,Steam,Soil,Plant,Seed};
use std::cell::Cell as Gate;
use serde_json::json;

thread_local! {
    static GATE:Gate<bool>=Gate::new(false);
}
pub(crate) fn enabled()->bool { GATE.with(|g|g.get()) }
fn chosen(value:bool){ GATE.with(|g|g.set(value)); }

#[derive(Clone,Copy)]
enum Scene{Open,Side,Sealed,Liquid,Ice,Ambient,NoN,LowE,Heat,Mature,BankSource,BankOutlet}

fn fixture(seed:u32,mode:Scene)->Scenario {
    let mut s=Scenario::new(5,8);
    let i=s.idx(2,4);
    let late=matches!(mode,Scene::Mature);
    let start=if late{DAY_TICKS/8}else{0};
    let span=if late{701}else{DAY_TICKS/16};
    let phase=(start..start+span).find(|&p|botany::transpiration_window(i,p as usize)).unwrap();
    s.u.seed_initial_simulation(seed);
    s.set_with(2,4,Plant,if matches!(mode,Scene::LowE){25}else{68},
       botany::pack(3,if matches!(mode,Scene::NoN){0}else{2}));
    s.set_with(2,5,Soil,if matches!(mode,Scene::NoN){0}else{4},4);
    s.set(1,4,Wall);s.set(3,4,Wall);
    s.set(2,6,Wall);
    match mode {
        Scene::Side=>s.set(1,4,Empty),
        Scene::Sealed=>s.set(2,2,Wall),
        Scene::Liquid=>s.set(2,3,Water),
        Scene::Ice=>s.set(2,3,Ice),
        Scene::Ambient=>s.set_with(2,3,Steam,110,1),
        _=>(),
    }
    s.u.temperatures.fill(20);
    if matches!(mode,Scene::Heat){s.u.temperatures[i]=56;}
    s.u.test_shared_bed=true;
    s.u.restore_simulation_ticks(phase*8);
    Trial::start(&mut s.u,false);
    if late {s.u.birth[i]=lifecycle::stamp(s.u.simulation_ticks-DAY_TICKS);}
    else {lifecycle::born(&mut s.u,i);}
    if matches!(mode,Scene::BankSource|Scene::BankOutlet){
        let k=if matches!(mode,Scene::BankSource){i-1}else{i-2};
        assert!(s.u.restore_shared_bed_checkpoint(vec![k as u32,
            u32::from_le_bytes([Seed as u8,30,0,1]),20|((lifecycle::stamp(s.u.simulation_ticks) as u32)<<16)]));
    }
    botany::transport(&mut s.u);
    assert!(s.u.rooted_plants[i]);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    s
}

fn body(s:&mut Scenario,on:bool){
    let pre=s.u.ecology_stats();
    chosen(on);
    botany::step_cell(&mut s.u,2,4,100);
    chosen(false);
    let post=s.u.ecology_stats();
    assert_eq!(&pre[25..=26],&post[25..=26]);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}

fn cells(s:&Scenario)->Vec<[u8;4]> {s.u.cells.iter().map(|c:&Cell|[c.species as u8,c.ra,c.rb,c.clock]).collect()}
fn state(a:&Scenario,b:&Scenario){
    assert_eq!(cells(a),cells(b));
    assert_eq!(a.u.temperatures,b.u.temperatures);
    assert_eq!(a.u.birth,b.u.birth);
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint());
    assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());
}

#[test]
fn r65_own_steam_native_guard(){
    println!("R65_GUARD_HEADER core only");
    // Fresh identical worlds bound the ordinary seeded lottery, not a forced
    // draw or a fabricated child. Use the first actual positive paid event.
    let mut chosen_seed=None;
    for seed in 1..=128 {
        let(mut a,mut b)=(fixture(seed,Scene::Open),fixture(seed,Scene::Open));
        let parent=a.idx(2,4);let top=parent-1;let out=parent-2;
        let opening=a.u.ecology_stats();
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert!(botany::transpiration_window(parent,(a.u.simulation_ticks/8) as usize));
        body(&mut a,false);body(&mut b,true);
        if b.u.cells[top].species!=Plant {state(&a,&b);continue;}
        assert_eq!(a.u.cells[top].species,Steam);
        assert_eq!(a.u.cells[out].species,Empty);
        assert_eq!(b.u.cells[out].species,Steam);
        assert!(matches!(lifecycle::stage_at(&b.u,parent),lifecycle::Stage::Young));
        assert_eq!((a.u.cells[top].ra,a.u.cells[top].rb,a.u.temperatures[top]),(b.u.cells[out].ra,b.u.cells[out].rb,b.u.temperatures[out]));
        assert_eq!(b.u.cells[out].clock,b.u.generation.wrapping_add(1));
        assert_eq!(b.u.cells[top].clock,b.u.generation.wrapping_add(1));
        let before=a.u.cells[parent];let after=b.u.cells[parent];let blade=b.u.cells[top];
        assert_eq!(before.ra-after.ra,30);
        assert_eq!(botany::nutrient(before.rb)-botany::nutrient(after.rb),1);
        assert_eq!((before.species,after.species,blade.ra,botany::nutrient(blade.rb)),(Plant,Plant,30,0));
        assert_eq!(botany::water(before.rb),botany::water(after.rb)+botany::water(blade.rb));
        assert_eq!(botany::water(blade.rb),1);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(a.u.birth[parent],b.u.birth[parent]);
        assert_eq!(b.u.birth[top],b.u.birth[parent]);
        let life=b.u.life_trial.as_ref().unwrap();
        assert_eq!(life.records.len(),1);
        assert_eq!(life.positions[top],life.positions[parent]);
        assert!(life.positions[parent].is_some());
        assert_eq!(b.count(Seed),0);
        for k in 0..a.u.cells.len(){if ![parent,top,out].contains(&k){
            assert_eq!(cells(&a)[k],cells(&b)[k]);assert_eq!(a.u.temperatures[k],b.u.temperatures[k]);assert_eq!(a.u.birth[k],b.u.birth[k]);
        }}
        botany::transport(&mut b.u);
        assert!(b.u.rooted_plants[parent]&&b.u.rooted_plants[top]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&opening[25..=26]);
        println!("R65_OWN_VAPOR_GUARD {}",json!({"seed":seed,"actual_own_steam":true,"same_packet_and_heat":true,
           "paid_e":30,"paid_n":1,"paid_branch_water":1,"parent_and_child_rooted":true,"same_parent":true,"new_seeds":0,
           "rng_equal":true,"age_equal":true,"wn_closed":true,"own_event_native":true}));
        chosen_seed=Some(seed);break;
    }
    let salt=chosen_seed.expect("natural positive likelihood not realized");
    for (label,mode) in [("regular_side",Scene::Side),("sealed",Scene::Sealed),("water",Scene::Liquid),("ice",Scene::Ice),
        ("ambient_not_own",Scene::Ambient),("no_n",Scene::NoN),("low_energy",Scene::LowE),("heat",Scene::Heat),
        ("mature",Scene::Mature),("bank_source",Scene::BankSource),("bank_outlet",Scene::BankOutlet)] {
        for seed in salt..salt+8 {
            let (mut a,mut b)=(fixture(seed,mode),fixture(seed,mode));
            body(&mut a,false);body(&mut b,true);state(&a,&b);
        }
        println!("R65_OWN_VAPOR_NEGATIVE {}",json!({"case":label,"states_equal":8}));
    }
}
