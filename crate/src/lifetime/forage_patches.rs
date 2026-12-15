use super::*;

// Test-only preregistered layout: pair every reference world with one
// three-patch forage layout. Move grass and its soil together, retaining the
// exact inventory in each row. No production rules or worldgen change.
fn forage_patches(seed: u32, start: u32) -> Scenario {
    let mut s = seasonal_basin(seed, true, start);
    s.u.life_trial = None;
    let grass_slots: Vec<_> = (3..36).filter(|x| x % 4 != 0).collect();
    let wood_slots: Vec<_> = (3..36).filter(|x| x % 4 == 0).collect();
    let target: Vec<_> = (3..14).chain(18..26).chain(30..36).chain(14..18).chain(26..30).collect();
    let old: Vec<_> = grass_slots.into_iter().chain(wood_slots).map(|x| {
        [18,19].map(|y| {
            let i = s.idx(x,y);
            (s.u.cells[i],s.u.temperatures[i])
        })
    }).collect();
    assert_eq!(old.len(),target.len());
    for (x,col) in target.into_iter().zip(old) {
        for (y,(cell,temperature)) in [18,19].iter().copied().zip(col) {
            let i=s.idx(x,y);
            s.u.cells[i]=cell;
            s.u.temperatures[i]=temperature;
        }
    }
    Trial::start(&mut s.u,true);
    s
}

fn row(s: &Scenario,y:usize) -> Vec<(u8,u8,u8,i16)> {
    let mut v:Vec<_>=(0..s.w).map(|x| {
        let i=s.idx(x,y);
        let c=s.u.cells[i];
        (c.species as u8,c.ra,c.rb,s.u.temperatures[i])
    }).collect();
    v.sort_unstable();
    v
}

#[test]
fn forage_fixture_only_reorders_equal_inventory() {
    let a=seasonal_basin(4,true,10*DAY_TICKS);
    let b=forage_patches(4,10*DAY_TICKS);
    for y in 0..a.h {
        assert_eq!(row(&a,y),row(&b,y));
        if y!=18 && y!=19 {
            for x in 0..a.w {
                assert_eq!(a.u.cells[a.idx(x,y)].species,b.u.cells[b.idx(x,y)].species);
            }
        }
    }
    assert_eq!(a.u.simulation_ticks,b.u.simulation_ticks);
    for x in 3..36 {
        let covered=(3..14).contains(&x)||(18..26).contains(&x)||(30..36).contains(&x);
        assert_eq!(b.u.cells[b.idx(x,18)].species,if covered {Plant}else{Species::Wood});
    }
    for x in [13,19,25,31] {
        assert_eq!(a.u.cells[a.idx(x,18)].species,Plant);
        assert_eq!(b.u.cells[b.idx(x,18)].species,Plant);
    }
    assert_eq!(b.u.cells[b.idx(37,18)].species,Predator);
}

#[test]
#[ignore]
fn forage_holdout_year_screen() {
    // Independently preregistered xorshift seed list, not selected from trials.
    const SEEDS:[[u32;5];4]=[[300566902,915654443,545313384,787197896,694634291],[771088436,598359763,697365824,234250253,888132428],[952223226,818105200,937715489,305514205,582876794],[441356868,37350078,800305967,112675545,592129357]];
    assert!(SEEDS.iter().flatten().all(|seed| !checkpoint::SEEDS.iter().flatten().any(|known|known==seed)));
    for (season,seeds) in SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            let control=seasonal_basin(seed,true,start);
            let connected=forage_patches(seed,start);
            for y in 0..control.h {assert_eq!(row(&control,y),row(&connected,y));}
            let ledger=control.u.ecology_stats()[25..=26].to_vec();
            for (arm,mut s) in [("reference",control),("patches",connected)] {
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let mut population=Vec::new();
                let mut demography=Vec::new();
                for _ in 0..40 {
                    s.run(DAY_TICKS);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    population.push([s.count(Plant),s.count(Mite),s.count(Predator)]);
                    // [recorded natural offspring, arrivals, consumed, living nonfounders]
                    demography.push([Mite,Predator].map(|species| {
                        let mut counts=[0u32;4];
                        for a in t.records.iter().filter(|a| a.species==species) {
                            counts[0]+=u32::from(a.parent.is_some());
                            counts[1]+=u32::from(a.arrival);
                            counts[2]+=u32::from(matches!(a.finish,Some((_,Outcome::Eaten))));
                            counts[3]+=u32::from((a.arrival||a.parent.is_some())&&a.finish.is_none());
                        }
                        counts
                    }));
                }
                let t=s.u.life_trial.as_ref().unwrap();
                let obs=|species| {
                    let g:Vec<_>=t.records.iter()
                        .filter(|a| !a.arrival && a.parent.is_none() && a.species==species)
                        .map(|a| serde_json::json!({
                            "ticks":a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth,
                            "alive":a.finish.is_none(),
                            "cause":a.finish.map(|v|format!("{:?}",v.1)),
                        })).collect();
                    assert_eq!(g.len(),if species==Mite {4} else {1});
                    g
                };
                println!("HABITAT_SCREEN {}",serde_json::json!({
                    "season":season,"seed":seed,"arm":arm,"ledger":ledger,
                    "mites":obs(Mite),"predator":obs(Predator),"population":population,"demography":demography
                }));
            }
        }
    }
}

#[test]
fn forage_known_reference_lineage_check() {
    let mut s=seasonal_basin(16,true,0);
    let stock=s.u.ecology_stats()[25..=26].to_vec();
    for _ in 0..20 {
        s.run(DAY_TICKS);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        assert_eq!(s.u.ecology_stats()[25..=26],stock);
    }
    let trial=s.u.life_trial.as_ref().unwrap();
    let mut observed:[Vec<u32>;2]=Default::default();
    for a in &trial.records {
        if a.arrival||a.parent.is_some()||!fauna::is_animal(a.species){continue;}
        observed[usize::from(a.species==Predator)].push(a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth);
    }
    assert_eq!(observed,[vec![11424,61824,60480,2016],vec![127008]]);
}
