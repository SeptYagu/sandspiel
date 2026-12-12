//! Closed, particle-count-conserving water cycle. Constant sunlight and a
//! simplified altitude gradient, not a quantitative atmospheric model.
use super::{Species, Universe};
use rand::Rng;

// Distinguish cool evaporated moisture from the existing hot steam.
pub const HUMID_VAPOR: u8 = 128;

pub fn ambient_at(y: usize, h: usize) -> i16 {
    if h <= 1 { return 20; }
    8 + (12 * y / (h - 1)) as i16
}

pub fn step(u: &mut Universe) {
    let w = u.width as usize;
    let h = u.height as usize;
    for x in 0..w {
        let mut light: u8 = 100;
        for y in 0..h {
            let i = x*h+y;
            let species = u.cells[i].species;
            match species {
                Species::Empty | Species::Gas => {},
                Species::Steam if u.cells[i].rb == HUMID_VAPOR => {
                    let t = &mut u.temperatures[i];
                    let diff = *t - ambient_at(y,h);
                    // Moist air approaches the local atmospheric temperature.
                    if diff != 0 { *t -= if diff.abs() < 8 { diff.signum() } else { diff / 8 }; }
                    if y < h/3 && *t <= 25 {
                        u.cells[i].species = Species::Cloud;
                        u.cells[i].rb = 0;
                    }
                },
                Species::Steam => {},
                Species::Cloud => {
                    light = light.saturating_sub(18);
                    let age = u.cells[i].rb.saturating_add(1);
                    u.cells[i].rb = age;
                    let threshold = 10 + u.cells[i].ra % 10;
                    // A cloud releases existing droplets, never creates water.
                    if age >= threshold && (y+1 == h || u.cells[i+1].species != Species::Cloud) {
                        u.cells[i].species = Species::Water;
                        u.cells[i].rb = 0;
                    }
                },
                Species::Water => {
                    // Only the first exposed water surface in a column receives sun.
                    if light >= 35 {
                        let t = &mut u.temperatures[i];
                        if *t >= 0 && *t < 30 { *t += 1; }
                        if *t >= 15 && *t < 100 && y > 0 && u.cells[i-1].species == Species::Empty {
                            let chance = if *t >= 25 { 16 } else { 32 };
                            if u.rng.gen_range(0..chance) == 0 {
                                u.cells[i].species = Species::Steam;
                                u.cells[i].rb = HUMID_VAPOR;
                                *t -= 2;
                            }
                        }
                    }
                    light = 0;
                },
                Species::Plant | Species::Seed | Species::Fungus => {
                    super::botany::step_cell(u,x,y,light);
                    if u.cells[i].species==Species::Plant { light=light.saturating_sub(28); }
                    else if u.cells[i].species!=Species::Empty { light=light.saturating_sub(12); }
                },
                Species::Soil => {
                    // Moisture evaporates from sunlit soil into a free air cell.
                    if light >= 35 && y > 0 && u.cells[i].rb > 0 &&
                        u.temperatures[i] >= 15 && u.cells[i-1].species == Species::Empty &&
                        u.rng.gen_range(0..32) == 0 {
                        u.cells[i].rb -= 1;
                        u.temperatures[i] -= 1;
                        u.cells[i-1] = super::Cell { species: Species::Steam, ra: 110, rb: HUMID_VAPOR, clock: u.generation };
                        u.temperatures[i-1] = u.temperatures[i];
                    }
                    light = 0;
                },
                Species::Ice => {
                    if light >= 35 && u.temperatures[i] < 2 { u.temperatures[i] += 1; }
                    light = 0;
                },
                _ => { light = 0; }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cell, Wind};
    fn cell(s: Species) -> Cell { Cell { species:s, ra:111, rb:0, clock:0 } }
    fn count(u: &Universe, s: Species) -> usize { u.cells.iter().filter(|c| c.species == s).count() }

    #[test]
    fn altitude_gradient_and_shade() {
        assert_eq!(ambient_at(0,100),8);
        assert_eq!(ambient_at(99,100),20);
        let mut u = Universe::new(2,4);
        u.cells[2] = cell(Species::Water);
        u.cells[4] = cell(Species::Wall);
        u.cells[6] = cell(Species::Water);
        step(&mut u);
        assert_eq!(u.temperatures[2],21);
        assert_eq!(u.temperatures[6],20);
    }

    #[test]
    fn lake_evaporates_forms_clouds_rains_without_changing_water_count() {
        let w = 32usize;
        let h = 40usize;
        let mut u = Universe::new(w as i32,h as i32);
        for wind in u.winds.iter_mut() {
            *wind = Wind { dx:126, dy:126, pressure:0, density:0 };
        }
        for x in 0..w {
            for y in 30..h { u.cells[x*h+y] = cell(Species::Water); }
        }
        let total = count(&u,Species::Water);
        let (mut vapor,mut cloud,mut rain) = (false,false,false);
        for _ in 0..1600 {
            u.tick();
            vapor |= count(&u,Species::Steam)>0;
            cloud |= count(&u,Species::Cloud)>0;
            if cloud {
                rain |= (0..w).any(|x| (0..h/3).any(|y| u.cells[x*h+y].species==Species::Water));
            }
            assert_eq!(count(&u,Species::Water)+count(&u,Species::Ice)+count(&u,Species::Steam)+count(&u,Species::Cloud),total);
        }
        assert!(vapor && cloud && rain, "vapor={} cloud={} rain={}",vapor,cloud,rain);
    }
}
