//! Optional census, separate from the step loop and the serialized history.
//! Compartments are disjoint; these are modeled water units, not counts of
//! wet cells or an estimate of water accessible to roots.
use super::{botany, Species, Universe};

pub(super) const SHALLOW_SOIL_DEPTH: usize = 4;

pub(super) fn census(u: &Universe) -> Vec<u32> {
    let mut water = [0u32; 8];
    // Cells are stored column-major. Each non-soil cell resets the local
    // profile, including a gap in a cave or beneath a detached bank.
    let height = u.height.max(1) as usize;
    for column in u.cells.chunks(height) {
        let mut soil_depth = 0;
        for c in column {
            if c.species == Species::Soil {
                soil_depth += 1;
                let compartment = if soil_depth <= SHALLOW_SOIL_DEPTH { 4 } else { 5 };
                water[compartment] += c.rb as u32;
                continue;
            }
            soil_depth = 0;
            match c.species {
                Species::Water => water[0] += 1,
                Species::Ice => water[1] += 1,
                Species::Steam => water[2] += 1,
                Species::Cloud => water[3] += 1,
                Species::Organic => water[7] += botany::water(c.ra) as u32,
                Species::Plant | Species::Seed | Species::Fungus | Species::Mite |
                Species::Predator | Species::TreeSeed | Species::TreeRoot |
                Species::TreeStem | Species::TreeLeaf => water[6] += botany::water(c.rb) as u32,
                _ => {},
            }
        }
    }
    u.shared_bed.water_into(&mut water);
    water.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, EMPTY_CELL};

    fn cell(species: Species, ra: u8, rb: u8) -> Cell {
        Cell { species, ra, rb, clock: 0 }
    }

    #[test]
    fn water_ledger_compartments_are_disjoint_and_match_published_total() {
        let mut u = Universe::new(4,12);
        for y in 0..8 {
            u.cells[y] = cell(Species::Soil,4,1);
        }
        u.cells[0] = EMPTY_CELL;
        u.cells[4] = cell(Species::Soil,4,6);
        // Second column: first run tests column reset, second tests gap reset.
        u.cells[12] = cell(Species::Soil,4,3);
        u.cells[18] = cell(Species::Soil,4,4);
        for (offset, species) in [Species::Water, Species::Ice, Species::Steam, Species::Cloud].iter().enumerate() {
            u.cells[24+offset] = cell(*species,0,0);
        }
        for (offset, species) in [
            Species::Plant, Species::Seed, Species::Fungus, Species::Mite, Species::Predator,
            Species::TreeSeed, Species::TreeRoot, Species::TreeStem, Species::TreeLeaf,
        ].iter().enumerate() {
            u.cells[36+offset] = cell(*species,80,botany::pack(3,2));
        }
        u.cells[45] = cell(Species::Organic,botany::pack(4,2),42);
        u.cells[46] = cell(Species::Wood,0,0);
        let before = (u.cells.clone(),u.simulation_ticks(),u.ecology_stats());
        let water = u.ecology_water_ledger();
        assert_eq!(water, [1,1,1,1,16,3,27,4]);
        assert_eq!(water.iter().sum::<u32>(), before.2[25]);
        assert_eq!((u.cells.clone(),u.simulation_ticks(),u.ecology_stats()),before);
    }

    #[test]
    fn water_ledger_tracks_real_soil_absorption_without_inventing_water() {
        let mut u = Universe::new(4,6);
        u.cells[2] = cell(Species::Soil,6,2);
        u.cells[3] = cell(Species::Water,0,0);
        assert_eq!(u.ecology_water_ledger(),[1,0,0,0,2,0,0,0]);
        crate::soil::absorb(&mut u,2,3);
        assert_eq!(u.ecology_water_ledger(),[0,0,0,0,3,0,0,0]);
        assert_eq!(u.ecology_stats()[25],3);
    }

    #[test]
    fn water_ledger_reports_empty_without_changing_stats_shape() {
        let u = Universe::new(3,5);
        assert_eq!(u.ecology_water_ledger(),[0;8]);
        assert_eq!(u.ecology_stats().len(),31);
    }
}
