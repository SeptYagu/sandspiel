// Native preview of local emergency nutrition; never deployed.
use super::*;
use sha2::{Digest,Sha256};

#[test]
#[ignore]
fn preview_litter_matched_open_basins() {
    let season:usize=std::env::var("LITTER_SEASON").unwrap().parse().unwrap();
    let fungi=std::env::var("LITTER_FUNGI").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    let horizon=12*DAY_TICKS;
    for &seed in &checkpoint::SEEDS[season] {
        for no_expiry in [false,true] {
            let run=|enabled| {
                let mut s=seasonal_basin_layout(seed,no_expiry,start,fungi);
                s.u.habitat.preview_litter=enabled;
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                let mut digest=Sha256::new();
                let mut trend=Vec::new();
                for _ in 0..12 {
                    s.run(DAY_TICKS);
                    let u=&s.u;
                    let stats=u.ecology_stats();
                    assert_eq!(stats[25..=26],ledger[..]);
                    let trial=u.life_trial.as_ref().unwrap();
                    trial.audit(u);
                    digest.update(&serde_json::to_vec(&(
                        &u.cells,&u.temperatures,&u.birth,u.simulation_random_state(),u.weather_checkpoint(),trial)).unwrap());
                    trend.push(stats);
                }
                let trial=s.u.life_trial.as_ref().unwrap();
                let mut rows=Vec::new();
                for species in [Predator,Mite,Fungus,Plant,Seed,TreeSeed].iter().copied() {
                    let mut founders=Vec::new();
                    let mut offspring=0u32;
                    let mut arrivals=0u32;
                    for a in trial.records.iter().filter(|a|a.species==species) {
                        if a.arrival {arrivals+=1;continue;}
                        if a.parent.is_some(){offspring+=1;continue;}
                        founders.push(a.finish.map_or((horizon,None),|(at,cause)|(at-a.birth,Some(cause))));
                    }
                    rows.push(serde_json::json!({
                        "species":format!("{:?}",species),
                        "founders":founders, "offspring":offspring, "arrivals":arrivals
                    }));
                }
                (rows,format!("{:x}",digest.finalize()),s.u.habitat.preview_litter_bites,trend)
            };
            let (a,ah,ac,at)=run(false);
            let (b,bh,bc,bt)=run(true);
            assert_eq!(ac,0);
            if bc==0 {assert_eq!((&a,&ah,&at),(&b,&bh,&bt),"state changed without a bite");}
            for i in 0..a.len(){
                assert_eq!(a[i]["founders"].as_array().unwrap().len(),b[i]["founders"].as_array().unwrap().len());
            }
            println!("LITTER_PREVIEW {}",serde_json::json!({
                "season":season,"fungi":fungi,"seed":seed,"noExpiry":no_expiry,
                "horizon":horizon,"dayTicks":DAY_TICKS,"control":a,"variant":b,
                "controlDailyHash":ah,"variantDailyHash":bh,"bites":bc,
                "controlStats":at,"variantStats":bt
            }));
        }
    }
}
