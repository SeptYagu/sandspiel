use super::*;
use crate::{lifetime::Trial,scenarios::Scenario};
use serde_json::json;
const X:usize=3;
const Y:usize=4;
const T:u32=9672;

fn stem(active:bool,corrected:bool,stacked:bool)->Scenario {
    let mut s=Scenario::new(10,12);
    let bottom_y=if stacked {Y+2}else{Y+1};
    let bottom=s.idx(X,bottom_y);
    s.soil(0,bottom_y+1,10,11,4,4);
    for x in 0..10 {s.set(x,11,Species::Wall);}
    s.set_with(X,bottom_y,Species::Plant,40,botany::pack(2,0));
    Trial::start(&mut s.u,false);
    let owner=s.u.life_trial.as_ref().unwrap().positions[bottom].unwrap();
    lifecycle::born(&mut s.u,bottom);
    for y in (Y..bottom_y).rev(){
        let i=s.idx(X,y);
        // After real upward transport the middle must still have the original 4-unit payment.
        let fixture_w=if stacked&&y==Y+1 {5}else{4};
        s.set_with(X,y,Species::Plant,95,botany::pack(fixture_w,0));
        s.u.life_trial.as_mut().unwrap().attach(owner,i,Species::Plant);
        lifecycle::born(&mut s.u,i);
    }
    s.u.temperatures.fill(18);
    s.u.test_grains.enabled=active;
    s.u.test_grains.compact_terminal=corrected;
    s.u.seed_initial_simulation(53021);
    s.u.restore_simulation_ticks(T-8);
    s
}
fn state(u:&Universe)->serde_json::Value {
    json!({"time":u.simulation_ticks,"cells":u.cells,"heat":u.temperatures,"birth":u.birth,
      "weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),"shared":u.shared_bed_checkpoint(),
      "seed_births":u.grass_seed_birth_observation(),"trial":u.life_trial})
}
fn verify(s:&Scenario,budget:(u64,u64)){
    assert_eq!(stock_plus_small(&s.u),budget);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
fn check_birth(s:&Scenario,p:usize,stock_seed:bool){
    let t=s.u.life_trial.as_ref().unwrap();
    if stock_seed{
        assert_eq!(s.u.cells[p].species,Species::Seed);
        let id=t.positions[p].unwrap();
        assert_eq!(t.records[id].species,Species::Seed);
        assert_eq!((t.records[id].birth,t.records[id].parent,t.records[id].arrival),(T,Some(0),false));
        return;
    }
    assert_eq!(s.u.cells[p].species,Species::Empty);
    let mut pairs=s.u.test_grains.born.iter().filter(|r|r.1==p);
    let row=pairs.next().unwrap();
    assert!(pairs.next().is_none());
    assert_eq!((row.0,row.2),(T,0));assert!(row.3>=4*GRAIN_E as usize);
    assert_eq!(row.4.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),4);
    for &i in &row.4{
        let d=&t.records[i];
        assert_eq!((d.species,d.birth,d.parent,d.arrival,d.parts),(Species::Seed,T,Some(0),false,[1,0,0]));
        let g:Vec<_>=s.u.test_grains.grains.iter().filter(|(_,g)|g.id==i).collect();
        assert_eq!(g.len(),1);
        assert_eq!((Kernel::grid(&s.u,*g[0].0),g[0].1.w,g[0].1.e),(p,1,GRAIN_E));
    }
}
#[test]
fn r78_real_native_same_pass_compact_head(){
    let mut a=stem(false,false,true);
    let mut b=stem(true,false,true);
    let mut c=stem(true,true,true);
    let mut off=stem(false,true,true);
    assert_eq!(state(&a.u),state(&b.u));assert_eq!(state(&a.u),state(&c.u));assert_eq!(state(&a.u),state(&off.u));
    let mat=stock_plus_small(&a.u);
    let top=a.idx(X,Y);let middle=a.idx(X,Y+1);let basal=a.idx(X,Y+2);
    for s in [&mut a,&mut b,&mut c,&mut off] {
        s.run(8);assert_eq!(s.u.simulation_ticks,T);verify(s,mat);
        assert_eq!(s.u.cells[basal].species,Species::Plant);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[basal],Some(0));
        assert!(s.u.life_trial.as_ref().unwrap().records[0].finish.is_none());
    }
    assert_eq!(state(&off.u),state(&a.u));
    check_birth(&a,top,true);check_birth(&b,top,false);check_birth(&b,middle,false);check_birth(&c,top,false);
    assert!(a.u.test_grains.born.is_empty()&&a.u.test_grains.compact_blocks.is_empty());
    assert_eq!(b.u.test_grains.born.len(),2);assert!(b.u.test_grains.compact_blocks.is_empty());
    assert_eq!(c.u.test_grains.born.len(),1);assert_eq!(c.u.test_grains.compact_blocks,vec![(T,top)]);
    assert_eq!(a.u.cells[middle].species,Species::Plant);
    assert_eq!(b.u.cells[middle].species,Species::Empty);
    assert_eq!(c.u.cells[middle].species,Species::Plant);
    assert_eq!(c.u.life_trial.as_ref().unwrap().positions[middle],Some(0));
    let soil=basal+1;
    assert_eq!(c.u.cells[soil].species,Species::Soil);
    assert!(c.u.cells[soil].rb>0&&c.u.temperatures[soil]>0);
    let initial_c=(c.u.test_grains.born[0].1,c.u.test_grains.born[0].2,c.u.test_grains.born[0].3,c.u.test_grains.born[0].4);
    assert_eq!(initial_c,(b.u.test_grains.born[0].1,b.u.test_grains.born[0].2,b.u.test_grains.born[0].3,b.u.test_grains.born[0].4));

    let mut normal=stem(true,false,false);let mut fixed=stem(true,true,false);
    let control_mat=stock_plus_small(&normal.u);
    normal.run(8);fixed.run(8);
    verify(&normal,control_mat);verify(&fixed,control_mat);
    assert_eq!(state(&normal.u),state(&fixed.u));
    assert_eq!(normal.u.test_grains.grains,fixed.u.test_grains.grains);check_birth(&fixed,top,false);
    assert!(fixed.u.test_grains.compact_blocks.is_empty());
    normal.run(8);fixed.run(8);
    verify(&normal,control_mat);verify(&fixed,control_mat);
    assert_eq!(state(&normal.u),state(&fixed.u));
    assert_eq!(normal.u.test_grains.grains,fixed.u.test_grains.grains);
    assert_eq!(normal.u.test_grains.moves,fixed.u.test_grains.moves);
    assert!(!blocks_terminal_from_fresh_compact(&mut fixed.u,top));
    println!("R78_NATIVE {}",json!({"stockSingleSeed":1,"oldRealTinyBirths":8,"fixedRealTinyBirths":4,
        "sameNativePass":T,"actualBlockedLiveLowerHead":1,"rootedLivingOwnerRetained":true,
        "oneHeadControlSame":true,"onePhaseLaterSame":true,"disabledStateEqual":true,"worldMaterialClosed":true}));
}

#[test]
fn r81_real_tiny_contact_and_existing_bite_observer(){
    let mut quiet=stem(true,true,false);
    let mut seen=stem(true,true,false);
    seen.u.test_grains.observe_tiny_soil=true;
    let mat=stock_plus_small(&quiet.u);
    let mut proof=false;
    for _ in 0..64 {
        quiet.run(8);seen.run(8);
        verify(&quiet,mat);verify(&seen,mat);
        assert_eq!(state(&quiet.u),state(&seen.u));
        assert_eq!(physical_key(&quiet.u),physical_key(&seen.u));
        if let Some(&(seed,child,t,i,j,na,nb,wa,wb))=seen.u.test_grains.settled.first(){
            let q=&seen.u.test_grains.contact_order[&seed];
            let hit=q.last.unwrap();
            assert_eq!((hit.tick,hit.air,hit.soil),(t,i,j));
            assert!(hit.viable&&hit.free&&hit.density==1);
            assert_eq!((hit.nitrogen,hit.water),(na,wa));
            assert_eq!((na-nb,wa-wb),(1,1));
            let trial=seen.u.life_trial.as_ref().unwrap();
            assert_eq!(trial.records[child].parent,Some(seed));
            assert_eq!(trial.records[seed].finish,Some((t,Outcome::Germinated)));
            assert!(!quiet.u.test_grains.observe_tiny_soil&&quiet.u.test_grains.contact_order.is_empty());
            proof=true;break;
        }
    }
    assert!(proof,"actual tiny seed with paid real contact required, not a synthetic occupancy point");
    let mut a=stem(true,true,false);
    let mut b=stem(true,true,false);
    b.u.test_grains.observe_tiny_soil=true;
    for s in [&mut a,&mut b] {
        s.run(8);
        let head=s.idx(X,Y);
        check_birth(s,head,false);
        let i=s.idx(X,Y-1);let tick=s.u.simulation_ticks;
        s.set_with(X,Y-1,Species::Mite,35,botany::pack(0,0));
        s.u.life_trial.as_mut().unwrap().register(i,Species::Mite,tick,None);
        lifecycle::born(&mut s.u,i);
        let after_initialization=stock_plus_small(&s.u);
        s.u.marks.clear();
        crate::fauna::step(&mut s.u);
        assert_eq!(s.u.test_grains.eaten.len(),1);
        verify(s,after_initialization);
    }
    assert_eq!(state(&a.u),state(&b.u));assert_eq!(physical_key(&a.u),physical_key(&b.u));
    assert!(a.u.test_grains.contact_order.is_empty());
    let g=b.u.test_grains.eaten[0];let z=&b.u.test_grains.contact_order[&g];
    assert!(z.any.is_none()&&z.first.is_none()&&z.last.is_none());
    let (at,site,bed)=z.eaten.unwrap();assert!(bed.is_none());
    assert_eq!((at,site),(b.u.simulation_ticks,b.idx(X,Y)));
    let trial=b.u.life_trial.as_ref().unwrap();
    assert_eq!(trial.records[g].finish,Some((at,Outcome::Eaten)));
    println!("R81_GUARD {}",json!({"sameRealPaidSoilGerm":true,"realPreContactBite":true,
      "observerOnOffPhysicalRngEqual":true,"materialClosed":true}));
}
