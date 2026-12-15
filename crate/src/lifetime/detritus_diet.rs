use super::*;

// Identical fungal founders and full material inventory in both arms.
// In the uncoupled arm, exchange a column containing a wood cell with its
// grass-and-soil counterpart two columns away, preserving founder coordinates.
fn detritus_basin(seed:u32,start:u32,coupled:bool) -> Scenario {
    let mut s=seasonal_basin(seed,true,start);
    s.u.life_trial=None;
    for x in [4,12,20,28] {
        s.set_with(x,17,Fungus,55,botany::pack(3,2));
        if !coupled {
            for y in [18,19] {
                let a=s.idx(x,y);let b=s.idx(x+2,y);
                s.u.cells.swap(a,b);
                s.u.temperatures.swap(a,b);
            }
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
fn detritus_fixture_matches_inventory_and_observer_is_readonly() {
    let mut control=detritus_basin(4,10*DAY_TICKS,true);
    let detached=detritus_basin(4,10*DAY_TICKS,false);
    for y in 0..control.h {assert_eq!(row(&control,y),row(&detached,y));}
    for x in [4,12,20,28] {
        assert_eq!(control.u.cells[control.idx(x,17)].species,Fungus);
        assert_eq!(detached.u.cells[detached.idx(x,17)].species,Fungus);
        assert_eq!(control.u.cells[control.idx(x,18)].species,Species::Wood);
        assert_eq!(detached.u.cells[detached.idx(x+2,18)].species,Species::Wood);
        for xx in (x-1)..=(x+1) {
            assert_ne!(detached.u.cells[detached.idx(xx,18)].species,Species::Wood);
        }
    }
    let mut observed=detritus_basin(4,10*DAY_TICKS,true);
    observed.u.habitat.detritus_observe=true;
    let inventory=control.u.ecology_stats()[25..=26].to_vec();
    for _ in 0..(DAY_TICKS/120) {
        control.run(120);observed.run(120);
        assert_eq!(control.u.cells,observed.u.cells);
        assert_eq!(control.u.temperatures,observed.u.temperatures);
        assert_eq!(control.u.birth,observed.u.birth);
        assert_eq!(control.u.simulation_random_state(),observed.u.simulation_random_state());
        assert_eq!(control.u.life_trial,observed.u.life_trial);
        assert_eq!(observed.u.ecology_stats()[25..=26],inventory);
    }
}

#[test]
#[ignore]
fn detritus_paired_diet_screen() {
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            let control=detritus_basin(seed,start,false);
            let connected=detritus_basin(seed,start,true);
            for y in 0..control.h {assert_eq!(row(&control,y),row(&connected,y));}
            let ledger=control.u.ecology_stats()[25..=26].to_vec();
            for (arm,mut s) in [("detached",control),("coupled",connected)] {
                s.u.habitat.detritus_observe=true;
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let mut population=Vec::new();
                let mut demography=Vec::new();
                let mut diet=Vec::new();
                for _ in 0..20 {
                    s.run(DAY_TICKS);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    population.push([s.count(Plant),s.count(Mite),s.count(Predator),s.count(Fungus),s.count(Species::Wood)]);
                    diet.push((s.u.habitat.detritus_bites,s.u.habitat.detritus_logs));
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
                    assert_eq!(g.len(),if species==Predator {1} else {4});
                    g
                };
                println!("DETRITUS_SCREEN {}",serde_json::json!({
                    "season":season,"seed":seed,"arm":arm,"ledger":ledger,
                    "mites":obs(Mite),"predator":obs(Predator),"fungi":obs(Fungus),"population":population,"demography":demography,"diet":diet
                }));
            }
        }
    }
}
