//! Temporary test corridor for habitat proof. Ordinary stock build is kept outside this overlay.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,lifecycle,species,SandApi,Species,Universe};
use self::Species::{Empty,Fire,Organic,Plant,Soil,Wall,Water};
use serde::Serialize;
use std::{cell::{Cell,RefCell},collections::BTreeMap};

#[derive(Serialize)]
struct Receipt{
    owner:usize,first:u32,last:u32,steps:u32,first_at:usize,first_birth:u16,
    soil:u32,organic:u32,genuine_contact_after:Option<u32>,
}
#[derive(Default)]
struct State{all:u64,owners:BTreeMap<usize,Receipt>}
thread_local! {
    static ACTIVE:Cell<bool>=Cell::new(false);
    static STATE:RefCell<State>=RefCell::new(State::default());
}
pub(super) fn configure(on:bool){ACTIVE.with(|a|a.set(on));STATE.with(|s|*s.borrow_mut()=State::default());}
pub(crate) fn enabled()->bool{ACTIVE.with(Cell::get)}
pub(crate) fn retained(u:&Universe,i:usize){
    STATE.with(|o|{
        let mut state=o.borrow_mut();state.all+=1;
        let Some(id)=u.life_trial.as_ref().and_then(|t|t.positions[i]) else{return;};
        let now=u.simulation_ticks;
        let leaf=state.owners.entry(id).or_insert(Receipt{owner:id,first:now,last:now,steps:0,first_at:i,
            first_birth:u.birth[i],soil:0,organic:0,genuine_contact_after:None});
        leaf.last=now;leaf.steps+=1;
        match u.cells[i+2].species {Soil=>leaf.soil+=1,Organic=>leaf.organic+=1,_=>unreachable!()}
    });
}
pub(crate) fn genuine_contact(u:&Universe,i:usize){
    let Some(id)=u.life_trial.as_ref().and_then(|t|t.positions[i]) else{return;};
    STATE.with(|o|{
        if let Some(r)=o.borrow_mut().owners.get_mut(&id){
            if r.last<u.simulation_ticks {r.genuine_contact_after.get_or_insert(u.simulation_ticks);}
        }
    });
}
pub(super) fn print_receipt(){
    STATE.with(|o|{
        let state=o.borrow();
        println!("GAP_ALL {}",state.all);
        println!("GAP_COUNT {}",state.owners.len());
        for r in state.owners.values(){println!("GAP_OWNER {}",serde_json::to_string(r).unwrap());}
    });
}
fn setup()->(Scenario,usize,usize){
    let mut s=Scenario::new(9,9);
    s.set_with(3,2,Plant,55,botany::pack(1,1));
    s.set_with(3,3,Organic,botany::pack(2,4),0);
    s.set(3,5,Wall);
    s.set_with(2,1,Soil,4,3);s.set(2,3,Wall);
    s.u.restore_simulation_ticks(8);let (leaf,bed)=(s.idx(3,2),s.idx(3,3));
    lifecycle::born(&mut s.u,leaf);
    Trial::start(&mut s.u,false);
    (s,leaf,bed)
}
fn solar_totals(u:&Universe)->(u32,u32){
    let stats=u.ecology_stats();(stats[25],stats[26])
}
#[test]
fn grass_young_gap_1334_native_guard(){
    for arm in [false,true] {
        let (mut s,leaf,bed)=setup();configure(arm);
        let initial=solar_totals(&s.u);let rn=s.u.simulation_random_state();
        let who=s.u.life_trial.as_ref().unwrap().positions[leaf].unwrap();
        let mark=s.u.birth[leaf];let grass=s.u.cells[leaf];
        let litter=s.u.cells[bed];
        species::update_organic(litter,SandApi{universe:&mut s.u,x:3,y:3});
        assert_eq!(s.u.cells[bed].species,Empty);assert_eq!(s.u.cells[bed+1].species,Organic);
        s.u.simulation_ticks=16;botany::transport(&mut s.u);
        assert_eq!(solar_totals(&s.u),initial);
        assert_eq!(s.u.simulation_random_state(),rn);
        assert!(!s.u.rooted_plants[leaf]);
        if arm {
            assert_eq!(s.u.cells[leaf],grass);assert_eq!(s.u.birth[leaf],mark);
            assert_eq!(s.u.life_trial.as_ref().unwrap().positions[leaf],Some(who));
            assert_eq!((s.u.cells[bed+1].ra,s.u.cells[bed+1].rb),(litter.ra,litter.rb));
            let side=s.idx(2,1);let earth=s.u.cells[side];
            species::update_soil(earth,SandApi{universe:&mut s.u,x:2,y:1});
            assert_eq!(s.u.cells[s.idx(2,2)].species,Soil);
            s.u.simulation_ticks=24;botany::transport(&mut s.u);
            assert!(s.u.rooted_plants[leaf]);assert_eq!(s.u.birth[leaf],mark);assert_eq!(solar_totals(&s.u),initial);
            assert!(botany::water(s.u.cells[leaf].rb)>botany::water(grass.rb));
            STATE.with(|r|assert_eq!(r.borrow().owners[&who].genuine_contact_after,Some(24)));
        }else{
            assert_eq!(s.u.cells[leaf].species,Organic);
            assert_eq!(s.u.life_trial.as_ref().unwrap().records[who].finish,Some((16,Outcome::Detached)));
        }
    }
    for category in ["deep","missing","blocked","frozen","adult","hazard","bank","adjacent-adult","new-litter"] {
        let (mut s,leaf,bed)=setup();configure(true);
        let first=s.u.cells[bed];species::update_organic(first,SandApi{universe:&mut s.u,x:3,y:3});
        assert_eq!(s.u.cells[bed].species,Empty);
        s.u.simulation_ticks=16;
        let mut chain=None;
        match category {
          "deep"=>{s.set(3,4,Empty);s.set(3,5,Soil);},
          "missing"=>{s.set(3,4,Empty);},
          "blocked"=>{s.set(3,3,Water);},
          "frozen"=>{s.u.temperatures[bed+1]=0;},
          "adult"=>{s.u.simulation_ticks=4*lifecycle::TICKS_PER_PHASE+16;},
          "hazard"=>{s.set(4,2,Fire);},
          "bank"=>{assert!(s.u.restore_shared_bed_checkpoint(vec![bed as u32,Species::Seed as u32 | (55<<8),9 | (1<<16)]));},
          "adjacent-adult"=>{
             s.u.simulation_ticks=4*lifecycle::TICKS_PER_PHASE+8;
             let i=s.idx(4,2);
             s.set_with(4,2,Plant,55,botany::pack(1,1));
             s.u.life_trial.as_mut().unwrap().register(i,Plant,8,None);
             // Current center is independently young, its adjacent older neighbor is not.
             lifecycle::born(&mut s.u,leaf);s.u.birth[i]=lifecycle::stamp(8);chain=Some(i);
          },
          "new-litter"=>{
             let i=s.idx(3,4);
             s.set_with(3,4,Plant,55,botany::pack(1,1));s.set(3,5,Empty);
             s.u.life_trial.as_mut().unwrap().register(i,Plant,8,None);lifecycle::born(&mut s.u,i);
             chain=Some(i);
          },
          _=>unreachable!(),
        }
        let q=solar_totals(&s.u);let rng=s.u.simulation_random_state();
        if category=="new-litter"{botany::transport_at(&mut s.u,&[chain.unwrap(),leaf]);}
        else{botany::transport(&mut s.u);}
        assert_eq!(solar_totals(&s.u),q);assert_eq!(s.u.simulation_random_state(),rng);
        assert!(!s.u.rooted_plants[leaf]);
        assert_eq!(s.u.cells[leaf].species,if category=="adjacent-adult"{Plant}else{Organic});
        if let Some(i)=chain{assert_eq!(s.u.cells[i].species,Organic);}
    }
    // Once real support disappears from the one-cell corridor, it is stock
    // Detachment on the next observed pass, not a saved/infinite exception.
    let (mut s,leaf,bed)=setup();configure(true);
    let root=s.u.cells[bed];species::update_organic(root,SandApi{universe:&mut s.u,x:3,y:3});
    s.u.simulation_ticks=16;botany::transport(&mut s.u);assert_eq!(s.u.cells[leaf].species,Plant);
    s.set(3,4,Empty);s.u.simulation_ticks=24;botany::transport(&mut s.u);
    assert_eq!(s.u.cells[leaf].species,Organic);
}
