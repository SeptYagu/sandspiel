//! Test-only audit of physical root-facing Soil mineral moves and guard cases.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,soil,Species,Universe};
use self::Species::{Empty,Organic,Plant,Seed,Soil,Wall};
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default)]
struct Audit {
    enabled:bool,moves:u64,donor_before:[u64;16],top_before:[u64;2],crop:[u64;2],
    owners:BTreeMap<usize,Exposure>,
}
#[derive(Serialize)]
struct Exposure {owner:usize,seed:bool,first:u32,last:u32,moves:u64,initial_zero:u64,first_zero:Option<u32>}
thread_local!{static AUDIT:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(enabled:bool){AUDIT.with(|a|*a.borrow_mut()=Audit{enabled,..Audit::default()});}
#[inline]
pub(crate) fn enabled()->bool {AUDIT.with(|a|a.borrow().enabled)}
pub(super) fn moves()->u64 {AUDIT.with(|a|a.borrow().moves)}
pub(crate) fn transfer(u:&Universe,crop:usize,top:usize,donor:usize,t0:u8,d0:u8){
    assert_eq!([top,donor],[crop+1,crop+2]);
    assert_eq!((u.cells[top].species,u.cells[donor].species),(Soil,Soil));
    assert!(u.cells[top].rb>0&&u.cells[donor].rb>0&&u.temperatures[top]>0&&u.temperatures[donor]>0);
    assert!(t0<=1&&d0>=t0+2&&d0<=soil::MAX_FERTILITY);
    assert_eq!((u.cells[top].ra,u.cells[donor].ra),(t0+1,d0-1));
    let k=u.cells[crop].species;
    assert!(matches!(k,Seed|Plant));
    let seed=k==Seed;
    let tick=u.simulation_ticks;
    let owner=u.life_trial.as_ref().and_then(|l|{
        let id=l.positions[crop]?;
        assert_eq!(l.records[id].species,k);
        assert!(l.records[id].finish.is_none());
        Some(id)
    });
    AUDIT.with(|a|{
        let mut a=a.borrow_mut();assert!(a.enabled);a.moves+=1;
        a.donor_before[usize::from(d0)]+=1;a.top_before[usize::from(t0)]+=1;
        a.crop[usize::from(seed)]+=1;
        if let Some(id)=owner {
            let e=a.owners.entry(id).or_insert(Exposure{owner:id,seed,first:tick,last:tick,moves:0,initial_zero:0,first_zero:None});
            assert_eq!(e.seed,seed);e.last=tick;e.moves+=1;e.initial_zero+=u64::from(t0==0);
            if t0==0{e.first_zero.get_or_insert(tick);}
        }
    });
}
pub(super) fn print_receipt(){
    AUDIT.with(|a|{
        let a=a.borrow();
        println!("N_MOVES {}",json!({"count":a.moves,"donor_before":a.donor_before,
            "top_before":a.top_before,"crop":a.crop}));
        println!("N_COUNT {}",a.owners.len());
        for e in a.owners.values(){println!("N_OWNER {}",serde_json::to_string(e).unwrap());}
    });
}

fn fixture(kind:&str,crop:Species)->Scenario{
    let mut s=Scenario::new(9,11);
    let cx=4;let cy=2;
    for x in [3,5] {for y in 2..11 {s.set(x,y,Wall);}}
    s.set_with(cx,cy,crop,if crop==Seed{6}else{55},if crop==Plant{botany::pack(1,0)}else{0});
    s.set_with(cx,cy+1,Soil,0,3);
    s.set_with(cx,cy+2,Soil,4,3);
    s.set(cx,cy+3,Wall);
    match kind {
        "regular"=>{},
        "top_dry"=>{let i=s.idx(cx,cy+1);s.u.cells[i].rb=0;},
        "donor_dry"=>{let i=s.idx(cx,cy+2);s.u.cells[i].rb=0;},
        "top_frozen"=>{let i=s.idx(cx,cy+1);s.u.temperatures[i]=0;},
        "donor_frozen"=>{let i=s.idx(cx,cy+2);s.u.temperatures[i]=0;},
        "same_gradient"=>{let i=s.idx(cx,cy+2);s.u.cells[i].ra=1;},
        "inverse_gradient"=>{let i=s.idx(cx,cy+1);let d=s.idx(cx,cy+2);s.u.cells[i].ra=1;s.u.cells[d].ra=0;},
        "rich_surface"=>{let i=s.idx(cx,cy+1);s.u.cells[i].ra=2;},
        "bare"=>s.set(cx,cy,Empty),
        "false_organic"=>s.set_with(cx,cy+2,Organic,botany::pack(3,4),0),
        "gap"=>s.set(cx,cy+2,Empty),
        "blocked"=>s.set(cx,cy+2,Wall),
        "deep_no_chain"=>{s.set_with(cx,cy+2,Soil,0,3);s.set_with(cx,cy+3,Soil,6,3);s.set(cx,cy+4,Wall);},
        "edge_above"=>{s.set_with(0,0,Soil,0,3);s.set_with(0,1,Soil,4,3);s.set(0,2,Wall);},
        "edge_below"=>{s.set_with(0,9,Plant,55,botany::pack(1,0));s.set_with(0,10,Soil,0,3);},
        _=>panic!("unknown fixture")
    }
    if matches!(kind,"edge_above"|"edge_below"){s.set(cx,cy,Empty);}
    s.u.seed_initial_simulation(48127);
    Trial::start(&mut s.u,false);
    s
}
fn broad(s:&Scenario)->Vec<(u8,u8,u8,i16)>{
    s.u.cells.iter().zip(&s.u.temperatures).map(|(c,t)|(c.species as u8,c.rb,c.clock,*t)).collect()
}
fn minerals(s:&Scenario)->Vec<u8>{s.u.cells.iter().map(|c|c.ra).collect()}
#[test]
fn grass_mineral_resupply_1451_native_guard(){
    for crop in [Seed,Plant]{
        let mut a=fixture("regular",crop);let mut b=fixture("regular",crop);
        let ci=a.idx(4,2);let top=ci+1;let donor=ci+2;
        let untouched=a.u.simulation_random_state();let original=a.u.ecology_stats();
        configure(false);soil::step(&mut a.u);assert_eq!(moves(),0);
        configure(true);soil::step(&mut b.u);assert_eq!(moves(),1);
        assert_eq!(broad(&a),broad(&b));
        let mut expected=minerals(&a);assert_eq!([expected[top],expected[donor]],[0,4]);
        expected[top]+=1;expected[donor]-=1;assert_eq!(minerals(&b),expected);
        assert_eq!(&a.u.ecology_stats()[25..=26],&original[25..=26]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&original[25..=26]);
        assert_eq!(a.u.simulation_random_state(),untouched);assert_eq!(b.u.simulation_random_state(),untouched);
        if crop==Seed {
            let id=b.u.life_trial.as_ref().unwrap().positions[ci].unwrap();
            // Ordinary seeded RNG retries, not a production test override.
            for k in 1..=64 {
                a.u.simulation_ticks=k*8;b.u.simulation_ticks=k*8;
                botany::step_cell(&mut a.u,4,2,100);
                botany::step_cell(&mut b.u,4,2,100);
                if b.u.cells[ci].species==Plant{break;}
            }
            let t=b.u.life_trial.as_ref().unwrap();let child=t.positions[ci].unwrap();
            assert_ne!(id,child);assert_eq!(t.records[child].parent,Some(id));
            assert_eq!(t.records[id].finish,Some((b.u.simulation_ticks,Outcome::Germinated)));
            assert_eq!(a.u.cells[ci].species,Seed);assert_eq!(b.u.cells[ci].species,Plant);
        }else{
            let id=b.u.life_trial.as_ref().unwrap().positions[ci];
            botany::transport_at(&mut a.u,&[ci]);botany::transport_at(&mut b.u,&[ci]);
            assert_eq!(b.u.life_trial.as_ref().unwrap().positions[ci],id);
            assert_eq!(botany::nutrient(a.u.cells[ci].rb),0);
            assert_eq!(botany::water(a.u.cells[ci].rb),botany::water(b.u.cells[ci].rb));
            assert_eq!(botany::nutrient(b.u.cells[ci].rb),1);
        }
        assert_eq!(b.u.cells[top].ra,0);assert_eq!(b.u.cells[donor].ra,3);
        assert_eq!(&a.u.ecology_stats()[25..=26],&original[25..=26]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&original[25..=26]);
        println!("N_MICRO {}",json!([format!("{:?}",crop),"real_same_bed_native_use",1]));
    }
    for kind in ["top_dry","donor_dry","top_frozen","donor_frozen","same_gradient","inverse_gradient",
                 "rich_surface","bare","false_organic","gap","blocked","deep_no_chain","edge_above","edge_below"] {
        let mut a=fixture(kind,Plant);let mut b=fixture(kind,Plant);
        configure(false);soil::step(&mut a.u);assert_eq!(moves(),0);
        configure(true);soil::step(&mut b.u);assert_eq!(moves(),0,"{}",kind);
        assert_eq!((broad(&a),minerals(&a)),(broad(&b),minerals(&b)),"{}",kind);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        println!("N_MICRO {}",json!([kind,"stock_bytes_equal",0]));
    }
}
