//! Closed historical comparisons. Natural immigration runs in the 50-day trial.
use super::*;

#[derive(Default)]
struct Rain {
    previous:[u32;2],
    liquid:u32,
    snow:u32,
    wet:u32,
    airborne:u32,
    streak:u32,
    longest:u32,
    samples:u32,
    // Downward exits, porous support, liquid support, other support.
    seen:[u32;4],
    retained:[u32;4],
    descended:u32,
    longest_open:u32,
    open:Vec<u32>,
    pending:Vec<(usize,usize)>,
}

impl Rain {
    fn follow(&mut self,u:&Universe) {
        for (i,kind) in self.pending.drain(..) {
            let stayed=u.cells[i].species==Species::Water;
            self.retained[kind]+=u32::from(stayed);
            if kind==0 {
                self.descended+=u32::from(u.cells[i+1].species==Species::Water && !stayed);
                if stayed {
                    self.open[i]+=1;
                    self.longest_open=self.longest_open.max(self.open[i]);
                } else {self.open[i]=0;}
            }
        }
    }

    fn sample(&mut self,u:&Universe) {
        // Weather clears both counters before climate on the boundary tick.
        if u.simulation_ticks%super::super::weather::INTERVAL==0 {self.previous=[0;2];}
        let now=[u.climate.precipitation,u.climate.snow];
        let flakes=now[1].checked_sub(self.previous[1]).unwrap();
        let drops=now[0].checked_sub(self.previous[0]+flakes).unwrap();
        self.previous=now;
        self.snow+=flakes;
        self.liquid+=drops;
        self.wet+=u32::from(drops>0);
        self.samples+=1;
        // Only liquid at least seven rows above the initial ground (y=19).
        // Include drops from earlier updates, even after the cloud disappears.
        assert!(self.pending.is_empty());
        self.open.resize(u.cells.len(),0);
        for x in 0..u.width as usize {
            for y in 0..=12 {
                let i=x*u.height as usize+y;
                if u.cells[i].species!=Species::Water {self.open[i]=0;continue;}
                let kind=match u.cells[i+1].species {
                    Species::Empty=>0,
                    s if super::super::porosity::porous(s)=>1,
                    Species::Water=>2,
                    _=>3,
                };
                if kind!=0 {self.open[i]=0;}
                self.seen[kind]+=1;
                self.pending.push((i,kind));
            }
        }
        let visible=!self.pending.is_empty();
        self.airborne+=u32::from(visible);
        self.streak=if visible {self.streak+1}else{0};
        self.longest=self.longest.max(self.streak);
    }
}

#[test]
fn mixed_precipitation_is_counted_once_across_weather_reset() {
    let mut u=Universe::new(1,26);
    let mut rain=Rain::default();
    for (tick,total,snow) in [(48,3,1),(56,4,2),(64,1,0),(72,1,0)] {
        u.simulation_ticks=tick;
        u.climate.precipitation=total;
        u.climate.snow=snow;
        u.cells[12].species=if tick==48 {Species::Ice}else{Species::Water};
        rain.sample(&u);
        rain.follow(&u);
    }
    assert_eq!((rain.liquid,rain.snow,rain.wet,rain.airborne,rain.longest),(3,2,2,3,3));
}

#[test]
fn airborne_observer_separates_free_fall_and_anchored_water() {
    let mut u=Universe::new(2,26);
    u.cells[3].species=Species::Water;
    u.cells[29].species=Species::Water;
    u.cells[30].species=Species::TreeLeaf;
    let mut rain=Rain::default();
    rain.sample(&u);
    u.cells.swap(3,4);
    rain.follow(&u);
    assert_eq!(rain.seen,[1,1,0,0]);
    assert_eq!(rain.retained,[0,1,0,0]);
    assert_eq!(rain.descended,1);
    rain.sample(&u);
    rain.follow(&u);
    assert_eq!(rain.longest_open,1);
}

#[test]
#[ignore]
fn seasonal_satiety_screen() {
    let mut winter_survivors=[[0u64;2];2];
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            for (arm,full,pause) in [
                ("control",false,false), ("pause",false,true),
                ("meal",true,false), ("both",true,true),
                ("roam",true,false), ("brood",true,false), ("roam-brood",true,false),
                ("mite-water",true,false), ("predator-water",true,false),
                ("water",true,false), ("water-brood",true,false),
                ("buffer",true,false), ("rest",true,false), ("winter",true,false),
            ] {
                let mut s=seasonal_basin(seed,true,start);
                s.u.habitat.closed=true;
                s.u.habitat.early_kill=!full;
                s.u.habitat.pause_pursuit=pause;
                s.u.habitat.measure_hunger=true;
                s.u.habitat.roam_grass=matches!(arm,"roam"|"roam-brood");
                s.u.habitat.prey_brood=matches!(arm,"brood"|"roam-brood"|"water-brood");
                s.u.habitat.retain_water=Some([
                    matches!(arm,"mite-water"|"water"|"water-brood"|"buffer"|"rest"|"winter"),
                    matches!(arm,"predator-water"|"water"|"water-brood"),
                ]);
                s.u.habitat.winter=Some([
                    matches!(arm,"buffer"|"winter"), matches!(arm,"rest"|"winter"),
                ]);
                let observe=matches!(arm,"meal"|"mite-water"|"winter");
                let mut rain=Rain::default();
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                for _ in 0..40 {
                    if observe {
                        for _ in 0..DAY_TICKS/32 {
                            s.run(1);
                            rain.follow(&s.u);
                            s.run(7);
                            rain.sample(&s.u);
                        }
                    } else {s.run(DAY_TICKS/4);}
                    s.u.life_trial.as_ref().unwrap().audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger,
                        "resource drift in {arm} season {season} seed {seed}");
                }
                let u=&s.u;
                assert_eq!(u.simulation_ticks,start+10*DAY_TICKS);
                if observe {
                    assert_eq!(rain.samples,10*DAY_TICKS/8);
                    // The final sample has no successor in this observation
                    // period. Exclude it from transition counts only.
                    for &(_,kind) in &rain.pending {rain.seen[kind]-=1;}
                    assert!(rain.descended+rain.retained[0]<=rain.seen[0]);
                    println!("BASIN_RAIN {}",serde_json::json!({
                        "season":season,"seed":seed,"arm":arm,"samples":rain.samples,
                        "liquid":rain.liquid,"snow":rain.snow,"wet":rain.wet,
                        "airborne":rain.airborne,"longest":rain.longest,
                        "seen":rain.seen,"retained":rain.retained,
                        "descended":rain.descended,"maxOpen":rain.longest_open
                    }));
                }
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
                    if season==3 && matches!(arm,"winter"|"mite-water") {
                        winter_survivors[usize::from(arm=="winter")][usize::from(species==Predator)]+=founders.alive;
                    }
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
    for k in 0..2 {
        assert!(winter_survivors[1][k]>winter_survivors[0][k],
            "winter cold response failed to improve founder survival: {:?}",winter_survivors);
    }
}


#[test]
#[ignore]
fn seasonal_fasting_budget_screen() {
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            let mut initial=None;
            for arm in [false,true] {
                let mut s=seasonal_basin(seed,true,start);
                s.u.habitat.fasting_budget=arm;
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                if let Some(before)=&initial {assert_eq!(&ledger,before);}
                else {initial=Some(ledger.clone());}
                for d in 1..=20 {
                    s.run(DAY_TICKS);
                    let u=&s.u;
                    let trial=u.life_trial.as_ref().unwrap();
                    trial.audit(u);
                    assert_eq!(u.ecology_stats()[25..=26],ledger);
                    if d!=10 && d!=20 {continue;}
                    let groups:Vec<_>=[Species::Mite,Species::Predator,Species::Plant].iter().map(|&sp| {
                        let mut founders=Cohort::default();
                        let mut active=0;
                        let mut exhausted=0;
                        for a in trial.records.iter().filter(|a|a.species==sp) {
                            active+=u32::from(a.finish.is_none());
                            if a.parent.is_none()&&!a.arrival {
                                founders.include(a,u.simulation_ticks);
                                exhausted+=u32::from(matches!(a.finish,Some((_,Outcome::Exhausted))));
                            }
                        }
                        assert_eq!(founders.count,match sp{Species::Mite=>4,Species::Predator=>1,_=>25});
                        serde_json::json!({"species":sp,"n":founders.count,"alive":founders.alive,
                            "ticks":founders.total_ticks as u64,"active":active,"exhausted":exhausted})
                    }).collect();
                    if !arm {assert_eq!(u.habitat.fasting_saved,0);}
                    println!("FASTING {}",serde_json::json!({"day":d,"season":season,"seed":seed,
                        "arm":arm,"ledger":ledger,"saved":u.habitat.fasting_saved,
                        "meals":u.test_fauna_tally[1],"groups":groups}));
                }
            }
        }
    }
}
