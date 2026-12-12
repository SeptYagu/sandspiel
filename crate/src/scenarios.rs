//! Reproducible ecology scenarios shared by regression tests.
//! These build a world directly (no GPU wind, no browser) so that ecology
//! results can be compared across changes.
use super::botany;
use super::{Cell, Species, Universe, Wind};

pub struct Scenario {
    pub u: Universe,
    pub w: usize,
    pub h: usize,
}

impl Scenario {
    pub fn new(w: usize, h: usize) -> Scenario {
        let mut u = Universe::new(w as i32, h as i32);
        for wind in u.winds.iter_mut() {
            *wind = Wind { dx: 126, dy: 126, pressure: 0, density: 0 };
        }
        Scenario { u, w, h }
    }

    pub fn idx(&self, x: usize, y: usize) -> usize { x * self.h + y }

    pub fn set(&mut self, x: usize, y: usize, s: Species) {
        self.set_with(x, y, s, botany::initial_ra(s).unwrap_or(110), 0);
    }

    pub fn set_with(&mut self, x: usize, y: usize, s: Species, ra: u8, rb: u8) {
        let i = self.idx(x, y);
        self.u.cells[i] = Cell { species: s, ra, rb, clock: 0 };
        self.u.temperatures[i] = super::thermal::initial(s);
    }

    pub fn soil(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, water: u8, fert: u8) {
        for x in x0..x1 {
            for y in y0..y1 {
                self.set_with(x, y, Species::Soil, fert, water);
            }
        }
    }

    pub fn count(&self, s: Species) -> usize {
        self.u.cells.iter().filter(|c| c.species == s).count()
    }

    /// Mean stored water per soil cell inside a rectangle.
    pub fn soil_water(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> f32 {
        let mut sum = 0u32;
        let mut n = 0u32;
        for x in x0..x1 {
            for y in y0..y1 {
                let c = self.u.cells[self.idx(x, y)];
                if c.species == Species::Soil { sum += c.rb as u32; n += 1; }
            }
        }
        if n == 0 { 0.0 } else { sum as f32 / n as f32 }
    }

    pub fn run(&mut self, ticks: u32) {
        for _ in 0..ticks { self.u.tick(); }
    }

}

/// The experiment reported in docs/REQUIREMENTS.md ECO-00A: a flat bed of
/// soil with seeds resting on the surface and a fixed amount of water.
/// `depth` soil rows sit on a wall floor; `water_rows` water cells cover it.
pub fn planting_bed(depth: usize, water_rows: usize) -> Scenario {
    let (w, h) = (64usize, 64usize);
    let mut s = Scenario::new(w, h);
    for x in 0..w {
        s.set(x, h - 1, Species::Wall);
    }
    s.soil(0, h - 1 - depth, w, h - 1, 0, super::soil::INITIAL_FERTILITY);
    // Water sits directly on the soil surface.
    for x in 0..w {
        for k in 0..water_rows {
            s.set(x, h - 1 - depth - 1 - k, Species::Water);
        }
    }
    // Thirteen seeds spread across the bed, resting on the soil surface.
    for k in 0..13 {
        let x = 4 + k * 4;
        s.set(x, h - 1 - depth - 1 - water_rows, Species::Seed);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Diagnostic table used while calibrating plant rates. Run with
    /// `cargo test --release -- --ignored --nocapture printing_planting_beds`.
    #[test]
    #[ignore]
    fn print_planting_beds() {
        for (label, depth, water) in [("thin 2 + 2 water", 2, 2), ("deep 15 + 2 water", 15, 2), ("deep 15 + 8 water", 15, 8)] {
            let mut s = planting_bed(depth, water);
            println!("{label}");
            for step in 0..=24 {
                if step > 0 { s.run(600); }
                let st = s.u.ecology_stats();
                println!(
                    "  t={:5} light={:3} plant={:3} seed={:2} water={:3} vapor={:3} cloud={:3} org={:3} W={:4} N={:4}",
                    s.u.simulation_ticks(), s.u.daylight(), s.count(Species::Plant), s.count(Species::Seed),
                    s.count(Species::Water), s.count(Species::Steam), s.count(Species::Cloud),
                    s.count(Species::Organic), st[25], st[26]
                );
            }
        }
    }


    /// The meadow test must not hide a resource leak: water and mineral units
    /// are checked while the bed is soaked and after the grass is established.
    #[test]
    fn watered_bed_conserves_water_and_minerals() {
        let mut s = planting_bed(15, 8);
        let st = s.u.ecology_stats();
        let (water0, nutrient0) = (st[25], st[26]);
        for tick in 0..4800 {
            s.run(1);
            if tick < 400 || tick % 40 == 0 {
                let st = s.u.ecology_stats();
                assert_eq!(st[25], water0, "water leaked at tick {}", tick);
                assert_eq!(st[26], nutrient0, "minerals leaked at tick {}", tick);
            }
        }
    }

    /// Ordinary watering establishes a meadow that survives several days and
    /// produces seeds for the next generation.
    #[test]
    fn watered_bed_becomes_a_persistent_meadow() {
        let mut s = planting_bed(15, 8);
        let mut peak_seed = 0usize;
        for day in 0..2 {
            for _ in 0..4 { s.run(2400); }
            let plant = s.count(Species::Plant);
            peak_seed = peak_seed.max(s.count(Species::Seed));
            assert!(plant > 20, "day {} has only {} plant cells", day + 1, plant);
        }
        assert!(peak_seed > 0, "no seed was produced for the next generation");
    }

    /// A regularly watered bed keeps a living meadow for three days, which is
    /// the normal play loop: water, grass, evapotranspiration, rain.
    #[test]
    fn rainfed_bed_survives_three_days() {
        let mut s = planting_bed(15, 8);
        let st = s.u.ecology_stats();
        let mut expected_water = st[25];
        let nutrient0 = st[26];
        for day in 0..3 {
            for _ in 0..2 { s.run(1200); }
            // Refill the sky as a rain event would.
            let w = s.w;
            for x in 0..w {
                for k in 0..3 { s.set(x, 6 + k, Species::Water); }
            }
            expected_water += (w * 3) as u32;
            for _ in 0..2 { s.run(1200); }
            let st = s.u.ecology_stats();
            assert_eq!(st[25], expected_water, "water accounting broke on day {}", day + 1);
            assert_eq!(st[26], nutrient0, "minerals leaked on day {}", day + 1);
            assert!(s.count(Species::Plant) > 40, "meadow died on day {}: {}", day + 1, s.count(Species::Plant));
        }
    }

    /// Without water nothing sprouts: the drought control for the meadow test.
    #[test]
    fn dry_bed_stays_bare() {
        let mut s = planting_bed(15, 0);
        s.run(4800);
        assert_eq!(s.count(Species::Plant), 0, "plants appeared without water");
        assert_eq!(s.count(Species::Seed), 13, "dry seeds must stay dormant");
    }

    /// A brief watering sprouts grass that then dies back from drought, but the
    /// water and mineral units stay in the world for a later recovery.
    #[test]
    fn drought_kills_the_meadow_without_losing_resources() {
        let mut s = planting_bed(15, 2);
        let st = s.u.ecology_stats();
        let (water0, nutrient0) = (st[25], st[26]);
        let mut peak = 0usize;
        for _ in 0..1200 {
            s.run(8);
            peak = peak.max(s.count(Species::Plant));
            let st = s.u.ecology_stats();
            assert_eq!(st[25], water0, "water leaked during drought");
            assert_eq!(st[26], nutrient0, "minerals leaked during drought");
        }
        assert!(peak > 0, "a light watering never sprouted anything");
        assert_eq!(s.count(Species::Plant), 0, "an unwatered bed cannot stay green");
    }

    /// Grass keeps a moist root zone instead of the surface drying out and
    /// every shoot dying of unreachable groundwater.
    #[test]
    fn watered_bed_keeps_moisture_in_the_rooting_layer() {
        let mut s = planting_bed(15, 8);
        s.run(2400);
        let w = s.w;
        let surface = s.soil_water(0, s.h - 1 - 15, w, s.h - 1 - 15 + 2);
        assert!(surface > 0.5, "rooting layer dried out: {}", surface);
    }
}
