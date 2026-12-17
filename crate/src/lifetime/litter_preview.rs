// Native preview of local emergency nutrition; never deployed.
use super::*;
use sha2::{Digest,Sha256};

#[test]
#[ignore]
fn preview_litter_matched_open_basins() {
    let season:usize=std::env::var("LITTER_SEASON").unwrap().parse().unwrap();
    let fungi=std::env::var("LITTER_FUNGI").unwrap()=="1";
    let reference=std::env::var("LITTER_REFERENCE").unwrap()=="1";
    let seeds:&[u32]=if reference {&checkpoint::SEEDS[season]} else {
        assert!(season==1||season==3);
        if season==1 {&[163,181,223,263,277,307,353]} else {&[401,439,467,487,523,587,599]}
    };
    let start=season as u32*10*DAY_TICKS;
    let horizon=12*DAY_TICKS;
    for &seed in seeds {
        for no_expiry in [false,true] {
            let run=|enabled| {
                let mut s=seasonal_basin_layout(seed,no_expiry,start,fungi);
                s.u.habitat.preview_litter=enabled;
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                let mut digest=Sha256::new();
                let mut trend=Vec::new();
                // Observation samples, not extra moves or a reachability score.
                // Counters: alive, textbook meal gate excluding donor, dry gated,
                // adjacent eligible litter, within 3 raw litter, adjacent rich soil,
                // and adjacent living fungi. Restrict to original founder.
                let mut exposure=[0u32;7];
                for _ in 0..12 {
                    if reference {
                        assert_eq!(DAY_TICKS%120,0);
                        for _ in 0..DAY_TICKS/120 {
                            s.run(120);
                            let u=&s.u;
                            let trial=u.life_trial.as_ref().unwrap();
                            if let Some(i)=trial.positions.iter().position(|p|p.map_or(false,|id|{
                                let r=&trial.records[id];
                                r.species==Predator && r.parent.is_none() && !r.arrival && r.finish.is_none()
                            })){
                                exposure[0]+=1;
                                let a=u.cells[i];
                                let x=i as i32/u.height;let y=i as i32%u.height;
                                if !(1..=12).contains(&a.ra) || u.temperatures[i]<botany::TEMP_MIN || botany::nutrient(a.rb)>=botany::MAX_RESERVE {continue;}
                                let mut visible=false;let mut local=[false;4];
                                for xx in (x-fauna::SIGHT).max(0)..=(x+fauna::SIGHT).min(u.width-1) {
                                    for yy in (y-fauna::SIGHT).max(0)..=(y+fauna::SIGHT).min(u.height-1) {
                                        let dx=(x-xx).abs();let dy=(y-yy).abs();
                                        let dist=dx+dy;
                                        if dist==0||dist>fauna::SIGHT {continue;}
                                        let p=u.cells[u.get_index(xx,yy)];
                                        let adjacent=dx<=1&&dy<=1;
                                        visible|=p.species==Mite;
                                        if p.species==Species::Organic && botany::nutrient(p.ra)>=2{
                                            local[0]|=adjacent;local[1]|=dist<=3;
                                        }
                                        local[2]|=adjacent&&p.species==Species::Soil&&p.ra>=2;
                                        local[3]|=adjacent&&p.species==Fungus;
                                    }
                                }
                                if !visible {
                                    exposure[1]+=1;
                                    exposure[2]+=u32::from(botany::water(a.rb)==0);
                                    for (j,yes) in local.iter().enumerate() {exposure[3+j]+=u32::from(*yes);}
                                }
                            }
                        }
                    }else{s.run(DAY_TICKS);}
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
                (rows,format!("{:x}",digest.finalize()),s.u.habitat.preview_litter_bites,trend,exposure)
            };
            let (a,ah,ac,at,ae)=run(false);
            let (b,bh,bc,bt,be)=run(true);
            assert_eq!(ac,0);
            if bc==0 {assert_eq!((&a,&ah,&at,ae),(&b,&bh,&bt,be),"state changed without a bite");}
            for i in 0..a.len(){
                assert_eq!(a[i]["founders"].as_array().unwrap().len(),b[i]["founders"].as_array().unwrap().len());
            }
            println!("LITTER_PREVIEW {}",serde_json::json!({
                "season":season,"fungi":fungi,"reference":reference,"seed":seed,"noExpiry":no_expiry,
                "horizon":horizon,"dayTicks":DAY_TICKS,"control":a,"variant":b,
                "controlDailyHash":ah,"variantDailyHash":bh,"bites":bc,
                "controlStats":at,"variantStats":bt,"controlExposure":ae,"variantExposure":be
            }));
        }
    }
}
