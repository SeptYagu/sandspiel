//! R50 observer and micro fixture. No added production ancestry or save registers.
use super::{Scenario,Trial,DAY_TICKS,Outcome};
use super::super::{botany,lifecycle,Cell,Species,Universe};
use self::Species::{Empty,Plant,Seed,Soil,Wall};
use serde::Serialize;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Clone,Copy,Serialize)]
struct Paid {
    mother:usize, seed:usize, source:usize, side:usize, foot:usize, face:usize, donor:usize,
    depth:usize, tick:u32, donor_before:u8, donor_water:u8, source_vigor:u8, same_live_stem:bool,
}
#[derive(Default)]
struct Audit {on:bool,start:u32,paid:Vec<Paid>,bites:[u64;6]}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){A.with(|q|*q.borrow_mut()=Audit{on,start,..Audit::default()});}
pub(crate) fn enabled()->bool{A.with(|q|q.borrow().on)}
pub(super) fn meal_types()->[u64;6]{A.with(|q|q.borrow().bites)}
pub(crate) fn bite(s:Species){
    let k=match s{Plant=>0,Seed=>1,Species::Fungus=>2,Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    A.with(|q|q.borrow_mut().bites[k]+=1);
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn paid(u:&Universe,i:usize,j:usize,foot:usize,face:usize,donor:usize,depth:usize,before:Cell,e:u8){
    let t=u.life_trial.as_ref().expect("experimental lifetimes required");
    let mother=t.positions[i].expect("terminal Plant must have a real tracked mother");
    let seed=t.positions[j].expect("paid seed must actually exist");
    assert!(t.records[mother].living()&&t.records[mother].species==Plant);
    assert_eq!(t.records[seed].parent,Some(mother));
    assert_eq!(t.records[seed].birth,u.simulation_ticks);
    assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature));
    assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Seed,6,0));
    assert_eq!((u.cells[donor].species,u.cells[donor].ra,u.cells[donor].rb),(Soil,before.ra-1,before.rb));
    assert!(e>=36&&before.ra>=2&&before.rb>0&&(1..=3).contains(&depth));
    assert_eq!(donor,face+depth);
    let same_live_stem=(i..=foot).all(|k|t.positions[k]==Some(mother));
    A.with(|q|{let mut a=q.borrow_mut();assert!(a.on);a.paid.push(Paid{
        mother,seed,source:i,side:j,foot,face,donor,depth,tick:u.simulation_ticks,
        donor_before:before.ra,donor_water:before.rb,source_vigor:e,same_live_stem,
    });});
}
pub(super) fn print_receipt(u:&Universe){
    A.with(|q|{
        let a=q.borrow();let t=u.life_trial.as_ref().unwrap();
        let mut days=BTreeMap::<u32,usize>::new();
        for x in &a.paid {
            let bonus=&t.records[x.seed];let primary=&t.records[x.seed+1];
            assert_eq!(bonus.parent,Some(x.mother));
            assert_eq!(primary.parent,Some(x.mother));
            assert_eq!((primary.species,bonus.species),(Seed,Seed));
            assert_eq!((primary.birth,bonus.birth),(x.tick,x.tick));
            assert!(!primary.arrival&&!bonus.arrival);
            *days.entry((x.tick-a.start)/DAY_TICKS).or_default()+=1;
            println!("SEED_COMMIT_PAID {}",serde_json::to_string(x).unwrap());
        }
        println!("SEED_COMMIT_TOTAL {}",serde_json::json!({"on":a.on,"total":a.paid.len(),"days":days}));
    });
}

#[test]
fn grass_seed_commit_0208_guard(){
    const CASES:[&str;11]=[
        "real_paid","low_vigor","reserved_mineral","young_mother","different_stamp","cold_destination",
        "blocked_descent","no_real_root_face","frozen_gap","dry_donor","last_donor_n",
    ];
    fn fixture(tag:&str)->Scenario{
        let mut s=Scenario::new(9,13);
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(52175);
        s.set_with(4,3,Plant,if tag=="low_vigor"{20}else{80},
            botany::pack(if tag=="low_vigor"{0}else{2},u8::from(tag=="reserved_mineral")));
        // Alternate landing bed for the emitted seed is not the mineral
        // source. In stock motion it really falls one pixel and germinates.
        s.set_with(5,5,Soil,4,4);
        s.set(5,6,Wall);
        if tag!="no_real_root_face"{s.set_with(4,5,Soil,0,0);}
        s.set_with(4,6,Soil,0,0);
        s.set_with(4,7,Soil,if tag=="last_donor_n"{1}else{4},if tag=="dry_donor"{0}else{3});
        if tag=="blocked_descent"{s.set(3,4,Wall);s.set(5,4,Wall);}
        if tag=="cold_destination"{
            for x in [3,5]{let j=s.idx(x,3);s.u.temperatures[j]=-2;}
        }
        if tag=="frozen_gap"{let j=s.idx(4,6);s.u.temperatures[j]=-2;}
        Trial::start(&mut s.u,false);
        let i=s.idx(4,3);let foot=s.idx(4,4);
        lifecycle::born(&mut s.u,i);
        super::grow(&mut s.u,i,foot,Plant,false);
        s.u.cells[foot]=Cell{species:Plant,ra:45,rb:botany::pack(1,0),clock:0};
        s.u.birth[foot]=if tag=="different_stamp"{2}else{s.u.birth[i]};
        let tick=if tag=="young_mother"{4*lifecycle::TICKS_PER_PHASE-8}else{8800};
        s.u.restore_simulation_ticks(tick);
        s
    }
    for tag in CASES{
        let (mut a,mut b)=(fixture(tag),fixture(tag));
        let i=b.idx(4,3);let foot=b.idx(4,4);let dst=b.idx(5,3);let donor=b.idx(4,7);
        let initial=b.u.ecology_stats();
        configure(false,0);botany::step_cell(&mut a.u,4,3,100);
        configure(true,0);botany::step_cell(&mut b.u,4,3,100);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"{tag}");
        assert_eq!(a.u.temperatures,b.u.temperatures,"{tag}");
        assert_eq!(a.u.simulation_ticks,b.u.simulation_ticks,"{tag}");
        assert_eq!(&initial[25..=26],&a.u.ecology_stats()[25..=26]);
        assert_eq!(&initial[25..=26],&b.u.ecology_stats()[25..=26]);
        assert_eq!((a.u.cells[i],a.u.birth[i]),(b.u.cells[i],b.u.birth[i]));
        assert_eq!((a.u.cells[foot],a.u.birth[foot]),(b.u.cells[foot],b.u.birth[foot]));
        if tag=="real_paid"{
            let paid=A.with(|q|q.borrow().paid.clone());
            assert_eq!(paid.len(),1);
            let x=paid[0];
            assert!(x.same_live_stem);
            assert_eq!((x.source,x.side,x.foot,x.donor,x.depth),(i,dst,foot,donor,2));
            assert_eq!((a.u.cells[i].species,a.u.cells[i].ra),(Seed,30));
            assert_eq!(a.u.cells[dst].species,Empty);
            assert_eq!((b.u.cells[dst].species,b.u.cells[dst].ra,b.u.cells[dst].rb),(Seed,6,0));
            assert_eq!((a.u.cells[donor].ra,b.u.cells[donor].ra),(4,3));
            assert_eq!(a.u.cells[donor].rb,b.u.cells[donor].rb);
            assert_eq!(b.u.grass_seed_birth_observation(),vec![8800,1,1,1]);
            for j in 0..b.u.cells.len(){
                if j==dst||j==donor{continue;}
                assert_eq!(a.u.cells[j],b.u.cells[j]);
                assert_eq!(a.u.birth[j],b.u.birth[j]);
            }
            print_receipt(&b.u);
            for _ in 0..512 {
                if b.u.life_trial.as_ref().unwrap().records[x.seed].finish.is_some(){break;}
                b.u.tick();
            }
            let t=b.u.life_trial.as_ref().unwrap();
            assert_eq!(t.records[x.seed].finish.map(|p|p.1),Some(Outcome::Germinated));
            assert_eq!(t.records.iter().filter(|p|p.species==Plant&&!p.arrival&&p.parent==Some(x.seed)).count(),1);
            assert_eq!(&initial[25..=26],&b.u.ecology_stats()[25..=26]);
            t.audit(&b.u);
        }else{
            assert!(A.with(|q|q.borrow().paid.is_empty()),"{tag}");
            assert_eq!(a.u.cells,b.u.cells,"{tag}");
            assert_eq!(a.u.birth,b.u.birth,"{tag}");
            assert_eq!(a.u.life_trial,b.u.life_trial,"{tag}");
            assert_eq!(a.u.grass_seed_birth_observation(),b.u.grass_seed_birth_observation(),"{tag}");
        }
    }
    println!("SEED_COMMIT_GUARD {}",serde_json::json!({"cases":CASES.len(),"actual_extra":1,"rejects":10,
        "actual_germination":true,"primary_unchanged":true,"root_unchanged":true,"conserved_wn_rng":true,"ordinary_seed":true}));
}
