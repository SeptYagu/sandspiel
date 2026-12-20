//! Test-only identity, actual physical paid route and native drop fixtures.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,Species,Universe};
use self::Species::{Empty,Organic,Plant,Soil,Stone,Wall,Water,Ice,TreeSeed,TreeStem,TreeRoot};
use serde::Serialize;
use std::cell::RefCell;
#[derive(Default)]
struct Probe{enabled:bool,listed:bool,events:Vec<Record>}
thread_local!{static P:RefCell<Probe>=RefCell::new(Probe::default());}
pub(crate) fn configure(enabled:bool){P.with(|v|*v.borrow_mut()=Probe{enabled,listed:true,..Probe::default()});}
pub(crate) fn enabled()->bool{P.with(|v|v.borrow().enabled)}
#[derive(Serialize)]
pub(crate) struct Record{
    at:u32,src:usize,owner:usize,birth:u32,seed:Option<usize>,
    h:usize,bed_w:u8,bed_n:u8,air_side:usize,cap_temp:i16,
    before:[u8;3],after:[u8;3],held:bool,spent:bool,
}
pub(crate) fn before(u:&Universe,i:usize,w:u8,n:u8,e:u8)->Option<Record>{
    if !P.with(|v|v.borrow().listed){return None;}
    let t=u.life_trial.as_ref()?;
    let owner=t.positions[i]?;
    let a=&t.records[owner];
    assert_eq!(u.cells[i].species,Plant);
    let h=u.height as usize;let x=i/h;let cap=i-1;
    let air_side=(if x%2==0 {[x.checked_sub(1).map(|_|cap-h),(x+1<u.width as usize).then(||cap+h)]}
        else {[(x+1<u.width as usize).then(||cap+h),x.checked_sub(1).map(|_|cap-h)]})
        .iter().flatten().copied().find(|&j|u.cells[j].species==Empty).unwrap();
    let bed=u.cells[i+1];
    Some(Record{at:u.simulation_ticks,src:i,owner,birth:a.birth,
        seed:a.parent.filter(|&id|t.records[id].species==Species::Seed),
        h,bed_w:bed.rb,bed_n:bed.ra,air_side,cap_temp:u.temperatures[cap],
        before:[w,n,e],after:[0;3],held:false,spent:false})
}
pub(crate) fn after(u:&Universe,r:Option<Record>,held:bool,spent:bool,w:u8,n:u8,e:u8){
    let Some(mut r)=r else{return;};
    let t=u.life_trial.as_ref().unwrap();
    assert_eq!(t.positions[r.src],Some(r.owner));
    assert_eq!(held,enabled());assert_ne!(held,spent);
    if held{
        assert_eq!(u.cells[r.src-1].species,Water);assert_eq!(r.before,[w,n,e]);
    }else{
        assert_eq!(u.cells[r.src-1].species,Plant);assert_eq!(t.positions[r.src-1],Some(r.owner));
        assert_eq!(u.cells[r.air_side].species,Water);
        assert_eq!(r.before,[w+1,n+1,e+u.cells[r.src-1].ra]);
        assert_eq!(u.cells[r.src-1].ra,(r.before[2]-5).min(36));
    }
    r.held=held;r.spent=spent;r.after=[w,n,e];
    P.with(|v|v.borrow_mut().events.push(r));
}
pub(super) fn print_receipt(){
    P.with(|v|{
        let v=v.borrow();println!("GSC_CAP_COUNT {}",v.events.len());
        for row in &v.events{println!("GSC_CAP {}",serde_json::to_string(row).unwrap());}
    });
}
#[test]
fn grass_draining_cap_1150_micro(){
    fn fixture(kind:usize,rng:u32)->Scenario{
        let mut s=Scenario::new(11,11);
        s.u.seed_initial_simulation(rng);
        // Isolate the drop from a second ordinary, lit branch purchase.
        // Warm midnight is a valid natural physics tick (not forced movement).
        s.u.restore_simulation_ticks(super::DAY_TICKS/2-1);
        let floor=s.idx(5,7);
        s.set_with(5,6,Soil,4,4);s.set(5,7,Wall);s.set(5,8,Wall);
        if kind==7{s.set(5,7,Empty);}
        if kind==8{s.set_with(5,6,Organic,botany::pack(2,4),0);}
        let (w,n)=(if kind==4{0}else{3},if kind==12{0}else{3});
        s.set_with(5,5,if kind==10{TreeSeed}else{Plant},88,botany::pack(w,n));
        match kind {
            0=>s.set_with(5,3,Water,110,0), // actual fall powered by stock particles
            1=>{s.set(5,4,Water);s.set(5,3,Water);}, // true liquid stack
            2=>{s.set(5,4,Water);s.set(4,5,Stone);s.set(6,5,Stone);}, // no downhill exit
            3=>s.set(5,4,Ice),
            5=>{s.set(5,4,Water);s.set(6,4,Water);}, // horizontal continuous water
            6=>{}, // ordinary unobstructed growth, full stock fallback
            11=>{s.set(5,4,Water);s.set(5,3,Stone);}, // sealed roof
            _=>s.set(5,4,Water),
        }
        s.u.temperatures.fill(20);
        if kind==9{s.u.temperatures[floor-3]=0;}
        Trial::start(&mut s.u,false);
        let src=floor-2;
        lifecycle::born(&mut s.u,src);
        if kind==10 {
            // Register the real TreeSeed first, then let ordinary woody
            // germination create the same owner at stem and paid soil root.
            // Keep the local Water cap in place for this branch-only negative.
            use super::super::woodland;
            let seed=s.u.life_trial.as_ref().unwrap().positions[src].unwrap();
            let ledger=s.u.ecology_stats();
            for _ in 0..48 {
                s.u.simulation_ticks+=8;
                s.u.marks.clear();
                woodland::step(&mut s.u,5,5,80);
                if s.u.cells[src].species==TreeStem {break;}
            }
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!((s.u.cells[src-1].species,s.u.cells[src].species,s.u.cells[src+1].species),
                       (Water,TreeStem,TreeRoot));
            let owner=t.positions[src].unwrap();
            assert_eq!(t.positions[src+1],Some(owner));assert_ne!(owner,seed);
            assert_eq!(t.records[owner].parent,Some(seed));assert!(t.records[owner].living());
            assert_eq!(t.records[seed].finish.map(|r|r.1),Some(lifecycle::Outcome::Germinated));
            assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[25..=26]);
            t.audit(&s.u);
            s.u.simulation_ticks+=8;
            s.u.marks.clear();
        }
        s
    }
    // Two held-in-physical-rain opportunities. Both start with a real drop
    // at y=3 and only stock particles can bring it to the shoot's cap y=4.
    for rng in [3u32,5]{
        let mut old=fixture(0,rng);let mut cap=fixture(0,rng);
        let src=old.idx(5,5);let anchor=src+1;
        let before=old.u.ecology_stats().to_vec();
        assert_eq!(old.u.cells[src-1].species,Empty);
        configure(false);old.u.tick();
        let events=P.with(|w|w.borrow().events.len());assert_eq!(events,1);
        assert_eq!(old.u.cells[src-1].species,Plant);
        configure(true);cap.u.tick();
        let events=P.with(|w|w.borrow().events.len());assert_eq!(events,1);
        assert_eq!(cap.u.cells[src-1].species,Water);
        assert_eq!(old.u.cells[src-2].species,Empty);assert_eq!(cap.u.cells[src-2].species,Empty);
        assert_eq!(cap.u.cells[anchor].species,Soil);assert_eq!(old.u.cells[anchor].species,Soil);
        assert_eq!(&old.u.ecology_stats()[25..=26],&before[25..=26]);
        assert_eq!(&cap.u.ecology_stats()[25..=26],&before[25..=26]);
        assert_eq!((old.u.cells[src].species,cap.u.cells[src].species),(Plant,Plant));
        let cost=P.with(|x|x.borrow().events[0].before);
        println!("GSC_MICRO_RAIN {}",serde_json::json!({"rng":rng,"root":anchor,"src":src,
            "opened_native":true,"stock_cap":"Plant","kept_cap":"Water","root_material":"Soil","initial":cost}));
        old.u.life_trial.as_ref().unwrap().audit(&old.u);
        cap.u.life_trial.as_ref().unwrap().audit(&cap.u);
    }
    // No issue touched outside the exact footprint. Short branch-focused
    // check keeps negative water arrangements from flowing before lookup.
    for kind in 1..=12{
        let mut a=fixture(kind,73);let mut b=fixture(kind,73);
        if kind==10{
            use super::super::woodland;
            assert_eq!(a.u.life_trial,b.u.life_trial);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            let ledger=a.u.ecology_stats();
            configure(false);woodland::step(&mut a.u,5,5,80);
            configure(true);woodland::step(&mut b.u,5,5,80);
            assert_eq!(a.u.life_trial,b.u.life_trial);
            for s in [&a,&b]{
                assert_eq!(&s.u.ecology_stats()[25..=26],&ledger[25..=26]);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
            }
        }else{
            configure(false);botany::step_cell(&mut a.u,5,5,80);
            configure(true);botany::step_cell(&mut b.u,5,5,80);
        }
        assert_eq!(P.with(|w|w.borrow().events.len()),0);
        assert_eq!(a.u.cells,b.u.cells);
        assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(a.u.birth,b.u.birth);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    }
}
