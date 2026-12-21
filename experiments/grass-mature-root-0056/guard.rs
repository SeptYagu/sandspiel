//! R48 guard and actual paid lineage receipts; no stored fields.
use super::{Scenario,Trial,DAY_TICKS};
use super::super::{botany,lifecycle,Species,Universe};
use self::Species::{Plant,Soil,Stone};
use std::{cell::RefCell,collections::BTreeMap};
#[derive(Default)]
struct Audit {
    on:bool,start:u32,total:u64,
    days:BTreeMap<u32,u64>,
    receipts:BTreeMap<(usize,usize),[u64;5]>,
    bites:[u64;6],
}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){A.with(|q|*q.borrow_mut()=Audit{on,start,..Audit::default()});}
pub(crate) fn enabled()->bool {A.with(|q|q.borrow().on)}
pub(super) fn meal_types()->[u64;6] {A.with(|q|q.borrow().bites)}
pub(crate) fn bite(s:Species){
    let k=match s {Plant=>0,Species::Seed=>1,Species::Fungus=>2,Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    A.with(|q|q.borrow_mut().bites[k]+=1);
}
pub(crate) fn paid(u:&Universe,i:usize,k:usize,depth:usize,old_n:u8,donor_w:u8,a:u8,n:u8){
    let t=u.life_trial.as_ref().expect("R48 treatment requires independent native lineage");
    let id=t.positions[i].expect("paid mineral to untracked Plant");
    assert!(t.records[id].living()&&t.records[id].species==Plant);
    assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature));
    assert!(u.rooted_plants[i]&&old_n>=2&&donor_w>0&&a>0&&n<4);
    assert_eq!(u.cells[i].rb,botany::pack(a,n+1));
    assert_eq!((u.cells[k].species,u.cells[k].ra,u.cells[k].rb),(Soil,old_n-1,donor_w));
    assert_eq!(k,i+1+depth);
    assert_eq!(u.cells[i+1].ra,0);
    assert!((1..=3).contains(&depth));
    for j in i+1..=k{assert!(u.cells[j].species==Soil&&u.temperatures[j]>0);}
    A.with(|a|{
        let mut q=a.borrow_mut();assert!(q.on);
        let day=(u.simulation_ticks-q.start)/DAY_TICKS;
        q.total+=1;*q.days.entry(day).or_insert(0)+=1;
        let r=q.receipts.entry((id,k)).or_default();
        r[0]+=1;r[depth]+=1;r[4]=u64::from(u.simulation_ticks);
    });
}
pub(super) fn print_receipt(u:&Universe){
    A.with(|a|{
        let q=a.borrow();
        let t=u.life_trial.as_ref().unwrap();
        for (&(owner,donor),&v) in &q.receipts{
            let p=&t.records[owner];
            println!("DEEP_ROOT_PAY {}",serde_json::json!({"owner":owner,"donor":donor,"details":v,
              "birth":p.birth,"arrival":p.arrival,"parent_seed":p.parent}));
        }
        assert_eq!(q.total,q.days.values().sum::<u64>());
        assert_eq!(q.total,q.receipts.values().map(|a|a[0]).sum::<u64>());
        println!("DEEP_ROOT_TOTAL {}",serde_json::json!({"on":q.on,"total":q.total,"days":q.days,"owners_donors":q.receipts.len()}));
    });
}
#[test]
fn grass_mature_root_0056_guard(){
    const CASES:[&str;11]=["warm_dry_path","real_face_first","air_gap","stone_gap","frozen_gap","dry_donor","last_n","dry_grass","empty_support","before_maturity","already_old"];
    fn garden(name:&str)->Scenario {
        let mut s=Scenario::new(9,10);
        s.u.seed_initial_simulation(16043);
        s.set_with(3,3,Plant,65,botany::pack(if name=="dry_grass"{0}else{3},0));
        if name!="empty_support"{s.set_with(3,4,Soil,if name=="real_face_first"{1}else{0},0);}
        if name!="air_gap"{s.set_with(3,5,if name=="stone_gap"{Stone}else{Soil},0,0);}
        s.set_with(3,6,Soil,if name=="last_n"{1}else{6},if name=="dry_donor"{0}else{4});
        for y in 4..=6 {
            let i=s.idx(3,y);s.u.temperatures[i]=if name=="frozen_gap"&&y==5{-5}else{20};
        }
        Trial::start(&mut s.u,false);
        let i=s.idx(3,3);lifecycle::born(&mut s.u,i);
        // Four real 1/8-day lifecycle phases. No rule retimes any phase.
        let mature=4*lifecycle::TICKS_PER_PHASE;
        let tick=match name{"before_maturity"=>mature-8,"already_old"=>240*lifecycle::TICKS_PER_PHASE,_=>mature};
        s.u.restore_simulation_ticks(tick);
        let stage=lifecycle::stage_at(&s.u,i);
        assert!(match name {
            "before_maturity"=>matches!(stage,lifecycle::Stage::Young),
            "already_old"=>matches!(stage,lifecycle::Stage::Old),
            _=>matches!(stage,lifecycle::Stage::Mature),
        });
        s
    }
    for name in CASES {
        let (mut a,mut b)=(garden(name),garden(name));let i=b.idx(3,3);let k=b.idx(3,6);
        let before=b.u.ecology_stats();
        configure(false,0);botany::transport(&mut a.u);
        configure(true,0);botany::transport(&mut b.u);
        assert_eq!(a.u.temperatures,b.u.temperatures);
        assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.simulation_ticks,b.u.simulation_ticks);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(a.u.life_trial,b.u.life_trial);
        assert_eq!(&before[25..=26],&a.u.ecology_stats()[25..=26]);
        assert_eq!(&before[25..=26],&b.u.ecology_stats()[25..=26]);
        let total=A.with(|q|q.borrow().total);
        if name=="warm_dry_path" {
            assert_eq!(total,1);
            assert_eq!(a.u.cells[k].ra,6);assert_eq!(b.u.cells[k].ra,5);
            assert_eq!(a.u.cells[k].rb,b.u.cells[k].rb);
            assert_eq!((b.u.cells[i].species,botany::nutrient(b.u.cells[i].rb)),(Plant,1));
            assert_eq!(botany::water(a.u.cells[i].rb),botany::water(b.u.cells[i].rb));
            assert_eq!(a.u.cells[i].ra,b.u.cells[i].ra);
            for (j,(c,d)) in a.u.cells.iter().zip(&b.u.cells).enumerate(){if j!=i&&j!=k{assert_eq!(c,d);}}
            A.with(|a|{let q=a.borrow();assert_eq!(q.receipts.len(),1);assert_eq!(q.receipts.values().next().unwrap()[2],1);});
        } else {
            assert_eq!(total,0,"{}",name);assert_eq!(a.u.cells,b.u.cells,"{}",name);
            if name=="real_face_first" {assert_eq!(botany::nutrient(b.u.cells[i].rb),1);}
            if name=="empty_support" {assert_ne!(b.u.cells[i].species,Plant);}
        }
        b.u.life_trial.as_ref().unwrap().audit(&b.u);
    }
    println!("DEEP_ROOT_GUARD {}",serde_json::json!({"cases":CASES.len(),"real_debit":1,"bound":3,"rejects":10,"mature_only":true,
        "unchanged_rng_clock_water_and_life":true,"stock_priority":true}));
}
