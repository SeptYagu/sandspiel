use super::*;
use serde_json::json;

const FUNGAL_SITES:[usize;4]=[6,14,22,30];
const MITE_BASE:[usize;4]=[13,19,25,31];
const MITE_ALT:[usize;4]=[12,20,28,34];
const SEEDS:[u32;5]=[16,31,73,127,191];
const EARLY_END:u32=DAY_TICKS/4;

fn paired_plot(seed:u32,start:u32,shifted:bool,trace:bool)->Scenario {
    let mut s=seasonal_basin(seed,true,start);
    s.u.life_trial=None;
    if shifted {
        for &x in &MITE_BASE {
            assert_eq!(s.u.cells[s.idx(x,17)].species,Mite);
            s.set(x,17,Species::Empty);
        }
        for &x in &MITE_ALT {
            assert_eq!(s.u.cells[s.idx(x,17)].species,Species::Empty);
            s.set(x,17,Mite);
        }
    }
    for &x in &FUNGAL_SITES {
        assert_eq!(s.u.cells[s.idx(x,17)].species,Species::Empty);
        s.set(x,17,Fungus);
    }
    Trial::start(&mut s.u,true);
    s.u.habitat.trace_fungal_bite=trace;
    s
}

#[test]
#[ignore]
fn trace_early_fungal_grazing_pairs() {
    for season in 0..4 {
        let start=season*10*DAY_TICKS;
        for seed in SEEDS {
            let mut control=paired_plot(seed,start,false,false);
            let mut baseline=paired_plot(seed,start,false,true);
            let mut shifted=paired_plot(seed,start,true,true);
            let totals=baseline.u.ecology_stats()[25..=26].to_vec();
            assert_eq!(control.u.ecology_stats()[25..=26],totals);
            assert_eq!(shifted.u.ecology_stats()[25..=26],totals);
            assert_eq!(baseline.u.simulation_random_state(),shifted.u.simulation_random_state());
            let diff:Vec<_>=baseline.u.cells.iter().zip(&shifted.u.cells).enumerate().filter_map(|(i,(a,b))|
                (a!=b).then_some(i)).collect();
            let mut planned:Vec<_>=MITE_BASE.iter().chain(&MITE_ALT).map(|&x|baseline.idx(x,17)).collect();
            planned.sort_unstable();
            assert_eq!(diff,planned);
            for tick in [8,24,120,EARLY_END] {
                let elapsed=baseline.u.simulation_ticks-start;
                for world in [&mut control,&mut baseline,&mut shifted] {
                    world.run(tick-elapsed);
                    world.u.life_trial.as_ref().unwrap().audit(&world.u);
                    assert_eq!(world.u.ecology_stats()[25..=26],totals);
                }
                assert_eq!(control.u.cells,baseline.u.cells);
                assert_eq!(control.u.temperatures,baseline.u.temperatures);
                assert_eq!(control.u.birth,baseline.u.birth);
                assert_eq!(control.u.simulation_random_state(),baseline.u.simulation_random_state());
                assert_eq!(control.u.life_trial,baseline.u.life_trial);
            }
            for (arm,world) in [(&baseline,"same"),(&shifted,"spacing")] {
                let t=arm.u.life_trial.as_ref().unwrap();
                let founder_losses:Vec<_>=t.records.iter().filter(|r|r.species==Fungus&&r.parent.is_none()&&!r.arrival)
                    .filter_map(|r|r.finish.map(|(tick,cause)|(tick-start,format!("{cause:?}")))).collect();
                assert_eq!(t.records.iter().filter(|r|r.species==Fungus&&r.parent.is_none()&&!r.arrival).count(),4);
                let terminal_bites=arm.u.habitat.fungal_bites.iter().filter(|b|b.founder&&b.last_part).count();
                assert_eq!(terminal_bites,founder_losses.iter().filter(|r|r.1=="Eaten").count());
                if world=="same" && (seed==31||seed==191) {
                    assert!(arm.u.habitat.fungal_bites.iter().any(|b|
                        b.tick==start+8&&b.target==arm.idx(14,17)&&b.target_id==Some(10)&&b.founder&&b.last_part));
                }
                println!("FUNGAL_EARLY {}",json!({"season":season,"seed":seed,"layout":world,"start":start,
                    "height":arm.h,"ledger":totals,"founder_losses":founder_losses,"bites":arm.u.habitat.fungal_bites}));
            }
        }
    }
}
