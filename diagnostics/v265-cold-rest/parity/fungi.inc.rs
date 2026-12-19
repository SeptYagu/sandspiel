use super::{botany,lifecycle,seasonal_basin_layout,Outcome,Scenario,Species,Trial,DAY_TICKS};
use crate::scenarios::forest_floor;
use std::io::Write;

#[test]
#[ignore]
fn fungal_founder_life_reference() {
    let season:usize=std::env::var("FUNGAL_SEASON").unwrap().parse().unwrap();
    let habitat=std::env::var("FUNGAL_HABITAT").unwrap();
    let sha=std::env::var("GITHUB_SHA").unwrap();
    assert_eq!(sha.len(),40);
    let mut out=std::io::BufWriter::new(std::fs::File::create(std::env::var("FUNGAL_OUT").unwrap()).unwrap());
    assert!(matches!(season,1|3));
    let start=season as u32*10*DAY_TICKS;
    const DAYS:u32=8;
    let mean=lifecycle::design_mean_ticks(Species::Fungus);
    assert_eq!(mean*6/5,39600);
    for seed in [std::env::var("FUNGAL_DEVSEED").unwrap().parse::<u32>().unwrap()] {
        assert!(matches!(seed,17040001|17040002));
        let mut matched=None;
        for no_expiry in [false,true] {
            let mut s:Scenario=match habitat.as_str(){
                "mixed"=>seasonal_basin_layout(seed,no_expiry,start,true),
                "forest"=>{
                    let mut x=forest_floor(2,8);
                    x.u.seed_initial_simulation(seed);
                    x.u.restore_simulation_ticks(start);
                    Trial::start(&mut x.u,no_expiry);
                    x
                },
                _=>panic!("unsupported habitat"),
            };
            s.u.test_shared_bed=true;
            assert!(s.u.test_shared_bed);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let signature=(s.u.cells.clone(),s.u.birth.clone(),s.u.temperatures.clone(),
                           s.u.simulation_random_state(),s.u.weather_checkpoint(),ledger.clone());
            if no_expiry {assert_eq!(matched.as_ref(),Some(&signature));}else{matched=Some(signature);}
            let initial=s.u.life_trial.as_ref().unwrap();
            assert_eq!(initial.no_expiry,no_expiry);
            initial.audit(&s.u);
            let founders:Vec<usize>=initial.records.iter().enumerate().filter(|(_,r)|r.species==Species::Fungus).map(|(id,r)|{
                assert_eq!(r.birth,start);assert!(r.parent.is_none()&&!r.arrival);id
            }).collect();
            assert_eq!(founders.len(),4);
            let mut daily=Vec::new();
            let founder_origin:Vec<_>=founders.iter().map(|&id|(id,initial.positions.iter().position(|p|*p==Some(id)).unwrap())).collect();
            let capture=|u:&crate::Universe|{
                dump_public_fields(u,&format!("raw-{}-{}",habitat,no_expiry));
                let path=format!("{}/id-{}-{}-{:06}.json",std::env::var("PROOF").unwrap(),habitat,no_expiry,u.simulation_ticks);
                std::fs::write(path,serde_json::to_vec(u.life_trial.as_ref().unwrap()).unwrap()).unwrap();
            };
            let mut observed_occupied=0;
            capture(&s.u);
            for day in 1..=DAYS {
                for _ in 0..DAY_TICKS/1200 {
                    s.run(1200);
                    capture(&s.u);
                    if !s.u.shared_bed_checkpoint().is_empty(){observed_occupied+=1;}
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                }
                let trial=s.u.life_trial.as_ref().unwrap();
                let remaining=founders.iter().filter(|&&id|trial.records[id].living()).count();
                let other:usize=trial.records.iter().enumerate().filter(|(i,a)|a.species==Species::Fungus && !founders.contains(i)&&a.living()).count();
                daily.push([day,remaining as u32,other as u32,s.count(Species::Wood) as u32]);
            }
            let trial=s.u.life_trial.as_ref().unwrap();
            assert_eq!(s.u.simulation_ticks,start+DAYS*DAY_TICKS);
            let later:Vec<_>=trial.records.iter().enumerate().filter(|(id,a)|a.species==Species::Fungus&&!founders.contains(id)).map(|(id,a)|serde_json::json!({"id":id,"birth":a.birth,"parent":a.parent,"arrival":a.arrival,"finish":a.finish,"censored":a.finish.is_none()})).collect();
            for id in founders {
                let a=&trial.records[id];
                assert_eq!(a.species,Species::Fungus);
                assert_eq!(a.birth,start);
                let last=a.finish.map_or(s.u.simulation_ticks,|v|v.0);
                let cause=a.finish.map(|v|v.1);
                assert!(!no_expiry||cause!=Some(Outcome::Expired));
                let endpoint=a.endpoint.or_else(||trial.positions.iter().position(|&x|x==Some(id)).map(|i|(i,s.u.cells[i],s.u.temperatures[i]))).unwrap();
                let (i,c,temp)=endpoint;
                let v=serde_json::json!({
                    "sha":sha,"season":season,"habitat":habitat,"seed":seed,"noExpiry":no_expiry,"id":id,
                    "founderOrigin":founder_origin,"laterFungi":later,"occupiedSamples":observed_occupied,"sharedBed":s.u.test_shared_bed,"birthTick":a.birth,"observedTicks":last-a.birth,"censored":a.finish.is_none(),"cause":cause,
                    "designMeanTicks":mean,"assignedLimitTicks":lifecycle::assigned_limit_ticks(a.species,a.birth),
                    "energy":c.ra,"water":botany::water(c.rb),"minerals":botany::nutrient(c.rb),"temp":temp,
                    "lastIndex":i,"waterMinerals":ledger,"daily":daily
                });
                writeln!(out,"{v}").unwrap();
            }
        }
    }
    out.flush().unwrap();
}
