//! Optional read-only inventory of modeled mineral units. These are stocks,
//! not transfers, bioavailable nutrients, or a prediction of root uptake.
use super::{botany, water_ledger::SHALLOW_SOIL_DEPTH, Cell, Species::*, Universe};

// The existing total census and optional breakdown share this accounting:
// a plant, seed, fungus or animal also carries one structural mineral.
#[inline]
pub(super) fn modeled_units(c: Cell) -> (u32, u32) {
    match c.species {
        Water | Ice | Steam | Cloud => (1, 0),
        Soil => (c.rb as u32, c.ra as u32),
        Plant | Seed | Fungus | Mite | Predator | TreeSeed | TreeRoot | TreeStem | TreeLeaf =>
            (botany::water(c.rb) as u32, 1 + botany::nutrient(c.rb) as u32),
        Organic => (botany::water(c.ra) as u32, botany::nutrient(c.ra) as u32),
        Wood => (0, 4),
        _ => (0, 0),
    }
}

pub(super) fn census(u: &Universe) -> Vec<u32> {
    // Fixed UI order: shallow/deep soil, grass, grass seed, trees, fungi,
    // animals, organic material, classic dead wood.
    let mut n = [0u32; 9];
    for column in u.cells.chunks(u.height.max(1) as usize) {
        let mut depth = 0;
        for &c in column {
            if c.species == Soil {
                depth += 1;
                let i = if depth > SHALLOW_SOIL_DEPTH { 1 } else { 0 };
                n[i] += modeled_units(c).1;
                continue;
            }
            depth = 0;
            let i = match c.species {
                Plant => 2,
                Seed => 3,
                TreeSeed | TreeRoot | TreeStem | TreeLeaf => 4,
                Fungus => 5,
                Mite | Predator => 6,
                Organic => 7,
                Wood => 8,
                _ => continue,
            };
            n[i] += modeled_units(c).1;
        }
    }
    let [seed, organic] = u.shared_bed.mineral_storage();
    n[3] += seed;
    n[7] += organic;
    n.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Species;
    #[test]
    fn mineral_ledger_counts_both_physical_layers_without_writes() {
        let h = 12;
        let mut u = Universe::new(4, h as i32);
        let mut set = |x: usize, y: usize, species: Species, ra, rb| {
            u.cells[x * h + y] = Cell { species, ra, rb, clock: 0 };
        };
        for y in 1..8 { set(0, y, Soil, y as u8, 4); }
        set(1, 0, Soil, 7, 4);
        set(1, 6, Soil, 9, 4);
        set(2, 5, Plant, 60, botany::pack(3, 2));
        set(3, 5, Plant, 60, botany::pack(3, 0));
        set(2, 6, Soil, 0, 4);
        set(3, 6, Soil, 0, 4);
        set(1, 1, Seed, 30, botany::pack(1, 4));
        for (y, species) in [TreeSeed, TreeRoot, TreeStem, TreeLeaf].iter().copied().enumerate() {
            set(2, y, species, 50, botany::pack(1, (y + 1) as u8));
        }
        set(3, 0, Fungus, 60, botany::pack(1, 5));
        set(3, 1, Mite, 65, botany::pack(1, 3));
        set(3, 2, Predator, 65, botany::pack(1, 4));
        set(3, 8, Organic, botany::pack(1, 2), 42);
        set(3, 9, Wood, 0, 0);
        set(3, 10, Water, 9, 3);
        let words = vec![
            (2 * h + 5) as u32,
            u32::from_le_bytes([Seed as u8, 30, botany::pack(1, 7), 0]),
            (1 << 16) | 20,
            (3 * h + 5) as u32,
            u32::from_le_bytes([Organic as u8, botany::pack(1, 6), 42, 0]),
            20,
        ];
        assert!(u.restore_shared_bed_checkpoint(words.clone()));
        let stats = u.ecology_stats();
        let before = (u.cells.clone(), u.temperatures.clone(), u.birth.clone(),
                      u.simulation_ticks(), u.simulation_random_state());
        let buckets = u.ecology_mineral_ledger();
        assert_eq!(buckets, vec![26, 18, 4, 13, 14, 6, 9, 8, 4]);
        assert_eq!(buckets.iter().sum::<u32>(), stats[26]);
        assert_eq!(stats[26], 102);
        assert_eq!(u.ecology_stats(), stats);
        assert_eq!(u.shared_bed_checkpoint(), words);
        assert_eq!((u.cells.clone(), u.temperatures.clone(), u.birth.clone(),
                    u.simulation_ticks(), u.simulation_random_state()), before);
        assert_eq!(Universe::new(3, 3).ecology_mineral_ledger(), vec![0; 9]);
        println!("MINERAL_LEDGER_NATIVE 26,18,4,13,14,6,9,8,4 total=102 two-layer unchanged");
    }
}
