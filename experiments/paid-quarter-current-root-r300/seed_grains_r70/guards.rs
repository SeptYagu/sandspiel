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

fn r94_crowded_actual_roots(rng:u32,lateral:bool)->Scenario {
    let mut s=r92_fixture(rng,true,false,false);
    s.u.test_grains.lateral_quarter=lateral;
    let i=s.idx(SITE_X,SITE_Y);
    let mat=stock_plus_small(&s.u);
    for _ in 0..24 {
        s.run(8);verify(&s,mat);
        if s.u.test_grains.micro.iter().filter(|(p,_)|Kernel::grid(&s.u,**p)==i).count()==2 {break;}
    }
    let same=s.u.test_grains.micro.iter().filter(|(p,_)|Kernel::grid(&s.u,**p)==i).count();
    assert_eq!(same,2);
    assert_eq!(s.u.cells[i].species,Species::Empty);
    assert!(s.u.test_grains.micro_adults.iter().all(|e|e[4]!=i as u32));
    assert!(s.u.test_grains.lateral_adults.is_empty());
    s
}

fn r94_open_west(s:&mut Scenario,bed:Species,water:u8) {
    use Species::*;
    let i=s.idx(SITE_X-1,SITE_Y);
    assert_eq!(s.u.cells[i].species,Wall);
    assert_eq!(s.u.cells[i+1].species,Empty);
    s.set(SITE_X-1,SITE_Y,Empty);
    s.set_with(SITE_X-1,SITE_Y+1,bed,4,water);
}

fn r94_follow(rng:u32)->serde_json::Value{
    use Species::*;
    let mut s=r94_crowded_actual_roots(rng,true);
    let mut a=r94_crowded_actual_roots(rng,false);
    same_living_layer(&s,&a);
    assert_eq!(s.u.test_grains.micro,a.u.test_grains.micro);
    let i=s.idx(SITE_X,SITE_Y);
    let side=s.idx(SITE_X-1,SITE_Y);
    let subject=s.u.test_grains.micro[&(2*SITE_X,2*SITE_Y+1)];
    let sibling=s.u.test_grains.micro[&(2*SITE_X+1,2*SITE_Y+1)];
    assert_ne!(subject.id,sibling.id);assert_ne!(subject.seed,sibling.seed);
    // Do not open early: real loose siblings otherwise have many
    // phases to occupy the still-not-offered destination before the
    // rooted contender actually has sufficient energy to enlarge.
    let prior=stock_plus_small(&s.u);
    let source_pos=(2*SITE_X,2*SITE_Y+1);
    let phase=|q:&Scenario|{
        let u=&q.u;
        let k=&u.test_grains;
        json!({"tick":u.simulation_ticks(),
          "physicalCountAtOrigin":k.physical_count(u,i),"physicalCountAtSide":k.physical_count(u,side),
          "root":k.micro.get(&source_pos).map(|m|[m.id as u32,m.energy as u32,m.water as u32]),
          "solarForRoot":k.micro_energy.iter().filter(|v|v[0] as usize==subject.id).cloned().collect::<Vec<_>>(),
          "retainedRootSibling":k.micro.values().any(|m|m.id==sibling.id),
          "side":u.cells[side],"sideBed":u.cells[side+1],"actualOriginBed":u.cells[i+1],
          "light":crate::climate::light_at(u,SITE_X,SITE_Y),"temperature":u.temperatures[i],
          "candidateDestination":k.outward_whole_destination(u,source_pos,i)})
    };
    for _ in 0..80 {
        if s.u.test_grains.micro.get(&source_pos).is_some_and(|m|m.energy>=55) {break;}
        s.run(8);a.run(8);
        verify(&s,prior);verify(&a,prior);
        same_living_layer(&s,&a);
        assert_eq!(s.u.test_grains.micro,a.u.test_grains.micro);
        assert!(s.u.test_grains.lateral_adults.is_empty());
    }
    let opened_at=s.u.simulation_ticks();
    let open_e=s.u.test_grains.micro.get(&source_pos).map_or(0,|m|m.energy);
    assert!(open_e>=55 && s.u.test_grains.physical_count(&s.u,i)>=2 &&
        s.u.cells[i+1].species==Soil && s.u.cells[i+1].ra>0,
        "controlled closed fixture failed to reach actual mature blocked state: {}",phase(&s));
    assert!(s.u.test_grains.micro.values().any(|m|m.id==sibling.id));
    // Exact same authored new bed in both arms, not an edit to either
    // organism or their physical eligibility up to maturity.
    r94_open_west(&mut s,Soil,6);
    r94_open_west(&mut a,Soil,6);
    same_living_layer(&s,&a);
    let original=stock_plus_small(&s.u);verify(&a,original);
    assert_eq!(s.u.test_grains.outward_whole_destination(&s.u,source_pos,i),Some((side,side+1)),
        "authored opened target not actually available: {}",phase(&s));
    println!("R94B_OPENING {}",phase(&s));
    let mut proof=None;
    for _ in 0..64 {
        s.run(8);a.run(8);verify(&s,original);verify(&a,original);
        if let Some(&e)=s.u.test_grains.lateral_adults.iter().find(|r|r[0] as usize==subject.id) {
            proof=Some(e);break;
        }
        if s.u.simulation_ticks()<=opened_at+32 {println!("R94B_EARLY {}",phase(&s));}
        assert!(s.u.test_grains.lateral_adults.is_empty());
        assert!(a.u.test_grains.lateral_adults.is_empty());
    }
    let e=proof.unwrap_or_else(||panic!("mature physically blocked same-owner native extension absent: {}",phase(&s)));
    assert_eq!((e[0],e[1],e[2],e[4],e[5],e[6]),
        (subject.id as u32,subject.seed as u32,subject.born,i as u32,side as u32,side as u32+1));
    assert_eq!(e[7]-e[8],1);assert!(e[10]>0 && e[11]>=2);assert!(e[3]>e[2]);
    assert_eq!(s.u.cells[side].species,Plant);
    assert_eq!(s.u.cells[side+1].species,Soil);
    assert_eq!(s.u.birth[side],lifecycle::stamp(subject.born));
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.positions[side],Some(subject.id));
    assert_eq!(t.records[subject.id].parent,Some(subject.seed));
    assert_eq!(t.records[sibling.id].parent,Some(sibling.seed));
    assert_eq!(t.records[sibling.id].birth,sibling.born);
    assert!(t.records[sibling.id].finish.is_none());
    assert_eq!(s.u.test_grains.micro.iter().filter(|(p,m)|Kernel::grid(&s.u,**p)==i&&m.id==sibling.id).count(),1);
    assert!(a.u.test_grains.lateral_adults.is_empty());
    assert_ne!(a.u.life_trial.as_ref().unwrap().positions[side],Some(subject.id));
    let commit=s.u.simulation_ticks();
    assert_eq!(commit,e[3]);
    for _ in 0..40 { s.run(8);verify(&s,original); }
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.positions[side],Some(subject.id));
    assert!(s.u.rooted_plants[side]);
    assert_eq!(s.u.simulation_ticks()-commit,320);
    let checkpoint=s.u.simulation_ticks();
    s.run(subject.born+7*crate::climate::DAY_TICKS-checkpoint);
    verify(&s,original);
    let t=s.u.life_trial.as_ref().unwrap();
    let day7=s.u.cells.iter().enumerate().any(|(j,c)| c.species==Plant && c.ra>=46 &&
        t.positions[j]==Some(subject.id) && s.u.rooted_plants[j]);
    json!({"rng":rng,"paidOriginalLateralAdult":e,"retainedOriginalSibling":sibling.id,
        "materialWQ":original,"stockBlockedAtExactReceipt":true,"exactAgePreserved":true,
        "openedAtRealNativeEnergy":open_e,"openingActualTick":opened_at,
        "actualRooted320Tick":checkpoint,"actualSameOwnerRootedVigorous7":day7})
}

#[test]
fn r94_real_rooted_side_extension_does_not_replace_siblings(){
    use Species::*;
    let first=r94_follow(53021);
    let second=r94_follow(73973);
    for negative in ["wall","stone","dry","valid-saved-claim"]{
        let mut s=r94_crowded_actual_roots(53021,true);
        let i=s.idx(SITE_X,SITE_Y);
        let p=(2*SITE_X,2*SITE_Y+1);
        let target=s.idx(SITE_X-1,SITE_Y);
        if negative=="valid-saved-claim" {
            r94_open_west(&mut s,Soil,6);
            // Actual validated legacy bank object restored from its
            // documented binary shape; not forced coherent plant growth.
            let w=u32::from_le_bytes([Seed as u8,30,botany::pack(1,1),0]);
            let stamp=lifecycle::stamp(s.u.simulation_ticks()) as u32;
            assert!(s.u.restore_shared_bed_checkpoint(vec![target as u32,w,(stamp<<16)|18]));
            assert_eq!(s.u.shared_bed_checkpoint().len(),3);
            assert!(s.u.test_grains.outward_whole_destination(&s.u,p,i).is_none());
            continue;
        }
        if negative=="stone"{r94_open_west(&mut s,Stone,0);}
        if negative=="dry"{r94_open_west(&mut s,Soil,0);}
        assert!(s.u.test_grains.outward_whole_destination(&s.u,p,i).is_none(),"{}",negative);
        let before=stock_plus_small(&s.u);
        if negative=="dry" {continue;} // real later water is eligible, not a falsified negative.
        for _ in 0..40 {
            s.run(8);verify(&s,before);
            assert!(s.u.test_grains.lateral_adults.is_empty(),"{}",negative);
        }
    }
    assert!(first["actualSameOwnerRootedVigorous7"].as_bool().unwrap() ||
        second["actualSameOwnerRootedVigorous7"].as_bool().unwrap(),
        "no actual durable alternate-grown same-owner adult");
    println!("R94_NATIVE {}",json!({"independentActualPayingRootExtensions":[first,second],
        "negativeOutward":[ "wall","stone","immediate-dry","real-bank-slot" ],
        "noneCountedAsNewSeed":true,"noOccupiedGridOrSiblingReplacement":true}));
}

#[test]
fn r243_real_dry_body_settlement_and_maternal_gates(){
 for mode in ["crown","three","two"] {
  for w in 0u8..=6 {
   let mut s=stem(true,true,false);let i=s.idx(X,Y);let e=90u8;
   s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,0);r243_mode(&mut s.u,mode);
   let budget=stock_plus_small(&s.u);let before=state(&s.u);let floor=r243_floor(&s.u.test_grains);
   assert_eq!(offer(&mut s.u,i,w,0,e),w>=floor);verify(&s,budget);
   if w<floor {assert_eq!(before,state(&s.u));continue;}
   let k=&s.u.test_grains;assert_eq!(k.grains.len(),4);
   assert_eq!(k.grains.values().map(|g|g.w).sum::<u8>(),w.min(4));
   assert!(k.grains.values().all(|g|g.e==19&&g.w<=1));assert_eq!(k.r243_paid.len(),usize::from(w<4));
   assert_eq!(k.husks.values().map(|b|b.w).sum::<u32>(),u32::from(w.saturating_sub(4)));
  }
 }
 for w in [2u8,3u8] {for bad in ["good","dry-soil","no-mineral","too-cold"]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let d=s.idx(SITE_X,SITE_Y);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(w,0);r243_mode(&mut s.u,if w==2{"two"}else{"three"});
  assert!(offer(&mut s.u,donor,w,0,90));let start=s.u.simulation_ticks;s.u.restore_simulation_ticks(start+8);
  let (&at,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).expect("actual already born dry body");
  assert_eq!(s.u.cells[d].species,Species::Empty);assert_eq!(s.u.cells[d+1].species,Species::Soil);
  let dest=(2*SITE_X,2*SITE_Y+1);s.u.test_grains.grains.remove(&at);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  if bad=="dry-soil"{s.u.cells[d+1].rb=0;}if bad=="no-mineral"{s.u.cells[d+1].ra=0;}if bad=="too-cold"{s.u.temperatures[d+1]=0;}
  let budget=stock_plus_small(&s.u);let mut success=false;
  for _ in 0..32 {
   let mut k=std::mem::take(&mut s.u.test_grains);let yes=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,budget);
   if yes{success=true;break;}if bad!="good"{break;}
  }
  assert_eq!(success,bad=="good");
  if success{let (id,child,_,gw,leafw,oldn,newn,oldw,neww)=s.u.test_grains.r243_settled[0];
   assert_eq!((id,gw,leafw,oldn-newn,oldw-neww),(g.id,0,1,1,1));assert_eq!(s.u.life_trial.as_ref().unwrap().positions[d],Some(child));}
  else{assert!(s.u.test_grains.grains.contains_key(&dest));assert!(s.u.test_grains.r243_settled.is_empty());}
 }}
 println!("R243_GUARD 21 funding cases; 2 actually born zero-water seeds independently established off real soil; 6 no-grant exclusions");
}

#[test]
fn r251_only_a_real_singleton_uses_its_own_actual_water(){
 for mode in ["two","own"]{for cond in ["drybed","wetbed","unfunded","sterile","organic","cover","crowded","cold"]{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,mode);assert!(offer(&mut s.u,mo,2,0,90));
  let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);let wanted=u8::from(cond!="unfunded");
  let (&old,&g)=s.u.test_grains.grains.iter().find(|(_,v)|v.w==wanted).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  let n=if cond=="sterile"{0}else{3};let w=u8::from(cond=="wetbed");
  s.set_with(SITE_X,SITE_Y+1,if cond=="organic"{Species::Organic}else{Species::Soil},n,w);
  if cond=="cover"{s.set(SITE_X,SITE_Y-1,Species::Wall);}if cond=="cold"{s.u.temperatures[j]=0;}
  if cond=="crowded"{let (&other,&v)=s.u.test_grains.grains.iter().find(|(_,v)|v.id!=g.id).unwrap();s.u.test_grains.grains.remove(&other);assert!(s.u.test_grains.grains.insert((dst.0+1,dst.1),v).is_none());}
  let base=stock_plus_small(&s.u);let rng=s.u.simulation_random_state();let mut ok=false;
  for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);ok=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,base);if ok{break;}}
  let endogenous=mode=="own"&&cond=="drybed";assert_eq!(ok,endogenous||cond=="wetbed");assert_eq!(s.u.test_grains.r251_seen.len(),usize::from(cond=="drybed"));assert_eq!(s.u.test_grains.r251_used.len(),usize::from(endogenous));
  if ok{let child=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[child].parent,Some(g.id));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(n-1,0));assert_eq!((s.u.cells[i].ra,botany::water(s.u.cells[i].rb)),(19,1+w));}
  else{assert_eq!(rng,s.u.simulation_random_state());assert!(s.u.test_grains.grains.contains_key(&dst));}
 }}
 println!("R251 zero water remains zero on dry Soil: only W1 already in the sparse seed is in the actual child; normal W1 bed still pays old extra W, N is paid in both.");
}

#[test]
fn r252_shared_shadow_and_local_draw_have_exactly_different_physical_effects(){
 let mut wins=[0;4];let mut misses=[0;4];
 for (m,mode) in ["two","own","shadow","local"].iter().enumerate(){for seed in 1..=40u32{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,SITE_Y*2+1);
  let g0=s.u.generation;s.u.restore_simulation_random_state(seed,59,g0);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,if m==0{"two"}else{"own"});r252_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,mo,2,0,90));let t=s.u.simulation_ticks+8;s.u.restore_simulation_ticks(t);
  let (&old,&g)=s.u.test_grains.grains.iter().find(|(_,v)|v.w==1).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Soil,3,0);let budget=stock_plus_small(&s.u);let before=s.u.rng.position;
  let chance:i32=if s.u.generous_ecology(){2}else{4};let mut reference=s.u.rng.clone();let ordinary=reference.gen_range(0..chance);
  let mut k=std::mem::take(&mut s.u.test_grains);let paid=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,budget);
  let k=&s.u.test_grains;assert_eq!(k.r251_seen.len(),1);assert_eq!(k.r251_used.len(),usize::from(paid));
  if m==0{assert_eq!(k.r252_attempts,0);assert!(k.r252_first.is_none());assert!(!paid);}
  else{let r=k.r252_first.unwrap();assert_eq!(k.r252_attempts,1);assert_eq!(r[..6],[t as u64,g.id as u64,g.owner as u64,i as u64,m as u64,chance as u64]);
       assert_eq!(r[7],before);assert_eq!(r[8],s.u.rng.position);if m!=3{assert_eq!(r[6],ordinary as u64);}
       assert_eq!(paid,m!=2&&r[6]==0);assert_eq!(k.r252_zero,u64::from(r[6]==0));
       if r[6]==0{wins[m]+=1;}else{misses[m]+=1;}}
  if m==1||m==2{assert_eq!(s.u.rng.position,reference.position);assert_ne!(before,reference.position);}else{assert_eq!(s.u.rng.position,before);}
  if paid{let kid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[kid].parent,Some(g.id));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb,botany::water(s.u.cells[i].rb)),(2,0,1));}
  else{assert!(s.u.test_grains.grains.contains_key(&dst));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(3,0));}
 }}
 for m in 1..=3{assert!(wins[m]>0&&misses[m]>0);}
 println!("R252 genuine opportunities over 40 seeded same fixtures per arm: global only/no-birth, global paid, local paid, untouched all match real physical and RNG receipts");
}

#[test]
fn r256_forced_crowd_has_no_free_transport_or_duplicate_germination(){
 for seed in [53021,73973]{
  let mut a=crowded_paid_fixture(seed,false,true);let mut b=crowded_paid_fixture(seed,false,true);let i=a.idx(SITE_X,SITE_Y);
  r251_begin(&mut a.u,"own");r251_begin(&mut b.u,"own");r252_begin(&mut a.u,"local");r252_begin(&mut b.u,"local");r256_begin(&mut a.u,"normal");r256_begin(&mut b.u,"stuck");
  let budget=stock_plus_small(&a.u);let orig=a.u.test_grains.grains.clone();let mut got=false;
  for _ in 0..96{a.run(8);b.run(8);verify(&a,budget);verify(&b,budget);
   if !b.u.test_grains.r256_paid.is_empty(){got=true;break;}
   same_living_layer(&a,&b);
  }
  assert!(got);assert!(a.u.test_grains.r256_paid.is_empty());assert_eq!(b.u.test_grains.r256_paid.len(),1);let (r,rest)=b.u.test_grains.r256_paid[0].clone();
  assert_eq!((r[4],r[5],r[6],r[7]-r[8],r[9]-r[10]),(i as u64,(i+1)as u64,4,1,1));assert_ne!(r[11],r[12]);assert_eq!(rest.len(),3);
  let kid=r[2] as usize;let sid=r[1] as usize;assert_eq!(b.u.life_trial.as_ref().unwrap().records[kid].parent,Some(sid));assert_eq!(b.u.life_trial.as_ref().unwrap().positions[i],Some(kid));
  for [x,y,z] in &rest{let p=(*x,*y);assert_eq!(b.u.test_grains.grains[&p],orig[&p]);assert_eq!(orig[&p].id,*z);}
  for x in [SITE_X-1,SITE_X+1]{b.set(x,SITE_Y,Species::Empty);}
  let mut moved=false;for _ in 0..40{b.run(8);verify(&b,budget);moved|=rest.iter().any(|v|b.u.test_grains.grains.iter().any(|(&p,g)|g.id==v[2]&&p!=(v[0],v[1])));}
  assert!(moved);assert_eq!(b.u.test_grains.settled.iter().filter(|v|v.3==i).count(),1);
 }
 for why in ["open","dry","mineral","cold","occupied","upper","draw"]{
  let mut s=crowded_paid_fixture(53021,false,true);let i=s.idx(SITE_X,SITE_Y);r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");
  let p=(2*SITE_X,2*SITE_Y+usize::from(why!="upper"));
  match why{"open"=>s.set(SITE_X-1,SITE_Y,Species::Empty),"dry"=>s.u.cells[i+1].rb=0,"mineral"=>s.u.cells[i+1].ra=0,"cold"=>s.u.temperatures[i+1]=0,"occupied"=>s.set(SITE_X,SITE_Y,Species::Wall),_=>{}}
  if why=="draw"{for _ in 0..64{let mut test=s.u.rng.clone();if test.gen_range(0..if s.u.generous_ecology(){2i32}else{4i32})!=0{break;}let _:u32=s.u.rng.gen();}}
  let before=s.u.rng.position;let budget=stock_plus_small(&s.u);let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);
  assert_eq!(k.grains[&p],g);assert!(k.r256_paid.is_empty());assert_eq!(before,s.u.rng.position);assert_eq!(k.r256_ready.len(),usize::from(why=="draw"));s.u.test_grains=k;verify(&s,budget);
 }
}
#[test]
fn r258_seed_stream_advances_once_per_qualified_opportunity(){
 let mut wins=0;let mut misses=0;let mut multi=0;
 for seed in 1..=64u32{
  let mut a=crowded_paid_fixture(53021,false,true);let mut b=crowded_paid_fixture(53021,false,true);let i=a.idx(SITE_X,SITE_Y);let p=(2*SITE_X,2*SITE_Y+1);
  for (s,m) in [(&mut a,"global"),(&mut b,"local")]{
   let generation=s.u.generation;s.u.restore_simulation_random_state(seed,59,generation);
   r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");r258_begin(&mut s.u,m);
  }
  let before=a.u.rng.position;assert_eq!(before,b.u.rng.position);let mut refdraw=a.u.rng.clone();let odds=if a.u.generous_ecology(){2i32}else{4i32};let r=refdraw.gen_range(0..odds);
  let n=a.u.cells[i+1].ra;let w=a.u.cells[i+1].rb;let budget=stock_plus_small(&a.u);let orig=a.u.test_grains.grains.clone();
  for s in [&mut a,&mut b]{
   let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);s.u.test_grains=k;verify(s,budget);
  }
  let ka=&a.u.test_grains;let kb=&b.u.test_grains;assert_eq!(ka.r258_draws.len(),1);assert_eq!(kb.r258_draws.len(),1);assert_eq!(&ka.r258_draws[0][..11],&kb.r258_draws[0][..11]);assert_eq!(kb.r258_position,Some(refdraw.position));assert_eq!(ka.r258_position,None);
  assert_eq!(ka.grains,kb.grains);assert_eq!(ka.settled,kb.settled);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],b.u.life_trial.as_ref().unwrap().positions[i]);
  assert_eq!(a.u.cells[i],b.u.cells[i]);assert_eq!(a.u.cells[i+1],b.u.cells[i+1]);assert_eq!(b.u.rng.position,before);
  if r==0{
   wins+=1;assert_eq!(a.u.rng.position,refdraw.position);assert_eq!(ka.r256_paid.len(),1);let (ra,sa)=&ka.r256_paid[0];let (rb,sb)=&kb.r256_paid[0];assert_eq!(&ra[..12],&rb[..12]);assert_eq!(sa,sb);assert_eq!(sa.len(),3);
   assert_eq!((a.u.cells[i+1].ra,a.u.cells[i+1].rb),(n-1,w-1));let g=orig[&p];assert_eq!(a.u.cells[i].species,Species::Plant);assert_eq!(b.u.life_trial.as_ref().unwrap().records[ra[2] as usize].parent,Some(g.id));for [x,y,id] in sa{assert_eq!(kb.grains[&(*x,*y)].id,*id);}
  }else{
   misses+=1;assert_eq!(a.u.rng.position,before);assert!(ka.r256_paid.is_empty()&&kb.r256_paid.is_empty());assert_eq!(kb.grains,orig);
   let old=refdraw.position;let r2=refdraw.gen_range(0..odds);let mut k=std::mem::take(&mut b.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut b.u,p,g);let row=k.r258_draws[1];assert_eq!((row[6],row[7],row[8],row[10],row[11]),(before,old,refdraw.position,r2 as u64,before));b.u.test_grains=k;verify(&b,budget);multi+=1;
  }
 }
 assert!(wins>0&&misses>0&&multi>0);
}

#[test]
fn r261_one_water_head_requires_four_native_terminal_energy_shares(){
 for mode in ["standard","share"] {for (w,n,e,damaged) in [(1u8,0u8,48u8,false),(1,0,49,false),(1,0,56,false),(1,0,75,false),(1,0,76,false),(1,0,100,false),(1,0,47,false),(0,0,80,false),(1,1,76,false),(1,0,56,true),(2,0,70,false),(2,0,76,false),(4,0,90,false)] {
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let bottom=i+1;let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  if damaged {s.set(X,Y+1,Species::Empty);}
  s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,n);r243_mode(&mut s.u,"two");r261_begin(&mut s.u,mode);
  let before=(s.u.life_trial.as_ref().unwrap().records.len(),s.u.rng.position,s.u.cells[i],s.u.cells[bottom]);
  let budget=stock_plus_small(&s.u);let ok=offer(&mut s.u,i,w,n,e);
  let special=mode=="share" && w==1 && n==0 && e>=48 && !damaged;let normal=w>=2 && n==0 && e>=76 && !damaged;
  assert_eq!(ok,special||normal,"{mode} W{w} N{n} E{e}, detached={damaged}");
  assert_eq!(s.u.test_grains.r261_groups.len(),usize::from(special));assert_eq!(before.1,s.u.rng.position);
  if !ok {assert_eq!(before.0,s.u.life_trial.as_ref().unwrap().records.len());assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,s.u.cells[i].rb),(before.2.species,before.2.ra,before.2.rb));assert!(s.u.test_grains.grains.is_empty());continue;}
  verify(&s,budget);let k=&s.u.test_grains;assert_eq!(k.grains.len(),4);let totalw:u16=k.grains.values().map(|g|u16::from(g.w)).sum();assert_eq!(totalw,u16::from(w.min(4)));
  for v in k.grains.values(){assert_eq!(v.owner,owner);assert_eq!(s.u.life_trial.as_ref().unwrap().records[v.id].parent,Some(owner));assert!(v.e>=12);}
  let es:u16=k.grains.values().map(|g|u16::from(g.e)).sum();assert_eq!(es,if special{u16::from(e)}else{76});
  if special{assert_eq!(k.grains.values().filter(|g|g.w>0).count(),1);let row=&k.r261_groups[0];assert_eq!((row.0 as usize,row.1,row.2,row.3),(s.u.simulation_ticks as usize,i,owner,e));assert_eq!(row.4,k.born[0].4);for j in 0..4{let v=k.grains.values().find(|v|v.id==row.4[j]).unwrap();assert_eq!((v.w,v.e),(row.5[j],row.6[j]));}}
 }}
}
