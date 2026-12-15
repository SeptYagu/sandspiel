//! Read-only game-model diagnostic: compare founder colonies under fixed
//! environments. This is not the full life-cycle acceptance matrix.
use super::{botany, lifecycle, Cohort, Fungus, Scenario, Species, Trial, DAY_TICKS};

const SEEDS: [[u32; 5]; 4] = [
    [2, 11, 16, 37, 73],
    [5, 19, 48, 92, 191],
    [7, 23, 47, 101, 131],
    [13, 29, 61, 103, 173],
];
const OBSERVE: u32 = 8 * DAY_TICKS;
const STRIDE: u32 = 120;
const DAYS_PER_SEASON: u32 = 10;
const FOUNDERS: u64 = 2;

fn plot(seed: u32, start: u32, water: u8, grazers: bool, no_expiry: bool) -> Scenario {
    let mut s = Scenario::new(18, 12);
    s.u.seed_initial_simulation(seed);
    for x in 0..18 { s.set(x, 11, Species::Wall); }
    s.soil(0, 7, 18, 11, water, 7);
    // Set the same nutrients and timber in every arm; only the
    // pre-registered moisture/grazing input is allowed to change.
    for x in 1..17 { s.set_with(x, 6, Species::Organic, botany::pack(0, 4), 0); }
    for x in [4, 12] {
        s.set(x, 6, Fungus);
        s.set(x + 1, 5, Species::Wood);
        s.set(x + 1, 6, Species::Wood);
    }
    if grazers {
        for x in [7, 10] { s.set(x, 5, Species::Mite); }
    }
    s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u, no_expiry);
    s
}

#[test]
#[ignore = "paired eight-day cloud-only founder diagnostic"]
fn lifetime_fungal_founder_habitats() {
    let mean = lifecycle::design_mean_ticks(Fungus);
    let target = mean * 6 / 5;
    assert_eq!(target, 39_600);
    for (habitat, water, grazers) in [("moist", 5, false), ("moist-grazed", 5, true), ("dry", 0, false)] {
        let mut group = [Cohort::default(), Cohort::default()];
        for (season, seeds) in SEEDS.iter().enumerate() {
            let start = season as u32 * DAYS_PER_SEASON * DAY_TICKS;
            for &seed in seeds {
                let mut normal = plot(seed, start, water, grazers, false);
                let mut open = plot(seed, start, water, grazers, true);
                assert_eq!(normal.u.cells, open.u.cells);
                assert_eq!(normal.u.temperatures, open.u.temperatures);
                assert_eq!(normal.u.simulation_random_state(), open.u.simulation_random_state());
                assert_eq!(normal.u.weather_checkpoint(), open.u.weather_checkpoint());
                let ledger = normal.u.ecology_stats()[25..=26].to_vec();
                assert_eq!(open.u.ecology_stats()[25..=26], ledger);
                for (arm, world) in [(&mut normal, 0usize), (&mut open, 1usize)] {
                    let t = arm.u.life_trial.as_ref().unwrap();
                    assert_eq!(t.surviving_founders(Fungus), FOUNDERS as usize);
                    for _ in 0..OBSERVE / STRIDE {
                        arm.run(STRIDE);
                        let trial = arm.u.life_trial.as_ref().unwrap();
                        trial.audit(&arm.u);
                        assert_eq!(arm.u.ecology_stats()[25..=26], ledger);
                        if trial.surviving_founders(Fungus) == 0 { break; }
                    }
                    let trial = arm.u.life_trial.as_ref().unwrap();
                    let now = arm.u.simulation_ticks;
                    let mut local = Cohort::default();
                    let mut causes = Vec::new();
                    let mut descendants = 0usize;
                    let mut arrivals = 0usize;
                    for record in trial.records.iter().filter(|r| r.species == Fungus) {
                        if record.arrival { arrivals += 1; continue; }
                        if record.parent.is_some() { descendants += 1; continue; }
                        assert_eq!(record.birth, start);
                        local.include(record, now);
                        group[world].include(record, now);
                        causes.push(record.finish.map(|(tick,cause)| (tick-start,cause)));
                    }
                    assert_eq!(local.count, FOUNDERS);
                    assert_eq!(causes.len() as u64, FOUNDERS);
                    println!("FUNGUS_FOUNDER_ROW habitat={habitat} season={season} seed={seed} no_expiry={} n={} alive={} ticks={} through={} descendants={} arrivals={} water={} minerals={} endpoints={:?}",
                        world==1,local.count,local.alive,local.total_ticks,now-start,descendants,arrivals,ledger[0],ledger[1],causes);
                }
            }
        }
        for (world, all) in group.iter().enumerate() {
            assert_eq!(all.count, (SEEDS.len() * SEEDS[0].len()) as u64 * FOUNDERS);
            let status = if habitat=="dry" { "negative-control" }
                else if world==0 { "normal-control" } else { all.verdict(mean) };
            println!("FUNGUS_FOUNDER_SUMMARY habitat={habitat} no_expiry={} n={} alive={} ticks={} L={} threshold={} status={status}",
                world==1,all.count,all.alive,all.total_ticks,mean,target);
        }
    }
}

// Re-run the exact 20 moist age-disabled cohorts. The 38 already dead
// contribute their actual outcomes even if we only advance the two worlds
// with living founders. That is continuation, not survival-biased selection.
#[test]
#[ignore = "cloud-only extension of frozen eight-day cohorts"]
fn lifetime_fungal_founder_tail() {
    use super::Outcome;
    const DAYS: [u32; 5] = [8, 16, 24, 32, 40];
    const EXPECTED: [[Option<(u32, Outcome)>; 2]; 20] = [
        [Some((6328, Outcome::Exhausted)), Some((23912, Outcome::Exhausted))],
        [Some((55776, Outcome::Exhausted)), Some((9104, Outcome::Exhausted))],
        [Some((3368, Outcome::Exhausted)), Some((26976, Outcome::Eaten))],
        [Some((67776, Outcome::Exhausted)), Some((19424, Outcome::Exhausted))],
        [Some((15240, Outcome::Exhausted)), Some((48368, Outcome::Exhausted))],
        [Some((17368, Outcome::Exhausted)), Some((17072, Outcome::Exhausted))],
        [Some((65656, Outcome::Exhausted)), Some((20368, Outcome::Exhausted))],
        [Some((54272, Outcome::Exhausted)), Some((11712, Outcome::Exhausted))],
        [Some((52752, Outcome::Exhausted)), Some((19296, Outcome::Exhausted))],
        [Some((3520, Outcome::Exhausted)), None],
        [Some((17032, Outcome::Eaten)), Some((21808, Outcome::Exhausted))],
        [Some((64880, Outcome::Exhausted)), Some((4992, Outcome::Exhausted))],
        [Some((21480, Outcome::Exhausted)), None],
        [Some((47968, Outcome::Exhausted)), Some((38824, Outcome::Exhausted))],
        [Some((30296, Outcome::Exhausted)), Some((54424, Outcome::Exhausted))],
        [Some((13464, Outcome::Exhausted)), Some((15344, Outcome::Exhausted))],
        [Some((13968, Outcome::Exhausted)), Some((14072, Outcome::Exhausted))],
        [Some((11512, Outcome::Exhausted)), Some((12792, Outcome::Exhausted))],
        [Some((13904, Outcome::Exhausted)), Some((11192, Outcome::Exhausted))],
        [Some((10832, Outcome::Exhausted)), Some((16888, Outcome::Exhausted))],
    ];
    let mean = lifecycle::design_mean_ticks(Fungus);
    let mut series: [Cohort; 5] = Default::default();
    for (season, seeds) in SEEDS.iter().enumerate() {
        let start = season as u32 * DAYS_PER_SEASON * DAY_TICKS;
        for (site, &seed) in seeds.iter().enumerate() {
            let mut s = plot(seed, start, 5, false, true);
            let ledger = s.u.ecology_stats()[25..=26].to_vec();
            assert_eq!(ledger,[360,570]);
            for (index, days) in DAYS.iter().enumerate() {
                let cutoff = start + days * DAY_TICKS;
                loop {
                    let t = s.u.life_trial.as_ref().unwrap();
                    if s.u.simulation_ticks >= cutoff || t.surviving_founders(Fungus)==0 { break; }
                    s.run(STRIDE);
                    s.u.life_trial.as_ref().unwrap().audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                }
                let world=s.u.life_trial.as_ref().unwrap();
                let now=s.u.simulation_ticks;
                let mut local=Cohort::default();
                let founders:Vec<_>=world.records.iter().filter(|x|x.species==Fungus&&!x.arrival&&x.parent.is_none()).collect();
                assert_eq!(founders.len(),2);
                let endpoints:Vec<_>=founders.iter().map(|r|r.finish.map(|(tick,cause)|(tick-start,cause))).collect();
                if index==0 {
                    let expected=EXPECTED[season*5+site];
                    assert_eq!(endpoints,expected,"cutoff drift at season {season}, seed {seed}");
                    println!("FUNGUS_TAIL_CUTOFF season={season} seed={seed} endpoints={endpoints:?}");
                }
                for f in founders {
                    assert_eq!(f.birth,start);
                    local.include(f,now);series[index].include(f,now);
                }
                assert_eq!(local.count,2);
                println!("FUNGUS_TAIL_ROW season={season} seed={seed} days={days} alive={} ticks={} through={} endpoints={endpoints:?}",
                    local.alive,local.total_ticks,now-start);
            }
        }
    }
    for (days,summary) in DAYS.iter().zip(series) {
        assert_eq!(summary.count,40);
        if *days==8 {assert_eq!((summary.total_ticks,summary.alive),(1_127_560,2));}
        println!("FUNGUS_TAIL_SUMMARY days={days} n={} alive={} ticks={} threshold={} status={}",
            summary.count,summary.alive,summary.total_ticks,mean*6/5,summary.verdict(mean));
    }
}

// Paired diagnostic only: move the same four logs and two dry litter
// cells farther along the same continuous bed. No new resources, walls,
// edits during a run, changed temperature, or altered grazing rules.
#[test]
#[ignore = "cloud-only paired spatial diagnosis, not LIFE-120 acceptance"]
fn lifetime_fungal_founder_layout() {
    for grazers in [false, true] {
        let mut groups = [Cohort::default(), Cohort::default()];
        for (season, seeds) in SEEDS.iter().enumerate() {
            let start = season as u32 * DAYS_PER_SEASON * DAY_TICKS;
            for &seed in seeds {
                let mut near = plot(seed, start, 5, grazers, true);
                let mut far = plot(seed, start, 5, grazers, true);
                for x in [4, 12] {
                    for y in [5, 6] {
                        let a = far.idx(x+1,y);
                        assert_eq!(far.u.cells[a].species, Species::Wood);
                        // Avoid the grazer starting cells (x=7 and x=10).
                        let b = far.idx(if x==4 {x-3} else {x+3},y);
                        assert_eq!(far.u.cells[b].species, if y==5 {Species::Empty} else {Species::Organic});
                        far.u.cells.swap(a,b);
                        far.u.temperatures.swap(a,b);
                    }
                }
                let ledger = near.u.ecology_stats()[25..=26].to_vec();
                assert_eq!(far.u.ecology_stats()[25..=26],ledger);
                assert_eq!(far.u.simulation_random_state(),near.u.simulation_random_state());
                assert_eq!(far.u.weather_checkpoint(),near.u.weather_checkpoint());
                assert_eq!(far.u.life_trial,near.u.life_trial);
                let mut hist_a = [0usize;256];
                let mut hist_b = [0usize;256];
                for c in &near.u.cells { hist_a[c.species as usize]+=1; }
                for c in &far.u.cells { hist_b[c.species as usize]+=1; }
                assert_eq!(hist_a,hist_b);
                for (label,s,k) in [("near",&mut near,0usize),("far",&mut far,1usize)] {
                    let ids: Vec<_> = s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
                        .filter_map(|(id,r)| (r.species==Fungus&&!r.arrival&&r.parent.is_none()).then_some(id)).collect();
                    assert_eq!(ids.len(),2);
                    let mut checkpoints=0;
                    for q in 0..=64 {
                        if q>0 {
                            for _ in 0..(DAY_TICKS/4)/STRIDE {
                                if s.u.life_trial.as_ref().unwrap().surviving_founders(Fungus)==0 {break;}
                                s.run(STRIDE);
                                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                            }
                        }
                        let t=s.u.life_trial.as_ref().unwrap();
                        let mut founders=[[0usize;5];2];
                        for (index,owner) in t.positions.iter().enumerate() {
                            let Some(k)=ids.iter().position(|id|Some(*id)==*owner) else {continue;};
                            let cell=s.u.cells[index];
                            let w=botany::water(cell.rb) as usize;
                            let n=botany::nutrient(cell.rb) as usize;
                            for (sum,v) in founders[k].iter_mut().zip([1,usize::from(w>0),w,n,cell.ra as usize]) {*sum+=v;}
                        }
                        assert_eq!(founders[0][0],t.records[ids[0]].parts[0]);
                        assert_eq!(founders[1][0],t.records[ids[1]].parts[0]);
                        let logs=s.count(Species::Wood);
                        let litter=s.count(Species::Organic);
                        println!("FUNGUS_LAYOUT_SAMPLE grazers={grazers} site={label} season={season} seed={seed} quarter={q} through={} logs={logs} litter={litter} founders={founders:?}",s.u.simulation_ticks-start);
                        checkpoints+=1;
                        if t.surviving_founders(Fungus)==0 {break;}
                    }
                    let now=s.u.simulation_ticks;
                    let t=s.u.life_trial.as_ref().unwrap();
                    let mut local=Cohort::default();
                    let endpoints:Vec<_>=ids.iter().map(|id| {
                        let r=&t.records[*id];
                        local.include(r,now);
                        groups[k].include(r,now);
                        r.finish.map(|(tick,cause)|(tick-start,cause))
                    }).collect();
                    println!("FUNGUS_LAYOUT_ROW grazers={grazers} site={label} season={season} seed={seed} n={} alive={} ticks={} water={} minerals={} checkpoints={checkpoints} endpoints={endpoints:?}",local.count,local.alive,local.total_ticks,ledger[0],ledger[1]);
                }
            }
        }
        for (site,g) in ["near","far"].into_iter().zip(groups) {
            assert_eq!(g.count,40);
            println!("FUNGUS_LAYOUT_SUMMARY grazers={grazers} site={site} n={} alive={} ticks={}",g.count,g.alive,g.total_ticks);
        }
    }
}

// Near-depth water distribution on exactly the same bed. The water summed
// through the four soil layers is unchanged in every column. No soaking,
// replenishing, protected cells or changes to maintenance/predation.
#[test]
#[ignore = "cloud-only paired equal-inventory water accessible-depth screen"]
fn lifetime_fungal_founder_water_depth() {
    let profiles = [("even",[5u8,5,5,5]),("upper",[6,6,4,4]),("lower",[4,4,6,6])];
    let marks=[0,8,24,120,480,960,2400];
    let cap=super::super::soil::CAPACITY;
    for grazers in [false,true] {
        let mut groups=[Cohort::default(), Cohort::default(), Cohort::default()];
        for (season,seeds) in SEEDS.iter().enumerate() {
            let start=season as u32 * DAYS_PER_SEASON * DAY_TICKS;
            for &seed in seeds {
                let base=plot(seed,start,5,grazers,true);
                let ledger=base.u.ecology_stats()[25..=26].to_vec();
                assert_eq!(ledger,[360,if grazers {572}else{570}]);
                for (arm,(label,profile)) in profiles.iter().enumerate() {
                    let mut s=plot(seed,start,5,grazers,true);
                    assert_eq!(profile.iter().map(|&v|v as u32).sum::<u32>(),20);
                    for x in 0..18 {
                        for y in 7..11 {
                            let i=s.idx(x,y);
                            assert_eq!(s.u.cells[i].species,Species::Soil);
                            assert!(profile[y-7]<=cap);
                            s.u.cells[i].rb=profile[y-7];
                        }
                    }
                    for (i,(c,b)) in s.u.cells.iter().zip(&base.u.cells).enumerate() {
                        assert_eq!(c.species,b.species);
                        assert_eq!(c.ra,b.ra);
                        if !matches!(i%s.h,7..=10){assert_eq!(c.rb,b.rb);}
                    }
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    assert_eq!(s.u.temperatures,base.u.temperatures);
                    assert_eq!(s.u.life_trial,base.u.life_trial);
                    assert_eq!(s.u.simulation_random_state(),base.u.simulation_random_state());
                    assert_eq!(s.u.weather_checkpoint(),base.u.weather_checkpoint());

                    let ids: Vec<_> = s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
                        .filter_map(|(id,r)| (r.species==Fungus&&!r.arrival&&r.parent.is_none()).then_some(id)).collect();
                    assert_eq!(ids.len(),2);
                    let mut lim=marks.to_vec();
                    for q in 2..=64 {lim.push(q*DAY_TICKS/4);}
                    let mut samples=0;
                    for cutoff in lim {
                        while s.u.simulation_ticks<start+cutoff {
                            if s.u.life_trial.as_ref().unwrap().surviving_founders(Fungus)==0 {break;}
                            s.run(STRIDE.min(start+cutoff-s.u.simulation_ticks));
                            s.u.life_trial.as_ref().unwrap().audit(&s.u);
                            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                        }
                        let t=s.u.life_trial.as_ref().unwrap();
                        let mut layer=[0u32;4];
                        for x in 0..18 {
                            for y in 7..11 {
                                let c=s.u.cells[s.idx(x,y)];
                                if c.species==Species::Soil {layer[y-7]+=c.rb as u32;}
                            }
                        }
                        let mut founders=[(0u32,0u32,0u32,0u32);2];
                        for (i,owner) in t.positions.iter().enumerate() {
                            let Some(k)=ids.iter().position(|id|Some(*id)==*owner) else {continue;};
                            let c=s.u.cells[i];
                            let w=botany::water(c.rb) as u32;
                            founders[k].0+=1;
                            founders[k].1+=u32::from(w>0);
                            founders[k].2+=w;
                            founders[k].3+=c.ra as u32;
                        }
                        for (k,id) in ids.iter().enumerate() {assert_eq!(founders[k].0 as usize,t.records[*id].parts[0]);}
                        println!("FUNGUS_WATER_SAMPLE grazers={grazers} profile={label} season={season} seed={seed} cutoff={cutoff} through={} soil={layer:?} founders={founders:?}",s.u.simulation_ticks-start);
                        samples+=1;
                        if t.surviving_founders(Fungus)==0 {break;}
                    }
                    let t=s.u.life_trial.as_ref().unwrap();
                    let now=s.u.simulation_ticks;
                    let mut local=Cohort::default();
                    let endpoints:Vec<_>=ids.iter().map(|id| {
                        let r=&t.records[*id];
                        assert_eq!(r.birth,start);
                        local.include(r,now);groups[arm].include(r,now);
                        r.finish.map(|(tick,cause)|(tick-start,cause))
                    }).collect();
                    assert_eq!(local.count,2);
                    println!("FUNGUS_WATER_ROW grazers={grazers} profile={label} season={season} seed={seed} n={} alive={} ticks={} through={} water={} minerals={} samples={samples} endpoints={endpoints:?}",local.count,local.alive,local.total_ticks,now-start,ledger[0],ledger[1]);
                }
            }
        }
        for (i,g) in groups.iter().enumerate(){
            assert_eq!(g.count,40);
            println!("FUNGUS_WATER_SUMMARY grazers={grazers} profile={} n={} alive={} ticks={} threshold=39600",profiles[i].0,g.count,g.alive,g.total_ticks);
        }
    }
}

// A canopy above an open corridor, not a mite-proof enclosure. Ground,
// fungus, timber and grazers start exactly where they would in the wet
// frozen comparator. Only eight wall cells are moved between cover arms.
#[test]
#[ignore = "cloud-only comparison of open cover within otherwise identical habitats"]
fn lifetime_fungal_founder_open_cover() {
    let cohort_x=[4usize,12];
    for grazers in [false,true] {
        let mut groups=[Cohort::default(),Cohort::default(),Cohort::default()];
        for (season,seeds) in SEEDS.iter().enumerate() {
            let start=season as u32 * DAYS_PER_SEASON * DAY_TICKS;
            for &seed in seeds {
                let base=plot(seed,start,5,grazers,true);
                let ledger=base.u.ecology_stats()[25..=26].to_vec();
                for (arm,label) in ["bare","above","beside"].iter().enumerate() {
                    let mut s=plot(seed,start,5,grazers,true);
                    if arm>0 {
                        for x in cohort_x {
                            let left=if arm==1{x-1}else{x+2};
                            for i in left..left+4 {
                                let u=s.idx(i,4);
                                assert_eq!(s.u.cells[u].species,Species::Empty);
                                s.set(i,4,Species::Wall);
                            }
                        }
                    }
                    assert_eq!(s.count(Species::Wall),if arm==0{18}else{26});
                    for x in cohort_x {
                        // One passable approach from the west, via y=5, is
                        // present at setup in both arms. Actual movement is
                        // independently observed; geometry alone is not proof.
                        for i in x-2..=x {
                            assert!(matches!(s.u.cells[s.idx(i,5)].species,Species::Empty|Species::Mite));
                        }
                    }
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    assert_eq!(s.u.life_trial,base.u.life_trial);
                    assert_eq!(s.u.simulation_random_state(),base.u.simulation_random_state());
                    assert_eq!(s.u.weather_checkpoint(),base.u.weather_checkpoint());
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let founded=|r:&super::Individual| !r.arrival&&r.parent.is_none();
                    let founder_ids:Vec<_>=tr.records.iter().enumerate().filter_map(|(i,r)|(r.species==Fungus&&founded(r)).then_some(i)).collect();
                    let grazer_ids:Vec<_>=tr.records.iter().enumerate().filter_map(|(i,r)|(r.species==Species::Mite&&founded(r)).then_some(i)).collect();
                    assert_eq!(founder_ids.len(),2);
                    assert_eq!(grazer_ids.len(),if grazers{2}else{0});
                    for &id in &founder_ids{
                        let tr=s.u.life_trial.as_mut().unwrap();
                        let origin=tr.positions.iter().position(|p|*p==Some(id)).unwrap();
                        assert_eq!(tr.records[id].parts,[1,0,0]);
                        tr.records[id].founder_fungal_losses=Some(([0;3],[None;3]));
                        tr.records[id].founder_fungal_origin=Some((Some(origin),None,None));
                    }
                    let mut seen=[[false;2];2];
                    let mut entry=[[None;2];2];
                    let mut together=0;
                    let mut sample_count=0;
                    loop {
                        let tr=s.u.life_trial.as_ref().unwrap();
                        let now=s.u.simulation_ticks;
                        let elapsed=now-start;
                        sample_count+=1;
                        let window=matches!(elapsed,0|32|48|120|240|480|960|1440|2880);
                        if window {
                            for (slot,&id) in founder_ids.iter().enumerate() {
                                let r=&tr.records[id];
                                let (loss,_)=r.founder_fungal_losses.unwrap();
                                let cumulative=r.parts[0] as u32+loss.iter().sum::<u32>();
                                assert!(cumulative>=1);
                                let growth=cumulative-1;
                                println!("FUNGUS_WINDOW_ROW grazers={grazers} arm={label} season={season} seed={seed} founder={slot} elapsed={elapsed} living={} tissue={} gross={growth} grazed={} exhausted={} other={}",r.living(),r.parts[0],loss[0],loss[1],loss[2]);
                            }
                        }
                        for (i,actual) in tr.positions.iter().enumerate() {
                            let Some(id)=grazer_ids.iter().position(|g|Some(*g)==*actual) else{continue;};
                            let x=i/s.h;
                            let y=i%s.h;
                            if !(5..=7).contains(&y){continue;}
                            for (k,&x0) in cohort_x.iter().enumerate() {
                                if x.abs_diff(x0)<=1 {
                                    if !seen[id][k]{seen[id][k]=true;entry[id][k]=Some(elapsed);}
                                }
                            }
                        }
                        // Record coexistence separately from chronology of deaths.
                        if tr.surviving_founders(Fungus)>0&&grazer_ids.iter().any(|i|tr.records[*i].finish.is_none()){together+=1;}
                        if elapsed>=16*DAY_TICKS||tr.surviving_founders(Fungus)==0 {break;}
                        let stride=if elapsed<960 {8}else{120};
                        s.run(stride.min(16*DAY_TICKS-elapsed));
                        s.u.life_trial.as_ref().unwrap().audit(&s.u);
                        assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    }
                    let now=s.u.simulation_ticks;
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let mut local=Cohort::default();
                    let endpoints:Vec<_>=founder_ids.iter().map(|id| {
                        let r=&tr.records[*id];
                        assert_eq!(r.birth,start);
                        local.include(r,now);groups[arm].include(r,now);
                        r.finish.map(|(tick,cause)|(tick-start,cause))
                    }).collect();
                    for (slot, &id) in founder_ids.iter().enumerate(){
                        let r=&tr.records[id];
                        let (counts,first)=r.founder_fungal_losses.unwrap();
                        let (origin,removed,grown)=r.founder_fungal_origin.unwrap();
                        assert_eq!(origin.is_some(),removed.is_none());
                        assert!(grown.zip(removed).map_or(true, |(g,(loss,_))|g<=loss));
                        assert!(r.finish.map_or(true,|(tick,_)|removed.unwrap().0<=tick-start));
                        println!("FUNGUS_ORIGIN_ROW grazers={grazers} arm={label} season={season} seed={seed} founder={slot} removed={removed:?} grown={grown:?} death={:?}",r.finish.map(|(t,cause)|(t-start,cause)));
                        for (i,&n) in counts.iter().enumerate(){assert_eq!(n==0,first[i].is_none());}
                        if let Some((t,reason))=r.finish {
                            let k=match reason{super::Outcome::Eaten=>0,super::Outcome::Exhausted=>1,_=>2};
                            assert!(counts[k]>0 && first[k].unwrap()<=t-start);
                        }
                        println!("FUNGUS_LOSS_ROW grazers={grazers} arm={label} season={season} seed={seed} founder={slot} through={} loss={counts:?} first={first:?}",now-start);
                    }
                    println!("FUNGUS_COVER_ROW grazers={grazers} arm={label} season={season} seed={seed} n={} alive={} ticks={} through={} water={} minerals={} samples={sample_count} coexist_samples={together} entries={entry:?} endpoints={endpoints:?}",local.count,local.alive,local.total_ticks,now-start,ledger[0],ledger[1]);
                }
            }
        }
        for (j,g) in groups.iter().enumerate() {
            assert_eq!(g.count,40);
            println!("FUNGUS_COVER_SUMMARY grazers={grazers} arm={} n={} alive={} ticks={} threshold=39600",["bare","above","beside"][j],g.count,g.alive,g.total_ticks);
        }
    }
}

#[test]
#[ignore = "cloud-only equal-resource litter corridor comparison"]
fn lifetime_fungal_founder_litter_corridors() {
    let cohort_x=[4usize,12];
    for grazers in [false,true] {
        let mut groups=[Cohort::default(),Cohort::default(),Cohort::default()];
        for (season,seeds) in SEEDS.iter().enumerate() {
            let start=season as u32 * DAYS_PER_SEASON * DAY_TICKS;
            for &seed in seeds {
                let base=plot(seed,start,5,grazers,true);
                let ledger=base.u.ecology_stats()[25..=26].to_vec();
                for (arm,label) in ["roof","linked","offset"].iter().enumerate() {
                    let mut s=plot(seed,start,5,grazers,true);
                    for x in cohort_x {
                        for i in x-1..x+3 {
                            let u=s.idx(i,4);
                            assert_eq!(s.u.cells[u].species,Species::Empty);
                            s.set(i,4,Species::Wall);
                        }
                        if arm>0 {
                            for k in 0..2 {
                                let src=s.idx(x-1-k,6);
                                let dst=s.idx(x-if arm==1{k}else{3+k},7);
                                assert_eq!(s.u.cells[src].species,Species::Organic);
                                assert_eq!(s.u.cells[dst].species,Species::Soil);
                                s.u.cells.swap(src,dst);
                                s.u.temperatures.swap(src,dst);
                            }
                        }
                    }
                    assert_eq!(s.count(Species::Wall),26);
                    assert_eq!(s.count(Species::Soil),base.count(Species::Soil));
                    assert_eq!(s.count(Species::Organic),base.count(Species::Organic));
                    for x in cohort_x {
                        // One passable approach from the west, via y=5, is
                        // present at setup in both arms. Actual movement is
                        // independently observed; geometry alone is not proof.
                        for i in x-2..=x {
                            assert!(matches!(s.u.cells[s.idx(i,5)].species,Species::Empty|Species::Mite));
                        }
                    }
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    assert_eq!(s.u.life_trial,base.u.life_trial);
                    assert_eq!(s.u.simulation_random_state(),base.u.simulation_random_state());
                    assert_eq!(s.u.weather_checkpoint(),base.u.weather_checkpoint());
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let founded=|r:&super::Individual| !r.arrival&&r.parent.is_none();
                    let founder_ids:Vec<_>=tr.records.iter().enumerate().filter_map(|(i,r)|(r.species==Fungus&&founded(r)).then_some(i)).collect();
                    let grazer_ids:Vec<_>=tr.records.iter().enumerate().filter_map(|(i,r)|(r.species==Species::Mite&&founded(r)).then_some(i)).collect();
                    assert_eq!(founder_ids.len(),2);
                    assert_eq!(grazer_ids.len(),if grazers{2}else{0});
                    for &id in &founder_ids{
                        let tr=s.u.life_trial.as_mut().unwrap();
                        let origin=tr.positions.iter().position(|p|*p==Some(id)).unwrap();
                        assert_eq!(tr.records[id].parts,[1,0,0]);
                        tr.records[id].founder_fungal_losses=Some(([0;3],[None;3]));
                        tr.records[id].founder_fungal_origin=Some((Some(origin),None,None));
                    }
                    let mut seen=[[false;2];2];
                    let mut entry=[[None;2];2];
                    let mut together=0;
                    let mut sample_count=0;
                    loop {
                        let tr=s.u.life_trial.as_ref().unwrap();
                        let now=s.u.simulation_ticks;
                        let elapsed=now-start;
                        sample_count+=1;
                        for (i,actual) in tr.positions.iter().enumerate() {
                            let Some(id)=grazer_ids.iter().position(|g|Some(*g)==*actual) else{continue;};
                            let x=i/s.h;
                            let y=i%s.h;
                            if !(5..=7).contains(&y){continue;}
                            for (k,&x0) in cohort_x.iter().enumerate() {
                                if x.abs_diff(x0)<=1 {
                                    if !seen[id][k]{seen[id][k]=true;entry[id][k]=Some(elapsed);}
                                }
                            }
                        }
                        // Record coexistence separately from chronology of deaths.
                        if tr.surviving_founders(Fungus)>0&&grazer_ids.iter().any(|i|tr.records[*i].finish.is_none()){together+=1;}
                        if elapsed>=16*DAY_TICKS||tr.surviving_founders(Fungus)==0 {break;}
                        let stride=if elapsed<960 {8}else{120};
                        s.run(stride.min(16*DAY_TICKS-elapsed));
                        s.u.life_trial.as_ref().unwrap().audit(&s.u);
                        assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    }
                    let now=s.u.simulation_ticks;
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let mut local=Cohort::default();
                    let endpoints:Vec<_>=founder_ids.iter().map(|id| {
                        let r=&tr.records[*id];
                        assert_eq!(r.birth,start);
                        local.include(r,now);groups[arm].include(r,now);
                        r.finish.map(|(tick,cause)|(tick-start,cause))
                    }).collect();
                    let orig:Vec<_>=founder_ids.iter().map(|id|tr.records[*id].founder_fungal_origin.unwrap().1).collect();
                    let grown:Vec<_>=founder_ids.iter().map(|id|tr.records[*id].founder_fungal_origin.unwrap().2).collect();
                    println!("FUNGUS_LITTER_EARLY grazers={grazers} arm={label} season={season} seed={seed} origin={orig:?} growth={grown:?}");
                    println!("FUNGUS_LITTER_ROW grazers={grazers} arm={label} season={season} seed={seed} n={} alive={} ticks={} through={} water={} minerals={} samples={sample_count} coexist_samples={together} entries={entry:?} endpoints={endpoints:?}",local.count,local.alive,local.total_ticks,now-start,ledger[0],ledger[1]);
                }
            }
        }
        for (j,g) in groups.iter().enumerate() {
            assert_eq!(g.count,40);
            println!("FUNGUS_LITTER_SUMMARY grazers={grazers} arm={} n={} alive={} ticks={} threshold=39600",["roof","linked","offset"][j],g.count,g.alive,g.total_ticks);
        }
    }
}
