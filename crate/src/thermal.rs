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

fn divisor(a: Species, b: Species) -> i32 {
    if a == Species::Wall || b == Species::Wall { 24 }
    else if a == Species::Empty || b == Species::Empty { 12 }
    else { 4 }
}

fn exchange(u: &mut Universe, a: usize, b: usize) {
    let delta = (u.temperatures[a] as i32 - u.temperatures[b] as i32) / divisor(u.cells[a].species, u.cells[b].species);
    u.temperatures[a] -= delta as i16;
    u.temperatures[b] += delta as i16;
}

pub fn step(u: &mut Universe) {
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
    let ticks=u.simulation_ticks;
    for (i, c) in u.cells.iter_mut().enumerate() {
        let t = &mut u.temperatures[i];
        // Approximate exchange with ambient air, and hysteresis to prevent
        // unstable oscillations at the freezing/boiling points.
        let air = super::climate::ambient_at_time(i % h, h, ticks);
        if c.species == Species::Empty && (*t - air).abs() > 1 {
            let diff = *t - air;
            *t -= if diff.abs() < 64 { diff.signum() } else { diff / 64 };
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cell, SandApi};
    #[test]
    fn conduction_conserves_pair_heat() {
        let mut u = Universe::new(2, 1);
        u.cells[0].species = Species::Water;
        u.cells[1].species = Species::Ice;
        u.temperatures = vec![100, -20];
        exchange(&mut u, 0, 1);
        assert_eq!(u.temperatures, vec![70, 10]);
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
