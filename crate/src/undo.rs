//! Immutable, independently restorable checkpoints. Adjacent edits share
//! equal runs of cells, temperatures and ages, never mutable world storage.
use super::{Cell, Universe, SimulationRandom, weather::Climate, EMPTY_CELL};
use std::{mem::size_of, rc::Rc};

const RUN:usize=512;
struct Block {
    cells:[Cell;RUN],
    heat:[i16;RUN],
    birth:[u16;RUN],
}

pub(super) struct Snapshot {
    blocks:Vec<Rc<Block>>,
    pub id:u32,
    pub thermal_tick:u8,
    pub simulation_ticks:u32,
    pub generation:u8,
    pub rng:SimulationRandom,
    pub climate:Climate,
}

// Include both Rc counters and allow for allocator alignment. A final
// partial block is charged in full. These are history bytes, not total WASM.
const BLOCK_BYTES:usize=size_of::<Block>()+2*size_of::<usize>()+16;
fn overhead(blocks:usize, climate:&Climate)->usize {
    // humidity + cloud + two i16 winds + two u32 air counters.
    size_of::<Snapshot>()+blocks*size_of::<Rc<Block>>()+14*climate.air.len()+7*16
}

impl Snapshot {
    pub fn full_cost(u:&Universe)->usize {
        let n=u.cells.len().div_ceil(RUN);
        overhead(n,&u.climate)+n*BLOCK_BYTES
    }

    pub fn capture(u:&Universe,id:u32)->(Self,usize) {
        let mut blocks=Vec::with_capacity(u.cells.len().div_ceil(RUN));
        let mut bytes=overhead(blocks.capacity(),&u.climate);
        for (k,cells) in u.cells.chunks(RUN).enumerate() {
            let n=cells.len();
            let start=k*RUN;
            let heat=&u.temperatures[start..start+n];
            let birth=&u.birth[start..start+n];
            if let Some(prev)=u.undo_stack.front() {
                let b=&prev.blocks[k];
                if &b.cells[..n]==cells && &b.heat[..n]==heat && &b.birth[..n]==birth {
                    blocks.push(Rc::clone(b));
                    continue;
                }
            }
            let mut b=Block{cells:[EMPTY_CELL;RUN],heat:[0;RUN],birth:[0;RUN]};
            b.cells[..n].copy_from_slice(cells);
            b.heat[..n].copy_from_slice(heat);
            b.birth[..n].copy_from_slice(birth);
            blocks.push(Rc::new(b));
            bytes+=BLOCK_BYTES;
        }
        (Self{id,blocks,thermal_tick:u.thermal_tick,simulation_ticks:u.simulation_ticks,
            generation:u.generation,rng:u.rng.clone(),climate:u.climate.clone()},bytes)
    }

    pub fn released(&self)->usize {
        overhead(self.blocks.capacity(),&self.climate)+
            self.blocks.iter().filter(|b|Rc::strong_count(b)==1).count()*BLOCK_BYTES
    }

    pub fn restore_arrays(&self,u:&mut Universe) {
        for (k,b) in self.blocks.iter().enumerate() {
            let start=k*RUN;
            let end=(start+RUN).min(u.cells.len());
            let n=end-start;
            u.cells[start..end].copy_from_slice(&b.cells[..n]);
            u.temperatures[start..end].copy_from_slice(&b.heat[..n]);
            u.birth[start..end].copy_from_slice(&b.birth[..n]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_edits_evict_oldest_within_each_budget() {
        for mib in [16,32,64] {
            let mut u=Universe::new(450,450);
            u.set_undo_budget_mib(mib);
            for i in 1..=52 {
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
}
