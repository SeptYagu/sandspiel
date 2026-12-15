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
