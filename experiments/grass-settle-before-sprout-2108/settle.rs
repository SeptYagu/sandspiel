//! Exact native observation plus separately gated developmental treatment.
use super::{botany,lifecycle,Outcome,Scenario,Trial};
use super::super::{Cell,SandApi,Species,Universe,species};
use self::Species::{Empty,Fungus,Organic,Plant,Seed,Soil,TreeLeaf,TreeSeed,Wall};
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};
#[derive(Default)]
struct Audit {active:bool,defer:bool,calls:u32,anonymous:u32,hits:BTreeMap<usize,Hit>,meals:[u64;6]}
#[derive(Serialize)]
struct Hit {
    id:usize, first:u32, last:u32, ticks:u32, first_site:usize, last_site:usize, first_depth:u8,
    first_birth:u16, first_image:[u8;4], first_temp:i16, depth_hist:[u32;2],
}
thread_local! { static AUDIT:RefCell<Audit>=RefCell::new(Audit::default()); }
pub(super) fn configure(defer:bool){AUDIT.with(|q|*q.borrow_mut()=Audit{active:true,defer,..Audit::default()});}
pub(super) fn attempts()->u32{AUDIT.with(|q|q.borrow().calls)}
pub(super) fn meal_types()->[u64;6]{AUDIT.with(|q|q.borrow().meals)}
pub(crate) fn bite(prey:Species){
    let k=match prey{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    AUDIT.with(|q|q.borrow_mut().meals[k]+=1);
}
fn image(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
pub(crate) fn should_defer(u:&Universe,i:usize,depth:u8)->bool{
    AUDIT.with(|q|{
        let mut q=q.borrow_mut();
        if !q.active{return false;}
        assert!((1..=2).contains(&depth)&&u.cells[i].species==Seed&&u.cells[i+1].species==Organic);
        q.calls+=1;
        if let Some(id)=u.life_trial.as_ref().and_then(|t|t.positions[i]){
            let now=u.simulation_ticks;
            let v=q.hits.entry(id).or_insert_with(||Hit{id,first:now,last:now,ticks:0,
                first_site:i,last_site:i,first_depth:depth,first_birth:u.birth[i],first_image:image(u.cells[i]),
                first_temp:u.temperatures[i],depth_hist:[0,0]});
            assert!(v.last<=now);assert_eq!(v.first_birth,u.birth[i]);
            v.last=now;v.last_site=i;v.ticks+=1;v.depth_hist[(depth-1) as usize]+=1;
        }else{q.anonymous+=1;}
        q.defer
    })
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    AUDIT.with(|q|{
        let q=q.borrow();
        for (id,h) in &q.hits {
            let s=&t.records[*id];
            assert_eq!(s.species,Seed);assert_eq!(h.first_birth,lifecycle::stamp(s.birth));
            if !q.defer{assert_eq!(s.finish,Some((h.first,Outcome::Germinated)));assert_eq!(h.ticks,1);}
            if let Some((tick,_))=s.finish {assert!(tick>=h.last);}
            println!("SETTLE_HIT {}",json!({"hit":h,"emitted":s.birth,"parent":s.parent,"arrival":s.arrival,"seed_end":s.finish}));
        }
        assert_eq!(q.hits.values().map(|r|r.ticks).sum::<u32>()+q.anonymous,q.calls);
        println!("SETTLE_TOTAL {}",json!({"attempts":q.calls,"unique":q.hits.len(),"anonymous":q.anonymous,"defer":q.defer}));
    });
}
fn fixture(last:Species,stack:bool,bed:Species)->Scenario{
    let mut s=Scenario::new(9,9);
    s.u.seed_initial_simulation(31907);
    s.set_with(4,2,Seed,30,botany::pack(1,0));
    s.set_with(4,3,bed,if bed==Soil{5}else{botany::pack(4,5)},if bed==Soil{4}else{0});
    if stack{s.set_with(4,4,Organic,botany::pack(2,3),0);}
    s.set(4,if stack{5}else{4},last);
    s.set_with(4,6,Soil,5,4);
    for j in 2..=6 {let i=s.idx(4,j);s.u.temperatures[i]=20;}
    Trial::start(&mut s.u,false);
    let i=s.idx(4,2);lifecycle::born(&mut s.u,i);
    s
}
fn step(s:&mut Scenario, y:usize, parked_call:bool){
    if parked_call{botany::step_parked_seed(&mut s.u,4,y);}
    else{botany::step_cell(&mut s.u,4,y,60);}
}
fn paired(s:&mut Scenario,defer:bool,parked_call:bool)->(usize,u32){
    configure(defer);
    let i=s.idx(4,2);let mut rolls=0;
    while s.u.cells[i].species==Seed&&attempts()==0&&rolls<96 {
        step(s,2,parked_call);rolls+=1;
    }
    assert!(rolls<96);
    (rolls,attempts())
}
#[test]
fn grass_settle_seed_2108_guard(){
    for stack in [false,true] {
        let mut s=fixture(Empty,stack,Organic);let mut n=fixture(Empty,stack,Organic);
        let i=s.idx(4,2);let originals=[image(n.u.cells[i]),image(n.u.cells[i+1])];
        let marks=[n.u.birth[i],n.u.birth[i+1]];let heat=[n.u.temperatures[i],n.u.temperatures[i+1]];
        let rs=n.u.ecology_stats();let prior=n.u.life_trial.clone().unwrap();
        let pre_germination=n.u.grass_germination_observation();
        let (x,z)=paired(&mut s,false,false);let (y,k)=paired(&mut n,true,false);
        assert_eq!((x,z),(y,k));assert_eq!(z,1);
        assert_eq!(s.u.simulation_random_state(),n.u.simulation_random_state());
        assert_eq!([image(n.u.cells[i]),image(n.u.cells[i+1])],originals);
        assert_eq!([n.u.birth[i],n.u.birth[i+1]],marks);
        assert_eq!([n.u.temperatures[i],n.u.temperatures[i+1]],heat);
        assert_eq!(n.u.life_trial.as_ref(),Some(&prior));
        assert_eq!(n.u.grass_germination_observation(),pre_germination);
        assert_ne!(s.u.grass_germination_observation(),pre_germination);
        assert_eq!((s.u.cells[i].species,n.u.cells[i].species),(Plant,Seed));
        assert_eq!(&n.u.ecology_stats()[25..=26],&rs[25..=26]);
        assert_eq!(&s.u.ecology_stats()[25..=26],&rs[25..=26]);
        if stack{
            let below=n.u.cells[i+2];species::update_organic(below,SandApi{universe:&mut n.u,x:4,y:4});
            let bed=n.u.cells[i+1];species::update_organic(bed,SandApi{universe:&mut n.u,x:4,y:3});
            let seed=n.u.cells[i];species::update_seed(seed,SandApi{universe:&mut n.u,x:4,y:2});
            assert_eq!([n.u.cells[i].species,n.u.cells[i+1].species,n.u.cells[i+2].species,n.u.cells[i+3].species],[Empty,Seed,Organic,Organic]);
            let original=prior.positions[i].unwrap();
            assert_eq!(n.u.life_trial.as_ref().unwrap().positions[i+1],Some(original));
            assert_eq!(n.u.birth[i+1],marks[0]);
            n.u.marks.clear();n.u.restore_simulation_ticks(8);
            for _ in 0..96 {if n.u.cells[i+1].species==Plant{break;} step(&mut n,3,false);}
            assert_eq!(n.u.cells[i+1].species,Plant);
            let t=n.u.life_trial.as_ref().unwrap();let child=t.positions[i+1].unwrap();
            assert_eq!(t.records[child].parent,Some(original));
            assert_eq!(t.records[original].finish,Some((8,Outcome::Germinated)));
            assert_ne!(n.u.grass_germination_observation(),pre_germination);
            assert_eq!(attempts(),1);
            botany::transport(&mut n.u);
            assert!(n.u.rooted_plants[i+1]);
            n.u.life_trial.as_ref().unwrap().audit(&n.u);
            assert_eq!(&n.u.ecology_stats()[25..=26],&rs[25..=26]);
        }
    }
    for (floor,stack,bed,parked) in [(Wall,false,Organic,false),(Wall,true,Organic,false),
        (Fungus,false,Organic,false),(Empty,true,Soil,false),(Empty,true,Organic,true)]{
        let mut s=fixture(floor,stack,bed);let mut n=fixture(floor,stack,bed);
        let i=s.idx(4,2);let a=paired(&mut s,false,parked);let b=paired(&mut n,true,parked);
        assert_eq!(a,b);assert_eq!(a.1,0);
        assert_eq!((s.u.cells[i].species,n.u.cells[i].species),(Plant,Plant));
        assert_eq!(s.u.cells,n.u.cells);
        assert_eq!(s.u.life_trial,n.u.life_trial);
        assert_eq!(s.u.simulation_random_state(),n.u.simulation_random_state());
    }
    println!("SETTLE_MICRO {}",json!({"defer_depths":[1,2],"untouched_defaults":5,
        "exact_draw":true,"actual_normal_seed_and_litter_motion":true,
        "same_seed_native_germinated_and_rooted":true,"unchanged_WN_birth_identity_precommit":true}));
}

