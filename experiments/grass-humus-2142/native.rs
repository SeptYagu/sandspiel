//! Native mechanics, not ordinary world prevalence or a release verdict.
use super::Trial;
use crate::{botany,climate::DAY_TICKS,lifecycle,scenarios::Scenario,soil,Species::*};
use std::cell::Cell;
thread_local! {static ARM:Cell<bool>=Cell::new(false);}
pub(crate) fn armed()->bool{ARM.with(Cell::get)}
fn arm(a:bool){ARM.with(|v|v.set(a));}
fn budget(s:&Scenario)->[u32;2]{let r=s.u.ecology_stats();[r[25],r[26]]}
fn fixture(kind:&str)->Scenario{
    let mut s=Scenario::new(7,8);
    s.u.seed_initial_simulation(8610441);
    let (x,y)=(2,3);
    let root=s.idx(x,y-1);
    let bed=s.idx(x,y);
    if kind=="side"{s.set_with(x+1,y,Plant,61,botany::pack(1,0));}
    else{s.set_with(x,y-1,if kind=="not_grass"{TreeSeed}else{Plant},61,
        botany::pack(u8::from(kind!="dry_root"),0));}
    s.set_with(x,y,Organic,botany::pack(if kind=="dry_bed"{0}else{3},if kind=="sterile"{0}else{6}),90);
    if kind=="dry_bed" {s.set(x,y+1,Wall);} // no damp neighboring Soil in this negative
    else if kind!="unstable" {
        s.soil(x,y+1,x+1,y+3,3,4); // exactly two real warm, damp footing cells
        s.set(x,y+3,Wall); // outer fixture boundary, not the direct support
    }
    if kind=="fungus"{s.set_with(x-1,y,Fungus,55,botany::pack(2,2));}
    s.u.temperatures.fill(18);
    if kind=="cold"{s.u.temperatures[bed]=0;}
    if kind=="overheated_root"{s.u.temperatures[root]=52;}
    if kind=="side"{let i=s.idx(x+1,y);lifecycle::born(&mut s.u,i);}
    else {lifecycle::born(&mut s.u,root);}
    Trial::start(&mut s.u,false);
    if kind=="expired"{s.u.simulation_ticks=45*DAY_TICKS;}
    s
}
fn advance(s:&mut Scenario,on:bool){
    arm(on);
    let day=s.u.simulation_ticks/ DAY_TICKS;
    s.u.simulation_ticks=day*DAY_TICKS+48;
    soil::step(&mut s.u);
    s.u.simulation_ticks+=64;
    soil::step(&mut s.u);
}
#[test]
fn grass_humus_2142_guard() {
    let mut stock=fixture("valid");
    let mut candidate=fixture("valid");
    let root=stock.idx(2,2);
    let bed=stock.idx(2,3);
    let old=candidate.u.cells[bed];
    let birth=candidate.u.birth[root];
    let actual_id=candidate.u.life_trial.as_ref().unwrap().positions[root].unwrap();
    let b=budget(&stock);
    let random=stock.u.simulation_random_state();
    assert_eq!(budget(&candidate),b);
    advance(&mut stock,false);
    advance(&mut candidate,true);
    assert_eq!((stock.u.cells[bed].species,stock.u.cells[bed].ra,stock.u.cells[bed].rb),(Organic,old.ra,92));
    assert_eq!((candidate.u.cells[bed].species,candidate.u.cells[bed].ra,candidate.u.cells[bed].rb),(Soil,6,3));
    assert_eq!(budget(&stock),b);assert_eq!(budget(&candidate),b);
    assert_eq!(candidate.u.simulation_random_state(),random);
    assert_eq!(stock.u.simulation_random_state(),random);
    // Existing uptake consumes one true previously inaccessible mineral
    // and one true water unit from this exact newly formed Soil cell.
    botany::transport(&mut stock.u);
    botany::transport(&mut candidate.u);
    assert!(stock.u.rooted_plants[root]&&candidate.u.rooted_plants[root]);
    assert_eq!(stock.u.cells[root].rb,botany::pack(1,0));
    assert_eq!(candidate.u.cells[root].rb,botany::pack(2,1));
    assert_eq!((candidate.u.cells[bed].ra,candidate.u.cells[bed].rb),(5,2));
    assert_eq!(candidate.u.cells[root].species,Plant);
    assert_eq!(candidate.u.life_trial.as_ref().unwrap().positions[root],Some(actual_id));
    assert_eq!(candidate.u.birth[root],birth);
    assert_eq!(candidate.u.simulation_random_state(),random);
    assert_eq!(budget(&stock),b);assert_eq!(budget(&candidate),b);
    // Stock's unchanged natural formation reaches the same initial Soil
    // later; it is delayed, not absent. No extra material is created.
    arm(false);
    for k in 2..6{
        stock.u.simulation_ticks=48+64*k;
        soil::step(&mut stock.u);
    }
    assert_eq!((stock.u.cells[bed].species,stock.u.cells[bed].ra,stock.u.cells[bed].rb),(Soil,6,3));
    assert_eq!(budget(&stock),b);
    println!("GRASS_HUMUS_GUARD earlier_real_soil_same_owner_actual_mineral_water_transfer");
    for kind in ["cold","dry_bed","dry_root","expired","fungus","not_grass","overheated_root","side","sterile","unstable"]{
        let mut a=fixture(kind);
        let mut b=fixture(kind);
        let resource=budget(&a);
        advance(&mut a,false);advance(&mut b,true);
        assert_eq!(a.u.cells,b.u.cells,"{}",kind);
        assert_eq!(a.u.temperatures,b.u.temperatures,"{}",kind);
        assert_eq!(a.u.birth,b.u.birth,"{}",kind);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"{}",kind);
        assert_eq!(budget(&a),resource);assert_eq!(budget(&b),resource);
        println!("GRASS_HUMUS_NEGATIVE {} exact_stock",kind);
    }
    arm(false);
}
