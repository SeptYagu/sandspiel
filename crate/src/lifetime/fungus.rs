//! Test only: matched initial-cohort fungus survival. All clocks use game ticks.
use super::*;
use crate::scenarios::forest_floor;
use serde_json::json;

const MATCHED_SEEDS: [u32; 6] = [211, 223, 229, 233, 239, 251];
const DAYS: u32 = 18;
const SUBSTEP: u32 = DAY_TICKS / 4;

fn trial_world(habitat: usize, seed: u32, start: u32, no_expiry: bool) -> Scenario {
    let mut s = if habitat == 0 {
        let mut s = forest_floor(6, 8);
        s.u.seed_initial_simulation(seed);
        s.u.restore_simulation_ticks(start);
        s
    } else {
        let mut s = seasonal_basin(seed, no_expiry, start);
        s.u.life_trial = None;
        for x in [6, 14, 22, 30] {
            let cell = s.idx(x, 17);
            assert_eq!(s.u.cells[cell].species, Species::Empty);
            s.set(x, 17, Fungus);
        }
        s
    };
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
fn compare_cold_fungus_holdout() {
    let chosen = |name: &str, limit: usize| std::env::var(name).ok().map(|v| {
        let n: usize = v.parse().expect("matrix selector must be numeric");
        assert!(n < limit, "matrix selector out of range");
        n
    });
    let chosen_habitat = chosen("LIFE_FUNGUS_HABITAT", 2);
    let chosen_season = chosen("LIFE_FUNGUS_SEASON", 4);
    for habitat in 0..2 {
        if chosen_habitat.is_some() && chosen_habitat != Some(habitat) { continue; }
        for season in 0..4 {
            if chosen_season.is_some() && chosen_season != Some(season) { continue; }
            let start = season as u32 * 10 * DAY_TICKS;
            for seed in MATCHED_SEEDS {
                let mut worlds = [
                    trial_world(habitat, seed, start, false),
                    trial_world(habitat, seed, start, true),
                    trial_world(habitat, seed, start, false),
                    trial_world(habitat, seed, start, true),
                ];
                let ids=colony_ids(&worlds[0]);
                let ledger=worlds[0].u.ecology_stats()[25..=26].to_vec();
                for world in &worlds[1..] {
                    assert_eq!(world.u.cells, worlds[0].u.cells);
                    assert_eq!(world.u.temperatures, worlds[0].u.temperatures);
                    assert_eq!(world.u.birth, worlds[0].u.birth);
                    assert_eq!(world.u.simulation_random_state(), worlds[0].u.simulation_random_state());
                    assert_eq!(colony_ids(world),ids);
                    assert_eq!(world.u.ecology_stats()[25..=26],ledger);
                }
                for (n,world) in worlds.iter_mut().enumerate().skip(2) {
                    world.u.life_trial.as_mut().unwrap().fungus_relaxation=
                        Some((n/2,ids.iter().map(|&id|(id,0)).collect()));
                }
                for (arm, s) in worlds.iter_mut().enumerate() {
                    assert_eq!(s.u.simulation_ticks, start);
                    for _ in 0..DAYS * 4 {
                        s.run(SUBSTEP);
                        s.u.life_trial.as_ref().unwrap().audit(&s.u);
                        assert_eq!(s.u.ecology_stats()[25..=26], ledger,
                            "fixture budget drift, habitat {habitat} season {season} seed {seed} arm {arm}");
                    }
                    assert_eq!(s.u.simulation_ticks, start + DAYS * DAY_TICKS);
                    let trial = s.u.life_trial.as_ref().unwrap();
                    for &id in &ids {
                        let r = &trial.records[id];
                        assert_eq!(r.species, Fungus);
                        let (end, outcome) = r.finish.map_or((s.u.simulation_ticks, "censored".to_string()),
                            |(tick, cause)| (tick, format!("{cause:?}")));
                        println!("FUNGUS_COLD_HOLDOUT {}", json!({
                            "arm": arm, "habitat": habitat, "season": season, "seed": seed, "id": id,
                            "ticks": end - r.birth, "censored": r.finish.is_none(), "outcome": outcome,
                            "parts": r.parts[0], "exposure":trial.fungus_relaxation.as_ref().map(|w|w.1[&id])
                        }));
                    }
                    let offspring = trial.records.iter().filter(|r| r.species == Fungus && r.parent.is_some()).count();
                    let arrivals = trial.records.iter().filter(|r| r.species == Fungus && r.arrival).count();
                    println!("FUNGUS_OTHER {}", json!({"arm":arm,"habitat":habitat,"season":season,
                        "seed":seed,"offspring":offspring,"arrivals":arrivals}));
                }
            }
        }
    }
}

#[test]
fn cold_fungus_gate_keeps_game_constraints() {
    use super::super::Species::Wood;
    for (temperature,water,food,expected_exposure,expected_alive) in [
        (1,1,true,1,true), (2,1,true,1,true),
        (0,1,true,0,true), (1,0,true,0,true),
        (1,1,false,0,true), (-15,1,true,0,false),
    ] {
        let mut s=Scenario::new(5,5);
        let i=s.idx(2,2);
        s.set(2,2,Fungus);
        if food{s.set(2,3,Wood);}
        s.u.cells[i].rb=botany::pack(water,0);
        s.u.temperatures[i]=temperature;
        s.u.generation=s.u.generation.wrapping_add(2);
        Trial::start(&mut s.u,false);
        let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        s.u.life_trial.as_mut().unwrap().fungus_relaxation=Some((1,[(id,0_u64)].iter().copied().collect()));
        let before=s.u.ecology_stats()[25..=26].to_vec();
        botany::step_cell(&mut s.u,2,2,0);
        assert_eq!(s.u.life_trial.as_ref().unwrap().fungus_relaxation.as_ref().unwrap().1[&id],expected_exposure,
            "temperature {temperature}, water {water}, food {food}");
        assert_eq!(s.u.cells[i].species==Fungus,expected_alive);
        assert_eq!(s.u.ecology_stats()[25..=26],before);
    }
}
