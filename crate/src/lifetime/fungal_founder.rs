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
    let set=std::env::var("FUNGAL_SEED_SET").unwrap();
    const OTHER:[[u32;5];4]=[
        [2017,2027,2029,2039,2053],[2063,2069,2081,2083,2087],
        [2089,2099,2111,2113,2129],[2131,2137,2141,2143,2153]
    ];
    let inputs=match set.as_str() {"original"=>SEEDS,"independent"=>OTHER,_=>panic!("unknown seed set")};
    const DAYS:u32=8;
    let mean=lifecycle::design_mean_ticks(Species::Fungus);
    assert_eq!(mean*6/5,39600);
    for seed in inputs[season] {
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
            // Every three game-hours, sample live founders only. Distances
            // are geometric through the grid, not claims of a traversable route.
            let mut diagnostics=vec![Vec::new();founders.len()];
            for day in 1..=DAYS {
                for _ in 0..DAY_TICKS/1200 {
                    s.run(1200);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    let h=s.u.height as usize;
                    let w=s.u.width as usize;
                    for (n,&id) in founders.iter().enumerate() {
                        if !t.records[id].living() {continue;}
                        let pos=t.positions.iter().enumerate().filter_map(|(p,&owner)|{
                            (owner==Some(id)).then_some(p)
                        }).collect::<Vec<_>>();
                        for p in pos {
                            let (x,y)=(p/h,p%h);
                            let c=s.u.cells[p];
                            let block=botany::blocker(&s.u,x,y,255);
                            let mut wood=4usize;
                            let mut litter=4usize;
                            for px in x.saturating_sub(3)..=(x+3).min(w-1) {
                                for py in y.saturating_sub(3)..=(y+3).min(h-1) {
                                    let d=x.abs_diff(px)+y.abs_diff(py);
                                    if d==0||d>3 {continue;}
                                    let q=px*h+py;
                                    let cell=s.u.cells[q];
                                    if cell.species==Species::Wood {wood=wood.min(d);}
                                    if cell.species==Species::Organic&&s.u.temperatures[q]>0&&
                                      (botany::nutrient(cell.ra)>0||cell.rb<crate::soil::DECAY_DONE) {
                                        litter=litter.min(d);
                                    }
                                }
                            }
                            diagnostics[n].push(serde_json::json!([
                                s.u.simulation_ticks-start,p,c.ra,botany::water(c.rb),
                                s.u.temperatures[p],block,wood,litter
                            ]));
                        }
                    }
                }
                let trial=s.u.life_trial.as_ref().unwrap();
                let remaining=founders.iter().filter(|&&id|trial.records[id].living()).count();
                let other:usize=trial.records.iter().enumerate().filter(|(i,a)|a.species==Species::Fungus && !founders.contains(i)&&a.living()).count();
                daily.push([day,remaining as u32,other as u32,s.count(Species::Wood) as u32]);
            }
            let trial=s.u.life_trial.as_ref().unwrap();
            assert_eq!(s.u.simulation_ticks,start+DAYS*DAY_TICKS);
            for (n,id) in founders.into_iter().enumerate() {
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
                    "lastIndex":i,"waterMinerals":ledger,"daily":daily,"seedSet":set,"diagnostics":diagnostics[n]
                });
                writeln!(out,"{v}").unwrap();
            }
        }
    }
    out.flush().unwrap();
}
