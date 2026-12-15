//! Approximate Celsius thermal field for natural phase changes.
use super::{Species, Universe};
pub const AMBIENT: i16 = 20;
pub const MIN: i16 = -100;
pub const MAX: i16 = 1400;

pub fn initial(s: Species) -> i16 {
    match s {
        Species::Ice => -20,
        Species::Steam => 110,
        Species::Cloud => 12,
        Species::Fire => 600,
        Species::Lava => 1100,
        _ => AMBIENT,
    }
}

/// Thermal resistance of a material. Air is a poor conductor, wood and walls
/// worse; wet minerals move heat quickly. Used to build a per-bond divisor so
/// a rock wall insulates and water mixes heat readily.
fn resistance(s: Species) -> i32 {
    match s {
        Species::Wall => 20,
        Species::Wood | Species::TreeRoot | Species::TreeStem => 8,
        Species::Empty | Species::Gas => 6,
        Species::Steam | Species::Cloud => 5,
        Species::Plant | Species::Organic | Species::Seed | Species::Fungus | Species::TreeSeed | Species::TreeLeaf => 4,
        Species::Ice => 2,
        Species::Water | Species::Lava | Species::Fire => 3,
        _ => 3,
    }
}

fn divisor(a: Species, b: Species) -> i32 {
    (resistance(a) + resistance(b)).max(2)
}

/// Cheap deterministic dither so integer division cannot freeze a small
/// gradient. Without it any difference below the divisor is truncated to zero
/// and the field stalls forever.
fn dither(seed: usize, tick: u8) -> i32 {
    let h = (seed as u32)
        .wrapping_mul(2654435761)
        .wrapping_add((tick as u32).wrapping_mul(40503));
    ((h >> 9) & 7) as i32
}

/// Integer division with stochastic rounding: the expected exchange equals the
/// exact value, so heat still diffuses when the difference is smaller than the
/// divisor, without storing a residue field.
fn scaled(diff: i32, div: i32, seed: usize, tick: u8) -> i32 {
    if diff == 0 { return 0; }
    let q = diff / div;
    let r = diff % div;
    let extra = if r != 0 && dither(seed, tick) < r.abs() { r.signum() } else { 0 };
    q + extra
}

fn exchange(u: &mut Universe, a: usize, b: usize) {
    // Equal neighbours cannot exchange anything, and a uniform field is the
    // common case in a settled world, so skip the divisors and the dither.
    if u.temperatures[a] == u.temperatures[b] { return; }
    let div = divisor(u.cells[a].species, u.cells[b].species);
    let diff = u.temperatures[a] as i32 - u.temperatures[b] as i32;
    let delta = scaled(diff, div, a ^ b, u.thermal_tick);
    #[cfg(test)]
    let delta = if B10_WHOLE_WORLD.with(|gate|gate.get()) {
        b10_balanced(diff, div, a, b, u.simulation_ticks)
    } else { delta };
    u.temperatures[a] -= delta as i16;
    u.temperatures[b] += delta as i16;
}

#[cfg(test)]
pub fn step(u: &mut Universe) {
    run::<true>(u);
}

// Group four adjacent temperatures into a native word without alignment
// assumptions. Only equality and per-lane tests use this representation.
#[inline(always)]
fn word(v: &[i16]) -> u64 {
    let [a,b,c,d] = [v[0],v[1],v[2],v[3]].map(i16::to_ne_bytes);
    u64::from_ne_bytes([a[0],a[1],b[0],b[1],c[0],c[1],d[0],d[1]])
}

#[inline(always)]
fn equal_bonds<const VERTICAL: bool>(t: &[i16], start: usize, stride: usize) -> bool {
    let group = &t[start..start+8];
    let a = word(group);
    let b = word(&group[4..]);
    if VERTICAL {
        // Each 32-bit pair contributes only its two temperatures' XOR.
        ((a ^ (a >> 16)) | (b ^ (b >> 16))) & 0x0000ffff0000ffff == 0
    } else {
        let peer = &t[start+stride..start+stride+8];
        (a ^ word(peer)) | (b ^ word(&peer[4..])) == 0
    }
}

// Each exchange phase visits disjoint bonds. Check only the pairs that
// are due, starting at the current parity, never a neighbouring column.
fn exchange_span<const VERTICAL: bool>(u: &mut Universe, mut i: usize, end: usize, stride: usize) {
    let step = if VERTICAL { 2 } else { 1 };
    let mut misses = 0;
    while i+8 <= end {
        if equal_bonds::<VERTICAL>(&u.temperatures, i, stride) {
            misses = 0;
        } else {
            misses += 1;
            if misses == 3 { break; }
            for j in (i..i+8).step_by(step) { exchange(u, j, j+stride); }
        }
        i += 8;
    }
    for j in (i..end).step_by(step) { exchange(u, j, j+stride); }
}

#[inline(always)]
fn stable_air(t: u64, air: u64) -> bool {
    // Bias signed lanes so crossing zero does not borrow from the next
    // lane. For the game's temperature range, t-air+1 must be 0, 1 or 2.
    // Both d and d+1 must fit in two bits. The lowest invalid lane fails
    // regardless of any carry it sends to a higher lane.
    const SIGN: u64 = 0x8000800080008000;
    const ONE: u64 = 0x0001000100010001;
    let d = (t ^ SIGN).wrapping_sub(air ^ SIGN).wrapping_add(ONE);
    (d | d.wrapping_add(ONE)) & 0xfffcfffcfffcfffc == 0
}

#[inline]
fn stable_group(cells: &[super::Cell], temps: &[i16], air: &[i16]) -> bool {
    // Only Empty and Wall can pass this test. Phase-changing materials
    // must always reach phase_change, even at the ambient temperature.
    let cells = &cells[..16];
    if cells[0].species as u8 > 1 ||
        cells.iter().fold(0u8, |acc, c| acc | c.species as u8) > 1 { return false; }
    let t = &temps[..16];
    let a = &air[..16];
    (0..16).step_by(4).all(|i| stable_air(word(&t[i..]), word(&a[i..])))
}

#[inline]
fn column_phases(cells: &mut [super::Cell], temps: &mut [i16], air: &[i16], base: usize, tick: u8) {
    let mut y = 0;
    let mut misses = 0;
    while y+16 <= cells.len() {
        if stable_group(&cells[y..], &temps[y..], &air[y..]) {
            misses = 0;
        } else {
            misses += 1;
            if misses == 3 { break; }
            for i in y..y+16 { phase_change(&mut cells[i], &mut temps[i], air[i], base+i, tick); }
        }
        y += 16;
    }
    for (i, ((c,t), &target)) in cells[y..].iter_mut().zip(&mut temps[y..]).zip(&air[y..]).enumerate() {
        phase_change(c, t, target, base+y+i, tick);
    }
}

pub(super) fn run<const COLUMNS:bool>(u:&mut Universe) {
    integrate::<COLUMNS, { !cfg!(feature="scalar-thermal") }>(u);
}

fn integrate<const COLUMNS:bool, const GROUPS:bool>(u:&mut Universe) {
    // Disjoint adjacent pairs, alternating axis and parity. Each bond is
    // visited once per eight simulation ticks, without a diffusion buffer.
    let phase = (u.thermal_tick / 2) % 4;
    let w = u.width as usize;
    let h = u.height as usize;
    if phase < 2 {
        for x in ((phase as usize)..w.saturating_sub(1)).step_by(2) {
            if COLUMNS && GROUPS {
                exchange_span::<false>(u, x*h, (x+1)*h, h);
            } else {
                for y in 0..h { exchange(u, x*h+y, (x+1)*h+y); }
            }
        }
    } else {
        for x in 0..w {
            let offset = (phase-2) as usize;
            if COLUMNS && GROUPS {
                let start = x*h + offset;
                let count = h.saturating_sub(offset) & !1;
                exchange_span::<true>(u, start, start+count, 1);
            } else {
                for y in (offset..h.saturating_sub(1)).step_by(2) {
                    exchange(u, x*h+y, x*h+y+1);
                }
            }
        }
    }
    #[cfg(test)] super::bench::mark(if phase < 2 { "heat_x" } else { "heat_y" });
    let ticks=u.simulation_ticks;
    // The atmospheric target only depends on the row, so compute it once per
    // step instead of once per cell: the altitude term is a division.
    let offset=super::climate::ambient_at_time(0,h,ticks)-super::climate::ambient_at(0,h);
    let ambient=&mut u.ambient;
    ambient.clear();
    for y in 0..h { ambient.push(super::climate::ambient_at(y,h)+offset); }
    let tick=u.thermal_tick;
    if COLUMNS {
        // Columns are contiguous. Pair slices once per column, avoiding a
        // runtime remainder and repeated temperature indexing per cell.
        if h==0 { return; }
        for (x,(cells,temps)) in u.cells.chunks_exact_mut(h)
            .zip(u.temperatures.chunks_exact_mut(h)).enumerate() {
            if GROUPS {
                column_phases(cells, temps, ambient, x*h, tick);
                continue;
            }
            for (y,((c,t),&air)) in cells.iter_mut().zip(temps).zip(ambient.iter()).enumerate() {
                phase_change(c,t,air,x*h+y,tick);
            }
        }
    } else {
        for (i,c) in u.cells.iter_mut().enumerate() {
            phase_change(c,&mut u.temperatures[i],ambient[i%h],i,tick);
        }
    }
}

#[inline]
fn phase_change(c:&mut super::Cell,t:&mut i16,air:i16,i:usize,tick:u8) {
        // Air drifts toward the local atmospheric temperature through a limited
        // exchange instead of being overwritten, so a warm plume is not erased
        // before it can spread to its neighbours.
        if c.species == Species::Empty {
            let diff = *t - air;
            if diff.abs() > 1 {
                let d = scaled(diff as i32, 12, i, tick);
                *t -= if d == 0 { diff.signum() } else { d as i16 };
            }
        }
        let next = match c.species {
            Species::Water if *t <= -2 => Some((Species::Ice, 0)),
            Species::Ice if *t >= 2 => Some((Species::Water, 0)),
            Species::Water if *t >= 100 => Some((Species::Steam, *t - 5)),
            Species::Steam if c.rb != super::climate::HUMID_VAPOR && *t <= 85 => Some((Species::Water, *t + 5)),
            Species::Lava if *t <= 700 => Some((Species::Stone, *t)),
            _ => None,
        };
        if let Some((species, temp)) = next {
            c.species = species;
            c.rb = 0;
            *t = temp;
        }
}


// Test-only B10 trade-off screen. Do not change the published solver or rebaseline
// the seeded worlds until the seasonal and measured performance gates pass.
#[cfg(test)]
fn b10_balanced(diff:i32, div:i32, a:usize, b:usize, ticks:u32) -> i32 {
    let q=diff/div;
    let r=(diff%div).unsigned_abs();
    if r==0 { return q; }
    let d=div as u32;
    let phase=(a.min(b) as u32).wrapping_mul(0x9e3779b1) ^
              (a.max(b) as u32).wrapping_mul(0x85ebca6b);
    let visit=(ticks/8)%d;
    let cursor=(visit*r+phase%d)%d;
    q + if cursor>=d-r { diff.signum() } else { 0 }
}


#[cfg(test)]
std::thread_local! { static B10_WHOLE_WORLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[cfg(test)]
mod b10_seasonal {
    use super::*;
    use crate::{climate::{DAY_TICKS,YEAR_TICKS},scenarios::Scenario};
    use rand::SeedableRng;
    const W:usize=28;
    const H:usize=26;
    fn world(seed:u64, material:Species,start:u32)->Scenario {
        let mut s=Scenario::new(W,H);
        s.u.restore_simulation_ticks(start);
        s.u.rng=rand_xoshiro::SplitMix64::seed_from_u64(seed);
        for x in 0..W { s.set(x,H-1,Species::Wall); }
        for x in 1..=10 { s.set(x,9,material); }
        for y in 5..=9 {s.set(1,y,Species::Wall);s.set(10,y,Species::Wall);}
        for x in 2..10 { for y in 7..9 {s.set(x,y,Species::Water);} }
        s.soil(13,19,27,H-1,5,6);
        for x in [14,17,20,23,26] { s.set(x,18,Species::Seed); }
        s
    }
    fn replay(u:&Universe)->Universe {
        let mut r=Scenario::new(W,H).u;
        r.cells.clone_from(&u.cells);
        r.temperatures.clone_from(&u.temperatures);
        r.birth.clone_from(&u.birth);
        r.restore_simulation_ticks(u.simulation_ticks());
        let rnd=u.simulation_random_state();
        r.restore_simulation_random_state(rnd[0],rnd[1],rnd[2] as u8);
        assert!(r.restore_weather_checkpoint(u.weather_checkpoint()));
        r
    }
    fn equal(a:&Universe,b:&Universe) {
        assert_eq!(a.cells,b.cells);
        assert_eq!(a.temperatures,b.temperatures);
        assert_eq!(a.birth,b.birth);
        assert_eq!(a.simulation_ticks(),b.simulation_ticks());
        assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
        assert_eq!(a.simulation_random_state(),b.simulation_random_state());
    }
    fn tick(u:&mut Universe, balanced:bool) {
        B10_WHOLE_WORLD.with(|flag|{
            assert!(!flag.replace(balanced));
            u.tick();
            flag.set(false);
        });
    }
    #[test]
    #[ignore]
    fn b10_matched_native_calendar() {
        // Start at late autumn and cross the winter/spring transition and
        // the following growing seasons continuously, not via clock jumps.
        let start=29*DAY_TICKS+DAY_TICKS/2-129;
        for seed in [16,73,191] {
            for material in [Species::Wall,Species::Wood] {
                let (mut old,mut new)=(world(seed,material,start),world(seed,material,start));
                equal(&old.u,&new.u);
                let ledger=old.u.ecology_stats();
                assert_eq!(ledger[25..27],new.u.ecology_stats()[25..27]);
                let mut first=0;
                let mut ice=[0;2];
                let mut plants=[0;2];
                let mut peak_warm=[0;2];
                for n in 1..=YEAR_TICKS {
                    tick(&mut old.u,false);
                    tick(&mut new.u,true);
                    if first==0 && (old.u.cells!=new.u.cells||old.u.temperatures!=new.u.temperatures) {
                        first=n;
                    }
                    if n%120==0 {
                        for (i,s) in [&old,&new].iter().enumerate() {
                            let now=s.u.ecology_stats();
                            assert_eq!(now[25..27],ledger[25..27],"seed={seed}, n={n}, {material:?}, arm {i}");
                            ice[i]=ice[i].max(s.count(Species::Ice));
                            plants[i]=plants[i].max(s.count(Species::Plant));
                            if (11*DAY_TICKS..=15*DAY_TICKS).contains(&n) {
                                peak_warm[i]=peak_warm[i].max(s.count(Species::Water));
                            }
                            if n%DAY_TICKS==0 {
                                println!("B10_DAY,{seed},{material:?},{i},{},{},{},{},{},{},{},{}",n/DAY_TICKS,
                                    s.count(Species::Ice),s.count(Species::Water),s.count(Species::Seed),s.count(Species::Plant),
                                    s.count(Species::TreeSeed),now[25],now[26]);
                            }
                        }
                    }
                    // Save field restoration uses full tick and random/age/weather
                    // state, and native undo restores the same fields. Compare the
                    // next 320 real ticks across another old-byte rollover.
                    if n==255 || n==11*DAY_TICKS+255 {
                        let mut checkpoint=replay(&new.u);
                        let mut restored=replay(&new.u);
                        let id=restored.push_undo();
                        for _ in 0..17 { tick(&mut restored,true); }
                        assert_eq!(restored.pop_undo_checkpoint(),id);
                        equal(&checkpoint,&restored);
                        let live_id=new.u.push_undo();
                        for _ in 0..320 {
                            tick(&mut checkpoint,true);tick(&mut restored,true);tick(&mut new.u,true);
                            equal(&checkpoint,&restored);equal(&checkpoint,&new.u);
                        }
                        assert_eq!(new.u.pop_undo_checkpoint(),live_id);
                        assert_eq!(new.u.simulation_ticks(),start+n);
                    }
                }
                println!("B10_SUM,{seed},{material:?},{first},{},{},{},{},{},{}",
                    ice[0],ice[1],peak_warm[0],peak_warm[1],plants[0],plants[1]);
                assert!(first>0);
            }
        }
    }
}

#[cfg(test)]
mod b10_screen {
    use super::*;

    #[test]
    fn b10_fixed_gradient_and_clock_boundaries() {
        for d in 4..=40 {
            for r in 1..d {
                for phase in [0,2,4,6] {
                    for (a,b) in [(0,1),(17,19),(124,427),(190_440,190_890)] {
                        for start in [0u32,248,504,u32::MAX-512] {
                            let mut extras=0;
                            let mut last=0;
                            for n in 0..d as u32 {
                                let tick=start+8*n+phase;
                                let x=b10_balanced(r,d,a,b,tick);
                                assert_eq!(x,b10_balanced(r,d,b,a,tick));
                                assert_eq!(x,-b10_balanced(-r,d,a,b,tick));
                                assert_eq!(0,b10_balanced(0,d,a,b,tick));
                                assert_eq!(3+x,b10_balanced(3*d+r,d,a,b,tick));
                                extras+=x;
                                // For a constant residual, even a partial window
                                // stays within one exchange of its ideal sum.
                                assert!((extras*d-(n as i32+1)*r).abs()<d);
                                last=tick;
                            }
                            assert_eq!(extras,r,"d={d} r={r} last={last}");
                        }
                    }
                }
            }
        }
        let orig=(4..=252).step_by(8).map(|t| scaled(1,40,1,t)).sum::<i32>();
        assert_eq!(orig,3,"frozen published wall fixture");
    }

    #[test]
    fn b10_closed_two_cell_relaxation() {
        for d in [4,6,12,16,40] {
            for initial in [2,8,24,120,-2,-8,-24,-120] {
                for (a,b,start) in [(0,1,4),(4,5,12),(124,426,252),(99,103,508)] {
                    for candidate in [false,true] {
                        let (mut left,mut right)=(20+initial,20);
                        let mut equal_after=None;
                        for n in 0..1200 {
                            let now=start+n*8;
                            let diff=left-right;
                            let q=if candidate {b10_balanced(diff,d,a,b,now)}
                                  else {scaled(diff,d,a ^ b,now as u8)};
                            assert!((diff-2*q).abs()<=diff.abs());
                            left-=q;
                            right+=q;
                            assert_eq!(left+right,40+initial);
                            if left==right { equal_after=Some(n+1); break; }
                        }
                        if candidate { assert!(equal_after.is_some()); }
                        if initial==24 {
                            println!("B10_TWO,{d},{a},{b},{start},{candidate},{equal_after:?}");
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cell, SandApi};

    fn fill(u: &mut Universe, s: Species, t: i16) {
        for c in u.cells.iter_mut() { c.species = s; c.rb = 0; }
        for temp in u.temperatures.iter_mut() { *temp = t; }
    }

    #[test]
    fn packed_air_test_respects_tolerance_zero_crossing_and_lane_borrows() {
        for baseline in [-36i16, -1, 0, 1, 20, 42] {
            let air = [baseline, -1, 0, baseline];
            for bits in 0..81 {
                let mut x = bits;
                let mut temps = air;
                for v in &mut temps { *v += x % 3 - 1; x /= 3; }
                assert!(stable_air(word(&temps),word(&air)), "{temps:?} vs {air:?}");
                for lane in 0..4 {
                    for diff in [-2i16, 2, 3, -3, 12, -12, 100, 1300] {
                        let mut bad = temps;
                        bad[lane] = air[lane] + diff;
                        assert!(!stable_air(word(&bad),word(&air)), "{bad:?} vs {air:?}");
                    }
                }
            }
        }
        for lane in 0..4 {
            let air = [0, -8, 1, 22];
            for t in MIN..=MAX {
                let mut temps = air;
                temps[lane] = t;
                assert_eq!(stable_air(word(&temps), word(&air)), (t - air[lane]).abs() <= 1);
            }
        }
    }

    #[test]
    fn grouped_heat_matches_scalar_at_edges_phase_changes_and_calendar_boundaries() {
        use super::super::climate::{DAY_TICKS, DAYS_PER_SEASON, HUMID_VAPOR};
        for h in [1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 49, 66, 93] {
            let mut a = Universe::new(7,h);
            let mut b = Universe::new(7,h);
            for ticks in [0, DAY_TICKS/2, DAY_TICKS*DAYS_PER_SEASON*3-DAY_TICKS/2] {
                for (i, t) in a.temperatures.iter_mut().enumerate() {
                    let y = i % h as usize;
                    *t = super::super::climate::ambient_at_time(y,h as usize,ticks) + (i%3) as i16 - 1;
                    a.cells[i] = super::super::EMPTY_CELL;
                }
                for (i, c) in a.cells.iter_mut().enumerate() {
                    let y = i % h as usize;
                    let x = i / h as usize;
                    if x == 0 { continue; }
                    let (s,t) = match (x, y%16) {
                        (1,7) => (Species::Water, -2),
                        (2,8) => (Species::Ice, 2),
                        (3,15) => (Species::Water, 100),
                        (4,0) => (Species::Steam, 85),
                        (5,1) => (Species::Lava, 700),
                        (6,_) => (Species::Stone, if y%2==0 { MIN } else { MAX }),
                        _ => continue,
                    };
                    c.species = s;
                    if s == Species::Steam && y > 0 { c.rb = HUMID_VAPOR; }
                    a.temperatures[i] = t;
                }
                b.cells.clone_from(&a.cells);
                b.temperatures.clone_from(&a.temperatures);
                for k in 0..24 {
                    for u in [&mut a, &mut b] {
                        u.simulation_ticks = ticks + 2*k;
                        u.thermal_tick = (248 + 2*k) as u8;
                        // Wake a previously stable group near a seam.
                        if k == 12 { u.temperatures[(h as usize-1).min(15)] = 400; }
                    }
                    integrate::<true,false>(&mut a);
                    integrate::<true,true>(&mut b);
                    assert_eq!(a.temperatures,b.temperatures,"h={h} ticks={ticks} k={k}");
                    assert_eq!(a.cells,b.cells,"h={h} ticks={ticks} k={k}");
                }
            }
        }
    }

    #[test]
    fn conduction_conserves_pair_heat() {
        let mut u = Universe::new(2, 1);
        u.cells[0].species = Species::Water;
        u.cells[1].species = Species::Ice;
        u.temperatures = vec![100, -20];
        exchange(&mut u, 0, 1);
        assert_eq!(u.temperatures[0] + u.temperatures[1], 80);
        assert!(u.temperatures[0] < 100 && u.temperatures[1] > -20);
    }

    #[test]
    fn small_gradients_still_diffuse() {
        // Differences below the old 4 / 12 / 24 °C divisors used to truncate to
        // zero and freeze the field.
        for (species, gap) in [(Species::Water, 2i16), (Species::Empty, 5), (Species::Wall, 8), (Species::Stone, 3)] {
            let mut u = Universe::new(4, 1);
            fill(&mut u, species, 20);
            u.temperatures[0] = 20 + gap * 3;
            u.temperatures[1] = if species == Species::Empty { 20 } else { 20 + gap * 2 };
            let hot = u.temperatures[0];
            let initial: Vec<i16> = u.temperatures.clone();
            let before: i32 = initial.iter().map(|t| *t as i32).sum();
            let mut spread = false;
            for _ in 0..16 {
                u.thermal_tick = u.thermal_tick.wrapping_add(2);
                step(&mut u);
                spread |= (1..4).any(|i| u.temperatures[i] > initial[i]);
            }
            let after: i32 = u.temperatures.iter().map(|t| *t as i32).sum();
            // Air exchanges heat with the atmosphere on purpose; solids do not.
            if species != Species::Empty {
                assert_eq!(before, after, "heat not conserved for {:?}", species);
            }
            assert!(u.temperatures[0] < hot, "hot cell never cooled for {:?}", species);
            assert!(spread, "heat never spread to any neighbour for {:?}", species);
        }
    }

    #[test]
    fn hot_spot_spreads_and_flattens() {
        let n = 24usize;
        let mut u = Universe::new(n as i32, 1);
        fill(&mut u, Species::Stone, 20);
        u.temperatures[0] = 320;
        let total: i32 = u.temperatures.iter().map(|t| *t as i32).sum();
        let start_peak = u.temperatures[0];
        for _ in 0..400 { u.thermal_tick = u.thermal_tick.wrapping_add(2); step(&mut u); }
        let peak = *u.temperatures.iter().max().unwrap();
        let warm = u.temperatures.iter().filter(|t| **t > 22).count();
        let sum: i32 = u.temperatures.iter().map(|t| *t as i32).sum();
        assert!(peak < start_peak, "peak never decayed: {} -> {}", start_peak, peak);
        assert!(warm >= 3, "heat never reached neighbours: {} warm cells", warm);
        assert!((sum - total).abs() <= n as i32, "heat was not conserved: {} -> {}", total, sum);
    }

    #[test]
    fn phases_preserve_water_cells() {
        let mut u = Universe::new(1, 1);
        u.cells[0].species = Species::Water;
        for (temp, expected) in [(-10, Species::Ice), (10, Species::Water), (120, Species::Steam), (70, Species::Water)].iter().cloned() {
            u.temperatures[0] = temp;
            step(&mut u);
            assert_eq!(u.cells[0].species, expected);
        }
        u.cells[0].species = Species::Lava;
        u.temperatures[0] = 600;
        step(&mut u);
        assert_eq!(u.cells[0].species, Species::Stone);
    }

    #[test]
    fn movement_and_undo_keep_temperature() {
        let mut u = Universe::new(2, 1);
        u.cells[0].species = Species::Water;
        u.temperatures = vec![70, 20];
        u.push_undo();
        let cell: Cell = u.cells[0];
        SandApi { x: 0, y: 0, universe: &mut u }.move_to(1, 0, cell, false);
        assert_eq!(u.temperatures, vec![20,70]);
        assert_eq!(u.cells[1].species, Species::Water);
        u.pop_undo();
        assert_eq!(u.temperatures, vec![70,20]);
        assert_eq!(u.cells[0].species, Species::Water);
    }
}
