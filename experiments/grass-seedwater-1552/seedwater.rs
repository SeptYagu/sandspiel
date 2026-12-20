//! Test-only exact seed identity, physical W/N and actual stock mite meals.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,climate,lifecycle,Cell,Species,Universe};
use self::Species::{Empty,Fungus,Plant,Seed,Soil,TreeLeaf,TreeSeed,Wall};
use rand::Rng;
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default)]
struct Audit {on:bool,paid:u64,rows:BTreeMap<usize,Exposure>,meals:[u64;6]}
#[derive(Serialize)]
struct Exposure {seed:usize,birth:u32,first:u32,last:u32,pocket_at_first:[u8;2],
    shallow_n:u8,lower_w:u8,paid:Option<(u32,usize,u8)>}
thread_local!{static AUDIT:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool){AUDIT.with(|a|*a.borrow_mut()=Audit{on,..Audit::default()});}
pub(super) fn paid()->u64{AUDIT.with(|a|a.borrow().paid)}
pub(super) fn meal_types()->[u64;6]{AUDIT.with(|a|a.borrow().meals)}
pub(crate) fn bite(_u:&Universe,prey:Species){
    let k=match prey{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    AUDIT.with(|a|a.borrow_mut().meals[k]+=1);
}
pub(crate) fn eligible(u:&Universe,i:usize)->bool{
    let seed=u.cells[i];let cap=u.cells[i+1];let deep=u.cells[i+2];
    assert_eq!((seed.species,cap.species,deep.species),(Seed,Soil,Soil));
    assert!((2..=botany::MAX_WATER).contains(&botany::water(seed.rb)) && cap.rb==0 && cap.ra>0 && deep.rb>0 &&
            u.temperatures[i+1]>0 && u.temperatures[i+2]>0);
    let tick=u.simulation_ticks;
    AUDIT.with(|a|{
        let mut a=a.borrow_mut();
        if let Some(t)=&u.life_trial {
            let id=t.positions[i].expect("untracked direct seed");
            assert_eq!(t.records[id].species,Seed);assert!(t.records[id].finish.is_none());
            let e=a.rows.entry(id).or_insert(Exposure{seed:id,birth:t.records[id].birth,first:tick,last:tick,
                pocket_at_first:[botany::water(seed.rb),botany::nutrient(seed.rb)],shallow_n:cap.ra,lower_w:deep.rb,paid:None});
            e.last=tick;
        }
        a.on
    })
}
pub(crate) fn germinated(u:&Universe,i:usize,before:Cell){
    let after=u.cells[i];
    assert_eq!(after.species,Plant);
    assert!(u.cells[i+1].species==Soil&&u.cells[i+1].rb==0&&u.cells[i+2].species==Soil&&u.cells[i+2].rb>0);
    assert_eq!(botany::water(after.rb),botany::water(before.rb));
    let added_n=u8::from(botany::nutrient(before.rb)<botany::MAX_RESERVE);
    assert_eq!(botany::nutrient(after.rb),botany::nutrient(before.rb)+added_n);
    AUDIT.with(|a|{
        let mut a=a.borrow_mut();assert!(a.on);a.paid+=1;
        if let Some(t)=&u.life_trial {
            let child=t.positions[i].expect("new Plant isn't physically tracked");
            let id=t.records[child].parent.expect("independent Plant missing germinated seed parent");
            assert_eq!(t.records[id].finish,Some((u.simulation_ticks,Outcome::Germinated)));
            let e=a.rows.get_mut(&id).expect("dry bed birth was not actually eligible");
            assert_eq!(e.last,u.simulation_ticks);
            assert!(e.paid.replace((u.simulation_ticks,child,added_n)).is_none());
        }
    });
}
pub(super) fn print_receipt(){
    AUDIT.with(|a|{
        let a=a.borrow();println!("WETSEED_TOTAL {}",json!({"paid":a.paid,"eligible":a.rows.len()}));
        for e in a.rows.values(){println!("WETSEED_OWNER {}",serde_json::to_string(e).unwrap());}
    });
}
fn first_true_seed()->u32{
    let mut s=Scenario::new(3,3);let cap=if s.u.generous_ecology(){2}else{4};
    for i in 1..=512{
        s.u.seed_initial_simulation(i);if s.u.rng.gen_range(0..cap)==0{return i;}
    }
    panic!("no success in deterministic guard seed range")
}
fn fixture(kind:&str,seed:u32)->(Scenario,usize){
    let mut s=Scenario::new(9,12);let (x,y)=(4,5);let i=s.idx(x,y);
    s.u.seed_initial_simulation(seed);
    s.set_with(x,y,Seed,6,botany::pack(if kind=="dry_seed"{0}else if kind=="thin_seed"{1}else if kind=="overpacked"{7}else{2},0));
    s.set_with(x,y+1,Soil,if kind=="no_fertility"{0}else{2},if kind=="old_wet"{1}else{0});
    s.set_with(x,y+2,Soil,4,if kind=="deep_dry"{0}else{1});
    match kind{
        "deep_frozen"=>s.u.temperatures[i+2]=0,
        "top_frozen"=>s.u.temperatures[i+1]=0,
        "gap"=>{s.set(x,y+2,Empty);s.set_with(x,y+3,Soil,4,3);},
        "deep_wall"=>s.set(x,y+2,Wall),
        "heavy_cover"=>for row in 1..=4{s.set_with(x,row,Soil,2,2);},
        "cold_seed"=>s.u.temperatures[i]=2,
        "extreme"=>s.u.temperatures[i]=56,
        _=>{},
    }
    Trial::start(&mut s.u,false);
    if kind=="expired"{lifecycle::born(&mut s.u,i);}
    s.u.restore_simulation_ticks(if kind=="expired"{101*climate::DAY_TICKS}else{8});
    (s,i)
}
fn image(s:&Scenario)->Vec<(u8,u8,u8,u8,u16,i16)>{
    s.u.cells.iter().zip(&s.u.birth).zip(&s.u.temperatures)
        .map(|((c,b),t)|(c.species as u8,c.ra,c.rb,c.clock,*b,*t)).collect()
}
#[test]
fn grass_seedwater_1552_native_guard(){
    let seed=first_true_seed();
    let (mut wet,j)=fixture("old_wet",seed);configure(false);botany::step_cell(&mut wet.u,4,5,100);
    assert_eq!(wet.u.cells[j].species,Plant);
    let exact_changed_rng=wet.u.simulation_random_state();
    for kind in ["own_wet_cap","old_wet","dry_seed","thin_seed","no_fertility","deep_dry",
                 "deep_frozen","top_frozen","gap","deep_wall","heavy_cover","parked","cold_seed","extreme","expired","overpacked"] {
        let (mut a,i)=fixture(kind,seed);let (mut b,k)=fixture(kind,seed);assert_eq!(i,k);
        let ancestor=a.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        let initial=a.u.ecology_stats();let before=a.u.simulation_random_state();
        assert_eq!(before,b.u.simulation_random_state());
        let step=|s:&mut Scenario|{if kind=="parked"{botany::step_parked_seed(&mut s.u,4,5);}
                                   else{botany::step_cell(&mut s.u,4,5,100);}};
        configure(false);step(&mut a);assert_eq!(paid(),0);
        configure(true);step(&mut b);
        assert_eq!(&a.u.ecology_stats()[25..=26],&initial[25..=26]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&initial[25..=26]);
        if kind=="own_wet_cap" {
            assert_eq!(paid(),1);assert_eq!(a.u.cells[i].species,Seed);
            assert_eq!(b.u.cells[i].species,Plant);
            assert_eq!(b.u.cells[i].rb,botany::pack(2,1));
            assert_eq!([a.u.cells[i+1].rb,a.u.cells[i+2].rb],[0,1]);
            assert_eq!([b.u.cells[i+1].rb,b.u.cells[i+2].rb],[0,1]);
            assert_eq!([a.u.cells[i+1].ra,a.u.cells[i+2].ra],[2,4]);
            assert_eq!([b.u.cells[i+1].ra,b.u.cells[i+2].ra],[1,4]);
            assert_eq!(before,a.u.simulation_random_state());
            assert_eq!(exact_changed_rng,b.u.simulation_random_state());
            let t=b.u.life_trial.as_ref().unwrap();
            let child=t.positions[i].unwrap();assert_ne!(ancestor,child);
            assert_eq!(t.records[child].parent,Some(ancestor));
            assert_eq!(t.records[ancestor].finish,Some((8,Outcome::Germinated)));
            botany::transport_at(&mut b.u,&[i]);assert!(b.u.rooted_plants[i]);
            assert_eq!(b.u.life_trial.as_ref().unwrap().positions[i],Some(child));
            println!("WETSEED_MICRO {}",json!([kind,"same_seed_conserved_native_germination",1]));
        }else{
            assert_eq!(image(&a),image(&b),"{}",kind);assert_eq!(a.u.life_trial,b.u.life_trial,"{}",kind);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"{}",kind);assert_eq!(paid(),0);
            let expected=if kind=="old_wet"{Plant}else if matches!(kind,"extreme"|"expired"){Species::Organic}else{Seed};assert_eq!(a.u.cells[i].species,expected);
            println!("WETSEED_MICRO {}",json!([kind,"stock_bytes_equal",0]));
        }
    }
}
