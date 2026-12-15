//! Test only: matched initial-cohort fungus survival. All clocks use game ticks.
use super::*;
use serde_json::json;

const MATCHED_SEEDS: [u32; 5] = [16, 31, 73, 127, 191];
const DAYS: u32 = 14;
const SUBSTEP: u32 = DAY_TICKS / 4;

const BEFORE: [usize; 4] = [13, 19, 25, 31];
const AFTER: [usize; 4] = [12, 20, 28, 34];

fn trial_world(layout: usize, seed: u32, start: u32, no_expiry: bool) -> Scenario {
    let mut s = seasonal_basin(seed, no_expiry, start);
    s.u.life_trial = None;
    if layout == 1 {
        for x in BEFORE {
            assert_eq!(s.u.cells[s.idx(x, 17)].species, Mite);
            s.set(x, 17, Species::Empty);
        }
        for x in AFTER {
            assert_eq!(s.u.cells[s.idx(x, 17)].species, Species::Empty);
            s.set(x, 17, Mite);
        }
    }
    for x in [6, 14, 22, 30] {
        assert_eq!(s.u.cells[s.idx(x, 17)].species, Species::Empty);
        s.set(x, 17, Fungus);
    }
    Trial::start(&mut s.u, no_expiry);
    s
}

fn colony_ids(s: &Scenario) -> Vec<usize> {
    let trial = s.u.life_trial.as_ref().unwrap();
    let ids: Vec<_> = trial.records.iter().enumerate().filter(|(_, r)| r.species == Fungus)
        .map(|(id, r)| {
            assert!(!r.arrival && r.parent.is_none() && r.finish.is_none());
            assert_eq!(r.birth, s.u.simulation_ticks);
            assert_eq!(r.parts, [1, 0, 0]);
            id
        }).collect();
    assert_eq!(ids.len(), 4);
    ids
}

#[test]
#[ignore]
fn paired_fungus_founder_lifetimes() {
    let chosen = |name: &str, limit: usize| std::env::var(name).ok().map(|v| {
        let n: usize = v.parse().expect("matrix selector must be numeric");
        assert!(n < limit, "matrix selector out of range");
        n
    });
    let chosen_layout = chosen("LIFE_FUNGUS_LAYOUT", 2);
    let chosen_season = chosen("LIFE_FUNGUS_SEASON", 4);
    for layout in 0..2 {
        if chosen_layout.is_some() && chosen_layout != Some(layout) { continue; }
        for season in 0..4 {
            if chosen_season.is_some() && chosen_season != Some(season) { continue; }
            let start = season as u32 * 10 * DAY_TICKS;
            for seed in MATCHED_SEEDS {
                let mut worlds = [
                    trial_world(layout, seed, start, false),
                    trial_world(layout, seed, start, true),
                ];
                assert_eq!(worlds[0].u.cells, worlds[1].u.cells);
                assert_eq!(worlds[0].u.temperatures, worlds[1].u.temperatures);
                assert_eq!(worlds[0].u.birth, worlds[1].u.birth);
                assert_eq!(worlds[0].u.simulation_random_state(), worlds[1].u.simulation_random_state());
                let base = trial_world(0, seed, start, false);
                let diff: Vec<_> = base.u.cells.iter().zip(&worlds[0].u.cells).enumerate()
                    .filter_map(|(i,(a,b))| (a!=b).then_some(i)).collect();
                let mut expected: Vec<_> = BEFORE.iter().chain(&AFTER)
                    .map(|&x| base.idx(x,17)).collect();
                expected.sort_unstable();
                assert_eq!(diff, if layout==1 { expected } else { vec![] });
                assert_eq!(base.u.simulation_random_state(), worlds[0].u.simulation_random_state());
                assert_eq!(base.u.temperatures, worlds[0].u.temperatures);
                assert_eq!(base.u.ecology_stats()[25..=26], worlds[0].u.ecology_stats()[25..=26]);
                let all_ids = [colony_ids(&worlds[0]), colony_ids(&worlds[1])];
                assert_eq!(all_ids[0], colony_ids(&base));
                assert_eq!(all_ids[0], all_ids[1]);
                let ledger = worlds[0].u.ecology_stats()[25..=26].to_vec();
                assert_eq!(worlds[1].u.ecology_stats()[25..=26], ledger);
                for (arm, s) in worlds.iter_mut().enumerate() {
                    assert_eq!(s.u.simulation_ticks, start);
                    for _ in 0..DAYS * 4 {
                        s.run(SUBSTEP);
                        s.u.life_trial.as_ref().unwrap().audit(&s.u);
                        assert_eq!(s.u.ecology_stats()[25..=26], ledger,
                            "fixture budget drift, layout {layout} season {season} seed {seed} arm {arm}");
                    }
                    assert_eq!(s.u.simulation_ticks, start + DAYS * DAY_TICKS);
                    let trial = s.u.life_trial.as_ref().unwrap();
                    for &id in &all_ids[arm] {
                        let r = &trial.records[id];
                        assert_eq!(r.species, Fungus);
                        let (end, outcome) = r.finish.map_or((s.u.simulation_ticks, "censored".to_string()),
                            |(tick, cause)| (tick, format!("{cause:?}")));
                        println!("FUNGUS_FOUNDER {}", json!({
                            "arm": arm, "layout": layout, "season": season, "seed": seed, "id": id,
                            "ticks": end - r.birth, "censored": r.finish.is_none(), "outcome": outcome,
                            "parts": r.parts[0]
                        }));
                    }
                    let offspring = trial.records.iter().filter(|r| r.species == Fungus && r.parent.is_some()).count();
                    let arrivals = trial.records.iter().filter(|r| r.species == Fungus && r.arrival).count();
                    println!("FUNGUS_OTHER {}", json!({"arm":arm,"layout":layout,"season":season,
                        "seed":seed,"offspring":offspring,"arrivals":arrivals}));
                }
            }
        }
    }
}
