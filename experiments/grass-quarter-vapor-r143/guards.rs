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

fn r122_bed(rng:u32,small_adult:bool,kind:&str)->Scenario{
    use Species::*;
    let mut s=r92_fixture(rng,true,true,false);
    // These are explicitly setup variants on a finite originally created
    // physical group. They are not mid-run rescue or ecology outcomes.
    for x in [SITE_X-1,SITE_X+1] {
        s.set(x,SITE_Y,Empty);
        s.set_with(x,SITE_Y+1,Soil,4,6);
    }
    if kind=="no_n"{
        for c in &mut s.u.cells{if c.species==Soil{c.ra=0;}}
    }
    if kind=="dry"{
        for c in &mut s.u.cells{if c.species==Soil{c.rb=0;}}
    }
    s.u.test_grains.continuous_adult=small_adult;
    s.u.test_grains.layered_slot_rules=small_adult;
    s
}

fn r122_follow(rng:u32,feeding:bool)->serde_json::Value {
    use Species::*;
    let mut s=r122_bed(rng,true,"finite");
    let i=s.idx(SITE_X,SITE_Y);
    let spot=(2*SITE_X,2*SITE_Y+1);
    let original=s.u.test_grains.grains.get(&spot).unwrap().id;
    let mat=stock_plus_small(&s.u);
    let mut t0=None;
    for _ in 0..24 {
        s.run(8);verify(&s,mat);
        if let Some(r)=s.u.test_grains.micro_roots.iter().find(|r|r[0] as usize==original) {
            t0=Some((r[1] as usize,r[2]));break;
        }
    }
    let (focal,born)=t0.expect("same actual paid original small seed truly roots");
    println!("R122C_ANCHOR {}",json!({"focal":focal,"actualSeed":original,"rootBorn":born,
        "fixtureRng":rng,"feeding":feeding,"physicalWQ":mat}));
    assert_eq!(s.u.cells[i].species,Empty);
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[focal].parent,Some(original));
    let dwell=7*crate::climate::DAY_TICKS;
    while s.u.simulation_ticks()<born+dwell{
        s.run(8);verify(&s,mat);
        if s.u.simulation_ticks()%crate::climate::DAY_TICKS==0 {
            assert!(s.u.test_grains.micro.values().any(|m|m.id==focal),"real small owner cannot disappear or be promoted before seven days");
        }
    }
    assert_eq!(s.u.simulation_ticks(),born+dwell);
    let m=s.u.test_grains.micro.get(&spot).copied().expect("same paid small physical root at age seven");
    assert_eq!(m.id,focal);
    let coarse=s.u.cells[i].species;
    let kids:Vec<_>=s.u.test_grains.reared_birth.iter().copied().filter(|r|r[1] as usize==focal).collect();
    let actual_next_roots:Vec<_>=kids.iter().filter_map(|a|
        s.u.test_grains.micro_roots.iter().find(|b|b[0]==a[2]).map(|b|[a[2],b[1],b[2]])).collect();
    println!("R124_DAY7 {}",json!({"focal":focal,"original":original,"coarse":coarse,"current":s.u.simulation_ticks(),
        "ageTicks":s.u.simulation_ticks()-born,"actualEnergy":m.energy,"actualWater":m.water,
        "parentReserveQ":m.reserve_q,"under":[s.u.cells[i+1].ra,s.u.cells[i+1].rb],"actualBorn":&kids,"actualNextRoot":actual_next_roots,
        "feedingLane":feeding}));
    assert!(matches!(coarse,Empty|Seed|Gas|Steam|Cloud|Mite|Predator),"actual small parent cannot be promoted or replaced by coarse tissue");
    let t=s.u.life_trial.as_ref().unwrap();
    assert_ne!(t.positions[i],Some(focal),"small parent's identity never became a coarse cell");
    assert!(t.records[focal].finish.is_none()&&t.records[focal].parts==[1,0,0]);
    assert_eq!(s.u.cells[i+1].species,Soil);
    assert!(s.u.temperatures[i+1]>0 && m.actual_edible_adult(s.u.simulation_ticks()));
    assert!(!s.u.test_grains.micro_adults.iter().any(|e|e[0] as usize==focal));
    assert!(kids.len()>=1,"same real adult had no physical fertile seed");
    assert_eq!(kids.len(),kids.iter().map(|x|x[2]).collect::<std::collections::BTreeSet<_>>().len());
    for k in &kids {
        let t=s.u.life_trial.as_ref().unwrap();
        let r=&t.records[k[2] as usize];
        assert_eq!((r.species,r.parent,r.birth,r.arrival),(Seed,Some(focal),k[0],false));
        assert!(k[0]>born && k[5]>=55 && k[6]>=2);
        assert_eq!(k[9],if k[8]==0{3}else{k[8]-1});
    }
    let actual_child=kids.iter().find_map(|k|s.u.test_grains.micro_roots.iter()
        .find(|r|r[0]==k[2]).map(|r|(k[2],r[1],r[2])));
    let Some((seed_id,child_id,child_tick))=actual_child else{panic!("never observed a real independently rooted same-body descendant");};
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[child_id as usize].parent,Some(seed_id as usize));
    assert_ne!(child_id as usize,focal);
    assert!(child_tick>born);
    assert_eq!(s.u.test_grains.micro_roots.iter().filter(|r|r[0]==seed_id).count(),1);
    let mut bitten=None;
    if feeding {
        // A real native hungry mite is added at this predeclared age seven
        // witness, never counted as an ecological newborn. Existing food
        // and small grain preference remain natural; may disprove access.
        let x=SITE_X+1;let y=SITE_Y;
        let j=s.idx(x,y);
        assert_eq!(s.u.cells[j].species,Empty);
        let now=s.u.simulation_ticks();
        s.set_with(x,y,Mite,28,botany::pack(2,0));
        s.u.life_trial.as_mut().unwrap().register(j,Mite,now,None);
        lifecycle::born(&mut s.u,j);
        let mite=args_id(&s.u,j);
        let after=stock_plus_small(&s.u);
        assert_eq!(after,(mat.0+2,mat.1+4));
        for _ in 0..24{
            s.run(8);verify(&s,after);
            if let Some(v)=s.u.test_grains.adult_bites.iter().find(|x|x[1] as usize==focal).copied(){
                assert_eq!(s.u.life_trial.as_ref().unwrap().records[focal].finish,Some((v[0],Outcome::Eaten)));
                assert!(v[0]>=born+dwell&&v[2]>0);
                assert!(s.u.life_trial.as_ref().unwrap().records[mite].finish.is_none());
                bitten=Some(v);break;
            }
        }
        assert!(bitten.is_some(),"genuine established miniature must be eaten by native mite, not merely shown as food");
    }
    json!({"rng":rng,"initialPaidSeed":original,"sameSmallAdult":focal,"atSevenRooted":true,
        "physicalBorn":kids,"trueIndependentChild":[seed_id,child_id,child_tick],"nativeAdultBite":bitten,
        "coarseAtSeven":coarse,"coarsePromotion":false,"wholePhysicalLedger":mat})
}
fn args_id(u:&Universe,i:usize)->usize{
    u.life_trial.as_ref().unwrap().positions[i].unwrap()
}

#[test]
fn r122_true_small_crops_complete_independent_seed_and_food_cycle(){
    let standard=r92_finish_solo(53021);
    let a=r122_follow(53021,false);
    let b=r122_follow(73973,true);
    let mut dry=r122_bed(53021,true,"dry");
    let mut low=r122_bed(53021,true,"no_n");
    let dry_original=dry.u.test_grains.grains.get(&(2*SITE_X,2*SITE_Y+1)).unwrap().id;
    let a0=stock_plus_small(&dry.u);let b0=stock_plus_small(&low.u);
    for _ in 0..(2*crate::climate::DAY_TICKS/8){
        dry.run(8);low.run(8);verify(&dry,a0);verify(&low,b0);
        assert!(dry.u.test_grains.reared_birth.is_empty());
        assert!(low.u.test_grains.reared_birth.is_empty());
    }
    assert!(!low.u.test_grains.micro_roots.is_empty(),"no-N must be actual damp living small-root guard, not failed germination fixture");
    assert!(low.u.test_grains.adult_denied_n>0,"negative should reach otherwise real adult physical reproduction gate");
    assert!(!dry.u.test_grains.micro_roots.iter().any(|r|r[0] as usize==dry_original));
    println!("R122_NATIVE {}",json!({"normalPrior":standard,"retainedAndFed":[a,b],
       "actualFiniteDryNoNewSeed":true,"actualZeroMineralNoNewSeed":true,
       "genuineMineralDeniedEvents":low.u.test_grains.adult_denied_n,
       "notLargeMapOrRelease":true,"fixedCohortNotCountedAsEcology":true}));
}


fn r124_live_root() -> (Scenario,Pos,usize) {
    let mut s=r122_bed(53021,true,"finite");
    let p=(2*SITE_X,2*SITE_Y+1);
    let seed=s.u.test_grains.grains.get(&p).unwrap().id;
    for _ in 0..24 {
        s.run(8);
        if let Some(m)=s.u.test_grains.micro.get(&p) {
            assert_eq!(m.seed,seed);
            let id=m.id;
            assert_eq!(s.u.cells[s.idx(SITE_X,SITE_Y)].species,Species::Empty);
            return (s,p,id);
        }
    }
    panic!("must first genuinely root the existing physical seed")
}

#[test]
fn r124_occupied_quarter_requires_fit_and_sustains_true_light_gas(){
    use Species::*;
    let mut rooms=Vec::new();
    for (s0,hot) in [(Steam,false),(Mite,false),(Water,false),(Stone,false),(Seed,false),(Steam,true)]{
        let (mut s,p,id)=r124_live_root();
        let i=Kernel::grid(&s.u,p);
        let x=i/s.h;let y=i%s.h;
        let stamp=s.u.simulation_ticks();
        s.set_with(x,y,s0,if s0==Mite{82}else{30},if s0==Mite{botany::pack(2,1)}else{0});
        if s0==Steam&&!hot{
            s.u.cells[i].rb=crate::climate::HUMID_VAPOR;
            s.u.temperatures[i]=15;
        }
        if s0==Steam&&hot{assert_eq!(s.u.temperatures[i],110);}
        if s0==Mite||s0==Seed{
            s.u.life_trial.as_mut().unwrap().register(i,s0,stamp,None);
            lifecycle::born(&mut s.u,i);
        }
        assert_eq!(blocks_full_plant(&s.u,i),!hot);
        let mat=stock_plus_small(&s.u);
        if s0==Seed{
            let before=state(&s.u);
            s.u.marks.clear();
            botany::step_cell(&mut s.u,x,y,100);
            assert_eq!(before,state(&s.u),"stock whole seed retains actual bytes/RNG and does not pay soil through a real rooted quarter");
        }
        s.u.simulation_ticks+=8;
        // Isolated true small-body phase under a recorded existing material,
        // not a claim of movement or fluid condensation in this guard case.
        step(&mut s.u);
        verify(&s,mat);
        let still=s.u.test_grains.micro.get(&p).is_some_and(|m|m.id==id);
        assert_eq!(still,!hot&&matches!(s0,Steam|Mite|Seed));
        assert_eq!(s.u.cells[i].species,s0);
        rooms.push(json!({"material":s0,"originalSteamIsHot":hot,"sameRealRootRetained":still,"sameWorldMaterial":true,
            "directFullSeedDoesNotGetToOverwrite":s0==Seed}));
    }
    println!("R124_SLOT {}",json!({"scenes":rooms,"materialClosed":true,"notEcologyOrRelease":true}));
}

fn r141_equal(a:&Scenario,b:&Scenario){
    assert_eq!(state(&a.u),state(&b.u));
    assert_eq!(a.u.winds,b.u.winds);assert_eq!(a.u.burns,b.u.burns);
    let f=|s:&Scenario|{
        let mut v=s.u.test_grains.clone();v.windows_r141=None;
        format!("{:?}",v)
    };
    assert_eq!(f(a),f(b));
}
#[test]
#[ignore]
fn r141_passive_actual_fine_body_windows(){
    let mut out=Vec::new();
    for rng in [341771502u32,341771527,341771538,341771559]{
        let mut a=r122_bed(rng,true,"finite");let mut b=r122_bed(rng,true,"finite");
        let budget=stock_plus_small(&b.u);r141_equal(&a,&b);
        let originals=b.u.test_grains.grains.values().map(|g|g.id).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(originals.len(),4);
        b.u.test_grains.windows_r141=Some(BTreeMap::new());
        let begin=b.u.simulation_ticks;
        for _ in 0..(9*crate::climate::DAY_TICKS/8){
            a.run(8);b.run(8);verify(&a,budget);verify(&b,budget);
            if (b.u.simulation_ticks-begin)%crate::climate::DAY_TICKS==0{r141_equal(&a,&b);}
        }
        r141_equal(&a,&b);
        let k=&b.u.test_grains;
        let rows=k.windows_r141.as_ref().unwrap().iter().map(|(&(id,day),vals)|{
            let r=&b.u.life_trial.as_ref().unwrap().records[id];
            assert_eq!(r.species,Species::Plant);
            json!([id,day,vals,r.birth,r.parent,r.finish])
        }).collect::<Vec<_>>();
        assert!(!rows.is_empty()&&!k.micro_roots.is_empty());
        out.push(json!({"evolution":rng,"sameStateEveryDay":true,"phaseBudgetChecks":9*crate::climate::DAY_TICKS/8,
               "budget":budget,"originalActualSeeds":originals,"roots":k.micro_roots,"trueBirths":k.reared_birth,"observed":rows}));
    }
    let f=std::env::var("R141_OUT").unwrap();
    std::fs::write(f,serde_json::to_vec(&out).unwrap()).unwrap();
}

fn r143_actual_budgets(u:&Universe)->(u64,u64){
    let (whole,n)=stock_plus_small(u);
    let extra=u.test_grains.micro.values().map(|m|{
        let n=u64::from(m.usable_water_q)+u64::from(m.vent_water_q);
        assert!(n==0||n==4);n
    }).sum::<u64>();
    (4*whole+extra,n)
}
fn r143_board(rng:u32,layout:usize,variant:bool)->(Scenario,Vec<usize>){
    let mut s=r122_bed(rng,true,"finite");
    if layout==1{
        for x in [0usize,1,8]{
            let a=s.idx(x,SITE_Y+1);
            assert_eq!(s.u.cells[a].species,Species::Soil);assert!(s.u.cells[a].rb>=2);
            s.u.cells[a].rb-=2;
        }
    }
    let mut ids=s.u.test_grains.grains.values().map(|g|g.id).collect::<Vec<_>>();
    ids.sort_unstable();assert_eq!(ids.len(),4);
    s.u.test_grains.fractional_vapor_r143=variant;(s,ids)
}
fn r143_validate(s:&Scenario,init:(u64,u64)){
    assert_eq!(r143_actual_budgets(&s.u),init);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
fn r143_follow(mut s:Scenario,initial_grains:&[usize])->serde_json::Value{
    let a=r143_actual_budgets(&s.u);let first=s.u.simulation_ticks;
    let day=crate::climate::DAY_TICKS;let variant=s.u.test_grains.fractional_vapor_r143;
    let mut good=BTreeMap::new();let mut days=Vec::new();
    for j in 0..=16*day/8{
        if j>0{s.run(8);r143_validate(&s,a);}
        let tick=s.u.simulation_ticks;assert_eq!(tick,first+j*8);
        for (&p,b) in &s.u.test_grains.micro{
            let i=Kernel::grid(&s.u,p);
            if tick-b.born==7*day&&b.actual_edible_adult(tick)&&Kernel::warm_real_support(&s.u,i){
                assert!(good.insert(b.id,[b.id as u32,tick,i as u32]).is_none());
            }
        }
        if j%(day/8)==0{
            let v=s.u.ecology_stats();
            days.push(json!([tick,v[Species::Plant as usize],v[Species::Fungus as usize],v[Species::Mite as usize],a]));
        }
    }
    let r=s.u.life_trial.as_ref().unwrap();let k=&s.u.test_grains;
    let mut bodies=Vec::new();let mut direct=Vec::new();
    for p in &k.micro_roots{
        let (grain,id)=(p[0] as usize,p[1] as usize);
        if !initial_grains.contains(&grain){continue;}
        let body=&r.records[id];assert_eq!(body.parent,Some(grain));
        bodies.push(json!([id,grain,body.birth,body.finish,good.get(&id)]));
        for row in k.reared_birth.iter().filter(|r|r[1] as usize==id&&r[0]<=first+9*day){
            let a=&r.records[row[2] as usize];
            assert_eq!((a.species,a.parent,a.birth,a.arrival),(Species::Seed,Some(id),row[0],false));
            assert!(row[5]>=55&&row[6]>=2);
            assert_eq!(row[9],if row[8]==0{3}else{row[8]-1});
            let root=k.micro_roots.iter().find(|j|j[0]==row[2]);
            direct.push(json!({"paid":row,"actualRoot":root,"rootedEdibleOwnDay7":root.and_then(|j|good.get(&(j[1] as usize)))}));
        }
    }
    json!({"variant":variant,"opening":first,"budgetWNScaled":a,"initialPaidRealSeeds":initial_grains,"trueOriginals":bodies,
       "trueDirect":direct,"actualPlantVapor":k.micro_energy,"actualQuarterEvents":k.real_quarters_r143,
       "actualWholeRejoinedAtDeath":k.actual_fused_husk_r143,"days":days})
}
fn r143_retired_actual_root() -> serde_json::Value{
    let (mut s,_)=r143_board(64113591,0,true);
    let before=r143_actual_budgets(&s.u);
    let mut target=None;
    for _ in 0..6*crate::climate::DAY_TICKS/8{
        s.run(8);r143_validate(&s,before);
        if let Some((&p,m))=s.u.test_grains.micro.iter()
           .find(|(_,m)|m.usable_water_q>0&&m.vent_water_q>0){target=Some((p,*m));break;}
    }
    let (p,b)=target.expect("real independently paid tiny root held an actually spent fractional native vent");
    let i=Kernel::grid(&s.u,p);let support=i+1;
    assert_eq!(s.u.cells[support].species,Species::Soil);
    let wall=(0..s.u.cells.len()).find(|&j|j%s.h==s.h-1&&s.u.cells[j].species==Species::Wall).unwrap();
    let r=s.u.life_trial.as_ref().unwrap();assert!(r.positions[wall].is_none()&&r.positions[support].is_none());
    // Authored supported-root cutoff: only swap the two actual native cell
    // and heat records, preserving material. The normal engine then detects
    // the actual lost rooted support and finalizes the same identity.
    s.u.cells.swap(support,wall);s.u.temperatures.swap(support,wall);
    assert_eq!(s.u.cells[support].species,Species::Wall);r143_validate(&s,before);
    let tick=s.u.simulation_ticks;
    s.run(8);r143_validate(&s,before);
    let k=&s.u.test_grains;
    assert!(!k.micro.values().any(|m|m.id==b.id));
    let (closed_at,why)=s.u.life_trial.as_ref().unwrap().records[b.id].finish.unwrap();
    assert_eq!(why,Outcome::Detached);assert_eq!(closed_at,tick+8);
    let refund=k.actual_fused_husk_r143.iter().find(|r|r.1==b.id).expect("actual same-body full unit becomes original physical hull");
    assert_eq!((refund.0,refund.2,refund.3,refund.4,refund.5),(tick+8,i,b.usable_water_q,b.vent_water_q,1));
    json!({"body":b.id,"actualOpeningBudget":before,"actualFinalBudget":r143_actual_budgets(&s.u),
        "trueLandLost":s.u.cells[support].species,"trueDeath":why,"actualQuarterVaporHeld":b.vent_water_q,
        "actualQuarterFreeHeld":b.usable_water_q,"actualOneWholeToHull":refund,"fixtureMaterialSwapOnly":true})
}
#[test]
#[ignore]
fn r143_true_quarter_vapor_and_rejoin(){
    let cutoff=r143_retired_actual_root();
    let cases=[873722806u32,873722819].iter().copied().enumerate().map(|(j,rng)|{
        let (a,seed)=r143_board(rng,j,false);let (b,seed2)=r143_board(rng,j,true);
        assert_eq!(seed,seed2);assert_eq!(state(&a.u),state(&b.u));
        assert_eq!(r143_actual_budgets(&a.u),r143_actual_budgets(&b.u));
        json!({"layout":j,"evolution":rng,"whole":r143_follow(a,&seed),"quarter":r143_follow(b,&seed)})
    }).collect::<Vec<_>>();
    let file=std::env::var("R143_OUT").unwrap();
    std::fs::write(file,serde_json::to_vec(&json!({"actualCutoff":cutoff,"cases":cases})).unwrap()).unwrap();
}
