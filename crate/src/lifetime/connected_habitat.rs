use super::*;

// Test-only preregistered layout: pair every reference world with one
// continuous forage band. Move grass and its soil together, retaining the
// exact inventory in each row. No production rules or worldgen change.
fn connected_basin(seed: u32, start: u32) -> Scenario {
    let mut s = seasonal_basin(seed, true, start);
    s.u.life_trial = None;
    let grass_slots: Vec<_> = (3..36).filter(|x| x % 4 != 0).collect();
    let wood_slots: Vec<_> = (3..36).filter(|x| x % 4 == 0).collect();
    let target: Vec<_> = (7..32).chain(3..7).chain(32..36).collect();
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
fn connected_fixture_only_reorders_equal_inventory() {
    let a=seasonal_basin(4,true,10*DAY_TICKS);
    let b=connected_basin(4,10*DAY_TICKS);
    for y in 0..a.h {
        assert_eq!(row(&a,y),row(&b,y));
        if y!=18 && y!=19 {
            for x in 0..a.w {
                assert_eq!(a.u.cells[a.idx(x,y)].species,b.u.cells[b.idx(x,y)].species);
            }
        }
    }
    assert_eq!(a.u.simulation_ticks,b.u.simulation_ticks);
    for x in 7..32 {assert_eq!(b.u.cells[b.idx(x,18)].species,Plant);}
    assert_eq!(b.u.cells[b.idx(37,18)].species,Predator);
}

#[test]
#[ignore]
fn connected_habitat_paired_screen() {
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            let control=seasonal_basin(seed,true,start);
            let connected=connected_basin(seed,start);
            for y in 0..control.h {assert_eq!(row(&control,y),row(&connected,y));}
            let ledger=control.u.ecology_stats()[25..=26].to_vec();
            for (arm,mut s) in [("reference",control),("continuous",connected)] {
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let mut population=Vec::new();
                for _ in 0..20 {
                    s.run(DAY_TICKS);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    population.push([s.count(Plant),s.count(Mite),s.count(Predator)]);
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
                    "mites":obs(Mite),"predator":obs(Predator),"population":population
                }));
            }
        }
    }
}
