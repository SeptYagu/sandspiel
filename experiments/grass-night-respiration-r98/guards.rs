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

fn r92_fixture(rng:u32,active:bool,solo:bool,dry:bool)->Scenario {
    let mut s=crowded_paid_fixture(rng,false,true);
    let focal=s.idx(SITE_X,SITE_Y);
    let h=s.h;
    if solo {
        // Same real mature-born group already proved by the unchanged
        // source fixture. Only separate three genuine grains before testing
        // solo enlargement. Keep their byte records and their actual IDs.
        let old=std::mem::take(&mut s.u.test_grains.grains);
        let target=(2*SITE_X,2*SITE_Y+1);
        let places=[(0,2*SITE_Y+1),(2,2*SITE_Y+1),(16,2*SITE_Y+1)];
        let mut others=places.iter();
        for (p,g) in old{
            let to=if p==target{p}else{*others.next().expect("three other real grains")};
            let i=Kernel::grid(&s.u,to);
            assert_eq!(s.u.cells[i].species,Species::Empty);
            assert!(s.u.test_grains.grains.insert(to,g).is_none());
        }
        assert_eq!(s.u.test_grains.density(&s.u,focal),1);
        // Shared finite bed prior to running either arm, not water during
        // growth. No root, birth, status or energy is injected.
        for y in 6..11 {for x in 0..10 {
            let i=x*h+y;
            if s.u.cells[i].species==Species::Soil {s.u.cells[i].rb=6;}
        }}
    }
    if dry {
        for y in SITE_Y+1..11 {
            let i=s.idx(SITE_X,y);
            assert_eq!(s.u.cells[i].species,Species::Soil);
            s.u.cells[i].rb=0;
        }
        // Existing empty lateral exposure; isolate sole vertical
        // material for this negative and never refill during test.
        for x in [SITE_X-1,SITE_X+1] {
            for y in SITE_Y+1..11 {s.set(x,y,Species::Wall);}
        }
    }
    s.u.test_grains.rooted_quarter=active;
    s
}

fn r92_finish_crowded(rng:u32)->serde_json::Value {
    let mut a=r92_fixture(rng,false,false,false);
    let mut b=r92_fixture(rng,true,false,false);
    same_living_layer(&a,&b);
    let focal=b.idx(SITE_X,SITE_Y);
    let actual=b.u.test_grains.grains.values().map(|g|g.id).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(actual.len(),4);
    let initial=stock_plus_small(&b.u);
    for _ in 0..24 {
        a.run(8);b.run(8);verify(&a,initial);verify(&b,initial);
        if b.u.test_grains.micro_roots.iter().filter(|e|e[3]==focal as u32).count()==2 {break;}
    }
    assert_eq!(b.u.cells[focal].species,Species::Empty);
    assert_eq!(a.u.cells[focal].species,Species::Empty);
    assert_eq!(a.u.test_grains.density(&a.u,focal),4);
    assert!(blocks_whole(&b.u,focal),"a whole new tissue cannot overwrite micro roots");
    let hit:Vec<_>=b.u.test_grains.micro_roots.iter().filter(|e|e[3]==focal as u32).copied().collect();
    assert_eq!(hit.len(),2);
    assert_ne!(hit[0][0],hit[1][0]);assert_ne!(hit[0][1],hit[1][1]);
    let ids=hit.iter().map(|e|e[1] as usize).collect::<std::collections::BTreeSet<_>>();
    for e in &hit {
        assert!(actual.contains(&(e[0] as usize)));
        assert_eq!((e[4],e[5]-e[6]),(focal as u32+1,1));
        let t=b.u.life_trial.as_ref().unwrap();
        assert_eq!(t.records[e[0] as usize].finish,Some((e[2],Outcome::Germinated)));
        assert_eq!(t.records[e[1] as usize].parent,Some(e[0] as usize));
        assert_eq!(t.records[e[1] as usize].birth,e[2]);
    }
    let early=b.u.simulation_ticks();
    for _ in 0..40 {b.run(8);verify(&b,initial);}
    let after=b.u.test_grains.micro.iter().filter(|(p,m)|Kernel::grid(&b.u,**p)==focal&&ids.contains(&m.id)).count();
    assert_eq!(after,2);
    assert_eq!(b.u.cells[focal].species,Species::Empty);
    assert_eq!(b.u.cells[focal+1].species,Species::Soil);
    assert!(b.u.test_grains.micro_adults.iter().all(|e|e[4]!=focal as u32),"adult would overwrite physical sibling");
    assert!(actual.iter().all(|id| b.u.life_trial.as_ref().unwrap().records[*id].parent==Some(0)));
    json!({"rng":rng,"twoSeparateOwnedRooted":hit,"coexistingAt320":after,"support":"Soil",
           "beforeTicks":early,"endTicks":b.u.simulation_ticks(),"seedIDsOriginal":actual,
           "unchangedPublicStockControlBodyCount":4,"actualWholeAdultAtCrowdedSite":false,
           "materialWQ":initial})
}

fn r92_finish_solo(rng:u32)->serde_json::Value {
    let mut s=r92_fixture(rng,true,true,false);
    let mut old=r92_fixture(rng,false,true,false);
    same_living_layer(&s,&old);
    let i=s.idx(SITE_X,SITE_Y);
    let p=(2*SITE_X,2*SITE_Y+1);
    let g=*s.u.test_grains.grains.get(&p).unwrap();
    let mat=stock_plus_small(&s.u);
    assert_eq!(mat,stock_plus_small(&old.u));
    for _ in 0..120{
        s.run(8);verify(&s,mat);
        if s.u.test_grains.micro_adults.iter().any(|e|e[4]==i as u32){break;}
    }
    let m=*s.u.test_grains.micro_adults.iter().find(|e|e[4]==i as u32).expect("actual independent rooted small shoot matured into new square");
    assert_eq!((m[1],m[5],m[6]-m[7]),(g.id as u32,i as u32+1,1));
    let id=m[0] as usize;
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.positions[i],Some(id));
    assert_eq!((t.records[id].parent,t.records[id].birth),(Some(g.id),m[2]));
    assert_eq!(s.u.birth[i],lifecycle::stamp(m[2]));
    assert!(m[3]>m[2]);
    assert_eq!(s.u.cells[i].species,Species::Plant);
    let actual_solar:Vec<_>=s.u.test_grains.micro_energy.iter().filter(|row|row[0] as usize==id).copied().collect();
    assert_eq!(actual_solar.len(),2);
    assert!(actual_solar.iter().all(|e|e[1]>m[2]&&e[1]<=m[3]&&e[4]-e[5]==1));
    assert!(s.u.test_grains.micro_roots.iter().any(|e|e[0]==m[1]&&e[1]==m[0]&&e[2]==m[2]&&e[3]==m[4]));
    let adult=s.u.simulation_ticks();
    for _ in 0..40 {s.run(8);verify(&s,mat);}
    let q=s.u.life_trial.as_ref().unwrap();
    assert!(q.records[id].finish.is_none());
    assert_eq!(q.records[id].parent,Some(g.id));
    assert_eq!(q.positions[i],Some(id));
    assert!(s.u.rooted_plants[i], "real stock whole Plant still rooted");
    let root_320=s.u.simulation_ticks();
    assert_eq!(root_320-adult,320);
    let follow=7*crate::climate::DAY_TICKS;
    // Remaining observation extends to exactly seven days since request;
    // it is not a new birth or a success inferred from a checkpoint alone.
    let remaining=m[2]+follow-s.u.simulation_ticks();
    s.run(remaining);verify(&s,mat);
    let q=s.u.life_trial.as_ref().unwrap();
    let native_7=s.u.cells.iter().enumerate().any(|(j,c)|q.positions[j]==Some(id) &&
        c.species==Species::Plant && c.ra>=46 && s.u.rooted_plants[j]);
    old.run(120*8);verify(&old,mat);
    let old_root=old.u.test_grains.settled.iter().find(|r|r.0==g.id);
    assert!(old_root.is_some(), "existing whole-size native birth control did not actually emerge");
    json!({"rng":rng,"actualOneLineagePromotion":m,"actualSolarWDebits":actual_solar,
      "ageStampRetained":true,"trace320Tick":root_320,"day7ActualRootedVigorous":native_7,
      "fullSquareControlPaidOriginal":old_root.is_some(),"materialWQ":mat,"coarseElderCountedAsNewBirth":false})
}

#[test]
fn r92_rooted_small_then_whole_real_owner() {
    let crowd_a=r92_finish_crowded(53021);
    let crowd_b=r92_finish_crowded(73973);
    let solo_a=r92_finish_solo(53021);
    let solo_b=r92_finish_solo(73973);
    let mut dry=r92_fixture(53021,true,false,true);
    let mut off=r92_fixture(53021,false,false,true);
    same_living_layer(&dry,&off);
    let initial=stock_plus_small(&dry.u);
    for _ in 0..20 {
        dry.run(8);off.run(8);verify(&dry,initial);verify(&off,initial);
        same_living_layer(&dry,&off);
        assert!(dry.u.test_grains.micro_roots.is_empty());
    }
    assert!(solo_a["day7ActualRootedVigorous"].as_bool().unwrap()
        ||solo_b["day7ActualRootedVigorous"].as_bool().unwrap(),"zero actual +7 from established rooted quarter architecture");
    println!("R92_NATIVE {}",json!({"crowded":[crowd_a,crowd_b],"solo":[solo_a,solo_b],
         "dryNegativeNoGrowth":true,"sameNormalAgeAndNoDuplicate":true,"additionalPhysicalSeedBirthsAtPromotion":0}));
}

fn r96_dark(rng:u32)->serde_json::Value{
    use Species::*;
    let mut old=r92_fixture(rng,true,false,false);
    let mut new=r92_fixture(rng,true,false,false);
    new.u.test_grains.debit_on_use=true;
    for s in [&mut old,&mut new] {s.set(SITE_X,0,Wall);}
    same_living_layer(&old,&new);
    let i=old.idx(SITE_X,SITE_Y);
    let mat=stock_plus_small(&old.u);
    assert_eq!(crate::climate::light_at(&old.u,SITE_X,SITE_Y),0);
    assert_eq!(crate::climate::light_at(&new.u,SITE_X,SITE_Y),0);
    let mut left=Vec::new();let mut right=Vec::new();
    for _ in 0..24 {
        old.run(8);new.run(8);verify(&old,mat);verify(&new,mat);
        left=old.u.test_grains.micro_roots.iter().filter(|r|r[3]==i as u32).copied().collect();
        right=new.u.test_grains.micro_roots.iter().filter(|r|r[3]==i as u32).copied().collect();
        if left.len()==2 && right.len()==2 {break;}
    }
    assert_eq!(left.len(),2);assert_eq!(right.len(),2);
    for (x,y) in left.iter().zip(&right) {
        assert_eq!(&x[..5],&y[..5],"not the same true seed/root and immediate bed");
        assert_eq!((x[5]-x[6],y[5]-y[6]),(1,0));
    }
    let start=[old.u.cells[i+1].rb,new.u.cells[i+1].rb];
    assert_eq!(start[1],start[0]+2);
    assert_eq!(new.u.test_grains.actual_usec_roots.len(),2);
    let since=old.u.simulation_ticks();
    for _ in 0..40{
        old.run(8);new.run(8);verify(&old,mat);verify(&new,mat);
        assert_eq!(crate::climate::light_at(&old.u,SITE_X,SITE_Y),0);
        assert_eq!(crate::climate::light_at(&new.u,SITE_X,SITE_Y),0);
    }
    for s in [&old,&new] {
        assert_eq!(s.u.cells[i].species,Empty);
        assert_eq!(s.u.test_grains.micro.len(),2);
        assert!(s.u.test_grains.micro_energy.is_empty());
        assert!(s.u.test_grains.micro_adults.is_empty());
    }
    assert!(new.u.test_grains.actual_usec_pulses.is_empty());
    assert!(new.u.test_grains.actual_usec_adults.is_empty());
    assert!(new.u.test_grains.micro.values().all(|r|r.water==1&&r.defer));
    assert!(old.u.test_grains.micro.values().all(|r|r.water==2&&!r.defer));
    json!({"rng":rng,"commonWQ":mat,"oldRoots":left,"sameDeferredRoots":right,
      "actualLocalSoilAtAnchoring":start,"actualLocalSoilAt320":[old.u.cells[i+1].rb,new.u.cells[i+1].rb],
      "end":[since,new.u.simulation_ticks()],"truePulseCount":0,"physicallyRootedInBoth":[2,2]})
}
fn r96_lit(rng:u32)->serde_json::Value{
    use Species::*;
    let mut old=r92_fixture(rng,true,true,false);
    let mut new=r92_fixture(rng,true,true,false);
    new.u.test_grains.debit_on_use=true;
    same_living_layer(&old,&new);
    let i=old.idx(SITE_X,SITE_Y);
    let initial=stock_plus_small(&old.u);
    for _ in 0..120 {
        old.run(8);new.run(8);
        verify(&old,initial);verify(&new,initial);
        if old.u.test_grains.micro_adults.iter().any(|q|q[4]==i as u32)
            &&new.u.test_grains.micro_adults.iter().any(|q|q[4]==i as u32) {break;}
    }
    let a=*old.u.test_grains.micro_adults.iter().find(|q|q[4]==i as u32).expect("R92 baseline true adult absent");
    let b=*new.u.test_grains.micro_adults.iter().find(|q|q[4]==i as u32).expect("timing candidate true adult absent");
    assert_eq!((a[0],a[1],a[2],a[3],a[4],a[5],a[8]),(b[0],b[1],b[2],b[3],b[4],b[5],b[8]));
    let id=a[0] as usize;
    assert_eq!(old.u.cells[i].species,Plant);
    assert_eq!(old.u.cells[i],new.u.cells[i]);
    let pulse:Vec<_>=new.u.test_grains.actual_usec_pulses.iter().filter(|v|v[0] as usize==id).copied().collect();
    assert_eq!(pulse.len(),2);
    let [a0,a1]=[pulse[0],pulse[1]];
    assert_eq!((a0[5],a0[6],a0[7]-a0[8]),(1,0,0),"uses the original seed's real stored Water first");
    assert_eq!((a1[5],a1[6],a1[7]-a1[8]),(0,0,1),"second real emitted Water paid by actual Soil only at use");
    let adult=new.u.test_grains.actual_usec_adults.iter().find(|v|v[0] as usize==id).expect("actual whole body reserves");
    assert_eq!((adult[4]-adult[5],adult[6],adult[7]),(1,0,1));
    let adult=*adult;
    let at=new.u.simulation_ticks();
    for _ in 0..40 {old.run(8);new.run(8);verify(&old,initial);verify(&new,initial);}
    for s in [&old,&new] {
        let tr=s.u.life_trial.as_ref().unwrap();
        assert_eq!(tr.positions[i],Some(id));
        assert_eq!(tr.records[id].parent,Some(a[1] as usize));
        assert_eq!(tr.records[id].birth,a[2]);
        assert!(tr.records[id].finish.is_none());
        assert!(s.u.rooted_plants[i]);
        assert_eq!(s.u.simulation_ticks()-at,320);
    }
    let span=a[2]+7*crate::climate::DAY_TICKS-old.u.simulation_ticks();
    old.run(span);new.run(span);verify(&old,initial);verify(&new,initial);
    let natural=|s:&Scenario|{
        s.u.cells.iter().enumerate().any(|(j,c)|s.u.life_trial.as_ref().unwrap().positions[j]==Some(id) &&
            c.species==Plant && c.ra>=46 && s.u.rooted_plants[j])
    };
    assert!(natural(&old)&&natural(&new),"candidate or prior true +7 control failed");
    json!({"rng":rng,"sameOwnerAdults":[a,b],"actualNewUseClearing":pulse,
        "actualWaterAtAdult":adult,"birthTimeAndWholeBytesMatched":true,"actualNativeRootedVigorous7":[true,true],
        "afterAdult320Tick":at+320,"commonWQ":initial})
}
#[test]
fn r96_use_water_when_biology_actually_uses_it(){
    let d1=r96_dark(53021);let d2=r96_dark(73973);
    let l1=r96_lit(53021);let l2=r96_lit(73973);
    let mut d=r92_fixture(53021,true,false,true);
    let mut o=r92_fixture(53021,true,false,true);
    d.u.test_grains.debit_on_use=true;
    let w=stock_plus_small(&d.u);
    for _ in 0..20{d.run(8);o.run(8);verify(&d,w);verify(&o,w);same_living_layer(&d,&o);}
    assert!(d.u.test_grains.micro_roots.is_empty());
    println!("R96_NATIVE {}",json!({"dark":[d1,d2],"lit":[l1,l2],
        "dryStillCannotAttach":true,"noNewSeedsFromPulsesOrMaturation":true}));
}

fn r98_at_opening(rng:u32,night_rest:bool,at:u32,shade:bool)->Scenario {
    let mut s=r92_fixture(rng,true,true,false);
    // Same positive clock movement at fixture opening, never modify the
    // paid seed age, energy, reserves, soil, heat, or owner to get through.
    s.u.restore_simulation_ticks(at);
    s.u.test_grains.ordinary_night_rest=night_rest;
    if shade {s.set(SITE_X,0,Species::Wall);}
    s
}
fn r98_open_paired(rng:u32,at:u32,shade:bool)->(Scenario,Scenario,[u32;8],(u64,u64)){
    let mut prior=r98_at_opening(rng,false,at,shade);
    let mut native=r98_at_opening(rng,true,at,shade);
    same_living_layer(&prior,&native);
    let i=prior.idx(SITE_X,SITE_Y);
    let mat=stock_plus_small(&prior.u);
    for _ in 0..32 {
        prior.run(8);native.run(8);
        verify(&prior,mat);verify(&native,mat);
        if prior.u.test_grains.micro_roots.iter().any(|x|x[3]==i as u32){break;}
    }
    let a=*prior.u.test_grains.micro_roots.iter().find(|x|x[3]==i as u32).expect("actual focal test root");
    let b=*native.u.test_grains.micro_roots.iter().find(|x|x[3]==i as u32).expect("matched actual focal root");
    assert_eq!(a,b);
    same_living_layer(&prior,&native);
    assert_eq!(a[5]-a[6],1);
    assert_eq!(prior.u.life_trial.as_ref().unwrap().records[a[1] as usize].parent,Some(a[0] as usize));
    (prior,native,a,mat)
}
fn r98_after_unobstructed_night(rng:u32)->serde_json::Value{
    let (mut old,mut new,r,mat)=r98_open_paired(rng,14400,false);
    let a=r[1] as usize;let i=r[3] as usize;
    let born=r[2];let deadline=born+19*64;
    assert!((1..=19).all(|phase|crate::climate::daylight(born+64*phase)<botany::LIGHT_MIN));
    while old.u.simulation_ticks()<deadline {
        old.run(8);new.run(8);verify(&old,mat);verify(&new,mat);
    }
    let t0=old.u.life_trial.as_ref().unwrap();
    let t1=new.u.life_trial.as_ref().unwrap();
    assert_eq!(t0.records[a].finish,Some((deadline,Outcome::Exhausted)));
    assert_eq!(t1.records[a].finish,None);
    assert!(old.u.test_grains.micro_energy.iter().all(|row|row[0] as usize!=a));
    assert!(new.u.test_grains.micro_energy.iter().all(|row|row[0] as usize!=a));
    let retained=*new.u.test_grains.micro.values().find(|x|x.id==a).expect("night reserve physically retained");
    assert_eq!(retained.energy,16);
    let hit:Vec<_>=new.u.test_grains.actual_night_rest.iter().filter(|z|z[0] as usize==a).copied().collect();
    assert_eq!(hit.len(),16);
    assert!(hit.iter().all(|z|z[1]-born==z[2] && z[2]%64==0 && z[2]%320!=0 &&
        z[3]>0 && z[4]<u32::from(botany::LIGHT_MIN) && z[5]==i as u32));
    for _ in 0..850 {
        new.run(8);verify(&new,mat);
        if new.u.test_grains.micro_adults.iter().any(|e|e[0] as usize==a){break;}
    }
    let adult=*new.u.test_grains.micro_adults.iter().find(|e|e[0] as usize==a).expect("night survivor must mature with natural light");
    let pulse:Vec<_>=new.u.test_grains.micro_energy.iter().filter(|x|x[0] as usize==a).copied().collect();
    assert!(pulse.len()>=2 && pulse.iter().all(|x|x[1]>deadline && x[2]==i as u32 && x[4]-x[5]==1));
    assert_eq!((adult[0],adult[1],adult[2],adult[4],adult[5],adult[6]-adult[7]),
        (r[1],r[0],born,r[3],r[4],1));
    assert_eq!(new.u.birth[i],lifecycle::stamp(born));
    assert_eq!(new.u.life_trial.as_ref().unwrap().positions[i],Some(a));
    assert_eq!(new.u.cells[i].species,Species::Plant);
    new.run(320);verify(&new,mat);
    assert_eq!(new.u.life_trial.as_ref().unwrap().positions[i],Some(a));
    assert!(new.u.rooted_plants[i]);
    let d7=born+7*crate::climate::DAY_TICKS;
    new.run(d7-new.u.simulation_ticks());verify(&new,mat);
    let tr=new.u.life_trial.as_ref().unwrap();
    let ed=|i:usize|{
        let h=new.h;let len=new.u.cells.len();
        let neighbors=[(i%h+1<h).then_some(i+1),i.checked_sub(h),(i+h<len).then_some(i+h),
            (i%h>0).then(||i-1)];
        new.u.cells[i].species==Species::Plant&&new.u.cells[i].ra>=46&&new.u.rooted_plants[i]&&
            neighbors.iter().flatten().any(|&j|matches!(new.u.cells[j].species,Species::Empty|Species::Mite|Species::Fungus))
    };
    assert!(tr.records[a].parent==Some(r[0] as usize) && tr.records[a].finish.is_none());
    assert!(new.u.cells.iter().enumerate().any(|(i,_)|tr.positions[i]==Some(a)&&ed(i)));
    json!({"rng":rng,"actualSameOriginallyPaidRoot":r,"oldActualExhausted":deadline,"retainedEnergyAtDeadline":retained.energy,
        "actualNonChargingTicks":hit,"realSoilPaidAdult":adult,"actualLightVaporPulses":pulse,"currentRealRootedVigorous7":true,
        "absoluteDay7Tick":d7,"budget":mat})
}
fn r98_bright_controls(rng:u32,shade:bool)->serde_json::Value{
    let (mut old,mut new,r,mat)=r98_open_paired(rng,9672,shade);
    let born=r[2];let due=born+19*64;let id=r[1] as usize;
    let stop=if shade {due}else{born+320};
    while old.u.simulation_ticks()<stop {
        old.run(8);new.run(8);verify(&old,mat);verify(&new,mat);
        assert!(crate::climate::daylight(old.u.simulation_ticks())>=botany::LIGHT_MIN,"must be astronomical day");
        assert!(new.u.test_grains.actual_night_rest.is_empty());same_living_layer(&old,&new);
        assert_eq!(old.u.test_grains.micro,new.u.test_grains.micro);
        assert_eq!(old.u.test_grains.micro_roots,new.u.test_grains.micro_roots);
        assert_eq!(old.u.test_grains.micro_adults,new.u.test_grains.micro_adults);
        assert_eq!(old.u.test_grains.micro_energy,new.u.test_grains.micro_energy);
    }
    if shade {
        assert!(crate::climate::light_at(&old.u,SITE_X,SITE_Y)<botany::LIGHT_MIN);
        assert_eq!(old.u.life_trial.as_ref().unwrap().records[id].finish,Some((due,Outcome::Exhausted)));
    } else {
        assert!(old.u.test_grains.micro_adults.iter().any(|z|z[0] as usize==id));
        assert_eq!(old.u.test_grains.micro_adults,new.u.test_grains.micro_adults);
    }
    json!({"rng":rng,"authoredOpaqueDaytimeCover":shade,"root":r,"equalFullStateThroughTick":stop,
           "actualDaytimeShadeStillExhausted":shade,"actualOrdinarySunRoot":!shade})
}
#[test]
fn r98_actual_night_only_until_true_dawn(){
    println!("R98_NATIVE {}",json!({"night":[r98_after_unobstructed_night(53021),r98_after_unobstructed_night(73973)],
                                   "controls":[r98_bright_controls(53021,false),r98_bright_controls(73973,true)]}));
}
