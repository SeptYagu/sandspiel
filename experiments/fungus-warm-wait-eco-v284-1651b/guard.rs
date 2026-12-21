//! Native mechanism assertions; separate exact stock/candidate processes.
use super::*;
use super::super::{climate::DAY_TICKS,lifetime::Trial,scenarios::Scenario};
use serde_json::json;

fn arm()->bool {
    match std::env::var("FUNGUS_WARM_FAST_ARM").unwrap().as_str() {
        "stock"=>false,"rest"=>true,_=>panic!("unexpected stock/treatment arm"),
    }
}

#[test]
#[ignore]
fn warm_fungal_fast_wait_only_existing_maintenance() {
    let treatment=arm();
    for id in 0..12 {
        let (x,y)=(4,4);
        let mut s=Scenario::new(9,9);
        let i=s.idx(x,y);
        let mut e=20;
        let mut w=1;
        let mut t=19;
        let mut ticks=16; // i40 + phase2: ordinary active payment, not 48 or 24
        match id {
            0=>{},
            1=>ticks=64, // i40 + phase8: old active AND existing 48-phase payment
            2=>e=21,     // outside low vigor gate
            3=>w=0,      // actual dry baseline
            4=>s.set_with(x+1,y,Species::Organic,pack(1,0),20), // usable, even without N
            5=>s.set_with(x+1,y,Species::Organic,pack(1,0),super::super::soil::DECAY_DONE), // spent
            6=>s.set(x+1,y,Species::Wood),
            7=>t=-2,     // separately published cold scope
            8=>ticks=19*lifecycle::TICKS_PER_PHASE+16,
            9=>ticks=40*lifecycle::TICKS_PER_PHASE+16, // unrevised expiry
           10=>t=56,     // unrevised lethal heat
           11=>s.set(x+1,y,Species::Fire),
            _=>unreachable!(),
        }
        s.set_with(x,y,Species::Fungus,e,pack(w,0));
        s.set(x,y+1,Species::Wall);
        s.u.seed_initial_simulation(73);
        assert!(s.u.test_generous_ecology);
        Trial::start(&mut s.u,false);
        lifecycle::born(&mut s.u,i);
        s.u.restore_simulation_ticks(ticks);
        s.u.marks.clear();
        s.u.cells[i].clock=s.u.generation.wrapping_sub(1);
        s.u.temperatures[i]=t;
        if matches!(id,4|5|6) { let j=s.idx(x+1,y);s.u.temperatures[j]=19; }
        let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        let before=s.u.ecology_stats();
        let entropy=s.u.simulation_random_state();
        let stamp=s.u.birth[i];
        let old=matches!(lifecycle::stage_at(&s.u,i),Stage::Old);
        assert_eq!(old,id==8);
        step_cell(&mut s.u,x,y,0);
        let post=s.u.cells[i];
        let after=s.u.ecology_stats();
        assert_eq!(&before[25..27],&after[25..27]);
        let trial=s.u.life_trial.as_ref().unwrap();trial.audit(&s.u);
        if matches!(id,9|10|11) {
            assert_eq!(post.species,Species::Organic);
            assert_eq!(trial.positions[i],None);
            assert_eq!(trial.records[owner].finish,
                Some((ticks,match id {9=>Outcome::Expired,10=>Outcome::Temperature,_=>Outcome::Hazard})));
        } else {
            assert_eq!(post.species,Species::Fungus);
            assert_eq!(trial.positions[i],Some(owner));
            assert_eq!(s.u.birth[i],stamp);
            if matches!(id,0|5) { assert_eq!(post.ra,if treatment {20}else{19}); }
            if id==1 {assert_eq!(post.ra,19);}
            if id==2 {assert_eq!(post.ra,20);}
        }
        println!("FUNGUS_WARM_FAST_BOUNDARY {}",json!({"case":id,"i":i,"phase":ticks/8,"rngPre":entropy,
            "rngPost":s.u.simulation_random_state(),"cells":s.u.cells.iter().map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),
            "births":s.u.birth,"physical":&after[25..27],"founderAt":trial.positions[i],"finish":trial.records[owner].finish}));
    }
}

#[test]
#[ignore]
fn warm_fungal_fast_wait_for_existing_falling_litter() {
    let treatment=arm();
    let (x,y)=(4,253);
    let mut s=Scenario::new(12,259);
    let i=s.idx(x,y);
    let j=s.idx(x+1,y);
    s.set_with(x,y,Species::Fungus,12,pack(1,0));
    s.set_with(x+1,1,Species::Organic,pack(1,2),17);
    for w in 0..s.w {s.set(w,y+1,Species::Wall);}
    for q in 1..y {s.set(x,q,Species::Wall);s.set(x+2,q,Species::Wall);}
    s.set(x+2,y,Species::Wall);
    s.u.seed_initial_simulation(73);
    s.u.test_shared_bed=true;
    assert!(s.u.test_generous_ecology);
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    let who=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    let origin=s.u.ecology_stats();
    assert_eq!(s.count(Species::Organic),1);
    let mut arriving=None;
    let mut feeding=None;
    let mut extinct_before_food=false;
    let mut held_cost_at_stock_death=false;
    let mut phase_e_before=s.u.cells[i].ra;
    for _ in 0..480u32 {
        let prior_j=s.u.cells[j];
        let prior_f=s.u.cells[i];
        s.run(1);
        let t=s.u.life_trial.as_ref().unwrap();
        let tnow=s.u.simulation_ticks;
        let a=s.u.ecology_stats();
        assert_eq!(&origin[25..27],&a[25..27]);
        if arriving.is_none() && s.u.cells[j].species==Species::Organic {
            assert_ne!(prior_j.species,Species::Organic);
            arriving=Some(tnow);
        }
        if arriving.is_none() {
            extinct_before_food |= matches!(t.records[who].finish,Some((_,Outcome::Exhausted)));
            if t.positions[i]==Some(who) && s.u.cells[i].ra < phase_e_before { held_cost_at_stock_death=true; }
            phase_e_before=s.u.cells[i].ra;
        }
        if t.positions[i]==Some(who)&&prior_j.species==Species::Organic&&s.u.cells[j].species==Species::Organic&&
            s.u.cells[j].rb>prior_j.rb&&s.u.cells[i].ra>=prior_f.ra.saturating_add(7) {
            feeding=Some(tnow);break;
        }
    }
    let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
    let arrived=arriving.expect("real initial litter did not physically settle beside this coordinate");
    assert!(arrived>200);
    if treatment {
        assert!(held_cost_at_stock_death,"treatment skipped even the existing offset rest charge");
        assert_eq!(tr.positions[i],Some(who));
        assert!(tr.records[who].finish.is_none()&&feeding.expect("original colony did not actually digest the arrived litter")>arrived);
    } else {
        assert!(extinct_before_food);
        assert!(matches!(tr.records[who].finish,Some((last,Outcome::Exhausted)) if last < arrived));
        assert!(feeding.is_none());
    }
    println!("FUNGUS_WARM_FAST_RECOVERY {}",json!({"arriveTick":arrived,"firstOriginalFeeding":feeding,
        "founderOriginal":who,"finish":tr.records[who].finish,"paidBeforeContact":held_cost_at_stock_death,
        "budget":&origin[25..27],"rngEnd":s.u.simulation_random_state(),"dayTicks":DAY_TICKS}));
}
