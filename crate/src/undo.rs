//! Immutable checkpoints share unchanged fields of each run independently.
//! A change to temperature must not copy cell contents or birth stamps.
use super::{weather::Climate, Cell, SimulationRandom, Universe};
use std::{
    mem::{size_of, size_of_val},
    rc::Rc,
};

const RUN: usize = 512;

struct Block {
    cells: Rc<[Cell]>,
    heat: Rc<[i16]>,
    birth: Rc<[u16]>,
}

pub(super) struct Snapshot {
    blocks: Vec<Block>,
    pub id: u32,
    pub thermal_tick: u8,
    pub simulation_ticks: u32,
    pub generation: u8,
    pub rng: SimulationRandom,
    pub climate: Climate,
    pub shared_bed: super::shared_bed::Bank,
    pub birth_observation: super::birth_observation::BirthObservation,
    pub grass_observation: super::grass_observation::GrassGerminationObservation,
    pub grass_seed_birth_observation: super::grass_observation::GrassSeedBirthObservation,
    pub death_observation: super::death_observation::DeathObservation,
}

// Charge the vector, weather arrays, and two counters plus an allocation
// allowance for each independent Rc. The last run is stored at actual length.
const RC_BYTES: usize = 2 * size_of::<usize>() + 16;

fn overhead(blocks: usize, climate: &Climate) -> usize {
    size_of::<Snapshot>() + blocks * size_of::<Block>() + 14 * climate.air.len() + 7 * 16
}

fn capture_field<T: Copy + Eq>(
    data: &[T],
    previous: Option<&Rc<[T]>>,
    bytes: &mut usize,
) -> Rc<[T]> {
    if let Some(prev) = previous {
        if prev.as_ref() == data {
            return Rc::clone(prev);
        }
    }
    *bytes += RC_BYTES + size_of_val(data);
    Rc::from(data)
}

fn released_field<T>(data: &Rc<[T]>) -> usize {
    if Rc::strong_count(data) == 1 {
        RC_BYTES + size_of_val(data.as_ref())
    } else {
        0
    }
}

impl Snapshot {
    pub fn full_cost(u: &Universe) -> usize {
        let n = u.cells.len().div_ceil(RUN);
        overhead(n, &u.climate)
            + n * 3 * RC_BYTES
            + size_of_val(u.cells.as_slice())
            + size_of_val(u.temperatures.as_slice())
            + size_of_val(u.birth.as_slice())
            + u.shared_bed.len_bytes()
    }

    pub fn capture(u: &Universe, id: u32) -> (Self, usize) {
        Self::capture_against(u, id, u.undo_stack.front())
    }

    pub fn capture_against(u: &Universe, id: u32, previous: Option<&Self>) -> (Self, usize) {
        let mut blocks = Vec::with_capacity(u.cells.len().div_ceil(RUN));
        let mut bytes = overhead(blocks.capacity(), &u.climate) + u.shared_bed.len_bytes();
        for (k, cells) in u.cells.chunks(RUN).enumerate() {
            let start = k * RUN;
            let end = start + cells.len();
            let prev = previous.map(|state| &state.blocks[k]);
            blocks.push(Block {
                cells: capture_field(cells, prev.map(|b| &b.cells), &mut bytes),
                heat: capture_field(&u.temperatures[start..end], prev.map(|b| &b.heat), &mut bytes),
                birth: capture_field(&u.birth[start..end], prev.map(|b| &b.birth), &mut bytes),
            });
        }
        let state = Self {
            id,
            blocks,
            thermal_tick: u.thermal_tick,
            simulation_ticks: u.simulation_ticks,
            generation: u.generation,
            rng: u.rng.clone(),
            climate: u.climate.clone(),
            shared_bed:u.shared_bed.clone(),
            birth_observation: u.birth_observation.clone(),
            grass_observation: u.grass_observation.clone(),
            grass_seed_birth_observation: u.grass_seed_birth_observation.clone(),
            death_observation: u.death_observation.clone(),
        };
        (state, bytes)
    }

    pub fn released(&self) -> usize {
        let mut bytes = overhead(self.blocks.capacity(), &self.climate) + self.shared_bed.len_bytes();
        for b in &self.blocks {
            bytes += released_field(&b.cells) + released_field(&b.heat) + released_field(&b.birth);
        }
        bytes
    }

    pub fn restore_arrays(&self, u: &mut Universe) {
        for (k, b) in self.blocks.iter().enumerate() {
            let start = k * RUN;
            let end = start + b.cells.len();
            u.cells[start..end].copy_from_slice(&b.cells);
            u.temperatures[start..end].copy_from_slice(&b.heat);
            u.birth[start..end].copy_from_slice(&b.birth);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::EMPTY_CELL;

    #[test]
    fn unchanged_fields_share_storage_even_in_a_partial_run() {
        let mut u = Universe::new(19, 27); // 512 cells plus one tail cell
        let full = Snapshot::full_cost(&u);
        u.push_undo();
        assert_eq!(u.undo_history_bytes(), full);
        let fixed = overhead(2, &u.climate);
        u.temperatures[RUN] = -17;
        u.push_undo();
        assert_eq!(u.undo_history_bytes(), full + fixed + RC_BYTES + size_of::<i16>());
        u.birth[RUN] = 54;
        u.push_undo();
        u.cells[RUN].species = super::super::Species::Water;
        u.push_undo();
        let h = &u.undo_stack;
        for (i, state) in h.iter().enumerate().take(3) {
            let a = &state.blocks[1];
            let b = &h[i + 1].blocks[1];
            assert_eq!(Rc::ptr_eq(&a.cells, &b.cells), i != 0);
            assert_eq!(Rc::ptr_eq(&a.birth, &b.birth), i != 1);
            assert_eq!(Rc::ptr_eq(&a.heat, &b.heat), i != 2);
        }
        u.reset();
        for i in 0..4 {
            assert!(u.pop_undo());
            assert_eq!(u.cells[RUN].species == super::super::Species::Water, i == 0);
            assert_eq!(u.birth[RUN], if i <= 1 { 54 } else { 0 });
            assert_eq!(u.temperatures[RUN], if i <= 2 { -17 } else { 20 });
        }
        assert_eq!(u.undo_history_bytes(), 0);
    }

    #[test]
    fn heat_only_edits_retain_history_under_the_smallest_budget() {
        for size in [300, 450] {
            let mut u = Universe::new(size, size);
            u.set_undo_budget_mib(16);
            for tick in 0..52 {
                u.temperatures.fill(tick);
                u.push_undo();
                assert!(u.undo_history_bytes() <= 16 * 1024 * 1024);
            }
            let depth = u.undo_depth();
            assert!(depth >= if size == 300 { 50 } else { 30 });
            for tick in (52 - depth..52).rev() {
                assert!(u.pop_undo());
                assert!(u.temperatures.iter().all(|&v| v == tick as i16));
            }
            assert_eq!(u.undo_history_bytes(), 0);
        }
    }

    #[test]
    fn trimming_shared_history_releases_only_the_last_owner() {
        let mut u = Universe::new(300, 300);
        u.set_undo_budget_mib(64);
        // Change ages and temperature everywhere but keep the same cells.
        // Retaining 50 such records should take under 20 MiB.
        for i in 1..=52 {
            u.birth.fill(i);
            u.temperatures.fill(i as i16);
            u.push_undo();
        }
        assert_eq!(u.undo_depth(), 50);
        assert!(u.undo_history_bytes() < 20 * 1024 * 1024);
        assert!(u.undo_history_bytes() > 16 * 1024 * 1024);
        u.set_undo_budget_mib(16);
        assert!(u.undo_history_bytes() <= 16 * 1024 * 1024);
        assert!((40..50).contains(&u.undo_depth()));
        let mut i = 52;
        while u.pop_undo() {
            assert_eq!(u.birth[0], i);
            assert_eq!(u.temperatures.last(), Some(&(i as i16)));
            assert_eq!(u.cells.last(), Some(&EMPTY_CELL));
            i -= 1;
        }
        assert_eq!(u.undo_history_bytes(), 0);
    }

    #[test]
    fn dense_edits_evict_oldest_within_each_budget() {
        for mib in [16,32,64] {
            let mut u=Universe::new(450,450);
            u.set_undo_budget_mib(mib);
            for i in 1..=52 {
                u.cells.fill(Cell { ra: i as u8, ..EMPTY_CELL });
                u.birth.fill(i);
                u.temperatures.fill(i as i16);
                u.simulation_ticks=i as u32;
                u.push_undo();
                assert!(u.undo_history_bytes()<=mib*1024*1024);
            }
            assert!(u.undo_depth()>=9 && u.undo_depth()<50);
            assert!(!u.has_undo(1));
            let mut expected=52;
            while u.pop_undo() {
                assert_eq!(u.simulation_ticks,expected as u32);
                assert_eq!(u.cells[0].ra, expected as u8);
                assert_eq!(u.birth.last(),Some(&expected));
                assert_eq!(u.temperatures[0],expected as i16);
                expected-=1;
            }
            assert_eq!(u.undo_history_bytes(),0);
        }
    }

    #[test]
    fn checkpoints_survive_play_and_branch_after_undo() {
        let mut u=Universe::new(32,31);
        let rng=u.simulation_random_state();
        let weather=u.weather_checkpoint();
        let first=u.push_undo();
        u.paint(5,5,3,super::super::Species::Water);
        for _ in 0..300 {u.tick();}
        let cells=u.cells.clone();
        let temps=u.temperatures.clone();
        let second=u.push_undo();
        u.reset();
        assert_eq!(u.pop_undo_checkpoint(),second);
        assert_eq!(u.cells,cells);
        assert_eq!(u.temperatures,temps);
        assert_eq!(u.simulation_ticks,300);
        u.push_undo();
        u.reset();
        assert!(u.pop_undo());
        assert_eq!(u.pop_undo_checkpoint(),first);
        assert_eq!(u.simulation_ticks,0);
        assert_eq!(u.weather_checkpoint(),weather);
        assert_eq!(u.simulation_random_state(),rng);
        assert!(u.cells.iter().all(|c|*c==EMPTY_CELL));
        assert_eq!(u.undo_history_bytes(),0);
    }
    #[test]
    fn edit_timeline_undo_redo_and_fork_restore_the_same_state() {
        use super::super::Species;
        let mut u=Universe::new(40,36);
        let before=u.push_undo();
        u.paint(15,14,5,Species::Water);
        for _ in 0..240 {u.tick();}
        let after_cells=u.cells.clone();
        let after_heat=u.temperatures.clone();
        let after_birth=u.birth.clone();
        let after_weather=u.weather_checkpoint();
        let after_rng=u.simulation_random_state();
        let after_thermal=u.thermal_tick;
        let after=u.push_undo();
        u.reset();
        u.paint(9,15,4,Species::Wall);
        let cleared=u.cells.clone();
        assert_eq!(u.undo_edit_checkpoint(),after);
        assert_eq!(u.cells,after_cells);
        assert_eq!(u.undo_edit_checkpoint(),before);
        assert_eq!(u.simulation_ticks(),0);
        assert_eq!(u.undo_edit_checkpoint(),0);
        let next=u.top_redo_checkpoint();
        assert_ne!(next,0);
        assert_eq!(u.redo_edit_checkpoint(),next);
        assert_eq!(u.cells,after_cells);
        assert_eq!(u.temperatures,after_heat);
        assert_eq!(u.birth,after_birth);
        assert_eq!(u.weather_checkpoint(),after_weather);
        assert_eq!(u.simulation_random_state(),after_rng);
        assert_eq!(u.thermal_tick,after_thermal);
        assert_eq!(u.simulation_ticks(),240);
        u.redo_edit_checkpoint();
        assert_eq!(u.cells,cleared);
        assert_eq!(u.redo_edit_checkpoint(),0);
        u.undo_edit_checkpoint();
        let old_future=u.top_redo_checkpoint();
        assert_ne!(old_future,0);
        u.push_undo();
        u.paint(7,25,3,Species::Sand);
        assert_eq!(u.redo_edit_checkpoint(),0);
        assert!(!u.has_edit_checkpoint(old_future));
        u.flush_undos();
        assert_eq!(u.undo_history_bytes(),0);
    }

    #[test]
    fn redo_exchanges_share_one_dense_history_budget() {
        let mut u=Universe::new(450,450);
        u.set_undo_budget_mib(16);
        for i in 1..=52 {
            u.cells.fill(Cell{ra:i,..EMPTY_CELL});
            u.temperatures.fill(i as i16);
            u.birth.fill(i as u16);
            u.push_undo();
        }
        u.cells.fill(Cell{ra:53,..EMPTY_CELL});
        for _ in 0..5 {
            assert_ne!(u.undo_edit_checkpoint(),0);
            assert!(u.undo_history_bytes()<=16*1024*1024);
        }
        for _ in 0..5 {
            assert_ne!(u.redo_edit_checkpoint(),0);
            assert!(u.undo_history_bytes()<=16*1024*1024);
        }
        assert_eq!(u.cells[0].ra,53);
        assert_eq!(u.redo_depth(),0);
        while u.pop_undo() {}
        assert_eq!(u.undo_history_bytes(),0);
    }

}
