//! Test only: matched initial-cohort fungus survival. All clocks use game ticks.
use super::*;
use crate::scenarios::forest_floor;
use serde_json::json;

const MATCHED_SEEDS: [u32; 5] = [16, 31, 73, 127, 191];
const DAYS: u32 = 14;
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
fn compare_founder_metabolism_witness() {
    let select=|name:&str, limit:usize| -> usize {
        let n=std::env::var(name).unwrap().parse::<usize>().unwrap();assert!(n<limit);n
    };
    let habitat=select("LIFE_FUNGUS_HABITAT",2);
    let season=select("LIFE_FUNGUS_SEASON",4);
    let start=season as u32*10*DAY_TICKS;
    for seed in MATCHED_SEEDS {
        let mut baseline=trial_world(habitat,seed,start,true);
        let mut traced=trial_world(habitat,seed,start,true);
        let ids=colony_ids(&baseline);
        assert_eq!(ids,colony_ids(&traced));
        traced.u.life_trial.as_mut().unwrap().fungus_trace=Some(ids.iter().map(|&i|(i,Default::default())).collect());
        let ledger=baseline.u.ecology_stats()[25..=26].to_vec();
        for _ in 0..DAYS*4 {
            baseline.run(SUBSTEP);traced.run(SUBSTEP);
            let a=&baseline.u;let b=&traced.u;
            assert_eq!(a.cells,b.cells);assert_eq!(a.temperatures,b.temperatures);assert_eq!(a.birth,b.birth);
            assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            assert_eq!(a.simulation_ticks,b.simulation_ticks);
            let ta=a.life_trial.as_ref().unwrap();let tb=b.life_trial.as_ref().unwrap();
            assert_eq!(ta.records,tb.records);assert_eq!(ta.positions,tb.positions);
            ta.audit(a);tb.audit(b);
            assert_eq!(a.ecology_stats()[25..=26],ledger);assert_eq!(b.ecology_stats()[25..=26],ledger);
        }
        let tr=traced.u.life_trial.as_ref().unwrap();
        for id in ids {
            let p=&tr.records[id];
            let (end,cause)=p.finish.map_or((traced.u.simulation_ticks,"censored".to_string()),
                |(tick,c)| (tick,format!("{c:?}")));
            let events=&tr.fungus_trace.as_ref().unwrap()[&id];
            assert!(events.iter().all(|r|r[0]>=start&&r[0]<=end));
            if cause=="Exhausted" {
                assert!(events.iter().any(|r|r[0]==end && r[11]==0),"terminal respiration witness absent");
            }
            println!("FUNGUS_METABOLISM {}",json!({"habitat":habitat,"season":season,
                "seed":seed,"id":id,"ticks":end-start,"parts":p.parts[0],"outcome":cause,
                "censored":p.finish.is_none(),"start":start,"events":events}));
        }
    }
}
