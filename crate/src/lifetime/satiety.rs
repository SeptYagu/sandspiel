//! Paired screening only. The mite-water arm is the current production profile.
use super::*;

#[test]
#[ignore]
fn seasonal_satiety_screen() {
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            for (arm,full,pause) in [
                ("control",false,false), ("pause",false,true),
                ("meal",true,false), ("both",true,true),
                ("roam",true,false), ("brood",true,false), ("roam-brood",true,false),
                ("mite-water",true,false), ("predator-water",true,false),
                ("water",true,false), ("water-brood",true,false),
            ] {
                let mut s=seasonal_basin(seed,true,start);
                s.u.habitat.early_kill=!full;
                s.u.habitat.pause_pursuit=pause;
                s.u.habitat.measure_hunger=true;
                s.u.habitat.roam_grass=matches!(arm,"roam"|"roam-brood");
                s.u.habitat.prey_brood=matches!(arm,"brood"|"roam-brood"|"water-brood");
                s.u.habitat.retain_water=Some([
                    matches!(arm,"mite-water"|"water"|"water-brood"),
                    matches!(arm,"predator-water"|"water"|"water-brood"),
                ]);
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                for _ in 0..40 {
                    s.run(DAY_TICKS/4);
                    s.u.life_trial.as_ref().unwrap().audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger,
                        "resource drift in {arm} season {season} seed {seed}");
                }
                let u=&s.u;
                assert_eq!(u.simulation_ticks,start+10*DAY_TICKS);
                let records=&u.life_trial.as_ref().unwrap().records;
                let meals=&u.habitat.meals;
                let routes=&u.habitat.last_routes;
                assert_eq!(meals.len(),u.test_fauna_tally[1] as usize);
                assert_eq!(meals.len(),u.habitat.hunger_steps[4] as usize);
                if !u.habitat.roam_grass {assert_eq!(u.habitat.roam_steps,0);}
                if !u.habitat.prey_brood {assert_eq!(u.habitat.deferred_broods,0);}
                assert_eq!(routes.len(),u.test_fauna_tally[3] as usize);
                assert_eq!(meals.len(),records.iter().filter(|a|a.species==Mite &&
                    matches!(a.finish,Some((_,Outcome::Eaten)))).count());
                if full {assert!(meals.iter().all(|&(_,before,after)|after-before==42));}
                for species in [Mite,Predator] {
                    let mut founders=Cohort::default();
                    let mut young=Cohort::default();
                    let mut first=None;
                    let mut adults=0;
                    let mut deaths=Vec::new();
                    for a in records.iter().filter(|a|a.species==species) {
                        if a.parent.is_none() {
                            founders.include(a,u.simulation_ticks);
                        } else {
                            young.include(a,u.simulation_ticks);
                            first.get_or_insert(a.birth-start);
                            if a.matured {adults+=1;}
                        }
                        if let Some((tick,cause))=a.finish {
                            let (_,cell,temp)=a.endpoint.as_ref().unwrap();
                            deaths.push((a.parent.is_none(),tick-start,cause,cell.ra,cell.rb,*temp));
                        }
                    }
                    assert_eq!(founders.count,if species==Mite {4}else{1});
                    println!("SATIETY {}",serde_json::json!({
                        "season":season,"seed":seed,"arm":arm,"species":species,
                        "ticks":founders.total_ticks as u64,"alive":founders.alive,
                        "eaten":founders.eaten,"births":young.count,"first":first,
                        "adults":adults,"youngAlive":young.alive,"deaths":deaths
                    }));
                }
                println!("MEALS {}",serde_json::json!({
                    "season":season,"seed":seed,"arm":arm,"start":start,
                    "meals":meals,"exhaustion":routes,
                    "hunger":u.habitat.hunger_steps,"roam":u.habitat.roam_steps,
                    "deferred":u.habitat.deferred_broods,"flux":u.habitat.water_flux
                }));
            }
        }
    }
}
