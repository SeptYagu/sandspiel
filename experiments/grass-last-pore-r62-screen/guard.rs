//! One actual deep pore, after all original uptake opportunities fail.
//! Present only in the isolated native test checkout.
use super::{lifecycle, Scenario, Trial, DAY_TICKS};
use crate::{botany, Species, Universe};
use self::Species::{Empty, Fire, Lava, Plant, Soil, Stone, Wall};
use std::{cell::{Cell, RefCell}, collections::BTreeSet};
use serde_json::json;

thread_local! {
    static ENABLED:Cell<bool>=Cell::new(false);
    static SHADOW:Cell<bool>=Cell::new(false);
    static MEALS:Cell<[u64;6]>=Cell::new([0;6]);
    static PRECIP:Cell<[u64;2]>=Cell::new([0;2]);
    static STOCK_SEEN:RefCell<BTreeSet<usize>>=RefCell::new(BTreeSet::new());
    static RECEIPTS:RefCell<Vec<[usize;4]>>=RefCell::new(Vec::new());
}
pub(super) fn configure(on:bool) {
    ENABLED.with(|v|v.set(on));
    SHADOW.with(|v|v.set(false));
    STOCK_SEEN.with(|v|v.borrow_mut().clear());
    MEALS.with(|v|v.set([0;6]));
    PRECIP.with(|v|v.set([0;2]));
    RECEIPTS.with(|r|r.borrow_mut().clear());
}
pub(super) fn start_observed(on:bool) {
    configure(on);
    SHADOW.with(|v|v.set(true));
}
pub(super) fn meal_types()->[u64;6]{MEALS.with(Cell::get)}
pub(super) fn climate_bodies()->[u64;2]{PRECIP.with(Cell::get)}
pub(crate) fn rain(freezing:bool){PRECIP.with(|cell|{let mut a=cell.get();a[usize::from(freezing)]+=1;cell.set(a);});}
pub(crate) fn bite(v:Species){
    let k=match v {Plant=>0,Species::Seed=>1,Species::Fungus=>2,
        Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    MEALS.with(|cell|{let mut a=cell.get();a[k]+=1;cell.set(a);});
}
pub(super) fn print_field(u:&Universe, t0:u32){
    let r=take();let t=u.life_trial.as_ref().unwrap();
    assert!(r.len()<=300000,"honest native logging admission");
    let mut owners=BTreeSet::new();
    let mut previous=t0 as usize;
    for &[stamp,own,i,d] in &r{
        assert!(stamp>=previous);previous=stamp;
        let p=&t.records[own];
        assert_eq!(p.species,Plant);
        let elapsed=stamp as u32;
        assert!(p.birth<=elapsed&&p.finish.is_none_or(|f|elapsed<=f.0));
        owners.insert(own);
        println!("R62_FIELD_ELIGIBLE {}",json!({"tick":stamp,"owner":own,"src":i,"donor":d,
            "owner_birth":p.birth,"owner_finish":p.finish,"own_plant":p.parent,"arrival":p.arrival}));
    }
    println!("R62_FIELD_TOTAL {}",json!({"on":ENABLED.with(Cell::get),"start":t0,"end":u.simulation_ticks,
        "opportunities":r.len(),"owners":owners.len(),"first":r.first()}));
}
pub(super) fn take()->Vec<[usize;4]> {RECEIPTS.with(|v|std::mem::take(&mut *v.borrow_mut()))}

pub(crate) fn after_ordinary_transport(u:&mut Universe,i:usize,y:usize,h:usize) {
    let active=ENABLED.with(Cell::get);
    if !(active||SHADOW.with(Cell::get)) || y+3>=h || u.cells[i].species!=Plant ||
        botany::water(u.cells[i].rb)!=0 ||
        !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i]) ||
        !matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature){return;}
    let near=[(y>0).then(||i-1),Some(i+1),i.checked_sub(h),(i+h<u.cells.len()).then(||i+h)];
    if near.iter().flatten().any(|&k|matches!(u.cells[k].species,Fire|Lava)) {return;}
    let path=[i+1,i+2,i+3];
    if !path.iter().all(|&k|u.cells[k].species==Soil&&u.temperatures[k]>0) {return;}
    if [u.cells[i+1].rb,u.cells[i+2].rb,u.cells[i+3].rb]!=[0,0,1] {return;}
    // This only executes after the original direct and contiguous-face
    // passes. There is no partial soil or nutrient update.
    let donor=i+3;
    let own=u.life_trial.as_ref().expect("real trial when enabled").positions[i]
        .expect("actual living recipient");
    let stem=u.life_trial.as_ref().unwrap();
    assert_eq!(stem.records[own].species,Plant);
    assert!(stem.records[own].living());
    if active {
        u.cells[donor].rb=0;
        u.cells[i].rb=botany::pack(1,botany::nutrient(u.cells[i].rb));
    }
    if active||STOCK_SEEN.with(|v|v.borrow_mut().insert(own)){
        RECEIPTS.with(|r|r.borrow_mut().push([u.simulation_ticks as usize,own,i,donor]));
    }
}
const X:usize=2;
const Y:usize=2;
const H:usize=8;
fn fixture(case:usize)->Scenario{
    let mut s=Scenario::new(5,H);
    let elapsed=match case {6=>100,7=>DAY_TICKS*29+99,8=>DAY_TICKS*40+99,_=>DAY_TICKS*8+99};
    s.u.seed_initial_simulation(4102026);
    s.u.test_root_contiguous_reach=true;
    s.u.test_shared_bed=true;
    s.u.temperatures.fill(18);
    let p=s.idx(X,Y);
    s.set_with(X,Y,Plant,42,botany::pack(if case==4 {1}else{0},0));
    for d in 1..=3{
        s.set_with(X,Y+d,Soil,if d==1{0}else{7},if d==3{1}else{0});
    }
    s.set(X,Y+4,Stone);
    match case {
        1=>s.u.cells[p+1].rb=1,
        2=>s.u.cells[p+2].rb=1,
        3=>s.set_with(X+1,Y,Soil,2,1),
        5=>s.set(X,Y+2,Wall),
        9=>s.u.temperatures[p+2]=0,
        10=>s.u.cells[p+3].rb=2,
        11=>s.u.cells[p+3].rb=0,
        12=>s.set(X,Y+1,Empty),
        13=>s.u.temperatures[p]=44,
        14=>s.set(X-1,Y,Fire),
        _=>{},
    }
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,p);
    s.u.restore_simulation_ticks(elapsed);
    match case {
        6=>assert!(matches!(lifecycle::stage_at(&s.u,p),lifecycle::Stage::Young)),
        7=>assert!(matches!(lifecycle::stage_at(&s.u,p),lifecycle::Stage::Old)),
        8=>assert!(matches!(lifecycle::stage_at(&s.u,p),lifecycle::Stage::Expired)),
        _=>assert!(matches!(lifecycle::stage_at(&s.u,p),lifecycle::Stage::Mature)),
    }
    s
}
#[test]
fn grass_last_pore_r62_guard(){
    let mut out=Vec::new();
    for case in 0..15{
        let (mut stock,mut candidate)=(fixture(case),fixture(case));
        let p=stock.idx(X,Y);
        let opening=stock.u.ecology_stats()[25..27].to_vec();
        let rng=stock.u.simulation_random_state();
        let t0=stock.u.simulation_ticks;
        let born=stock.u.birth[p];
        assert_eq!(stock.u.cells,candidate.u.cells);
        configure(false);
        botany::transport(&mut stock.u);
        assert!(take().is_empty());
        configure(true);
        botany::transport(&mut candidate.u);
        let receipt=take();
        configure(false);
        assert_eq!(&stock.u.ecology_stats()[25..27],opening.as_slice());
        assert_eq!(&candidate.u.ecology_stats()[25..27],opening.as_slice());
        assert_eq!(stock.u.simulation_random_state(),rng);
        assert_eq!(candidate.u.simulation_random_state(),rng);
        assert_eq!(stock.u.simulation_ticks,t0);
        assert_eq!(candidate.u.simulation_ticks,t0);
        assert_eq!(stock.u.temperatures,candidate.u.temperatures);
        assert_eq!(stock.u.birth,candidate.u.birth);
        assert_eq!(stock.u.shared_bed_checkpoint(),candidate.u.shared_bed_checkpoint());
        assert_eq!(stock.u.life_trial.as_ref().unwrap().positions,candidate.u.life_trial.as_ref().unwrap().positions);
        if case==0 {
            let owner=candidate.u.life_trial.as_ref().unwrap().positions[p].unwrap();
            assert_eq!(receipt,vec![[t0 as usize,owner,p,p+3]]);
            assert_eq!(candidate.u.birth[p],born);
            assert_eq!(candidate.u.cells[p].species,Plant);
            assert_eq!(candidate.u.cells[p].ra,stock.u.cells[p].ra);
            assert_eq!((botany::water(stock.u.cells[p].rb),botany::water(candidate.u.cells[p].rb)),(0,1));
            assert_eq!(botany::nutrient(stock.u.cells[p].rb),botany::nutrient(candidate.u.cells[p].rb));
            assert_eq!((stock.u.cells[p+3].rb,candidate.u.cells[p+3].rb),(1,0));
            let mut restored=candidate.u.cells.clone();
            restored[p].rb=stock.u.cells[p].rb;restored[p+3].rb=stock.u.cells[p+3].rb;
            assert_eq!(restored,stock.u.cells);
        }else{
            assert!(receipt.is_empty(),"physical negative {case}");
            assert_eq!(stock.u.cells,candidate.u.cells);
        }
        out.push(json!({"case":case,"moves":receipt,"budget":opening,"rng":rng,"identicalOtherBytes":true}));
    }
    println!("R62_LAST_PORE_MICRO {}",json!({"witnesses":out}));
}
