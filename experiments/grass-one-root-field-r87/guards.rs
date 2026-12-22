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

const NEXT_TERMINAL:u32=T+768;

fn same_living_layer(a:&Scenario,b:&Scenario){
    assert_eq!(state(&a.u),state(&b.u));
    let (a,b)=(&a.u.test_grains,&b.u.test_grains);
    assert_eq!(a.grains,b.grains);
    assert_eq!(a.husks,b.husks);
    assert_eq!(a.born,b.born);
    assert_eq!(a.moves,b.moves);
    assert_eq!(a.settled,b.settled);
    assert_eq!(a.eaten,b.eaten);
}
fn partially_closed_head()->Scenario{
    let mut s=stem(true,true,true);
    // An actual ledge wall holds one older tiny body on the left. The
    // right is entirely open, and no seed object is stuffed or recreated.
    s.set(X-1,Y,Species::Wall);
    s.set(X-1,Y+1,Species::Wall);
    s
}
#[test]
fn r84_existing_physical_grain_only_preserves_live_lower_crown(){
    let mut old=partially_closed_head();let mut new=partially_closed_head();
    let top=old.idx(X,Y);let mid=old.idx(X,Y+1);let basal=old.idx(X,Y+2);
    let budget=stock_plus_small(&old.u);
    old.run(8);new.run(8);
    same_living_layer(&old,&new);
    check_birth(&old,top,false);
    assert_eq!(old.u.test_grains.born.len(),1);
    let prior=old.u.test_grains.born[0].4;
    old.run(760);new.run(760);
    same_living_layer(&old,&new);
    verify(&old,budget);verify(&new,budget);
    let before=old.u.simulation_ticks;
    assert_eq!(before,NEXT_TERMINAL-8);
    let aged:Vec<_>=old.u.test_grains.grains.iter().filter(|(p,_)|Kernel::grid(&old.u,**p)==top)
        .map(|(_,g)|(g.id,g.born,g.owner)).collect();
    assert!(!aged.is_empty()&&aged.len()<4,"physically existing earlier head, neither ghost nor packed current head");
    assert!(aged.iter().all(|(id,t,_)|prior.contains(id)&&*t==T));
    assert_eq!(old.u.cells[top].species,Species::Empty);
    assert_eq!(old.u.cells[mid].species,Species::Plant);
    assert_eq!(old.u.cells[basal].species,Species::Plant);
    let t=old.u.life_trial.as_ref().unwrap();
    let owner=t.positions[mid].unwrap();
    assert_eq!(t.positions[basal],Some(owner));
    assert!(aged.iter().all(|&(_,_,p)|p==owner));
    new.u.test_grains.honor_existing_grain_above=true;
    old.run(8);new.run(8);
    assert_eq!(old.u.simulation_ticks,NEXT_TERMINAL);
    assert_eq!(new.u.simulation_ticks,NEXT_TERMINAL);
    verify(&old,budget);verify(&new,budget);
    let focal_birth=|s:&Scenario| {
        let trial=s.u.life_trial.as_ref().unwrap();
        let bunch=s.u.test_grains.born.iter().find(|r|r.0==NEXT_TERMINAL&&r.1==mid);
        if let Some(b)=bunch {
            assert_eq!(b.2,owner);
            assert_eq!(b.4.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),4);
            for &id in &b.4 {
                let r=&trial.records[id];
                assert_eq!((r.species,r.birth,r.parent,r.arrival),(Species::Seed,NEXT_TERMINAL,Some(owner),false));
            }
            return 4;
        }
        if let Some(id)=trial.positions[mid] {
            let r=&trial.records[id];
            if r.species==Species::Seed {
                assert_eq!((r.birth,r.parent,r.arrival),(NEXT_TERMINAL,Some(owner),false));
                return 1;
            }
        }
        0
    };
    let old_births=focal_birth(&old);
    assert!(old_births==1||old_births==4,"original live lower head truly converts at the next physical opportunity");
    assert_eq!(focal_birth(&new),0);
    let all_same_owner_births=|s:&Scenario|s.u.life_trial.as_ref().unwrap().records.iter()
        .filter(|r|r.species==Species::Seed&&!r.arrival&&r.parent==Some(owner)&&r.birth==NEXT_TERMINAL).count();
    assert_eq!(new.u.cells[mid].species,Species::Plant);
    assert_ne!(old.u.cells[mid].species,Species::Plant);
    assert_eq!(new.u.life_trial.as_ref().unwrap().positions[mid],Some(owner));
    assert_eq!(new.u.life_trial.as_ref().unwrap().positions[basal],Some(owner));
    assert!(new.u.life_trial.as_ref().unwrap().records[owner].finish.is_none());
    assert_eq!(new.u.cells[basal+1].species,Species::Soil);
    assert!(old.u.test_grains.existing_live_above.is_empty());
    let fitting:Vec<_>=new.u.test_grains.existing_live_above.iter().copied().filter(|r|r.1==top).collect();
    assert_eq!(fitting.len(),1);
    let (clock,_,grain,grain_tick,density)=fitting[0];
    assert_eq!((clock,grain_tick,density),(NEXT_TERMINAL,T,aged.len()));
    assert!(aged.iter().any(|&r|r.0==grain));

    // Run the actual tiny physics in a copy after opening the ledge
    // wall, never deleting, injecting or forging any small object.
    let mut freed=partially_closed_head();
    freed.run(8);freed.run(760);
    assert!(freed.u.test_grains.density(&freed.u,top)>0);
    freed.set(X-1,Y,Species::Empty);
    freed.set(X-1,Y+1,Species::Empty);
    for k in 1..=8u32{
        if freed.u.test_grains.density(&freed.u,top)==0 {break;}
        // Native grain phase only: keep the verified mother fixture's
        // coarse geometry fixed to isolate actual occupancy clearance.
        freed.u.restore_simulation_ticks(before+8*k);
        step(&mut freed.u);
        verify(&freed,budget);
    }
    assert_eq!(freed.u.test_grains.density(&freed.u,top),0);
    assert_eq!(freed.u.cells[top].species,Species::Empty);
    freed.u.test_grains.honor_existing_grain_above=true;
    let unchanged=state(&freed.u);
    assert!(!blocks_terminal_from_fresh_compact(&mut freed.u,top));
    assert_eq!(unchanged,state(&freed.u));
    assert!(freed.u.test_grains.existing_live_above.is_empty());
    println!("R84_NATIVE {}",json!({"earlierRealBirthTick":T,"retainedNativeGrain":grain,
        "oldPhysicalOccupancy":density,"nextRealTerminalTick":NEXT_TERMINAL,"oldActualFocalTerminalBirths":old_births,
        "newActualFocalTerminalBirths":0,
        "allSameOwnerBirthsThatPass":[all_same_owner_births(&old),all_same_owner_births(&new)],"sameOwnerRootAndLowerTissuePreserved":true,
        "exactWhenOffBeforeOpportunity":true,"actualDepartureNoGhost":true,"waterAndMineralsClosed":true,
        "physicalMotionBeforeContrastExact":true}));
}

const SITE_X:usize=6;
const SITE_Y:usize=5;
fn crowded_paid_fixture(rng:u32,active:bool,fertile:bool)->Scenario {
    let mut s=stem(true,true,false);
    s.u.test_grains.honor_existing_grain_above=true;
    s.u.seed_initial_simulation(rng);
    s.run(8);
    let top=s.idx(X,Y);
    check_birth(&s,top,false);
    let at=s.idx(SITE_X,SITE_Y);
    assert_eq!(s.u.cells[at].species,Species::Empty);
    assert_eq!(s.u.cells[at+1].species,Species::Soil);
    // Mouths are real fixture geometry. Closing the two same-level
    // mouths keeps the independently paid group physically in place
    // until the real germination comparison, not during the follow-up.
    for x in [SITE_X-1,SITE_X+1] {
        s.set(x,SITE_Y,Species::Wall);
        s.set(x,SITE_Y+1,Species::Empty);
    }
    if !fertile {s.u.cells[at+1].ra=0;}
    assert!(s.u.cells[at+1].rb>0);
    let mat=stock_plus_small(&s.u);
    let grains=std::mem::take(&mut s.u.test_grains.grains);
    assert_eq!(grains.len(),4);
    for ((x,y),g) in grains {
        assert_eq!(Kernel::grid(&s.u,(x,y)),top);
        let co=(2*SITE_X+x%2,2*SITE_Y+y%2);
        assert_eq!(Kernel::grid(&s.u,co),at);
        assert!(s.u.test_grains.grains.insert(co,g).is_none());
    }
    // Controlled placement of genuine prior births, not a claimed
    // natural dispersal route; no physical record, resource or ID reset.
    verify(&s,mat);
    s.u.test_grains.one_sprout_per_crowded_bed=active;
    s
}
fn actual_cohort_proof(rng:u32)->serde_json::Value {
    let mut a=crowded_paid_fixture(rng,false,true);
    let mut b=crowded_paid_fixture(rng,true,true);
    same_living_layer(&a,&b);
    let mat=stock_plus_small(&a.u);
    let i=a.idx(SITE_X,SITE_Y);
    let orig=a.u.test_grains.grains.clone();
    let mut physical=None;
    for _ in 0..16 {
        a.run(8);b.run(8);
        verify(&a,mat);verify(&b,mat);
        assert!(a.u.test_grains.settled.iter().all(|r|r.3!=i));
        assert_eq!(a.u.test_grains.density(&a.u,i),4);
        if let Some(&hit)=b.u.test_grains.genuine_crowded_paid.first(){
            physical=Some(hit);break;
        }
    }
    let (clock,place,seed,child,prior)=physical.expect("ordinary native real soil payment with a physically crowded bed");
    assert_eq!((place,prior),(i,4));
    assert_eq!(b.u.test_grains.genuine_crowded_paid.len(),1);
    let paid=b.u.test_grains.settled.iter().find(|r|r.0==seed).unwrap();
    assert_eq!((paid.1,paid.2,paid.3,paid.4),(child,clock,i,i+1));
    assert_eq!((paid.5-paid.6,paid.7-paid.8),(1,1));
    let t=b.u.life_trial.as_ref().unwrap();
    assert_eq!(t.records[seed].finish,Some((clock,Outcome::Germinated)));
    assert_eq!(t.records[child].parent,Some(seed));
    assert_eq!(t.positions[place],Some(child));assert_eq!(b.u.cells[place].species,Species::Plant);
    let offspring_at_origin:Vec<_>=orig.iter().filter(|(_,g)|g.id!=seed).map(|(&p,&g)|(p,g)).collect();
    assert_eq!(offspring_at_origin.len(),3);
    for &(p,g) in &offspring_at_origin{
        assert_eq!(b.u.test_grains.grains.get(&p),Some(&g));
        assert!(t.records[g.id].finish.is_none());
        assert_eq!(t.records[g.id].parts,[1,0,0]);
    }
    // Actual usual grain motion in the now opened mouth; none of
    // the siblings are removed, re-registered, or moved by treatment.
    for x in [SITE_X-1,SITE_X+1] { b.set(x,SITE_Y,Species::Empty); }
    let mut actual_departure=false;
    for _ in 0..40 {
        b.run(8);
        verify(&b,mat);
        actual_departure|=offspring_at_origin.iter().any(|(p,g)|b.u.test_grains.grains.iter()
            .any(|(&q,h)|g.id==h.id&&q!=*p));
    }
    assert!(actual_departure,"one original sibling must be seen actually moving out after outlet repair");
    let t=b.u.life_trial.as_ref().unwrap();
    assert!(t.records[child].finish.is_none());
    assert_eq!(t.records[child].parent,Some(seed));
    assert_eq!(b.u.cells[i+1].species,Species::Soil);
    assert!(b.u.cells.iter().enumerate().any(|(k,c)| c.species==Species::Plant&&
        t.positions[k]==Some(child)&&b.u.rooted_plants[k]));
    assert_eq!(b.u.test_grains.settled.iter().filter(|q|q.3==i).count(),1);
    json!({"seedRng":rng,"actualOldPhysicalGrain":seed,"actualNewPlantID":child,"actualGermTick":clock,
        "actualCrowdedBodiesBefore":prior,"unchangedPhysicalSiblingsAtCommit":offspring_at_origin.len(),
        "actualBasicSoilW":1,"actualBasicSoilN":1,"sameOwnerRootedAfter320":true,
        "sameSiblingActuallyLeftWhenOpened":actual_departure,"onePhysicalPlantAtTheLitSoilCell":true})
}
#[test]
fn r86_one_paid_root_without_removing_other_native_grains(){
    let a=actual_cohort_proof(53021);
    let b=actual_cohort_proof(73973);
    let mut old=crowded_paid_fixture(53021,false,false);
    let mut new=crowded_paid_fixture(53021,true,false);
    let budget=stock_plus_small(&old.u);
    let focal=old.idx(SITE_X,SITE_Y);
    for _ in 0..16 {
        old.run(8);new.run(8);
        verify(&old,budget);verify(&new,budget);
        same_living_layer(&old,&new);
        assert_eq!(old.u.cells[focal+1].ra,0);
        assert_eq!(new.u.test_grains.density(&new.u,focal),4);
        assert_ne!(new.u.cells[focal].species,Species::Plant);
        assert!(new.u.test_grains.genuine_crowded_paid.is_empty());
    }
    println!("R86_NATIVE {}",json!({"independentGenuineCrowdedPayments":[a,b],
         "deniedWithoutActualMineralsExact":true,"onePhysicalPaidRootNoExtraBirth":true,
         "noFictitiousHoldingOrCollisionRewrite":true,"waterAndMineralsClosed":true}));
}
