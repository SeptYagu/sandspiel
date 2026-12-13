//! Reproducible simulation benchmarks for PERF-01.
//!
//! These are not micro-optimisations in search of a problem: they exist so a
//! change can be compared against the same worlds and the same tick count, and
//! so the report can say which phase actually costs the time.
//!
//! Run with:
//!   cargo test --release --lib perf_ -- --ignored --nocapture
//!
//! Every scenario is built from fixed rules (no GPU wind, no browser), so the
//! numbers are comparable between runs on the same machine. They are *not* a
//! claim about phone frame rates: the browser adds rendering, uploads and the
//! wind solve on top of `tick`.
use super::{botany, soil, Cell, Species, Universe, Wind};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// One world size and one content pattern, built deterministically.
pub struct Bench {
    pub name: &'static str,
    pub universe: Universe,
}

fn new(size: usize) -> Universe {
    let mut u = Universe::new(size as i32, size as i32);
    for wind in u.winds.iter_mut() {
        *wind = Wind { dx: 126, dy: 126, pressure: 0, density: 0 };
    }
    u
}

fn ground(u: &mut Universe, rows_from_bottom: usize, species: Species, ra: u8, rb: u8) {
    let (w, h) = (u.width as usize, u.height as usize);
    for x in 0..w {
        for k in 0..rows_from_bottom {
            let y = h - 1 - k;
            u.cells[x * h + y] = Cell { species, ra, rb, clock: 0 };
        }
    }
}

fn bench_worlds(size: usize) -> Vec<Bench> {
    let mut worlds = Vec::new();

    // Idle air with a stone floor: the cheapest possible world.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    u.initialize_temperatures();
    worlds.push(Bench { name: "empty", universe: u });

    // Dense loose sand, the classic worst case for the particle pass.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 2, Species::Sand, 0, 0);
    u.initialize_temperatures();
    worlds.push(Bench { name: "dense sand", universe: u });

    // Standing water: liquid movement plus the climate pass.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 3, Species::Water, 110, 0);
    u.initialize_temperatures();
    worlds.push(Bench { name: "dense water", universe: u });

    // Static terrain: soil and stone that should be skipped cheaply.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 3, Species::Stone, 0, 0);
    ground(&mut u, size / 4, Species::Soil, soil::INITIAL_FERTILITY, soil::CAPACITY);
    u.initialize_temperatures();
    worlds.push(Bench { name: "static terrain", universe: u });

    // A growing meadow on wet soil: photosynthesis, transport, hydrology.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 6, Species::Soil, soil::INITIAL_FERTILITY, soil::CAPACITY);
    let (w, h) = (u.width as usize, u.height as usize);
    let surface = h - size / 6 - 1;
    for x in 0..w {
        // Connect the canopy to soil. Diagonal checkerboard cells without
        // a basal row all become litter at the first transport pass.
        for y in surface.saturating_sub(5)..=surface {
            if y == surface || x % 2 == 0 {
                u.cells[x * h + y] = Cell { species: Species::Plant, ra: 55, rb: botany::pack(2, 2), clock: 0 };
            }
        }
    }
    u.initialize_temperatures();
    worlds.push(Bench { name: "meadow", universe: u });

    // Mixed animals on the same meadow.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 6, Species::Soil, soil::INITIAL_FERTILITY, soil::CAPACITY);
    let surface = h - size / 6 - 1;
    for x in 0..w {
        for y in surface.saturating_sub(3)..=surface {
            if x % 3 == 1 {
                u.cells[x * h + y] = Cell { species: Species::Plant, ra: 60, rb: botany::pack(1, 1), clock: 0 };
            }
        }
        if x % 12 == 0 {
            u.cells[x * h + surface] = Cell { species: Species::Mite, ra: 70, rb: botany::pack(2, 2), clock: 0 };
        }
        if x % 48 == 0 {
            u.cells[x * h + surface.saturating_sub(1)] = Cell { species: Species::Predator, ra: 80, rb: botany::pack(2, 2), clock: 0 };
        }
    }
    u.initialize_temperatures();
    worlds.push(Bench { name: "animals", universe: u });

    // Burning log pile: fire, smoke, phase changes and the heat field.
    let mut u = new(size);
    ground(&mut u, 4, Species::Wall, 0, 0);
    ground(&mut u, size / 8, Species::Wood, 0, 90);
    let surface = h - size / 8 - 1;
    for x in 0..w {
        if x % 5 < 2 {
            u.cells[x * h + surface] = Cell { species: Species::Fire, ra: 110, rb: 0, clock: 0 };
        }
    }
    u.initialize_temperatures();
    worlds.push(Bench { name: "fire", universe: u });

    worlds
}

// Check outside the timed region. Invalid runs must not look like speedups.
fn check_load(name: &str, u: &Universe) {
    if name == "woodland" {
        let stats = u.ecology_stats();
        for kind in [Species::TreeRoot, Species::TreeStem, Species::TreeLeaf] {
            assert!(stats[kind as usize + 2] >= u.width as u32/12, "lost {kind:?} in woodland");
        }
        return;
    }
    if !matches!(name, "meadow" | "animals") { return; }
    let stats = u.ecology_stats();
    let grass = stats[Species::Plant as usize];
    let mites = stats[Species::Mite as usize];
    let predators = stats[Species::Predator as usize];
    println!("LOAD {name} size={} tick={} grass={grass} mites={mites} predators={predators}",
        u.width, u.simulation_ticks());
    assert!(grass >= u.width as u32 / 2, "lost grass in {name}");
    if name == "animals" {
        assert!(mites > 0 && predators > 0, "lost a consumer in {name}");
    }
}

/// Median and p95 of one phase, in microseconds per call.
fn stats(mut samples: Vec<Duration>) -> (f64, f64) {
    samples.sort();
    let n = samples.len().max(1);
    let us = |d: Duration| d.as_secs_f64() * 1e6;
    let median = us(samples[n / 2]);
    let p95 = us(samples[(n * 95 / 100).min(n - 1)]);
    (median, p95)
}

// This entire module and the phase boundaries are cfg(test). Only the
// reporting thread collects durations. Other tests never share its clock.
struct Trace {
    last: Instant,
    samples: Vec<(&'static str, Duration)>,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

#[inline]
pub(super) fn mark(name: &'static str) {
    TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            let now = Instant::now();
            trace.samples.push((name, now - trace.last));
            trace.last = now;
        }
    });
}

// Keep the seven historical comparison fixtures unchanged. Include a
// connected canopy in the phase report so woody transport is timed too.
fn profile_worlds(size: usize) -> Vec<Bench> {
    let mut worlds = bench_worlds(size);
    let mut u = new(size);
    let depth = size/6;
    ground(&mut u, depth, Species::Soil, soil::INITIAL_FERTILITY, soil::CAPACITY);
    let root = size-depth;
    let organ = |species| Cell { species, ra: 56, rb: botany::pack(3, 3), clock: 0 };
    for x in (4..size-4).step_by(8) {
        let base = x*size+root;
        u.cells[base] = organ(Species::TreeRoot);
        for y in 1..=6 { u.cells[base-y] = organ(Species::TreeStem); }
        for col in x-2..=x+2 { u.cells[col*size+root-7] = organ(Species::TreeLeaf); }
    }
    u.initialize_temperatures();
    worlds.push(Bench { name: "woodland", universe: u });
    worlds
}

fn run(size: usize) {
    const TICKS: usize = 128;
    for (original, measured) in profile_worlds(size).into_iter().zip(profile_worlds(size)) {
        let name = original.name;
        let (mut normal, mut traced) = (original.universe, measured.universe);
        for u in [&mut normal, &mut traced] {
            // No GPU in this benchmark. Keep the movement scan enabled for
            // fire, and use the confirmed still field for the other worlds.
            if name != "fire" { u.confirm_calm_wind(); }
            for _ in 0..48 { u.tick(); }
            check_load(name, u);
        }

        let mut ticks = Vec::with_capacity(TICKS);
        for _ in 0..TICKS {
            let start = Instant::now();
            normal.tick();
            ticks.push(start.elapsed());
        }
        let samples = Vec::with_capacity(TICKS * 5);
        TRACE.with(|slot| *slot.borrow_mut() = Some(Trace { samples, last: Instant::now() }));
        for _ in 0..TICKS { traced.tick(); }
        let trace = TRACE.with(|slot| slot.borrow_mut().take().unwrap());

        for u in [&normal, &traced] { check_load(name, u); }
        assert_eq!(normal.cells, traced.cells, "{size} {name}");
        assert_eq!(normal.temperatures, traced.temperatures);
        assert_eq!(normal.birth, traced.birth);
        assert_eq!(normal.burns, traced.burns);
        assert_eq!(normal.weather_checkpoint(), traced.weather_checkpoint());
        assert_eq!(normal.simulation_random_state(), traced.simulation_random_state());
        assert_eq!(normal.simulation_ticks(), traced.simulation_ticks());
        assert_eq!(normal.ecology_stats(), traced.ecology_stats());

        // Sum actual calls rather than adding medians from separate passes.
        let mut phases: BTreeMap<&str, Vec<Duration>> = BTreeMap::new();
        for (label, elapsed) in trace.samples {
            phases.entry(label).or_default().push(elapsed);
        }
        for (label, calls) in [
            ("wind", TICKS), ("particles", TICKS), ("heat_x", TICKS/4), ("heat_y", TICKS/4),
            ("air_phase", TICKS/2), ("weather", TICKS / super::weather::INTERVAL as usize),
            ("index", TICKS/8), ("climate", TICKS/8),
        ] {
            assert_eq!(phases[label].len(), calls, "{size} {name} {label}");
        }
        if name == "woodland" { assert_eq!(phases["trees"].len(), TICKS/8); }
        if name == "animals" { assert_eq!(phases["animals"].len(), TICKS/8); }
        if name == "meadow" { assert_eq!(phases["grass"].len(), TICKS/8); }
        let average = |v: &[Duration]| v.iter().sum::<Duration>().as_secs_f64()*1e6/TICKS as f64;
        let mean = average(&ticks);
        let (median, p95) = stats(ticks);
        let mut total = 0.0;
        let mut parts = Vec::new();
        for (label, values) in phases {
            let cost = average(&values);
            total += cost;
            parts.push(format!("{label}({})={cost:.1}", values.len()));
        }
        println!("PHASES {size} {name} us/tick mean={mean:.1} median={median:.1} p95={p95:.1} traced={total:.1} {}",
            parts.join(" "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PERF-01 baseline. Ignored by default because it takes a few seconds and
    /// prints a report rather than asserting: thresholds belong to the device,
    /// not to this machine.
    #[test]
    #[ignore]
    fn perf_report() {
        for size in [300usize, 450] {
            run(size);
        }
    }

    fn prime_comparison(u: &mut Universe) {
        for x in 0..u.width {
            for y in 0..u.height {
                let i=(x*u.height+y) as usize;
                if (x+2*y)%13==0 {
                    u.winds[i]=Wind{dx:208,dy:218,pressure:80,density:0};
                }
            }
        }
    }

    #[test]
    fn calm_and_driven_weather_match_full_scans_across_resets() {
        let (mut a,mut b)=(new(47),new(47));
        for u in [&mut a,&mut b] {
            // Even a small bias in calm RGBA8 values matters when a
            // natural wind lies just below a particle threshold.
            u.winds.fill(Wind{dx:128,dy:128,pressure:0,density:0});
            u.confirm_calm_wind();
            u.climate.wind_x.fill(7);
            u.climate.wind_y.fill(-9);
            u.paint(5,4,4,Species::Gas);
            u.paint(18,8,5,Species::Steam);
            u.paint(28,9,3,Species::Cloud);
            u.paint(17,31,9,Species::Soil);
            u.paint(18,25,3,Species::Plant);
            u.paint(25,14,3,Species::Predator);
            u.paint(22,15,3,Species::Mite);
            u.paint(2,21,3,Species::TreeLeaf);
            u.push_undo();
        }
        for tick in 0..160 {
            for u in [&mut a,&mut b] {
                if tick==24 {
                    u.winds();
                    assert!(!u.calm_gpu);
                    prime_comparison(u);
                    u.confirm_calm_wind();
                    assert!(!u.calm_gpu);
                }
                if tick==40 {u.reset();}
                if tick==48 {assert!(u.pop_undo());u.confirm_calm_wind();}
            }
            a.tick_engine::<true,true,false,0>();
            b.tick();
            assert_eq!(a.cells,b.cells,"cell drift at {tick}");
            assert_eq!(a.temperatures,b.temperatures);
            assert_eq!(a.birth,b.birth);
            assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
            assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            assert_eq!(a.burns,b.burns);
        }
    }

    #[test]
    fn live_groups_match_scalar_after_crossings_freeze_undo_and_clock_wrap() {
        for kind in [Species::Sand, Species::Water, Species::Soil, Species::Stone] {
            let world = || {
                let mut u = Universe::new(13, 99);
                u.cells.fill(Cell { species: kind, ra: 110,
                    rb: if kind == Species::Soil { 2 } else { 0 }, clock: 0 });
                u.winds.fill(Wind { dx: 128, dy: 128, pressure: 0, density: 0 });
                u.confirm_calm_wind();
                u.restore_simulation_ticks(127);
                u.restore_simulation_random_state(16, 0, 254);
                u
            };
            let (mut reference, mut short, mut long) = (world(), world(), world());
            for t in 0..136 {
                for u in [&mut reference, &mut short, &mut long] {
                    match t {
                        1 => {
                            u.push_undo();
                            for y in [15, 32, 63, 96] { u.paint(6, y, 1, Species::Empty); }
                            u.paint(3, 48, 1, Species::Fungus);
                            u.paint(3, 47, 1, Species::Water);
                            u.temperatures[3*99+47] = -20;
                        }
                        19 => { u.winds(); prime_comparison(u); }
                        36 => { assert!(u.pop_undo()); }
                        48 => { u.paint(6, 16, 3, Species::Fire); }
                        80 => { u.paint(5, 31, 3, Species::Water); }
                        _ => {}
                    }
                }
                reference.tick_engine::<true,true,true,0>();
                short.tick_engine::<true,true,true,16>();
                long.tick_engine::<true,true,true,32>();
                for u in [&short, &long] {
                    assert_eq!(reference.cells,u.cells,"{kind:?} at step {t}");
                    assert_eq!(reference.temperatures,u.temperatures);
                    assert_eq!(reference.simulation_random_state(),u.simulation_random_state());
                    assert_eq!(reference.birth,u.birth);
                    assert_eq!(reference.burns,u.burns);
                    assert_eq!(reference.weather_checkpoint(),u.weather_checkpoint());
                }
            }
        }
    }

    #[test]
    fn very_low_fire_energy_expires_without_wraparound() {
        let mut u=new(16);
        for x in 2..14 {
            u.cells[x*16+8]=Cell{species:Species::Fire,ra:(x%3) as u8,rb:0,clock:0};
        }
        u.tick();
        assert!(u.cells.iter().all(|cell| cell.species!=Species::Fire));
    }

    #[test]
    fn inert_dispatch_matches_existing_physics_with_wind() {
        for (a,b) in bench_worlds(48).into_iter().zip(bench_worlds(48)) {
            let (mut previous,mut candidate)=(a.universe,b.universe);
            prime_comparison(&mut previous);prime_comparison(&mut candidate);
            for _ in 0..128 {
                previous.tick_dispatch::<false>();
                candidate.tick_dispatch::<true>();
            }
            assert_eq!(previous.cells,candidate.cells,"{}",a.name);
            assert_eq!(previous.temperatures,candidate.temperatures,"{}",a.name);
            assert_eq!(previous.burns,candidate.burns,"{}",a.name);
            assert_eq!(previous.ecology_stats(),candidate.ecology_stats(),"{}",a.name);
            assert_eq!(previous.simulation_ticks(),candidate.simulation_ticks(),"{}",a.name);
        }
    }

    #[test]
    #[ignore]
    fn perf_inert_dispatch_comparison() {
        compare::<false,true,true,0>("PERF03");
        compare::<true,false,true,0>("HEAT_AND_SOURCES");
        compare::<true,true,false,0>("ECO_WORK");
        compare::<true,true,true,16>("SPAN16");
        compare::<true,true,true,32>("SPAN32");
    }

    // Isolate each change against its own reference. SPAN=0 keeps both
    // sides of the earlier benchmarks on scalar particle dispatch.
    fn compare<const SKIP:bool,const FAST:bool,const LOCAL:bool,const SPAN:usize>(label:&str) {
        let (mut baseline_sum,mut candidate_sum)=(0.0,0.0);
        for size in [300,450] {
            for (a,b) in bench_worlds(size).into_iter().zip(bench_worlds(size)) {
                let (mut previous,mut candidate)=(a.universe,b.universe);
                if (!LOCAL || SPAN!=0) && a.name!="fire" {
                    previous.confirm_calm_wind();
                    candidate.confirm_calm_wind();
                }
                for _ in 0..48 {
                    previous.tick_engine::<SKIP,FAST,LOCAL,0>();
                    candidate.tick_engine::<true,true,true,SPAN>();
                }
                check_load(a.name, &previous);
                check_load(b.name, &candidate);
                let (mut base,mut next)=(Vec::new(),Vec::new());
                for i in 0..100 {
                    let mut old=||{let start=Instant::now();previous.tick_engine::<SKIP,FAST,LOCAL,0>();base.push(start.elapsed())};
                    let mut new=||{let start=Instant::now();candidate.tick_engine::<true,true,true,SPAN>();next.push(start.elapsed())};
                    if i%2==0 {old();new();} else {new();old();}
                }
                check_load(a.name, &previous);
                check_load(b.name, &candidate);
                let (b50,b95)=stats(base);
                let (n50,n95)=stats(next);
                println!("{label} {size} {}: base {b50:.0}/{b95:.0} us; candidate {n50:.0}/{n95:.0} us",a.name);
                baseline_sum+=b50;candidate_sum+=n50;
                assert!(n50<=b50*1.12,"meaningful per-scene regression: {size} {}",a.name);
                assert_eq!(previous.simulation_random_state(),candidate.simulation_random_state());
                assert_eq!(previous.weather_checkpoint(),candidate.weather_checkpoint());
                assert_eq!(previous.birth,candidate.birth);
                assert_eq!(previous.burns,candidate.burns);
                assert_eq!(previous.cells,candidate.cells,"{}",a.name);
                assert_eq!(previous.temperatures,candidate.temperatures,"{}",a.name);
            }
        }
        assert!(candidate_sum<baseline_sum*0.97,"no measurable aggregate gain: {baseline_sum:.0} → {candidate_sum:.0} us");
    }

    /// A coarse guard so a regression that doubles the tick cost is noticed by
    /// the normal test run on the development machine. The bound is deliberately
    /// loose: it catches accidents, not hardware differences.
    #[test]
    fn perf_empty_world_tick_stays_cheap() {
        let mut u = new(300);
        ground(&mut u, 4, Species::Wall, 0, 0);
        u.initialize_temperatures();
        for _ in 0..40 {
            u.tick();
        }
        let start = Instant::now();
        for _ in 0..40 {
            u.tick();
        }
        let per_tick = start.elapsed().as_secs_f64() / 40.0;
        assert!(per_tick < 0.02, "an empty 300x300 tick took {:.1} ms", per_tick * 1000.0);
    }
}
