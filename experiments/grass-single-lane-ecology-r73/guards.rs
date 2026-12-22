//! True native guard for conserved single-body width. No extra births.
use super::*;
use crate::lifetime::Trial;
use crate::scenarios::Scenario;
use serde_json::json;
const X:usize=3;
const TOP:usize=2;
fn set_seed(u:&mut Universe,x:usize,y:usize,e:u8,w:u8,n:u8){
    let i=u.get_index(x as i32,y as i32);
    assert_eq!(u.cells[i].species,Species::Empty);
    u.cells[i]=Cell{species:Species::Seed,ra:e,rb:botany::pack(w,n),clock:0};
    u.temperatures[i]=18;
    let tick=u.simulation_ticks;
    u.life_trial.as_mut().unwrap().register(i,Species::Seed,tick,None);
    lifecycle::born(u,i);
}
fn base(on:bool)->Scenario{
    let mut s=Scenario::new(8,9);
    s.soil(0,5,8,8,4,4);
    for x in 0..8{s.set(x,8,Species::Wall);}
    s.u.temperatures.fill(18);
    s.u.seed_initial_simulation(20651);
    Trial::start(&mut s.u,false);
    s.u.test_lanes.enabled=on;
    s
}
fn sum(u:&Universe)->(u32,u32){
    let a=u.ecology_stats();let b=u.test_lanes.balance();
    (a[25]+b.0,a[26]+b.1)
}
#[test]
fn r72_same_falling_id_keeps_whole_and_y_per_step(){
    let mut s=base(true);
    let i=s.idx(X,TOP);let j=s.idx(X,TOP+1);
    set_seed(&mut s.u,X,TOP,34,2,1);
    let raw=s.u.cells[i];let birth=s.u.birth[i];let heat=s.u.temperatures[i];let w=sum(&s.u);
    s.run(1);
    assert_eq!(s.u.test_lanes.adopted.len(),1);
    let (id,src,dst,p)=s.u.test_lanes.adopted[0];
    assert_eq!((id,src,dst),(0,i,j));
    assert_eq!(Bank::base(&s.u,p),j);
    assert!(s.u.test_lanes.moves.is_empty());
    let g=s.u.test_lanes.grains[&p];
    assert_eq!((g.id,g.cell.ra,g.cell.rb,g.temp,g.stamp),(0,raw.ra,raw.rb,heat,birth));
    assert_eq!(sum(&s.u),w);
    s.run(1);
    let k=&s.u.test_lanes;
    assert_eq!(k.moves,vec![(0,p,(p.0,p.1+1))]);
    assert_eq!(sum(&s.u),w);
    assert_eq!(s.u.life_trial.as_ref().unwrap().records.len(),1);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    println!("R72_GUARD {}",json!({"kind":"same_fall_and_distance","actualAdoption":k.adopted,"physicalMove":k.moves,"newIds":0,"closed":true}));
}
#[test]
fn r72_two_lanes_share_one_coarse_cell_without_overwrite(){
    let mut a=base(false);let mut b=base(true);
    for s in [&mut a,&mut b]{
        set_seed(&mut s.u,X,TOP,34,2,1);s.run(1);
        set_seed(&mut s.u,X,TOP-1,25,3,0);let w=sum(&s.u);s.run(5);
        assert_eq!(sum(&s.u),w);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }
    assert_eq!(a.count(Species::Seed),2);
    let p=b.idx(X,4);
    assert_eq!(a.count(Species::Seed),2);
    assert_eq!(a.u.cells[p].species,Species::Seed);
    assert_eq!(a.u.cells[p-1].species,Species::Seed);
    assert_eq!(b.u.test_lanes.count(&b.u,p),2);
    assert_eq!(b.u.test_lanes.grains.len(),2);
    assert_eq!(b.u.test_lanes.grains.keys().filter(|x|x.1==4).count(),2);
    assert_eq!(b.count(Species::Seed),0);
    assert_eq!(sum(&a.u),sum(&b.u));
    let places:Vec<_>=b.u.test_lanes.grains.iter().map(|(p,g)|(p,g.id)).collect();
    println!("R72_GUARD {}",json!({"kind":"physical_quarter_area","coarse":p,"actualSlots":places,"nativeStockRows":[3,4],"pairedWAndN":true,"newIds":0}));
}
#[test]
fn r72_same_germination_and_same_autonomous_meal(){
    let mut s=base(true);
    set_seed(&mut s.u,X,TOP,34,2,1);let w=sum(&s.u);
    for _ in 0..20{
        s.run(8);assert_eq!(sum(&s.u),w);
        if !s.u.test_lanes.roots.is_empty(){break;}
    }
    let rs=&s.u.test_lanes.roots;assert_eq!(rs.len(),1);
    let (original,child,i)=rs[0];
    assert_eq!(s.u.cells[i].species,Species::Plant);
    assert_eq!(s.u.cells[i].ra,55);
    assert_eq!((botany::water(s.u.cells[i].rb),botany::nutrient(s.u.cells[i].rb)),(3,2));
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.records[child].parent,Some(original));assert_eq!(original,0);
    t.audit(&s.u);
    let mut a=base(true);
    set_seed(&mut a.u,X,TOP,34,2,1);a.run(1);
    assert_eq!(a.u.test_lanes.grains.len(),1);
    let y=a.u.test_lanes.grains.keys().next().unwrap().1;
    let m=a.idx(X-1,y);
    a.set_with(X-1,y,Species::Mite,35,0);
    a.u.restore_simulation_ticks(8);
    let old=a.u.simulation_ticks;
    a.u.life_trial.as_mut().unwrap().register(m,Species::Mite,old,None);
    lifecycle::born(&mut a.u,m);
    let w=sum(&a.u);
    a.u.marks.clear();
    crate::fauna::step(&mut a.u);
    assert_eq!(sum(&a.u),w);
    assert_eq!(a.u.test_lanes.meals,vec![0]);
    assert_eq!((a.u.cells[m].ra,botany::water(a.u.cells[m].rb),botany::nutrient(a.u.cells[m].rb)),(65,2,2));
    assert_eq!(a.u.life_trial.as_ref().unwrap().records[0].finish,Some((8,lifecycle::Outcome::Eaten)));
    a.u.life_trial.as_ref().unwrap().audit(&a.u);
    println!("R72_GUARD {}",json!({"kind":"ordinary_root_and_whole_meal","rootEnergy":55,"rootWater":3,"rootReserve":2,
      "realNaturalMealEnergy":30,"realNaturalMealWater":2,"realNaturalMealN":2,"trueGerminatedId":original,
      "trueEatenId":a.u.test_lanes.meals[0],"closed":true,"oldBehaviors":true}));
}
#[test]
fn r72_no_departure_no_shrink(){
    let mut a=base(false);let mut b=base(true);
    for s in [&mut a,&mut b]{
        s.set(X,TOP+1,Species::Wall);
        set_seed(&mut s.u,X,TOP,30,3,1);s.run(12);
        assert!(s.u.test_lanes.adopted.is_empty());
        assert_eq!(s.count(Species::Seed),1);
    }
    assert_eq!(&a.u.cells,&b.u.cells);assert_eq!(a.u.birth,b.u.birth);
    assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(sum(&a.u),sum(&b.u));
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    println!("R72_GUARD {}",json!({"kind":"hard_negative","sameStock":true,"replacement":false}));
}

#[test]
fn r73_crowded_true_normal_expiration_and_hot_presence() {
    let mut s=base(true);
    set_seed(&mut s.u,X,TOP,34,2,1);s.run(1);
    set_seed(&mut s.u,X,TOP-1,25,3,0);s.run(5);
    let j=s.idx(X,4);
    assert_eq!(s.u.test_lanes.count(&s.u,j),2);
    let w=sum(&s.u);
    let age=lifecycle::assigned_limit_ticks(Species::Seed,0);
    s.u.restore_simulation_ticks(age);
    s.run(8);
    let k=&s.u.test_lanes;
    assert_eq!(k.death,[0,0,2]);
    assert!(k.grains.is_empty());
    assert_eq!(sum(&s.u),w);
    let t=s.u.life_trial.as_ref().unwrap();
    assert!(t.records.iter().all(|r|r.finish.is_some_and(|(_,x)|x==lifecycle::Outcome::Expired)));
    t.audit(&s.u);

    let mut hot=base(true);
    set_seed(&mut hot.u,X,TOP,34,2,1);hot.run(1);
    let p=*hot.u.test_lanes.grains.keys().next().unwrap();
    let i=Bank::base(&hot.u,p);
    hot.u.temperatures[i]=100;
    let w=sum(&hot.u);
    super::evaluate(&mut hot.u);
    assert_eq!(hot.u.test_lanes.death,[0,1,0]);
    assert_eq!(sum(&hot.u),w);
    assert_eq!(hot.u.life_trial.as_ref().unwrap().records[0].finish,Some((1,lifecycle::Outcome::Temperature)));
    hot.u.life_trial.as_ref().unwrap().audit(&hot.u);
    println!("R73_MICRO {}",json!({"kind":"closed_normal_crowd_expiry_and_heat","trueExpired":2,
       "trueOverTemperature":1,"closed":true,"newSeeds":0}));
}

#[test]
fn r73_native_order_real_germination_precedes_real_mite_meal() {
    let mut seen_root=0;
    let mut seen_seed=0;
    for random in 1..=24 {
        let mut s=base(true);
        set_seed(&mut s.u,X,TOP,34,2,1);s.run(3);
        let p=*s.u.test_lanes.grains.keys().next().unwrap();
        assert_eq!(p.1,4);
        let i=s.idx(X-1,p.1);
        s.set_with(X-1,p.1,Species::Mite,35,0);
        s.u.restore_simulation_ticks(8);
        s.u.life_trial.as_mut().unwrap().register(i,Species::Mite,8,None);
        lifecycle::born(&mut s.u,i);
        let gen=s.u.generation;
        s.u.restore_simulation_random_state(random,0x734f6b89,gen);
        s.u.marks.clear();
        let w=sum(&s.u);
        crate::ecology_work::step(&mut s.u);
        assert_eq!(sum(&s.u),w);
        if !s.u.test_lanes.roots.is_empty(){
            assert!(s.u.test_lanes.meals.is_empty());
            assert_eq!(s.u.cells[i].ra,59);
            seen_root+=1;
        }else {
            assert_eq!(s.u.test_lanes.meals,vec![0]);
            assert_eq!(s.u.cells[i].ra,65);
            seen_seed+=1;
        }
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }
    assert!(seen_root>0&&seen_seed>0);
    println!("R73_MICRO {}",json!({"kind":"real_stage_order","germinatedThenLeafBite":seen_root,
        "didNotGerminateThenSeedMeal":seen_seed,"closed":true,"trials":24}));
}
