// Native, unmodified production dynamics with test-only individual identities.
// JS produces the exact optional starting map bytes used by the create dialog.
use super::*;
use std::{fs,path::PathBuf,time::Instant};
#[test]
#[ignore]
fn map01_full_board_seedling_trajectories() {
    let dir=PathBuf::from(std::env::var("MAP01_FIXTURE").unwrap());
    let m:serde_json::Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=m["size"].as_u64().unwrap() as usize;
    assert!(n==300||n==450);
    let mut s=Scenario::new(n,n);
    let raw=fs::read(dir.join("cells.bin")).unwrap();
    let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
    for (i,c) in raw.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Species::Empty,1=>Species::Wall,3=>Species::Water,13=>Species::Stone,
          19=>Seed,22=>Species::Soil,23=>Species::Organic,18=>Fungus,25=>TreeSeed,_=>panic!("unexpected material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true; // current released engine enables it, test switch defaults false.
    s.u.seed_initial_simulation(m["simulationSeed"].as_u64().unwrap() as u32);
    let initial=s.u.ecology_stats();
    let l=&m["ledger"];let v=|key:&str|l[key].as_u64().unwrap() as u32;
    assert_eq!(initial[25],v("liquid")+v("soilWater")+v("organicWater")+v("biologicalWater"));
    assert_eq!(initial[26],v("minerals")+v("organicMinerals")+v("biologicalMinerals"));
    Trial::start(&mut s.u,false);
    let mut kids=Vec::new();
    let clock=Instant::now();
    let last_day=std::env::var("MAP01_DAYS").ok().map(|v|v.parse::<u32>().unwrap()).unwrap_or(12);
    assert!(last_day==4 || last_day==12 || last_day==1);
    let founder=|r:&Individual| !r.arrival && r.parent.is_none() && r.birth==0;
    for day in 0..=last_day{
        if day>0{s.run(DAY_TICKS);}
        if day==0 || day==1 || day==4 || day==12 {
            let window=clock.elapsed().as_secs_f64();
            let trial=s.u.life_trial.as_ref().unwrap();trial.audit(&s.u);
            if day==4{
                // Register every truly germinated shoot up through day four, even if already dead.
                kids=trial.records.iter().enumerate().filter_map(|(i,r)|{
                    let p=&trial.records[r.parent?];
                    (r.species==Plant && p.species==Seed && matches!(p.finish,Some((t,Outcome::Germinated)) if t==r.birth)).then_some(i)
                }).collect();
            }
            let alive=kids.iter().filter(|&&i|trial.records[i].living()).count();
            let from_start=|i:usize| founder(&trial.records[trial.records[i].parent.unwrap()]);
            let original=kids.iter().filter(|&&i|from_start(i)).count();
            let original_alive=kids.iter().filter(|&&i|from_start(i)&&trial.records[i].living()).count();
            let founders=|species:Species|trial.records.iter().filter(|r|r.species==species && founder(r)).count();
            let alive_founders=|species:Species|trial.records.iter().filter(|r|r.species==species && founder(r)&&r.living()).count();
            let pop=|species:Species| {
                let rows:Vec<_>=trial.records.iter().filter(|r|r.species==species).collect();
                serde_json::json!({"currentIds":rows.iter().filter(|r|r.living()).count(),
                    "naturalBorn":rows.iter().filter(|r|r.parent.is_some()).count(),
                    "arrivals":rows.iter().filter(|r|r.arrival).count(),
                    "founders":founders(species),"aliveFounders":alive_founders(species),
                    "founderDeathTick":rows.iter().filter(|r|founder(r)).filter_map(|r|r.finish.map(|f|f.0)).collect::<Vec<_>>()})
            };
            let e=s.u.ecology_stats();
            println!("MAP01_DAY {}",serde_json::json!({"size":n,"seed":m["seed"],"arm":m["arm"],"ticks":s.u.simulation_ticks,
             "day":day,"genuineSproutsByDay4":if day>=4{Some(kids.len())}else{None},"sameSproutsAlive":if day>=4{Some(alive)}else{None},
             "fromStartingSeeds":if day>=4{Some(original)}else{None},"sameFromStartingSeedsAlive":if day>=4{Some(original_alive)}else{None},
             "startingGrassSeeds":founders(Seed),"startingGrassSeedsStillUngerminated":alive_founders(Seed),
             "grassCells":e[11],"seeds":e[19],"mites":e[15],"fungi":e[18],"predators":e[24],
             "fungalIdentities":pop(Fungus),"miteIdentities":pop(Mite),"predatorIdentities":pop(Predator),"establishedTrees":pop(TreeStem),
             "water":e[25],"minerals":e[26],"simSeconds":window}));
        }
    }
}

