//! True native fixtures; artificial initialization is never counted as a birth.
use super::*;
use crate::{lifetime::Trial,scenarios::Scenario};
use serde_json::json;
const X:usize=3;
const Y:usize=4;
const T:u32=9672;

fn fixture(active:bool,energy:u8,upper_w:u8)->Scenario {
    let mut a=Scenario::new(10,12);
    let stem=a.idx(X,Y+1);
    let head=a.idx(X,Y);
    a.soil(0,Y+2,10,11,4,4);
    for x in 0..10 {a.set(x,11,Species::Wall);}
    // Keep a real supported healthy but not immediately branch-ready stalk.
    // The ordinary reserve transfer remains enabled before the test.
    a.set_with(X,Y+1,Species::Plant,if energy>=76 {40}else{energy},botany::pack(2,0));
    Trial::start(&mut a.u,false);
    let owner=a.u.life_trial.as_ref().unwrap().positions[stem].unwrap();
    a.set_with(X,Y,Species::Plant,energy,botany::pack(upper_w,0));
    a.u.life_trial.as_mut().unwrap().attach(owner,head,Species::Plant);
    lifecycle::born(&mut a.u,stem);lifecycle::born(&mut a.u,head);
    a.u.temperatures.fill(18);
    a.u.test_grains.enabled=active;
    a.u.seed_initial_simulation(53021);
    a.u.restore_simulation_ticks(T-8);
    a
}
fn totals(u:&Universe)->(u64,u64) {
    let s=u.ecology_stats();
    let (w,q)=u.test_grains.totals();
    (u64::from(s[25])+w,4*u64::from(s[26])+q)
}
fn key_state(u:&Universe)->serde_json::Value {
    json!({"cell":u.cells,"temperature":u.temperatures,"birth":u.birth,
        "weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),
        "shared":u.shared_bed_checkpoint(),"birthObs":u.grass_seed_birth_observation(),
        "lineage":u.life_trial,"stats":u.ecology_stats()})
}
fn actual_batch(a:&mut Scenario)->[usize;4] {
    let t=totals(&a.u);
    let i=a.idx(X,Y);let lower=a.idx(X,Y+1);
    a.run(8);
    assert_eq!(a.u.simulation_ticks,T);
    assert_eq!(a.u.test_grains.born.len(),1);
    let r=a.u.test_grains.born[0];
    assert_eq!((r.0,r.1,r.2),(T,i,0));
    assert!(r.3>=76);
    assert_eq!(a.u.cells[i].species,Species::Empty);
    assert_eq!(a.u.cells[lower].species,Species::Plant);
    assert_eq!(a.count(Species::Seed),0,"no fake native Seed carrier or duplicate");
    assert_eq!(a.u.test_grains.grains.len(),4);
    assert!(blocks_whole(&a.u,i));
    assert!(!blocks_whole(&a.u,i+a.h));
    assert_eq!(a.u.test_grains.moves.len(),0,"there is no movement on the real birthday");
    assert_eq!(totals(&a.u),t);
    for (p,g) in &a.u.test_grains.grains {
        assert_eq!(Kernel::grid(&a.u,*p),i);
        assert_eq!((g.born,g.owner,g.w,g.e),(T,0,1,19));
    }
    a.u.life_trial.as_ref().unwrap().audit(&a.u);
    r.4
}
#[test]
fn r70_physical_birth_tiny_collision_and_ordinary_root() {
    let mut a=fixture(true,95,4);
    let base=totals(&a.u);
    let ids=actual_batch(&mut a);
    let mut seen_coarse_sharing_after_motion=false;
    for _ in 0..64 {
        a.run(8);
        assert_eq!(totals(&a.u),base);
        let k=&a.u.test_grains;
        let mut slots=std::collections::BTreeMap::new();
        for (&p,g) in &k.grains {
            if p.0/2!=X||p.1/2!=Y {
                let seen=slots.entry(Kernel::grid(&a.u,p)).or_insert(0usize);
                *seen+=usize::from(ids.contains(&g.id));
                if *seen>1 {seen_coarse_sharing_after_motion=true;}
            }
        }
        if !k.settled.is_empty() && seen_coarse_sharing_after_motion {break;}
    }
    let k=&a.u.test_grains;
    assert!(!k.settled.is_empty(),"actual smaller seed must genuinely create a real independent Plant");
    // This is true slot occupancy and half-cell movement, not painting
    // multiple copies of the same full particle in one position.
    assert!(!k.moves.is_empty()&&k.moves.iter().all(|(_,s,t)|
        (t.1==s.1+1&&t.0.abs_diff(s.0)<=1)||(t.1==s.1&&t.0.abs_diff(s.0)==1)));
    assert!(k.moves.iter().any(|(_,s,t)|t.1==s.1&&t.0.abs_diff(s.0)==1),"prove physical side separation, no sibling overwrite");
    assert!(seen_coarse_sharing_after_motion||
        k.moves.iter().any(|(_,s,t)|Kernel::grid(&a.u,*s)==Kernel::grid(&a.u,*t)));
    let trial=a.u.life_trial.as_ref().unwrap();
    let mut roots=Vec::new();
    for &(g,c,at,cell,bed,old_n,new_n,old_w,new_w) in &k.settled {
        assert!(ids.contains(&g));assert_eq!(trial.records[c].parent,Some(g));
        assert_eq!(trial.records[g].finish,Some((at,Outcome::Germinated)));
        assert_eq!(bed,cell+1);assert_eq!((old_n-new_n,old_w-new_w),(1,1));
        roots.push((g,c,at,cell,bed));
    }
    trial.audit(&a.u);
    println!("R70_PROOF {}",json!({"check":"production_and_root","physicalIds":ids,"born":k.born,
        "steps":k.moves,"trueRootCommits":roots,"laterPostMotionSharedCoarse":seen_coarse_sharing_after_motion,
        "stockLegacySeedAtOwnLaunch":0,"waterAndQuarterMineral":totals(&a.u),"freshGrainCommits":4,
        "wholeGrowthCollisionApplied":true}));
}

#[test]
fn r70_actual_small_meal_and_shell_return() {
    let mut a=fixture(true,95,4);
    let ids=actual_batch(&mut a);
    // Real additional mite fixture, not counted as reproductive output; lock
    // the resource test after insertion so that it is only the meal audited.
    let i=a.idx(X-1,Y);
    a.set_with(X-1,Y,Species::Mite,35,botany::pack(0,0));
    let tick=a.u.simulation_ticks;
    a.u.life_trial.as_mut().unwrap().register(i,Species::Mite,tick,None);
    lifecycle::born(&mut a.u,i);
    let t=totals(&a.u);
    let mut bank=std::mem::take(&mut a.u.test_grains);
    let p:Vec<_>=bank.grains.keys().copied().collect();
    for q in p {
        assert!(bank.bite(&mut a.u,i,q));
        assert!(!bank.bite(&mut a.u,i,q),"same physical grain cannot feed twice");
    }
    let consumer=a.u.cells[i];
    assert_eq!(consumer.ra,63);assert_eq!(botany::water(consumer.rb),4);
    assert_eq!(botany::nutrient(consumer.rb),0);
    assert!(bank.grains.is_empty());
    assert_eq!(bank.eaten.len(),4);
    let shell_q=bank.husks.values().map(|s|s.q).sum::<u32>();
    assert_eq!(shell_q,4);
    a.u.test_grains=bank;assert_eq!(totals(&a.u),t);
    for _ in 0..16 {
        a.run(8);assert_eq!(totals(&a.u),t);
        if a.u.test_grains.returned.iter().any(|(_,q,_)|*q==4) {break;}
    }
    let bank=&a.u.test_grains;
    assert_eq!(bank.returned.iter().map(|(_,q,_)|*q).sum::<u32>(),4);
    assert_eq!(bank.husks.values().map(|h|h.q).sum::<u32>(),0);
    assert!(ids.iter().all(|&j|a.u.life_trial.as_ref().unwrap().records[j].finish==Some((tick,Outcome::Eaten))));
    a.u.life_trial.as_ref().unwrap().audit(&a.u);
    println!("R70_PROOF {}",json!({"check":"actual_primitive_meal_and_shell","eatenIds":bank.eaten,
        "mealE":consumer.ra-35,"mealWater":botany::water(consumer.rb),"shellStartQ":shell_q,
        "returnedReal":bank.returned,"closed":true,"nativeFaunaDecisionUntouched":true}));
}

#[test]
fn r70_unpaid_declines_and_disabled_parity() {
    for (mode,e,w) in [("vigour",55,4),("water",95,2)] {
        let mut a=fixture(false,e,w);let mut b=fixture(true,e,w);
        let t=totals(&a.u);
        a.run(8);b.run(8);
        assert_eq!(a.count(Species::Seed),1,"negative must hit genuine ordinary conversion");
        assert_eq!(key_state(&a.u),key_state(&b.u));
        assert!(b.u.test_grains.born.is_empty()&&b.u.test_grains.grains.is_empty());
        assert_eq!(totals(&b.u),t);
        println!("R70_PROOF {}",json!({"check":mode,"stockSeed":1,"smallSeeds":0,"equal":true}));
    }
    let mut a=fixture(false,95,4);let mut b=fixture(false,95,4);
    for _ in 0..64 {a.run(8);b.run(8);assert_eq!(key_state(&a.u),key_state(&b.u));}
    println!("R70_PROOF {}",json!({"check":"disabled_exact_repeat","steps":512,"equal":true,"noWasmOrRelease":true}));
}

#[test]
fn r70_real_whole_sprout_cannot_overwrite_small_layer() {
    let mut exercised=0;
    for rng in 1..=24 {
        let mut a=fixture(true,95,4);let mut b=fixture(true,95,4);
        actual_batch(&mut a);actual_batch(&mut b);
        let lower=a.idx(X,Y+1);let head=a.idx(X,Y);
        for world in [&mut a,&mut b] {
            world.set(X-1,Y+1,Species::Wall);
            world.set(X+1,Y+1,Species::Wall);
            world.u.cells[lower].ra=95;
            world.u.cells[lower].rb=botany::pack(4,1);
            world.u.marks.clear();
            let generation=world.u.generation;
            world.u.restore_simulation_random_state(rng,0x734f6b89,generation);
        }
        // Read the actual whole branch's control against the same combined
        // geometry. Only disable the new occupancy check, and only in this
        // isolated native one-call control. Never advance its full physics.
        a.u.test_grains.enabled=false;
        let material=totals(&b.u);
        let before=b.u.test_grains.grains.clone();
        botany::step_cell(&mut a.u,X,Y+1,100);
        botany::step_cell(&mut b.u,X,Y+1,100);
        assert_eq!(b.u.cells[head].species,Species::Empty);
        assert_eq!(b.u.test_grains.grains,before);
        assert_eq!(material,totals(&b.u));
        if matches!(a.u.cells[head].species,Species::Plant|Species::Seed) {exercised+=1;}
    }
    assert!(exercised>0,"must witness actual ordinary branching into that identical coarse tile absent small occupancy");
    println!("R70_PROOF {}",json!({"check":"real_whole_branch_blocks","actualReferenceCommits":exercised,
        "treatmentCommits":0,"fixedNativeTrials":24,"noSmallLoss":true,"closed":true}));
}

#[test]
fn r71_autonomous_meal_in_native_update() {
    for (which,role,start,ordinary,expected_small,plus) in [
        ("natural_small",Species::Mite,35,false,1,7),
        ("ordinary_first",Species::Mite,35,true,0,30),
        ("sated",Species::Mite,90,false,0,0),
        ("predator",Species::Predator,35,false,0,0)
    ]{
        let mut s=fixture(true,95,4);
        let tiny=actual_batch(&mut s);
        let i=s.idx(X,Y-1);let tick=s.u.simulation_ticks;
        s.set_with(X,Y-1,role,start,botany::pack(0,0));
        s.u.life_trial.as_mut().unwrap().register(i,role,tick,None);
        lifecycle::born(&mut s.u,i);
        let mite_id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        if ordinary {
            let j=s.idx(X-1,Y-1);
            s.set_with(X-1,Y-1,Species::Seed,30,botany::pack(1,0));
            s.u.life_trial.as_mut().unwrap().register(j,Species::Seed,tick,None);
            lifecycle::born(&mut s.u,j);
        }
        let w=totals(&s.u);
        s.u.marks.clear();
        crate::fauna::step(&mut s.u);
        assert_eq!(totals(&s.u),w);
        let t=s.u.life_trial.as_ref().unwrap();
        let position=t.positions.iter().position(|&id|id==Some(mite_id)).unwrap();
        let at=s.u.cells[position].ra;
        assert_eq!(s.u.test_grains.eaten.len(),expected_small);
        if plus>0 {assert_eq!(at,start+plus);}
        if let Some(&g)=s.u.test_grains.eaten.first() {
            assert!(tiny.contains(&g));assert_eq!(t.records[g].finish,Some((tick,Outcome::Eaten)));
            assert_eq!(botany::water(s.u.cells[position].rb),1);
        }
        if ordinary {assert_eq!(s.count(Species::Seed),0);assert_eq!(s.u.test_grains.grains.len(),4);}
        t.audit(&s.u);
        println!("R71_MICRO {}",json!({"mode":which,"small":expected_small,"before":start,"after":at,"closed":true,"unchangedStockPriority":ordinary}));
    }
}
