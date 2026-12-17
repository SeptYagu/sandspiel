use super::{botany,lifecycle,seasonal_basin_layout,Outcome,Scenario,Species,Trial,DAY_TICKS};
use crate::scenarios::forest_floor;
use std::io::Write;

#[test]
#[ignore]
fn fungal_founder_life_reference() {
    const SEEDS:[[u32;5];4]=[
        [1151,1153,1163,1171,1181],
        [1187,1193,1201,1213,1217],
        [1223,1229,1231,1237,1249],
        [1259,1277,1279,1283,1289],
    ];
    let season:usize=std::env::var("FUNGAL_SEASON").unwrap().parse().unwrap();
    let habitat=std::env::var("FUNGAL_HABITAT").unwrap();
    let sha=std::env::var("GITHUB_SHA").unwrap();
    assert_eq!(sha.len(),40);
    let mut out=std::io::BufWriter::new(std::fs::File::create(std::env::var("FUNGAL_OUT").unwrap()).unwrap());
    let start=season as u32*10*DAY_TICKS;
    const DAYS:u32=8;
    let mean=lifecycle::design_mean_ticks(Species::Fungus);
    assert_eq!(mean*6/5,39600);
    for seed in SEEDS[season] {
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
            let mut ecological=Vec::new();
            for day in 1..=DAYS {
                for _ in 0..DAY_TICKS/1200 {
                    s.run(1200);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                }
                let trial=s.u.life_trial.as_ref().unwrap();
                let mut nonfungal:std::collections::BTreeMap<String,[u64;4]>=std::collections::BTreeMap::new();
                for record in trial.records.iter().filter(|r|r.species!=Species::Fungus) {
                    let key=format!("{:?}",record.species);
                    let bucket=nonfungal.entry(key).or_insert([0;4]);
                    if record.parent.is_none()&&!record.arrival&&record.birth==start {
                        bucket[0]+=1;
                        bucket[1]+=(record.finish.map_or(s.u.simulation_ticks,|v|v.0)-start) as u64;
                        bucket[2]+=u64::from(record.living());
                    } else if record.living() {bucket[3]+=1;}
                }
                ecological.push(nonfungal);
                let remaining=founders.iter().filter(|&&id|trial.records[id].living()).count();
                let other:usize=trial.records.iter().enumerate().filter(|(i,a)|a.species==Species::Fungus && !founders.contains(i)&&a.living()).count();
                daily.push([day,remaining as u32,other as u32,s.count(Species::Wood) as u32]);
            }
            let trial=s.u.life_trial.as_ref().unwrap();
            assert_eq!(s.u.simulation_ticks,start+DAYS*DAY_TICKS);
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
                    "birthTick":a.birth,"observedTicks":last-a.birth,"censored":a.finish.is_none(),"cause":cause,
                    "designMeanTicks":mean,"assignedLimitTicks":lifecycle::assigned_limit_ticks(a.species,a.birth),
                    "energy":c.ra,"water":botany::water(c.rb),"minerals":botany::nutrient(c.rb),"temp":temp,
                    "lastIndex":i,"waterMinerals":ledger,"daily":daily,"ecological":ecological
                });
                writeln!(out,"{v}").unwrap();
            }
        }
    }
    out.flush().unwrap();
}
