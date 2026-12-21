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

// Native matrix observations live on the runner only. Not part of a
// persisted state, device, growing rule, or default gameplay observation.
use serde_json::json;
use serde::Serialize;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};
#[derive(Serialize)]
struct Formation{tick:u32,site:usize,root:usize,id:usize,progress:u8,formed_w:u8,formed_n:u8,
    water_to_root:u8,mineral_to_root:u8}
#[derive(Default)]
struct Observe{
    first:Option<[usize;3]>,receiving:BTreeSet<usize>,larger_progress:u64,
    formations:Vec<Formation>,latest:BTreeMap<usize,usize>,all_w:u64,all_n:u64,
}
thread_local!{
    static TRACK:RefCell<Option<Observe>>=RefCell::new(None);
    static MEALS:Cell<[u64;6]>=Cell::new([0;6]);
    static RAIN:Cell<[u64;2]>=Cell::new([0;2]);
}
pub(super) fn start_observed(on:bool){
    arm(on);
    TRACK.with(|x|assert!(x.borrow_mut().replace(Observe::default()).is_none()));
    MEALS.with(|x|x.set([0;6]));RAIN.with(|x|x.set([0;2]));
}
pub(crate) fn wants_shadow()->bool{TRACK.with(|p|p.borrow().is_some())}
pub(crate) fn first_eligible(u:&crate::Universe,i:usize,above:usize,used:bool) {
    TRACK.with(|v|{
        let mut s=v.borrow_mut();let Some(p)=s.as_mut()else{return;};
        let id=u.life_trial.as_ref().unwrap().positions[above].expect("real viable attached grass");
        p.first.get_or_insert([u.simulation_ticks as usize,i,id]);
        if used{p.larger_progress+=1;}
    });
}
pub(crate) fn newly_paid_formation(u:&crate::Universe,site:usize,root:usize,progress:u8,oldt:crate::Cell){
    TRACK.with(|v|{
        let mut s=v.borrow_mut();let Some(p)=s.as_mut()else{return;};
        assert!(armed()&&u.cells[site].species==Soil&&root+1==site);
        let t=u.life_trial.as_ref().unwrap();
        let id=t.positions[root].unwrap();
        assert_eq!(u.cells[site].ra,botany::nutrient(oldt.ra));
        assert_eq!(u.cells[site].rb,botany::water(oldt.ra));
        let f=Formation{tick:u.simulation_ticks,site,root,id,progress,formed_w:u.cells[site].rb,formed_n:u.cells[site].ra,
            water_to_root:0,mineral_to_root:0};
        assert!(p.formations.len()<100_000);
        p.latest.insert(site,p.formations.len());
        p.formations.push(f);
    });
}
pub(crate) fn in_place_uptake(u:&crate::Universe,i:usize,j:usize,dw:u8,dn:u8){
    if (dw|dn)==0 || !armed(){return;}
    TRACK.with(|v|{
        let mut s=v.borrow_mut();let Some(p)=s.as_mut()else{return;};
        let Some(&o)=p.latest.get(&j) else{return;};
        let f=&mut p.formations[o];
        if f.tick!=u.simulation_ticks||f.root!=i{return;}
        let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();
        if f.id!=id{return;}
        assert_eq!((f.water_to_root,f.mineral_to_root),(0,0));
        f.water_to_root=dw;f.mineral_to_root=dn;
        p.all_w+=u64::from(dw);p.all_n+=u64::from(dn);
        if dn>0{p.receiving.insert(id);}
    });
}
pub(super) fn print_field(u:&crate::Universe,t0:u32) {
    let p=TRACK.with(|x|x.borrow_mut().take().unwrap());
    let t=u.life_trial.as_ref().unwrap();
    for f in &p.formations {
        assert!(t.records[f.id].birth<=f.tick&&t.records[f.id].finish.is_none_or(|v|v.0>=f.tick));
        println!("R64_FORMED {}",json!(f));
    }
    let founder=p.receiving.iter().copied().filter(|&id|{
        let a=&t.records[id];a.species==Plant&&!a.arrival&&a.parent.is_none()&&a.birth==t0
    }).collect::<Vec<_>>();
    println!("R64_FIELD_TOTAL {}",json!({"on":armed(),"start":t0,"end":u.simulation_ticks,
        "first":p.first,"extra_steps":p.larger_progress,"formations":p.formations.len(),
        "roots_paid_n":p.receiving,"paid_original_founders":founder,"water_to_same_root":p.all_w,"mineral_to_same_root":p.all_n}));
}
pub(super) fn meal_types()->[u64;6]{MEALS.with(Cell::get)}
pub(super) fn climate_bodies()->[u64;2]{RAIN.with(Cell::get)}
pub(crate) fn rain(freezing:bool){RAIN.with(|v|{let mut a=v.get();a[usize::from(freezing)]+=1;v.set(a);});}
pub(crate) fn bite(t:crate::Species){
    let k=match t{Plant=>0,Seed=>1,Fungus=>2,crate::Species::TreeLeaf=>3,TreeSeed=>4,_=>5};
    MEALS.with(|v|{let mut a=v.get();a[k]+=1;v.set(a);});
}
