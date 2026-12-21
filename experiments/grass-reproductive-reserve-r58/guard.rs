// Native proof at the stock paid branch commit boundary only.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Plant,Seed,Soil,Wall};
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct Event { tick:u32, i:usize, j:usize, owner:Option<usize>, crown:Option<usize>,
    stamp:u16, before:(u8,u8,u8), after:(u8,u8,u8), chosen_leaf:(u8,u8,u8), deferred:bool }
#[derive(Default)]
struct Audit {
    active:bool,on:bool,start:u32,meals:[u64;6],precip:[u64;2],
    events:Vec<Event>, first_by_owner:BTreeMap<usize,u32>, ordinary:BTreeMap<usize,(usize,u32)>,
}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){A.with(|a|*a.borrow_mut()=Audit{active:true,on,start,..Audit::default()});}
pub(crate) fn enabled()->bool{A.with(|a|{let a=a.borrow();a.active&&a.on})}
fn identity(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
pub(crate) fn event(u:&Universe,i:usize,j:usize,pre:(u8,u8,u8,Cell),deferred:bool,after:(u8,u8,u8)){
    A.with(|q|{
        let mut a=q.borrow_mut();if !a.active{return;}
        assert!(u.simulation_ticks>=a.start);
        assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young));
        assert_eq!(a.on,deferred);
        let h=u.height as usize;let y=i%h;
        assert!(y>0&&y+1<h&&j%h==y&&(i/h).abs_diff(j/h)==1);
        assert_eq!((u.cells[i].species,u.cells[i+1].species,u.cells[i-1].species),(Plant,Soil,Plant));
        assert!(u.temperatures[i+1]>0);
        assert_eq!(u.birth[i],u.birth[i-1]);
        assert_eq!((pre.2,pre.3.species),(1,Empty));
        assert!(pre.0>=65);
        let owner=identity(u,i);let crown=identity(u,i-1);
        let new=u.cells[j];
        if deferred{
            assert_eq!(new,pre.3);
            assert_eq!(after,(pre.0,pre.1,pre.2));
            assert_eq!((u.cells[i].ra,u.cells[i].rb),(after.0,botany::pack(after.1,after.2)));
            assert_eq!(identity(u,j),None);
        }else{
            let w=u8::from(pre.1>0);
            assert_eq!(after,(pre.0-30,pre.1-w,0));
            assert_eq!((new.species,new.ra,new.rb),(Plant,30,botany::pack(w,0)));
            assert_eq!(u.birth[i],u.birth[j]);
            assert_eq!(owner,identity(u,j));
        }
        if let Some(m)=owner{a.first_by_owner.entry(m).or_insert(u.simulation_ticks);}
        a.events.push(Event{tick:u.simulation_ticks,i,j,owner,crown,stamp:u.birth[i],
            before:(pre.0,pre.1,pre.2),after,chosen_leaf:(new.species as u8,new.ra,new.rb),deferred});
    })
}
pub(crate) fn ordinary_seed(u:&Universe,i:usize,j:usize){
    A.with(|q|{
        let mut a=q.borrow_mut();if !a.active{return;}
        let Some(m)=identity(u,i) else{return;};
        if !a.first_by_owner.get(&m).is_some_and(|&t|t<u.simulation_ticks){return;}
        let t=u.life_trial.as_ref().unwrap();
        let k=t.positions[j].unwrap();
        assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature|lifecycle::Stage::Old));
        assert_eq!(u.cells[j].species,Seed);
        assert_eq!(t.records[k].parent,Some(m));
        assert!(!t.records[k].arrival);
        assert_eq!(t.records[k].birth,u.simulation_ticks);
        assert!(a.ordinary.insert(k,(m,u.simulation_ticks)).is_none());
    })
}
pub(crate) fn rain(frozen:bool){A.with(|r|{let mut a=r.borrow_mut();if a.active{a.precip[usize::from(frozen)]+=1;}});}
pub(crate) fn bite(s:Species){
    use self::Species::{Fungus,Mite,TreeLeaf,TreeSeed};
    let j=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,Mite=>5,_=>5};
    A.with(|r|{let mut a=r.borrow_mut();if a.active{a.meals[j]+=1;}});
}
pub(super) fn meal_types()->[u64;6]{A.with(|a|a.borrow().meals)}
pub(super) fn climate_bodies()->[u64;2]{A.with(|a|a.borrow().precip)}
pub(super) fn print_receipt(u:&Universe){
    let trial=u.life_trial.as_ref().unwrap();
    A.with(|r|{
        let a=r.borrow();
        let same=a.events.iter().filter(|v|v.owner.is_some()&&v.owner==v.crown).count();
        let reached=a.events.iter().filter_map(|v|v.owner).collect::<BTreeSet<_>>();
        assert_eq!(reached.len(),a.first_by_owner.len());
        println!("REPRO_RESERVE_TOTAL {}",json!({"on":a.on,"start":a.start,"end":u.simulation_ticks,
            "count":a.events.len(),"unique":reached.len(),"same_crown":same,
            "untracked":a.events.iter().filter(|q|q.owner.is_none()||q.crown.is_none()).count(),
            "first":a.events.first().map(|q|q.tick),"ordinary":a.ordinary.len()}));
        for v in &a.events{
            let (p,c)=(v.owner.unwrap(),v.crown.unwrap());
            for id in [p,c].iter().copied() {
                let q=&trial.records[id];
                assert_eq!(q.species,Plant);
                assert!(q.birth<=v.tick&&q.finish.is_none_or(|e|e.0>=v.tick));
            }
            println!("REPRO_RESERVE_BRANCH {}",json!(v));
        }
        for (&k,&(m,t)) in &a.ordinary{
            let q=&trial.records[k];
            assert_eq!(q.species,Seed);assert_eq!(q.parent,Some(m));assert_eq!(q.birth,t);assert!(!q.arrival);
            println!("REPRO_RESERVE_ORDINARY {}",json!({"seed":k,"mother":m,"tick":t}));
        }
    })
}

const X:usize=4;
const Y:usize=5;
fn fixture(on:bool,k:usize,rng:u32)->Scenario{
    let mut s=Scenario::new(9,12);
    s.u.seed_initial_simulation(rng);
    s.u.test_generous_ecology=k!=6;
    s.set_with(X,Y,Plant,90,botany::pack(1,if k==2{2}else if k==8{0}else{1}));
    if k==4{s.set(X,Y+1,Wall);}else{s.set_with(X,Y+1,Soil,4,4);}
    s.set(X-1,Y,Wall);
    if k==7{s.set(X+1,Y,Wall);}
    if k==9||k==10{s.set_with(X,Y-1,Plant,90,botany::pack(1,0));}
    s.u.temperatures.fill(20);
    let i=s.idx(X,Y);let upper=i-1;
    if k==5{s.u.temperatures[i+1]=0;}
    if k==11{s.u.temperatures[i]=56;}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    if !matches!(k,1|9|10) {
        super::grow(&mut s.u,i,upper,Plant,false);
        let mut c=s.u.cells[i];c.rb=botany::pack(1,0);s.u.cells[upper]=c;
    }
    if k==9{s.u.restore_simulation_ticks(DAY_TICKS/8);}
    if !matches!(k,1){lifecycle::born(&mut s.u,upper);}
    if k==3{s.u.restore_simulation_ticks(DAY_TICKS/2);}
    if k==12{s.u.restore_simulation_ticks(DAY_TICKS*40);}
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    configure(on,s.u.simulation_ticks);
    s
}
fn step(s:&mut Scenario){botany::step_cell(&mut s.u,X,Y,90);}
fn seed_rng_at(u:&mut Universe,seed:u32){
    let mut s=Scenario::new(3,3);
    s.u.seed_initial_simulation(seed);
    let r=s.u.simulation_random_state();
    let generation=u.simulation_random_state()[2] as u8;
    u.restore_simulation_random_state(r[0],r[1],generation);
}
fn ledger(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn image(u:&Universe)->(Vec<Cell>,Vec<i16>,Vec<u16>,Vec<u32>,Vec<u32>,Vec<u32>,Trial){
    (u.cells.clone(),u.temperatures.clone(),u.birth.clone(),u.simulation_random_state(),ledger(u),
      u.grass_seed_birth_observation(),u.life_trial.as_ref().unwrap().clone())
}
#[test]
fn grass_reproductive_reserve_r58_guard(){
    // Find one deterministic input draw that executes the real paid branch.
    // This is a path guard, not a selected ecological world or efficacy panel.
    let rng=(1..=256u32).find(|&r|{
        let mut s=fixture(false,0,r);step(&mut s);
        A.with(|a|a.borrow().events.len()==1)
    }).expect("ordinary paid side leaf absent from fixed draw range");
    let mut old=fixture(false,0,rng);
    let mut next=fixture(true,0,rng);
    assert_eq!(image(&old.u),image(&next.u));
    let p=old.idx(X,Y);let j=old.idx(X+1,Y);
    let m=ledger(&old.u);let bed=old.u.cells[p+1];let crown=old.u.cells[p-1];let stamp=old.u.birth[p];
    let mother=identity(&old.u,p).unwrap();
    configure(false,0);step(&mut old);
    let was=A.with(|a|a.borrow().events[0].clone());
    configure(true,0);step(&mut next);
    let now=A.with(|a|a.borrow().events[0].clone());
    assert_eq!((was.before,was.i,was.j,was.owner,was.crown),(now.before,now.i,now.j,now.owner,now.crown));
    assert_eq!((now.owner,now.crown),(Some(mother),Some(mother)));
    assert_eq!((old.u.cells[j].species,next.u.cells[j].species),(Plant,Empty));
    assert_eq!((botany::nutrient(old.u.cells[p].rb),botany::nutrient(next.u.cells[p].rb)),(0,1));
    assert_eq!((old.u.cells[p+1],next.u.cells[p+1]),(bed,bed));
    assert_eq!((old.u.cells[p-1],next.u.cells[p-1]),(crown,crown));
    assert_eq!((old.u.birth[p],next.u.birth[p]),(stamp,stamp));
    assert_eq!(old.u.grass_seed_birth_observation(),next.u.grass_seed_birth_observation());
    assert_eq!(old.u.simulation_random_state(),next.u.simulation_random_state());
    assert_eq!(ledger(&old.u),m);assert_eq!(ledger(&next.u),m);
    for s in [&old,&next].iter().copied(){s.u.life_trial.as_ref().unwrap().audit(&s.u);}
    for k in [1,2,3,4,5,6,7,8,9,11,12].iter().copied(){
        let mut a=fixture(false,k,rng);step(&mut a);
        let mut b=fixture(true,k,rng);step(&mut b);
        assert_eq!(image(&a.u),image(&b.u),"negative case {}",k);
        assert_eq!(A.with(|a|a.borrow().events.len()),0);
    }
    let mut neighbor=fixture(true,10,rng);step(&mut neighbor);
    A.with(|a|{
        let a=a.borrow();assert_eq!(a.events.len(),1);
        assert!(a.events[0].owner.is_some()&&a.events[0].crown.is_some());
        assert_ne!(a.events[0].owner,a.events[0].crown,"same stamp must not certify true ownership");
    });
    // Advance only the ordinary birth clock in this constructed fixture,
    // without granting any new resource; real lifetimes run in the matrix.
    let next_rng=(1..=256u32).find(|&r|{
        let mut s=fixture(true,0,rng);step(&mut s);
        s.u.restore_simulation_ticks(DAY_TICKS/2);seed_rng_at(&mut s.u,r);
        step(&mut s);s.u.cells[j].species==Seed
    }).expect("ordinary mature seed path absent in native fixture");
    let mut a=fixture(false,0,rng);step(&mut a);a.u.restore_simulation_ticks(DAY_TICKS/2);seed_rng_at(&mut a.u,next_rng);step(&mut a);
    let mut b=fixture(true,0,rng);step(&mut b);b.u.restore_simulation_ticks(DAY_TICKS/2);seed_rng_at(&mut b.u,next_rng);step(&mut b);
    let t=b.u.life_trial.as_ref().unwrap();
    let q=t.positions[j].unwrap();let id=t.positions[p].unwrap();
    assert_eq!((a.u.cells[j].species,b.u.cells[j].species),(Plant,Seed));
    assert_eq!((t.records[q].species,t.records[q].parent,t.records[q].birth),(Seed,Some(id),DAY_TICKS/2));
    assert!(t.records[id].finish.is_none());
    assert_ne!(q,id);assert_eq!(b.u.birth[p],stamp);
    assert_eq!(ledger(&a.u),m);assert_eq!(ledger(&b.u),m);
    for s in [&a,&b].iter().copied(){s.u.life_trial.as_ref().unwrap().audit(&s.u);}
    assert_eq!(A.with(|a|a.borrow().ordinary.len()),1);
    println!("REPRO_RESERVE_GUARD {}",json!({"positive":1,"negative":11,"same_stamp_distinct_owner_detected":true,
        "stock_actual_leaf_and_retained_present_n":true,"same_pre_cost_site_and_rng":true,
        "real_later_ordinary_seed_parentage":true,"no_first_step_birth":true,"root_crown_and_clock_unchanged":true,
        "water_mineral_closed":true,"fixture_time_jump_no_ecology_claim":true}));
}
