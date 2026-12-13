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
    u.temperatures[a] -= delta as i16;
    u.temperatures[b] += delta as i16;
}

#[cfg(test)]
pub fn step(u: &mut Universe) {
    run::<true>(u);
}

pub(super) fn run<const COLUMNS:bool>(u:&mut Universe) {
    // Disjoint adjacent pairs, alternating axis and parity. Each bond is
    // visited once per eight simulation ticks, without a diffusion buffer.
    let phase = (u.thermal_tick / 2) % 4;
    let w = u.width as usize;
    let h = u.height as usize;
    if phase < 2 {
        for x in ((phase as usize)..w.saturating_sub(1)).step_by(2) {
            for y in 0..h { exchange(u, x*h+y, (x+1)*h+y); }
        }
    } else {
        for x in 0..w {
            for y in (((phase-2) as usize)..h.saturating_sub(1)).step_by(2) {
                exchange(u, x*h+y, x*h+y+1);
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

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cell, SandApi};

    fn fill(u: &mut Universe, s: Species, t: i16) {
        for c in u.cells.iter_mut() { c.species = s; c.rb = 0; }
        for temp in u.temperatures.iter_mut() { *temp = t; }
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
