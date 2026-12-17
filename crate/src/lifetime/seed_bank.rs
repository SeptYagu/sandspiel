// Test-only native audit; no dashboard, storage, or production rule changes.
use super::{viable_on_bed,lifecycle,Outcome,Scenario,Species,Trial,DAY_TICKS};
use std::io::Write;

#[test]
#[ignore]
fn seasonal_dormant_seed_bank() {
    const SEEDS:[[u32;5];4]=[
        [1009,1013,1019,1021,1031],[1033,1039,1049,1051,1061],
        [1063,1069,1087,1091,1093],[1097,1103,1109,1117,1123],
    ];
    let season:usize=std::env::var("SEED_BANK_SEASON").unwrap().parse().unwrap();
    let substrate=std::env::var("SEED_BANK_SUBSTRATE").unwrap();
    let ground=match substrate.as_str(){
        "stone"=>Species::Stone,
        "sand"=>Species::Sand,
        _=>panic!("invalid substrate"),
    };
    let sha=std::env::var("GITHUB_SHA").unwrap();
    assert_eq!(sha.len(),40);
    let target_path=std::env::var("SEED_BANK_OUT").unwrap();
    let mut results=std::io::BufWriter::new(std::fs::File::create(target_path).unwrap());
    let start=season as u32*10*DAY_TICKS;
    let targets=[1036080,2303280];
    assert_eq!(lifecycle::design_mean_ticks(Species::Seed)*6/5,targets[0] as u64);
    assert_eq!(lifecycle::design_mean_ticks(Species::TreeSeed)*6/5,targets[1] as u64);
    for seed in SEEDS[season] {
        let mut base_signature=None;
        for no_expiry in [false,true] {
            let mut s=Scenario::new(4,5);
            s.u.seed_initial_simulation(seed);
            for x in 0..4 {
                s.set(x,4,ground);
                s.set(x,3,if x%2==0 {Species::Seed} else {Species::TreeSeed});
            }
            s.u.restore_simulation_ticks(start);
            Trial::start(&mut s.u,no_expiry);
            for x in 0..4 { lifecycle::born(&mut s.u,x*5+3); }
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let signature=(s.u.cells.clone(),s.u.birth.clone(),s.u.temperatures.clone(),
                           s.u.simulation_random_state(),s.u.weather_checkpoint(),ledger.clone());
            if no_expiry {assert_eq!(base_signature.as_ref(),Some(&signature));}
            else {base_signature=Some(signature);}
            let mut probes=[0u32;4];
            let mut failures=[0u32;4];
            let mut last_ok=[None::<u32>;4];
            let mut first_failure=[None::<u32>;4];
            let mut done=[false;4];
            for t in (0..=targets[1]).step_by(8) {
                if t>0 { s.run(8); }
                if t%(5*DAY_TICKS)!=0 && !targets.contains(&t) { continue; }
                assert_eq!(s.u.simulation_ticks,start+t);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let trial=s.u.life_trial.as_ref().unwrap();
                trial.audit(&s.u);
                assert_eq!(trial.records.len(),4,"unexpected germination or arrival; the dry-storage fixture is not valid");
                for id in 0..4 {
                    let k=id%2;
                    if done[id]||t>targets[k] {continue;}
                    let r=&trial.records[id];
                    let species=if k==0 {Species::Seed} else {Species::TreeSeed};
                    assert_eq!(r.species,species);
                    assert!(!r.arrival&&r.parent.is_none()&&r.birth==start);
                    if r.finish.is_none(){
                        let mut cells=trial.positions.iter().enumerate().filter(|(_,v)|**v==Some(id));
                        let (i,_)=cells.next().expect("live seed position");
                        assert!(cells.next().is_none());
                        assert_eq!(s.u.birth[i],lifecycle::stamp(start));
                        probes[id]+=1;
                        if viable_on_bed(&s.u,i){last_ok[id]=Some(t);}
                        else {failures[id]+=1;if first_failure[id].is_none(){first_failure[id]=Some(t);}}
                    }
                    if t==targets[k] {
                        let observed=r.finish.map_or(t,|(stamp,_)|stamp-start);
                        let cause=r.finish.map(|(_,why)|why);
                        assert_ne!(cause,Some(Outcome::Germinated));
                        let v=serde_json::json!({
                            "sha":sha,"season":season,"substrate":substrate,"seed":seed,"noExpiry":no_expiry,
                            "id":id,"kind":if k==0{"grass-seed"}else{"tree-seed"},"birth":start,
                            "assignedTicks":lifecycle::assigned_limit_ticks(species,start),
                            "designMeanTicks":lifecycle::design_mean_ticks(species),"targetTicks":targets[k],
                            "observedTicks":observed,"alive":r.finish.is_none(),"cause":cause,
                            "probes":probes[id],"probeFailures":failures[id],"lastSuccessfulProbe":last_ok[id],
                            "firstFailedProbe":first_failure[id],"waterMinerals":ledger
                        });
                        writeln!(results,"{v}").unwrap();
                        done[id]=true;
                    }
                }
            }
            assert!(done.iter().all(|v|*v));
        }
    }
    results.flush().unwrap();
}
