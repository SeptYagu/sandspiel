//! Measurement only, independent of production's geometry and birth-stamp heuristic.
use super::{Scenario,Trial};
use super::super::{botany,climate,lifecycle,Cell,Species,Universe};
use self::Species::{Empty,Fungus,Organic,Plant,Seed,Soil,TreeLeaf,TreeSeed,Wall};
use serde::Serialize;
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Audit {active:bool,enabled:bool,paid:u64,rows:Vec<Event>,meals:[u64;6]}
#[derive(Serialize)]
pub(crate) struct Event {
    tick:u32,at:usize,donor:usize,donor_birth:u32,donor_marker:u16,
    available:u8,seed_image:[u8;4],seed_temp:i16,seed:Option<usize>,
    target:Option<Target>,eligible:u8,credit:u8,unrecovered:u8,
}
#[derive(Serialize)]
struct Target {at:usize,bed:usize,owner:usize,real_owner_chain:bool,prior:[u8;4],after:[u8;4],temperature:i16,birth:u16}
thread_local!{static AUDIT:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(enabled:bool){AUDIT.with(|a|*a.borrow_mut()=Audit{active:true,enabled,..Audit::default()});}
pub(crate) fn enabled()->bool{AUDIT.with(|a|a.borrow().enabled)}
pub(super) fn paid()->u64{AUDIT.with(|a|a.borrow().paid)}
pub(super) fn meal_types()->[u64;6]{AUDIT.with(|a|a.borrow().meals)}
pub(crate) fn bite(prey:Species){
    let k=match prey{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    AUDIT.with(|a|a.borrow_mut().meals[k]+=1);
}
fn bytes(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
pub(crate) fn before(u:&Universe,i:usize,e:u8,w:u8,n:u8,found:Option<(usize,usize)>,eligible:u8)->Option<Event>{
    if !AUDIT.with(|a|a.borrow().active){return None;}
    let t=u.life_trial.as_ref()?;
    let donor=t.positions[i]?;
    assert_eq!(t.records[donor].species,Plant);
    let target=found.map(|(at,bed)|{
        assert_eq!(at,i+1);
        assert!((1..=8).contains(&(bed-at)) && at/u.height as usize==bed/u.height as usize);
        assert!(matches!(u.cells[bed].species,Soil|Organic));
        let b=u.birth[i];assert_ne!(b,0);
        for j in at..bed {assert_eq!((u.cells[j].species,u.birth[j]),(Plant,b));}
        let owner=t.positions[at].expect("untracked actual receiving stem");
        assert!(t.records[owner].living());
        let prior=bytes(u.cells[at]);
        assert_eq!(eligible,(e-e.min(30)).min(100u8.saturating_sub(prior[1])));
        Target{at,bed,owner,real_owner_chain:(at..bed).all(|j|t.positions[j]==Some(donor)),
               prior,after:prior,temperature:u.temperatures[at],birth:b}
    });
    if target.is_none(){assert_eq!(eligible,0);}
    Some(Event{tick:u.simulation_ticks,at:i,donor,donor_birth:t.records[donor].birth,donor_marker:u.birth[i],
        available:e,seed_image:[Seed as u8,e.min(30),botany::pack(w,n),u.generation.wrapping_add(1)],
        seed_temp:u.temperatures[i],seed:None,target,eligible,credit:0,unrecovered:e-e.min(30)})
}
pub(crate) fn after(u:&Universe,record:Option<Event>,credit:u8){
    let Some(mut q)=record else {
        assert!(!AUDIT.with(|a|a.borrow().active)||credit==0,"paid event lacks a real tracked donor");
        return;
    };
    let t=u.life_trial.as_ref().unwrap();
    let who=t.positions[q.at].expect("actual seed failed to commit");
    let seed=&t.records[who];
    assert_eq!((seed.species,seed.parent,seed.birth),(Seed,Some(q.donor),q.tick));
    assert_eq!(bytes(u.cells[q.at]),q.seed_image);
    assert_eq!(u.temperatures[q.at],q.seed_temp);
    assert_eq!(u.birth[q.at],lifecycle::stamp(q.tick));
    assert!(credit<=q.eligible && (enabled()||credit==0));
    if let Some(a)=&mut q.target {
        let mut expected=a.prior;expected[1]+=credit;
        a.after=bytes(u.cells[a.at]);
        assert_eq!(a.after,expected);
        assert_eq!((t.positions[a.at],u.birth[a.at],u.temperatures[a.at]),(Some(a.owner),a.birth,a.temperature));
    }else{assert_eq!(credit,0);}
    q.credit=credit;q.seed=Some(who);q.unrecovered-=credit;
    assert_eq!(u16::from(q.seed_image[1])+u16::from(q.credit)+u16::from(q.unrecovered),u16::from(q.available));
    AUDIT.with(|a|{let mut a=a.borrow_mut();a.paid+=u64::from(credit>0);a.rows.push(q);});
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    let end=u.simulation_ticks;
    AUDIT.with(|a|{
        let a=a.borrow();let mut first=BTreeMap::<usize,u32>::new();let mut cross=BTreeSet::new();
        for r in &a.rows {
            if r.credit>0 {
                let x=r.target.as_ref().unwrap();
                if x.real_owner_chain {first.entry(x.owner).or_insert(r.tick);}
                else {cross.insert(x.owner);}
            }
            println!("STEM_HEAD {}",serde_json::to_string(r).unwrap());
        }
        // This is a same-identity endpoint after salvage, not proof that the
        // same leaf tile or energy quanta survived. The stock comparison
        // remains authoritative for root, edible and survival differences.
        let retained=first.iter().filter(|(k,when)|t.records[**k].finish.map_or(end,|f|f.0)>=**when+climate::DAY_TICKS).count();
        let mut subsequent=0;
        for r in &t.records{
            if r.species==Seed&&!r.arrival && r.parent.and_then(|k|first.get(&k)).is_some_and(|&when|r.birth>=when+climate::DAY_TICKS){subsequent+=1;}
        }
        println!("STEM_TOTAL {}",json!({"events":a.rows.len(),"paid":a.paid,"retained_same_owner_1d":retained,
            "later_direct_seeds_of_credited_owner":subsequent,"cross_receiving_owners":cross.len(),
            "distinct_same_chain_recipients":first.len()}));
    });
}

fn fixture(kind:&str)->(Scenario,usize,usize){
    let mut s=Scenario::new(9,14);
    s.u.seed_initial_simulation(17);
    let head=s.idx(3,2);let lower=s.idx(3,3);
    let e=if kind=="no_surplus"{30}else if kind=="shifted"{45}else{80};
    let w=if kind=="no_surplus"||kind=="shifted"{0}else{2};
    s.set_with(3,2,Plant,e,botany::pack(w,2));
    let independent=kind=="aliased_age_other_owner";
    if independent{s.set_with(3,3,Plant,50,botany::pack(1,1));}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,head);
    if independent{lifecycle::born(&mut s.u,lower);}
    let receiver=if kind=="saturated"{100}else if kind=="capacity_two"{98}else{50};
    if !independent&&kind!="shifted"{
        let bottom=if kind=="overlong"{11}else{3};
        for y in 3..=bottom{
            let z=s.idx(3,y);
            super::grow(&mut s.u,head,z,Plant,false);
            s.set_with(3,y,Plant,receiver,botany::pack(1,1));
            s.u.birth[z]=s.u.birth[head];
        }
    }
    match kind{
        "gap"=>s.set_with(3,5,Soil,5,4),
        "non_bed"=>s.set(3,4,Wall),
        "overlong"=>s.set_with(3,12,Soil,5,4),
        "organic"=>s.set_with(3,4,Organic,botany::pack(2,2),0),
        "shifted"=>{s.set_with(4,3,Plant,50,botany::pack(1,1));s.set_with(4,4,Soil,5,4);},
        _=>s.set_with(3,4,Soil,5,4),
    }
    if kind=="shifted" {s.u.life_trial=None;Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,head);}
    if kind=="distinct_stamp"{s.u.birth[lower]=lifecycle::stamp(climate::DAY_TICKS/8);}
    // Exact already exercised R34b stock mature phase of a day-zero plant.
    s.u.restore_simulation_ticks(10440);
    (s,head,lower)
}
fn only_image(u:&Universe)->Vec<[u8;4]>{u.cells.iter().copied().map(bytes).collect()}
#[test]
fn grass_ripe_stem_1950_native_guard(){
    for (name,expect,relation) in [("same_root",49,"own"),("capacity_two",2,"own"),("organic",49,"own"),
        ("saturated",0,"own"),("distinct_stamp",0,"none"),("gap",0,"none"),("non_bed",0,"none"),
        ("overlong",0,"none"),("no_surplus",0,"none"),("shifted",0,"not_terminal"),
        ("aliased_age_other_owner",49,"different_owner_detected_only_in_test")] {
        let (mut a,i,lower)=fixture(name);let (mut b,j,l)=fixture(name);assert_eq!((i,lower),(j,l));
        let before=a.u.ecology_stats();let rng=a.u.simulation_random_state();assert_eq!(rng,b.u.simulation_random_state());
        configure(false);botany::step_cell(&mut a.u,3,2,100);assert_eq!(paid(),0);
        configure(true);botany::step_cell(&mut b.u,3,2,100);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(a.u.simulation_random_state(),rng);
        assert_eq!(&a.u.ecology_stats()[25..=26],&before[25..=26]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&before[25..=26]);
        assert!(a.u.birth==b.u.birth && a.u.temperatures==b.u.temperatures);
        assert_eq!(a.u.life_trial,b.u.life_trial);
        let mut image=only_image(&a.u);image[lower][1]+=expect;
        assert_eq!(image,only_image(&b.u),"{}",name);
        assert_eq!(paid(),u64::from(expect>0));
        AUDIT.with(|a|{
            let a=a.borrow();
            if relation=="not_terminal" {
                assert!(a.rows.is_empty());
                assert_eq!(b.u.cells[i].species,Plant);
            }else{
                assert_eq!(a.rows.len(),1);
                let e=&a.rows[0];assert_eq!(e.credit,expect);
                assert_eq!(b.u.cells[i].species,Seed);
                assert_eq!(b.count(Seed),1);
                let target_relation=e.target.as_ref().map_or("none",|v|{
                    if v.real_owner_chain {"own"} else {"different_owner_detected_only_in_test"}
                });
                assert_eq!(target_relation,relation);
                assert_eq!(bytes(b.u.cells[i]),e.seed_image);
            }
        });
        println!("STEM_MICRO {}",json!([name,expect,relation,"seed_bytes_birth_heat_RNG_WN_exact"]));
    }
}
