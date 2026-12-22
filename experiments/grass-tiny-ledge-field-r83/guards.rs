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

fn live_shelf(active:bool,overhang:&[usize],rng:u32)->Scenario {
    let mut s=stem(true,true,false);
    s.u.test_grains.tiny_ledge=active;
    let basal=s.idx(X,Y+1);
    let owner=s.u.life_trial.as_ref().unwrap().positions[basal].unwrap();
    for &x in overhang {
        let i=s.idx(x,Y+1);
        assert_eq!(s.u.cells[i].species,Species::Empty);
        s.set_with(x,Y+1,Species::Plant,18,botany::pack(2,0));
        s.u.life_trial.as_mut().unwrap().attach(owner,i,Species::Plant);
        s.u.birth[i]=s.u.birth[basal];
    }
    s.u.seed_initial_simulation(rng);
    s
}
fn same_core(a:&Scenario,b:&Scenario){
    assert_eq!(state(&a.u),state(&b.u));
    let (x,y)=(&a.u.test_grains,&b.u.test_grains);
    assert_eq!(x.grains,y.grains);assert_eq!(x.husks,y.husks);
    assert_eq!(x.born,y.born);assert_eq!(x.moves,y.moves);
    assert_eq!(x.settled,y.settled);assert_eq!(x.eaten,y.eaten);
}
fn real_paid_route(overhang:&[usize],rng:u32,opening:usize)->serde_json::Value{
    let mut a=live_shelf(false,overhang,rng);let mut b=live_shelf(true,overhang,rng);
    same_core(&a,&b);
    let mat=stock_plus_small(&a.u);
    let head=a.idx(X,Y);
    a.run(8);b.run(8);
    same_core(&a,&b);
    check_birth(&a,head,false);check_birth(&b,head,false);
    let projected=b.u.test_grains.born[0].4;
    assert!(a.u.test_grains.ledge_moves.is_empty()&&b.u.test_grains.ledge_moves.is_empty());
    let mut seen=None;
    for _ in 0..72 {
        a.run(8);b.run(8);
        verify(&a,mat);verify(&b,mat);
        let mut moved=std::collections::BTreeSet::new();
        for &(at,grain,from,to,drop) in &b.u.test_grains.ledge_moves {
            assert!(projected.contains(&grain));assert!(at>T&&moved.insert((at,grain)));
            assert_eq!(from.1,to.1);assert_eq!(drop.1,to.1+1);
            assert_eq!(from.0.abs_diff(to.0),1);
            assert!((2..=3).contains(&from.0.abs_diff(drop.0)));
            assert_eq!(from.0<to.0,from.0<drop.0);
        }
        if let Some(&step)=b.u.test_grains.settled.iter().find(|q|b.u.test_grains.ledge_moves.iter().any(|m|m.1==q.0)){
            seen=Some(step);break;
        }
    }
    let (germ,child,born,i,j,old_n,new_n,old_w,new_w)=seen.expect("real rolled grain must reach a paid and physically separate Plant emergence");
    assert_eq!(i/b.h,opening,"complete real drop through the intended open side, not its mirror");
    assert_eq!(j,i+1);assert_eq!((old_n-new_n,old_w-new_w),(1,1));
    let &(drop_at,from,to)=b.u.test_grains.first_route_drop.get(&germ).expect("actual matched aperture before paid germ");
    assert!(drop_at<born);
    assert_eq!(from.1+1,to.1);assert_eq!(to.0/2,opening);
    assert!(a.u.test_grains.ledge_moves.is_empty()&&!a.u.test_grains.settled.iter().any(|q|q.0==germ));
    let t=b.u.life_trial.as_ref().unwrap();
    assert_eq!((t.records[child].parent,t.records[child].species,t.records[child].birth),(Some(germ),Species::Plant,born));
    assert_eq!(t.records[germ].parent,Some(0));
    assert_eq!(t.records[germ].finish,Some((born,Outcome::Germinated)));
    assert_eq!(b.u.cells[i].ra,GRAIN_E);
    for _ in 0..40{b.run(8);verify(&b,mat);}
    assert_eq!(b.u.simulation_ticks,born+320);
    let t=b.u.life_trial.as_ref().unwrap();assert!(t.records[child].finish.is_none());
    let h=b.h;let u=&b.u;
    assert!(u.cells.iter().enumerate().any(|(n,cell)|cell.species==Species::Plant&&t.positions[n]==Some(child)&&
        [(n%h+1<h).then(||n+1),n.checked_sub(h),(n+h<u.cells.len()).then(||n+h)].iter().flatten()
          .any(|&q|matches!(u.cells[q].species,Species::Soil|Species::Organic))));
    json!({"seed":rng,"openingColumn":opening,"firstActualGermTick":born,"realW":1,"realN":1,
      "legacySameSeedGermAtThatClock":false,"aliveDirectRoot320":true})
}
#[test]
fn r82_actual_tiny_ledge_one_subslot_and_paid_soil() {
    let routes=[real_paid_route(&[1,2,4],53021,5),real_paid_route(&[2,4,5],73973,1)];
    for shelf in [&[][..],&[1usize,2,4,5][..]]{
        let mut a=live_shelf(false,shelf,53021);let mut b=live_shelf(true,shelf,53021);
        let mat=stock_plus_small(&a.u);
        for _ in 0..8 {
            a.run(8);b.run(8);
            verify(&a,mat);verify(&b,mat);
            same_core(&a,&b);
            assert!(b.u.test_grains.ledge_moves.is_empty());
        }
        assert!(!a.u.test_grains.born.is_empty());
    }
    println!("R82_NATIVE {}",json!({"mirroredActualPaidRoutes":routes,"ordinaryOpenPathUnchanged":true,
        "extendedSealedShelfUnchanged":true,"realSameSeedAndMatterClosed":true,"noDoubleRollPerPass":true}));
}
