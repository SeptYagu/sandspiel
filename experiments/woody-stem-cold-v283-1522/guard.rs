//! Experimental native guards only. Source stock/candidate built in separate runners.
use super::*;
use super::super::{climate::DAY_TICKS, lifetime::Trial, scenarios::Scenario};
use serde_json::json;
use Species::{Organic, Soil, TreeRoot, TreeSeed, TreeStem, Wall};

fn just_germinated()->(Scenario,usize,usize) {
    let mut s=Scenario::new(9,9);
    s.soil(0,4,9,8,5,8);
    for x in 0..9 {s.set(x,8,Wall);}
    s.set(4,3,TreeSeed);
    s.u.seed_initial_simulation(73);
    s.u.test_shared_bed=true;
    Trial::start(&mut s.u,false);
    let i=s.idx(4,3); let root=s.idx(4,4);
    let e=s.u.ecology_stats();
    for _ in 0..128 {
        s.run(8);
        if s.u.cells[i].species==TreeStem {break;}
    }
    assert!(s.u.simulation_ticks<1200);
    let t=s.u.life_trial.as_ref().unwrap();
    t.audit(&s.u);
    assert_eq!((s.u.cells[i].species,s.u.cells[root].species),(TreeStem,TreeRoot));
    assert_eq!(t.positions[i],t.positions[root]);
    let id=t.positions[i].unwrap();
    let parent=t.records[id].parent.unwrap();
    assert_eq!(t.records[parent].species,TreeSeed);
    assert_eq!(t.records[parent].finish,Some((s.u.simulation_ticks,Outcome::Germinated)));
    assert_eq!(&s.u.ecology_stats()[25..27],&e[25..27]);
    (s,i,root)
}

#[test]
#[ignore]
fn grounded_juvenile_stem_cold_lever_real_guard() {
    for code in 0..10 {
        let (mut s,i,root)=just_germinated();
        // These controlled boundary invocations retain actual rooted native
        // seed identity. Set only local reserve/temperature and phase, then
        // run the exact woodland physical transport and single step used
        // by climate. Not a long cumulative treatment simulation.
        let mut t=-7;
        let mut w=3;
        let mut target=i;
        let mut ticks=384;
        match code {
            1=>ticks=2304, // one of the ordinary 12 payments, both charge
            2=>t=2,       // ordinary warm boundary
            3=>w=0,       // the existing root remains physically, stem is dry
            4=>t=-9,      // severe relative to intervention: original upkeep
            5=>t=-24,     // existing hard climate death; normal onset unchanged
            6=>target=root, // stock tree-root physiology
            7=>ticks+=390*DAY_TICKS, // old with a still unchanged original stamp
            8=>ticks+=500*DAY_TICKS, // expired with the unchanged normal profile
            _=>{},
        }
        if code==9 {
            // Keep every same-ID part, replace only the deliberately isolated
            // setup's external supporter before the accounting interval.
            for x in 0..s.w { for y in 4..8 {
                let j=s.idx(x,y);
                if s.u.cells[j].species==Soil {s.set(x,y,Wall);}
            }}
        }
        s.u.restore_simulation_ticks(ticks);
        s.u.marks.clear();
        transport(&mut s.u);
        assert!((code==9) ^ (s.u.rooted_plants.get(i)==Some(&true)));
        let mut w0=w;
        let mut e0=27;
        if code==9 {w0=water(s.u.cells[target].rb);e0=s.u.cells[target].ra;}
        else {
            s.u.cells[target].ra=e0;
            s.u.cells[target].rb=pack(w,0);
            s.u.temperatures[target]=t;
            s.u.cells[target].clock=s.u.generation.wrapping_sub(1);
        }
        let pre=s.u.cells[target];
        let which=s.u.life_trial.as_ref().unwrap().positions[i];
        let stage=match lifecycle::stage_at(&s.u,target) {Stage::Young=>0,Stage::Mature=>1,Stage::Old=>2,Stage::Expired=>3};
        let original=s.u.simulation_random_state();
        let before=s.u.ecology_stats();
        let thermal=s.u.temperatures[target];
        let h=s.h;
        step(&mut s.u,target/h,target%h,0);
        let after=s.u.ecology_stats();
        assert_eq!(&before[25..27],&after[25..27],"resource moved or lost");
        assert_eq!(original,s.u.simulation_random_state(),"maintenance altered RNG");
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let post=s.u.cells[target];
        assert_eq!(pre.ra,e0);
        assert_eq!(water(pre.rb),w0);
        assert_eq!(s.u.temperatures[target],thermal);
        assert_eq!(s.u.simulation_ticks,ticks);
        let arm=std::env::var("WOOD_COLD_GUARD_ARM").unwrap();
        assert!(matches!(arm.as_str(),"stock"|"stem"));
        let expected=if code==0 && arm=="stem"{27}
            else if [0,1,2,3,4,6].contains(&code){26}
            else if [5,8,9].contains(&code){post.ra}
            else{27};
        assert_eq!(post.ra,expected,"wrong maintenance amount fixture {code}");
        if [5,8,9].contains(&code){assert_eq!(post.species,Organic);assert!(s.u.life_trial.as_ref().unwrap().positions[i].is_none());}
        else {
            assert_eq!(post.species,pre.species);
            assert_eq!(post.rb,pre.rb);
            assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],which);
        }
        println!("WOOD_COLD_GUARD {}",json!({"fixture":code,"phase":ticks/8,"before":[pre.species as u8,pre.ra,pre.rb],
            "after":[post.species as u8,post.ra,post.rb],"realGerminationOwner":true,
            "temperature":thermal,"stockResourcesBefore":[before[25],before[26]],
            "stockResourcesAfter":[after[25],after[26]],"rng":original,"stage":stage,
            "hasOriginalStem":s.u.life_trial.as_ref().unwrap().positions[i].is_some()}));
    }
}
