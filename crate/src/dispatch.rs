//! Only writes in the current pass may suppress another visit. The old
//! eight-bit clock remains in the cell for file / texture compatibility.
//! Never persist this scratch space or trust a loaded clock on its own.
#[derive(Default)]
pub(super) struct Marks {
    bits: Vec<u64>,
    touched: Vec<usize>,
    #[cfg(test)]
    pub legacy: bool,
}

impl Marks {
    pub fn new(n:usize)->Self {
        Self {bits:vec![0;n.div_ceil(64)], ..Self::default()}
    }
    #[inline]
    pub fn write(&mut self,i:usize) {
        let k=i/64;
        if self.bits[k]==0 {self.touched.push(k);}
        self.bits[k]|=1<<(i%64);
    }
    pub fn clear(&mut self) {
        for k in self.touched.drain(..) {self.bits[k]=0;}
    }
    #[inline]
    pub fn skip(&self,i:usize,clock:u8,generation:u8)->bool {
        if clock!=generation.wrapping_add(1) {return false;}
        #[cfg(test)]
        if self.legacy {return true;}
        self.bits[i/64] & (1<<(i%64)) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Universe,Species,Cell,Wind};
    use super::Marks;
    #[test]
    fn sparse_marks_are_local_to_a_single_pass() {
        let mut marks=Marks::new(450*450);
        for index in [0,1,63,64,64,450*450-1] {
            marks.write(index);
            assert!(marks.skip(index,0,255));
        }
        assert_eq!(marks.touched.len(),3);
        assert!(!marks.skip(65,0,255));
        marks.clear();
        assert!(marks.bits.iter().all(|&x|x==0));
    }

    fn grass(start:u32,clock:u8,legacy:bool)->Universe {
        let mut u=Universe::new(4,4);
        u.confirm_calm_wind();
        u.restore_simulation_ticks(start);
        u.restore_simulation_random_state(16,0,(start*2) as u8);
        u.marks.legacy=legacy;
        for i in [3,7,11,15] {u.cells[i].species=Species::Wall;}
        u.cells[6]=Cell{species:Species::Soil,ra:0,rb:5,clock:0};
        u.cells[5]=Cell{species:Species::Plant,ra:55,rb:0,clock};
        for _ in start..start.div_ceil(128)*128+8 {u.tick();}
        u
    }

    #[test]
    fn wrapped_clocks_do_not_cancel_photosynthesis() {
        for start in [127,128,255,256] {
            let a=grass(start,0,false);
            let b=grass(start,17,false);
            assert_eq!(a.cells[5].ra,b.cells[5].ra);
            assert_eq!(a.cells[5].rb,b.cells[5].rb);
            assert_eq!(a.birth,b.birth);
            assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            if start%128==0 {
                let old=grass(start,17,true);
                assert_eq!((old.cells[5].ra,b.cells[5].ra),(55,78));
            }
        }
    }

    #[test]
    fn moving_water_takes_exactly_one_step_across_rollover() {
        let mut u=Universe::new(1,12);
        u.confirm_calm_wind();
        u.generation=254;
        u.cells[0]=Cell{species:Species::Water,ra:110,rb:0,clock:0};
        u.push_undo();
        u.tick();
        assert_eq!(u.cells[1].species,Species::Water);
        let advanced=u.cells.clone();
        assert!(u.pop_undo());
        u.tick();
        assert_eq!(u.cells,advanced);
        u.tick();
        assert_eq!(u.cells[2].species,Species::Water);
    }

    #[test]
    fn wind_moves_a_stale_particle_once_per_pass() {
        let mut u=Universe::new(8,1);
        u.winds.fill(Wind{dx:126,dy:246,pressure:0,density:0});
        u.cells[0]=Cell{species:Species::Sand,ra:110,rb:0,clock:1};
        u.apply_wind::<true>();
        assert_eq!(u.cells[1].species,Species::Sand);
        assert_eq!(u.cells.iter().filter(|c|c.species==Species::Sand).count(),1);
    }
}
