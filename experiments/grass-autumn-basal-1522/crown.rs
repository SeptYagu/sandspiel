//! Test-only audit of the original successful autumn leaf-fall draw.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,climate,lifecycle,Species,Universe};
use self::Species::{Fire,Organic,Plant,Soil};
use rand::Rng;
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default)]
struct Audit {enabled:bool,total:u64,eligible:u64,kept:u64,rows:BTreeMap<usize,Exposure>}
#[derive(Serialize)]
struct Exposure {
    owner:usize,birth:u32,first:u32,last:u32,first_position:usize,first_stamp:u16,
    first_soil_heat:i16,first_soil:[u8;2],first_energy:u8,draws:u64,kept:u64,
}
thread_local!{static AUDIT:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(enabled:bool){AUDIT.with(|a|*a.borrow_mut()=Audit{enabled,..Audit::default()});}
#[inline] pub(crate) fn enabled()->bool {AUDIT.with(|a|a.borrow().enabled)}
pub(super) fn kept()->u64 {AUDIT.with(|a|a.borrow().kept)}
pub(crate) fn draw(u:&Universe,i:usize,energy:u8,basal:bool,keep:bool){
    let t=u.simulation_ticks;
    assert_eq!(climate::season_at(t),climate::Season::Autumn);
    assert!(climate::daylight(t)<55&&t/8%240==0&&energy>=70);
    assert!(!keep||basal);
    AUDIT.with(|a|{
        let mut a=a.borrow_mut();
        a.total+=1;
        if !basal{return;}
        a.eligible+=1;
        assert_eq!(keep,a.enabled);
        a.kept+=u64::from(keep);
        assert_eq!(u.cells[i+1].species,Soil);
        assert!(u.temperatures[i+1]>0&&u.birth[i]>0);
        if let Some(l)=&u.life_trial {
            let id=l.positions[i].expect("untracked physical basal grass");
            assert_eq!(l.records[id].species,Plant);
            assert!(l.records[id].finish.is_none());
            let de=u.cells[i+1];
            let e=a.rows.entry(id).or_insert(Exposure{owner:id,birth:l.records[id].birth,first:t,last:t,
                first_position:i,first_stamp:u.birth[i],first_soil_heat:u.temperatures[i+1],
                first_soil:[de.ra,de.rb],first_energy:energy,draws:0,kept:0});
            e.last=t;e.draws+=1;e.kept+=u64::from(keep);
        }
    });
}
pub(super) fn print_receipt(){
    AUDIT.with(|a|{
        let a=a.borrow();println!("CROWN_TOTAL {}",json!({"total":a.total,"eligible":a.eligible,"kept":a.kept}));
        println!("CROWN_COUNT {}",a.rows.len());
        for e in a.rows.values(){println!("CROWN_OWNER {}",serde_json::to_string(e).unwrap());}
    });
}
fn fixture(kind:&str,seed:u32)->(Scenario,u32){
    let mut s=Scenario::new(9,11);let (x,y)=(4,2);let p=s.idx(x,y);
    s.u.seed_initial_simulation(seed); // Only before the restored seasonal tick.
    let active=(if kind=="summer"{50}else{60})*climate::DAY_TICKS+3840;
    let life=match kind {"young"=>lifecycle::TICKS_PER_PHASE,"old"=>29*climate::DAY_TICKS,
        "expired"=>36*climate::DAY_TICKS,_=>7*climate::DAY_TICKS};
    s.set_with(x,y,Plant,80,botany::pack(2,1));
    match kind {
        "floating"|"canopy"=>{},
        "real_organic"=>{s.set_with(x,y+1,Organic,botany::pack(3,4),0);s.set_with(x,y+2,Soil,4,3);},
        _=>s.set_with(x,y+1,Soil,4,3),
    }
    s.u.restore_simulation_ticks(active-life);
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,p);
    if kind=="canopy" {
        super::grow(&mut s.u,p,p+1,Plant,false);
        s.set_with(x,y+1,Plant,70,botany::pack(2,1));s.u.birth[p+1]=s.u.birth[p];
        s.set_with(x,y+2,Soil,4,3);
    }
    s.u.restore_simulation_ticks(active);
    match kind {
        "frozen_bed"=>{let j=s.idx(x,y+1);s.u.temperatures[j]=0;},
        "outside_growth"=>s.u.temperatures[p]=2,
        "extreme"=>s.u.temperatures[p]=56,
        "fire"=>s.set(x+1,y,Fire),
        _=>{},
    }
    (s,active)
}
fn clock_source(leaf_fall:bool)->u32{
    let mut s=Scenario::new(2,2);
    for seed in 1..=512{
        s.u.seed_initial_simulation(seed);
        if (s.u.rng.gen_range(0..16)==0)==leaf_fall{return seed;}
    }
    panic!("no ordinary draw in fixed guard search")
}
fn bytes(s:&Scenario)->Vec<(u8,u8,u8,u8,u16,i16)>{
    s.u.cells.iter().zip(&s.u.birth).zip(&s.u.temperatures)
        .map(|((c,b),t)|(c.species as u8,c.ra,c.rb,c.clock,*b,*t)).collect()
}
#[test]
fn grass_autumn_basal_1522_native_guard(){
    let hit=clock_source(true);let miss=clock_source(false);
    for kind in ["mature","young","floating","canopy","real_organic","frozen_bed",
                 "outside_growth","old","expired","extreme","fire","miss","summer"]{
        let seed=if kind=="miss"{miss}else{hit};
        let (mut a,t)=fixture(kind,seed);let (mut b,v)=fixture(kind,seed);assert_eq!(t,v);
        let i=a.idx(4,2);let id=b.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        let origin=b.u.birth[i];let e=a.u.ecology_stats();assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        let mut check_next=a.u.rng.clone();assert_eq!(check_next.gen_range(0..16)==0,kind!="miss");
        let expected=match kind{"expired"=>Some(Outcome::Expired),"extreme"=>Some(Outcome::Temperature),
            "fire"=>Some(Outcome::Hazard),"miss"|"summer"|"canopy"=>None,_=>Some(Outcome::LeafFall)};
        let dropped=matches!(kind,"mature"|"young"|"floating"|"canopy"|"real_organic"|"frozen_bed"|"outside_growth"|"old");
        let exercise=matches!(kind,"mature"|"young");
        configure(false);botany::step_cell(&mut a.u,4,2,0);
        assert_eq!(kept(),0);
        configure(true);botany::step_cell(&mut b.u,4,2,0);
        assert_eq!(a.u.life_trial.as_ref().unwrap().records[id].finish,expected.map(|k|(t,k)),"{}",kind);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"{}",kind);
        assert_eq!(&a.u.ecology_stats()[25..=26],&e[25..=26]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&e[25..=26]);
        let counted=AUDIT.with(|x|{let a=x.borrow();(a.total,a.eligible,a.kept)});
        assert_eq!(counted,(u64::from(dropped),u64::from(exercise),u64::from(exercise)),"{}",kind);
        if exercise{
            assert_eq!(a.u.cells[i].species,Organic);assert_eq!(b.u.cells[i].species,Plant);
            assert_eq!(b.u.cells[i].ra,79);assert_eq!(b.u.cells[i].rb,botany::pack(2,1));
            assert_eq!(b.u.birth[i],origin);assert_eq!(b.u.life_trial.as_ref().unwrap().positions[i],Some(id));
            assert!(b.u.life_trial.as_ref().unwrap().records[id].finish.is_none());
            botany::transport_at(&mut b.u,&[i]);
            assert!(b.u.rooted_plants[i]);assert_eq!(b.u.life_trial.as_ref().unwrap().positions[i],Some(id));
            b.u.life_trial.as_ref().unwrap().audit(&b.u);
            println!("CROWN_MICRO {}",json!([kind,"exact_draw_conserved_rooted_same_crown",1]));
        }else{
            assert_eq!(bytes(&a),bytes(&b),"{}",kind);
            assert_eq!(a.u.life_trial,b.u.life_trial,"{}",kind);
            if dropped{assert_eq!(a.u.cells[i].species,Organic);}
            println!("CROWN_MICRO {}",json!([kind,"stock_bytes_equal",0]));
        }
    }
}
