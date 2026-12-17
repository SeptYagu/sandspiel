//! Test only: matched initial-cohort fungus survival. All clocks use game ticks.
use super::*;
use crate::scenarios::forest_floor;
use serde_json::json;

const MATCHED_SEEDS: [u32; 6] = [257, 263, 269, 271, 277, 281];
thread_local!{
    static TREATMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static DISCOUNTS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static TRACE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static GATES: std::cell::RefCell<[u32;64]> = const { std::cell::RefCell::new([0;64]) };
}
pub(crate) fn comparative_fungus_litter_enabled()->bool{TREATMENT.with(|t|t.get())}
pub(crate) fn comparative_fungus_litter_discount(){DISCOUNTS.with(|t|t.set(t.get()+1));}
pub(crate) fn comparative_fungus_gate_tracing()->bool{TRACE.with(|t|t.get())}
pub(crate) fn comparative_fungus_gate_record(active:bool,wet:bool,wood:bool,litter:bool,low:bool,odd:bool){
    let mask=usize::from(active)|(usize::from(wet)<<1)|(usize::from(wood)<<2)|
      (usize::from(litter)<<3)|(usize::from(low)<<4)|(usize::from(odd)<<5);
    GATES.with(|t|t.borrow_mut()[mask]+=1);
}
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
fn compare_wood_access_respite_v244() {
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
                for (arm, s) in worlds.iter_mut().enumerate() {
                    TRACE.with(|t|t.set(arm<2));
                    TREATMENT.with(|t|t.set(arm>=2));
                    DISCOUNTS.with(|t|t.set(0));
                    GATES.with(|t|*t.borrow_mut()=[0;64]);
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
                            "arm": arm+2, "habitat": habitat, "season": season, "seed": seed, "id": id,
                            "ticks": end - r.birth, "censored": r.finish.is_none(), "outcome": outcome,
                            "parts": r.parts[0]
                        }));
                    }
                    let mut other=Vec::new();
                    for (id,r) in trial.records.iter().enumerate() {
                        if !matches!(r.species,Mite|Predator|Plant|Seed|TreeStem)||r.parent.is_some()||r.arrival {continue;}
                        let (end,observed)=r.finish.map_or((s.u.simulation_ticks,None),|(t,o)|(t,Some(o)));
                        other.push(json!({"id":id,"species":format!("{:?}",r.species),"ticks":end-r.birth,"outcome":observed}));
                    }
                    let living=[Fungus,Mite,Predator].map(|sp|trial.records.iter().filter(|r|r.species==sp&&r.living()&&r.finish.is_none()).count());
                    println!("SENESCENT_FUNGUS_OTHER {}",json!({"arm":arm+2,"habitat":habitat,"season":season,"seed":seed,
                        "discounted_pulses":DISCOUNTS.with(|t|t.get()),"living":living,"founders":other}));
                    if arm<2 {
                        let counts=GATES.with(|t|t.borrow().to_vec());
                        println!("FUNGUS_GATE {}",json!({"arm":arm+2,"habitat":habitat,"season":season,
                          "seed":seed,"hist":counts}));
                    }
                    let species_broods=[Fungus,Mite,Predator,Plant,Seed,TreeStem].map(|sp|
                        trial.records.iter().filter(|r|r.species==sp&&r.parent.is_some()).count());
                    println!("FUNGUS_WEB {}",json!({"arm":arm+2,"habitat":habitat,"season":season,"seed":seed,
                      "broods":species_broods}));
                    let offspring = trial.records.iter().filter(|r| r.species == Fungus && r.parent.is_some()).count();
                    let arrivals = trial.records.iter().filter(|r| r.species == Fungus && r.arrival).count();
                    println!("FUNGUS_OTHER {}", json!({"arm":arm+2,"habitat":habitat,"season":season,
                        "seed":seed,"offspring":offspring,"arrivals":arrivals}));
                }
            }
        }
    }
}
