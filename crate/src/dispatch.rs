//! Only writes in the current pass may suppress another visit. The old
//! eight-bit clock remains in the cell for file / texture compatibility.
//! Never persist this scratch space or trust a loaded clock on its own.
use super::{Cell, SandApi, Species, Universe};

// Keep the live scan order. Each group is inspected only when the cursor
// reaches it, after all movement from earlier groups and neighbouring columns.
// Zero selects the scalar reference in the differential tests.
pub(super) const SPAN: usize = if cfg!(feature = "scalar-particles") { 0 } else { 16 };

// A pair is read by value without requiring alignment, a particular host
// byte order or any unsafe casts. Callers mask the relevant bytes.
#[inline(always)]
fn cell_pair(a: Cell, b: Cell) -> u64 {
    u64::from_le_bytes([
        a.species as u8, a.ra, a.rb, a.clock,
        b.species as u8, b.ra, b.rb, b.clock,
    ])
}

// Empty (0) and Wall (1) alone have no species bits above bit zero.
// Inspect the live span again at every pass, including after edits.
#[inline(always)]
pub(super) fn air_or_wall<const N: usize>(cells: &[Cell]) -> bool {
    let cells = &cells[..N];
    if cfg!(feature = "scalar-air") {
        return cells.iter().fold(0u8, |a, c| a | c.species as u8) <= 1;
    }
    let mut pairs = cells.chunks_exact(2);
    let mut bits = 0;
    for pair in &mut pairs {
        bits |= cell_pair(pair[0], pair[1]);
    }
    bits & 0x000000fe000000fe == 0 &&
        pairs.remainder().iter().all(|c| c.species as u8 <= 1)
}

#[inline(always)]
fn uniform<const N: usize>(cells: &[Cell], kind: Species, still_water: bool) -> bool {
    let cells = &cells[..N];
    let mask = if still_water { 0x00ff00ff00ff00ff } else { 0x000000ff000000ff };
    let expected = kind as u64 * 0x0000000100000001;
    let mut diff = 0u64;
    let mut pairs = cells.chunks_exact(2);
    for pair in &mut pairs {
        diff |= cell_pair(pair[0], pair[1]) ^ expected;
    }
    diff & mask == 0 && pairs.remainder().iter().all(|c|
        c.species == kind && (!still_water || c.rb == 0))
}

// The texture cache belongs to the previous submission, not necessarily
// the last particle pass. Prove both spans uniform before skipping either.
#[inline(always)]
pub(super) fn unchanged_wind_span(cells: &[Cell], cache: &[u8]) -> bool {
    let kind = cells[0].species;
    let id = kind as u8;
    if cells[31].species != kind || cache[0] != id || cache[31] != id {
        return false;
    }
    let expected = u64::from_le_bytes([id; 8]);
    let mut diff = 0;
    for block in cache[..32].chunks_exact(8) {
        diff |= u64::from_le_bytes([
            block[0], block[1], block[2], block[3],
            block[4], block[5], block[6], block[7],
        ]) ^ expected;
    }
    diff == 0 && uniform::<32>(cells, kind, false)
}

// Only these nonporous neighbours rule out every downhill and lateral
// move. In particular, never infer a blocked pore from a solid far exit.
#[inline(always)]
fn blocks_water(kind: Species) -> bool {
    use super::Species::*;
    matches!(kind, Wall | Sand | Water | Ice | Stone | Soil)
}

// Below and both banks must block every move. Each bank may be a
// different solid material. Reject gaps and mixed spans conservatively.
#[inline]
fn enclosed_span<const N:usize>(bank:&[Cell])->bool {
    let kind=bank[0].species;
    blocks_water(kind) && blocks_water(bank[N].species) && uniform::<N>(bank,kind,false)
}

impl Universe {
    #[inline]
    fn enclosed_water(&self, x: i32, y: usize, i: usize) -> bool {
        let h = self.height as usize;
        if x == 0 || x+1 >= self.width || y+1 >= h { return false; }
        let cells = &self.cells;
        blocks_water(cells[i+1].species)
            && blocks_water(cells[i-h].species) && blocks_water(cells[i+h].species)
            && blocks_water(cells[i-h+1].species) && blocks_water(cells[i+h+1].species)
    }

    // The caller checked the live cell below and owns the next visit in
    // this column. A vertical fall into air needs no coordinate lookup or
    // lifetime transfer. Keep the ordinary sampler, including rejections.
    #[inline]
    fn fall_into_air(&mut self, i:usize, mut cell:Cell) {
        self.rng.direction_sample();
        let mut vacancy=super::EMPTY_CELL;
        if cell.species==Species::Water {
            use rand::Rng;
            if self.rng.gen_range(0..20i32)==0 {
                cell.ra=100+self.rng.gen_range(0..50i32) as u8;
            }
            super::porosity::clear_wait(&mut cell);
            // Water swaps even with air. Sand leaves a fresh vacancy.
            vacancy=self.cells[i+1];
        }
        self.move_inert(i,i+1,cell,vacancy);
    }

    // Only for nonliving, unlike materials. Callers have selected the
    // replacement, including clearing any water pore wait on displacement.
    #[inline]
    fn move_inert(&mut self,i:usize,dst:usize,mut cell:Cell,mut vacancy:Cell) {
        let clock=self.generation.wrapping_add(1);
        cell.clock=clock;
        vacancy.clock=clock;
        self.marks.write(dst);
        self.cells[i]=vacancy;
        self.cells[dst]=cell;
        self.birth[i]=0;
        self.birth[dst]=0;
        self.temperatures.swap(i,dst);
    }

    // Both diagonals and the cell below are in bounds. Return the next
    // offset, skipping a freshly marked destination in this column only.
    #[inline]
    fn mineral_step(&mut self,i:usize,h:usize,cell:Cell)->usize {
        use super::Species::*;
        let mut below=self.cells[i+1];
        if cell.species==Sand {
            let left=self.rng.direction_sample()%2==0;
            let diagonal=if left {i+1-h} else {i+1+h};
            if self.cells[diagonal].species==Empty {
                self.move_inert(i,diagonal,cell,super::EMPTY_CELL);
                return 1;
            }
        } else {
            // Stone supported by both upper diagonals never self-writes.
            if self.cells[i-h-1].species==Stone && self.cells[i+h-1].species==Stone {
                return 1;
            }
            if below.species==Empty {
                self.move_inert(i,i+1,cell,super::EMPTY_CELL);
                return 2;
            }
        }
        if matches!(below.species,Water|Gas|Steam|Cloud|Oil|Acid) {
            super::porosity::clear_wait(&mut below);
            self.move_inert(i,i+1,cell,below);
            return 2;
        }
        // A stationary mineral only refreshes its own clock.
        self.cells[i].clock=self.generation.wrapping_add(1);
        1
    }

    pub(super) fn particles<const SKIP: bool, const FAST: bool, const N: usize>(&mut self, x: i32) {
        let h = self.height as usize;
        let column = x as usize * h;
        let mut y = 0;
        let mut misses = 0;
        while y < h {
            let mut end = if N == 0 { h } else { (y + N).min(h) };
            if SKIP && FAST && N != 0 && end - y == N {
                if self.settled::<N>(x, y, column + y) {
                    misses = 0;
                    y = end;
                    continue;
                }
                // Two boundaries are common at a thin layer. After three
                // misses in a row, finish this column in one scalar loop.
                // Reassess at every column, including on the next tick.
                misses += 1;
                if misses == 3 { end = h; }
            }
            // Mixed groups, moving edges and the final short group use
            // the same per-particle dispatch as the ungrouped reference.
            while y < end {
                let i = column + y;
                let cell = self.cells[i];
                if !FAST {
                    self.burns[i] = super::Wind { dx: 0, dy: 0, pressure: 0, density: 0 };
                }
                if !SKIP || !matches!(cell.species, Species::Empty | Species::Wall | Species::Mite | Species::Predator) {
                    if !self.marks.skip(i, cell.clock, self.generation) {
                        #[cfg(test)]
                        let tracking=self.life_trial.is_some();
                        #[cfg(not(test))]
                        let tracking=false;
                        if SKIP && FAST && N!=0 && !cfg!(feature="scalar-fall") && !tracking
                            && matches!(cell.species, Species::Sand | Species::Water)
                            && y+1<h && self.cells[i+1].species==Species::Empty
                        {
                            self.fall_into_air(i,cell);
                            // The destination was just marked. Even across a
                            // group boundary it cannot act again this pass.
                            y+=2;
                            continue;
                        }
                        if SKIP && FAST && N!=0 && !cfg!(feature="scalar-minerals") && !tracking
                            && matches!(cell.species,Species::Sand|Species::Stone)
                            && x>0 && x+1<self.width && y+1<h
                            && self.cells[i+1].species!=Species::Fungus
                            && (if cell.species==Species::Sand {self.cells[i+1].species!=Species::Empty}
                                else {y>0 && self.winds[i].pressure<=120})
                        {
                            y+=self.mineral_step(i,h,cell);
                            continue;
                        }
                        if SKIP && FAST && N != 0 && !cfg!(feature="scalar-enclosed")
                            && cell.species == Species::Water && cell.rb == 0
                            && self.enclosed_water(x, y, i)
                        {
                            // Even when the direction cannot matter, keep all
                            // rejection draws. Still water does not self-write.
                            self.rng.direction_sample();
                        } else {
                            cell.update(SandApi { universe: self, x, y: y as i32 });
                        }
                    }
                }
                y += 1;
            }
        }
    }

    #[inline]
    fn settled<const N: usize>(&mut self, x: i32, y: usize, start: usize) -> bool {
        use super::Species::*;
        let h = self.height as usize;
        let end = start + N;
        let cells = &self.cells;
        let group = &cells[start..end];
        let kind = group[0].species;
        match kind {
            // Empty and Wall are the only two IDs with no bits above bit 0.
            Empty | Wall => return air_or_wall::<N>(group),
            // Wet soil with solid soil beneath it neither falls nor draws
            // a random direction. Dry grains and pore exits need a real visit.
            Soil => return y + N < h && cells[end].species == Soil
                && group.iter().all(|c| c.species == Soil && c.rb != 0),
            Stone if x > 0 && x + 1 < self.width && y > 0 => {
                // update_stone returns before reading pressure in this case.
                return group.iter().all(|c| c.species == Stone)
                    && cells[start-h-1..end-h-1].iter().all(|c| c.species == Stone)
                    && cells[start+h-1..end+h-1].iter().all(|c| c.species == Stone);
            }
            Sand | Water if x > 0 && x + 1 < self.width && y + N < h => {}
            _ => return false,
        }
        // Include both lower diagonals and the two lateral neighbours.
        // Standing water can only take a two-cell step via an empty first
        // cell. Any momentum or pore counter requires the original update.
        let scalar = cfg!(feature = "scalar-settled");
        let banks=kind==Water && !scalar && !cfg!(feature="scalar-banks");
        if banks {
            if !blocks_water(cells[end].species) {return false;}
        } else if cells[end].species != kind { return false; }
        let left = &cells[start-h..=end-h];
        let right = &cells[start+h..=end+h];
        if scalar {
            if !group.iter().all(|c| c.species == kind && (kind != Water || c.rb == 0))
                || !left.iter().all(|c| c.species == kind)
                || !right.iter().all(|c| c.species == kind)
            {
                return false;
            }
        } else {
            // Reject a broken lower diagonal before loading three spans.
            if banks {
                if !uniform::<N>(group,Water,true)
                    || !enclosed_span::<N>(left) || !enclosed_span::<N>(right) {
                    return false;
                }
            } else if left[N].species != kind || right[N].species != kind
                || !uniform::<N>(group, kind, kind == Water)
                || !uniform::<N>(left, kind, false)
                || !uniform::<N>(right, kind, false)
            {
                return false;
            }
            if self.marks.unmarked(start, end) {
                // Nothing in the span can move or observe another draw.
                // Keep the original sampler (including every rejection),
                // without interleaving clock writes or testing each mark.
                let mut rng = self.rng.clone();
                for _ in 0..N { rng.direction_sample(); }
                self.rng = rng;
                if kind == Sand {
                    let clock = self.generation.wrapping_add(1);
                    for cell in &mut self.cells[start..end] { cell.clock = clock; }
                }
                return true;
            }
        }
        // Preserve the actual range sampler, including rejection draws,
        // and the clock written by a stationary sand grain. No marks are
        // generated by a self-write. Marked destinations consume no draws.
        for i in start..end {
            if self.marks.skip(i, self.cells[i].clock, self.generation) { continue; }
            let mut api = SandApi { universe: self, x, y: (y + i - start) as i32 };
            if kind == Water {
                api.rand_dir();
            } else {
                api.rand_dir_2();
                self.cells[i].clock = self.generation.wrapping_add(1);
            }
        }
        true
    }
}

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
    // Conservative check for a nonempty, half-open range. Marks outside
    // the span must not disable the fast path for an entire column.
    #[inline]
    fn unmarked(&self, start: usize, end: usize) -> bool {
        #[cfg(test)]
        if self.legacy { return false; }
        if self.touched.is_empty() { return true; }
        let first = start / 64;
        let last = (end - 1) / 64;
        let low = u64::MAX << (start % 64);
        let high = u64::MAX >> (63 - (end - 1) % 64);
        if first == last { return self.bits[first] & low & high == 0; }
        self.bits[first] & low == 0 && self.bits[last] & high == 0
            && self.bits[first+1..last].iter().all(|&word| word == 0)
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
    fn water_enclosure_checks_live_edges_and_porous_neighbours() {
        use super::super::Species::*;
        let mut u = Universe::new(3, 7);
        let center=10;
        for kind in [Wall, Sand, Water, Ice, Stone, Soil] {
            assert!(!super::super::porosity::porous(kind));
            u.cells.fill(Cell { species: kind, ra: 110, rb: 0, clock: 0 });
            u.cells[center].species=Water;
            assert!(u.enclosed_water(1,3,center));
            assert!(!u.enclosed_water(0,3,3));
            assert!(!u.enclosed_water(2,3,17));
            assert!(!u.enclosed_water(1,6,13));
            for index in [3,4,11,17,18] {
                for other in [Empty, Gas, Oil, Steam, Cloud, Fungus, Plant, Seed,
                    TreeRoot, TreeLeaf, TreeSeed, TreeStem, Wood, Organic, Mite, Predator] {
                    u.cells[index].species=other;
                    assert!(!u.enclosed_water(1,3,center));
                }
                u.cells[index].species=kind;
            }
        }
    }

    #[test]
    fn mineral_contacts_match_scalar_with_diagonals_pressure_and_displaced_water() {
        use super::super::Species::*;
        for kind in [Sand,Stone] {
            for lower in [Empty,Wall,Water,Gas,Steam,Cloud,Oil,Acid,Fungus,Plant,Soil,Ice] {
                for seed in 0..16u32 {
                    let make=|| {
                        let mut u=Universe::new(3,35);
                        u.seed_initial_simulation(seed);
                        u.generation=255;
                        u.cells.fill(Cell{species:Wall,ra:0,rb:0,clock:0});
                        for y in [1,15,31] {
                            let i=35+y;
                            u.cells[i]=Cell{species:kind,ra:112,rb:5,clock:0};
                            u.cells[i+1]=Cell{species:lower,ra:87,rb:192,clock:12};
                            u.temperatures[i]=37;
                            u.temperatures[i+1]=10;
                            u.birth[i+1]=8;
                            u.winds[i].pressure=120+(seed&1) as u8;
                            if seed&2!=0 {u.cells[i-34].species=Empty;}
                            if seed&4!=0 {u.cells[i+36].species=Empty;}
                            if seed&8!=0 {
                                u.cells[i-36].species=Stone;
                                u.cells[i+34].species=Stone;
                            }
                        }
                        u
                    };
                    let (mut base,mut fast)=(make(),make());
                    base.particles::<true,true,0>(1);
                    fast.particles::<true,true,16>(1);
                    assert_eq!(base.cells,fast.cells,"{kind:?} over {lower:?}, seed {seed}");
                    assert_eq!(base.temperatures,fast.temperatures);
                    assert_eq!(base.birth,fast.birth);
                    assert_eq!(base.marks.bits,fast.marks.bits);
                    assert_eq!(base.simulation_random_state(),fast.simulation_random_state());
                }
            }
        }
    }

    #[test]
    fn falling_air_swaps_match_scalar_across_spans_clocks_and_pore_waits() {
        for kind in [Species::Sand,Species::Water] {
            for seed in 1..=32 {
                let make=|| {
                    let mut u=Universe::new(3,99);
                    u.seed_initial_simulation(seed);
                    u.generation=255;
                    u.cells.fill(Cell{species:Species::Wall,ra:0,rb:0,clock:0});
                    for (y,rb) in [(0,0),(15,4),(31,64),(45,128),(63,192),(79,255),(97,0)] {
                        let i=99+y;
                        u.cells[i]=Cell{species:kind,ra:72,rb,clock:0};
                        u.cells[i+1]=Cell{species:Species::Empty,ra:17,rb:5,clock:19};
                        u.temperatures[i]=-5;
                        u.temperatures[i+1]=93;
                        u.birth[i]=15;
                        u.birth[i+1]=45;
                    }
                    u.marks.write(99+45);
                    u
                };
                let (mut base,mut fast)=(make(),make());
                base.particles::<true,true,0>(1);
                fast.particles::<true,true,16>(1);
                assert_eq!(base.cells,fast.cells);
                assert_eq!(base.birth,fast.birth);
                assert_eq!(base.temperatures,fast.temperatures);
                assert_eq!(base.simulation_random_state(),fast.simulation_random_state());
                assert_eq!(base.marks.bits,fast.marks.bits);
                assert_eq!(fast.cells[99+45].species,kind);
                assert_eq!(fast.cells[99+98].species,kind);
            }
        }
    }

    #[test]
    fn mixed_water_matches_scalar_after_opening_a_lateral_exit() {
        let make=|| {
            let mut u=Universe::new(5,35);
            u.cells.fill(Cell {species:Species::Wall,ra:0,rb:0,clock:0});
            for y in 0..35 {
                u.cells[70+y]=Cell {species:Species::Water,ra:110,rb:0,clock:0};
                u.cells[35+y].species=Species::Sand;
                u.cells[105+y].species=Species::Stone;
                u.temperatures[70+y]=y as i16;
            }
            for (i,rb) in [(71,3),(76,64),(83,128),(88,192)] {u.cells[i].rb=rb;}
            u.generation=255;
            u.marks.write(85);
            u
        };
        let (mut base,mut fast)=(make(),make());
        for step in 0..3 {
            if step!=0 {
                for u in [&mut base,&mut fast] {
                    u.generation=u.generation.wrapping_add(2);
                    u.marks.clear();
                    u.cells[105+15+step].species=Species::Empty;
                }
            }
            base.particles::<true,true,0>(2);
            fast.particles::<true,true,16>(2);
            assert_eq!(base.cells,fast.cells);
            assert_eq!(base.birth,fast.birth);
            assert_eq!(base.temperatures,fast.temperatures);
            assert_eq!(base.simulation_random_state(),fast.simulation_random_state());
            assert_eq!(base.marks.bits,fast.marks.bits);
        }
        assert_eq!(fast.cells[121].species,Species::Water);
    }

    #[test]
    fn water_banks_preserve_marks_and_reject_each_hole() {
        use super::super::Species::*;
        for bank in [Wall,Stone,Ice,Sand,Soil,Water] {
            let make=|| {
                let mut u=Universe::new(3,17);
                u.cells.fill(Cell{species:bank,ra:3,rb:4,clock:0});
                for i in 17..33 {u.cells[i]=Cell{species:Water,ra:91,rb:0,clock:0};}
                for i in 34..51 {u.cells[i].species=Wall;}
                u.generation=255;
                u.marks.write(21);
                u
            };
            let (mut slow,mut fast)=(make(),make());
            slow.particles::<true,true,0>(1);
            fast.particles::<true,true,16>(1);
            assert_eq!(slow.cells,fast.cells);
            assert_eq!(slow.simulation_random_state(),fast.simulation_random_state());
            assert_eq!(slow.marks.bits,fast.marks.bits);
            let mut u=make();
            if !cfg!(any(feature="scalar-banks",feature="scalar-settled")) {
                assert!(u.settled::<16>(1,0,17));
            }
            for i in (0..17).chain(33..51) {
                let before=u.cells[i];
                for kind in [Empty,Fungus,Organic,Steam,Oil] {
                    u.cells[i].species=kind;
                    assert!(!u.settled::<16>(1,0,17));
                }
                u.cells[i]=before;
            }
        }
    }

    #[test]
    fn standing_water_needs_intact_neighbours_and_no_waiting_counter() {
        let mut u = Universe::new(3, 33);
        let water = Cell { species: Species::Water, ra: 110, rb: 0, clock: 0 };
        u.cells.fill(water);
        let start = 33 + 16;
        assert!(u.settled::<16>(1, 16, start));
        for index in [start-33, start-33+16, start+16, start+33, start+33+16] {
            for kind in [Species::Empty, Species::Gas, Species::Fungus, Species::Organic] {
                u.cells[index].species = kind;
                assert!(!u.settled::<16>(1, 16, start));
            }
            u.cells[index] = water;
        }
        for rb in [1, 3, 6, 64, 128, 192, 255] {
            u.cells[start+15].rb = rb;
            assert!(!u.settled::<16>(1, 16, start));
        }
        u.cells[start+15] = water;
        assert!(u.settled::<16>(1, 16, start));
        assert!(!u.settled::<16>(0, 16, 16));
        assert!(!u.settled::<16>(1, 17, start+1));
    }

    #[test]
    fn marked_sand_and_water_keep_the_exact_range_draws() {
        for kind in [Species::Water, Species::Sand] {
            let make = || {
                let mut u = Universe::new(3, 33);
                u.cells.fill(Cell { species: kind, ra: 110, rb: 0, clock: 0 });
                u.generation = 255;
                for i in [33, 48, 49, 64] { u.marks.write(i); }
                u
            };
            let (mut old, mut grouped) = (make(), make());
            old.particles::<true,true,0>(1);
            grouped.particles::<true,true,16>(1);
            assert_eq!(old.cells, grouped.cells);
            assert_eq!(old.simulation_random_state(), grouped.simulation_random_state());
        }
    }

    #[test]
    fn mark_ranges_exclude_adjacent_bits_and_include_word_boundaries() {
        let mut marks = Marks::new(256);
        for bit in 0..256 {
            marks.write(bit);
            for len in [1, 16, 32, 64, 65, 144] {
                for start in 0..=256-len {
                    assert_eq!(marks.unmarked(start, start+len), !(start..start+len).contains(&bit));
                }
            }
            marks.clear();
            assert!(marks.unmarked(0, 256));
        }
    }

    #[test]
    fn air_spans_ignore_metadata_but_never_skip_an_active_lane() {
        use super::super::Species::*;
        let mut cells = [Cell { species: Empty, ra: 255, rb: 255, clock: 255 }; 18];
        for i in (0..18).step_by(2) { cells[i].species = Wall; }
        for offset in 0..=1 {
            let span = &mut cells[offset..];
            assert!(super::air_or_wall::<17>(span));
            for i in 0..17 {
                let old = span[i].species;
                for kind in [Sand, Water, Gas, Fire, Ice, Steam, Cloud, Mite, Fungus, Soil] {
                    span[i].species = kind;
                    assert_eq!(super::air_or_wall::<16>(span), i == 16);
                    assert!(!super::air_or_wall::<17>(span));
                }
                span[i].species = old;
            }
        }
    }

    #[test]
    fn dense_checks_distinguish_species_from_water_counters_and_clocks() {
        for kind in [Species::Sand, Species::Water] {
            let mut cells = [Cell { species: kind, ra: 255, rb: 0, clock: 255 }; 17];
            for i in 0..17 {
                cells[i].rb = 128;
                assert!(super::uniform::<16>(&cells, kind, false));
                assert_eq!(super::uniform::<16>(&cells, kind, true), i == 16);
                assert!(!super::uniform::<17>(&cells, kind, true));
                cells[i].rb = 0;
                cells[i].species = if kind == Species::Sand { Species::Water } else { Species::Sand };
                assert_eq!(super::uniform::<16>(&cells, kind, false), i == 16);
                assert!(!super::uniform::<17>(&cells, kind, false));
                cells[i].species = kind;
            }
        }
    }

    #[test]
    fn dense_columns_match_after_rejections_marked_seams_and_clock_rollover() {
        use rand::RngCore;
        for kind in [Species::Sand, Species::Water] {
            let mut base = Universe::new(3, 113);
            let mut fast = Universe::new(3, 113);
            let mut saw_rejection = false;
            for seed in 0..64u32 {
                for u in [&mut base, &mut fast] {
                    u.restore_simulation_random_state(seed, 0, 0);
                    // Enter mid-tick, after wind increments the even saved generation.
                    u.generation = (seed as u8).wrapping_sub(1);
                    u.marks.clear();
                    u.cells.fill(Cell { species: kind, ra: seed as u8, rb: 0, clock: seed as u8 });
                    if seed % 2 == 1 {
                        // First span straddles a word. Some marks match the
                        // current clock, some belong to overwritten cells.
                        for i in [112, 127, 128, 191, 192, 226] { u.marks.write(i); }
                        u.cells[128].clock = (seed as u8).wrapping_add(1);
                    }
                }
                base.particles::<true,true,0>(1);
                fast.particles::<true,true,16>(1);
                assert_eq!(base.cells, fast.cells);
                assert_eq!(base.simulation_random_state(), fast.simulation_random_state());
                if seed % 2 == 0 {
                    let minimum = (seed as u64).wrapping_add(113u64.wrapping_mul(0x9e3779b97f4a7c15));
                    saw_rejection |= base.rng.position != minimum;
                }
                assert_eq!(base.rng.next_u32(), fast.rng.next_u32());
                assert_eq!(base.rng.next_u64(), fast.rng.next_u64());
            }
            assert!(saw_rejection);
        }
    }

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
        let mut seen=[false;2];
        // Include wrap boundaries during both reduced carbon gain and
        // a whole-unit vapor release, regardless of the prior cell clock.
        for start in [127,255].iter().copied().chain((1..=1000).map(|i|i*128)) {
            if crate::climate::daylight(start+8)<crate::botany::LIGHT_MIN {continue;}
            let a=grass(start,0,false);
            let b=grass(start,17,false);
            assert_eq!(a.cells[5].ra,b.cells[5].ra);
            assert_eq!(a.cells[5].rb,b.cells[5].rb);
            assert_eq!(a.birth,b.birth);
            assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            if start%128==0 {
                let old=grass(start,17,true);
                let open=crate::botany::transpiration_window(5,((start+8)/8) as usize);
                assert_eq!((old.cells[5].ra,b.cells[5].ra),(55,if open {78}else{56}));
                assert_eq!(b.cells[5].rb,if open {0}else{1});
                seen[open as usize]=true;
                if seen==[true,true] && start>=256 {break;}
            }
        }
        assert_eq!(seen,[true,true]);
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
    fn wind_filter_preserves_thresholds_and_weather_bias() {
        use super::super::Species::*;
        for dx in 0..=255u8 {
            for dy in 0..=255u8 {
                let wind = Wind { dx, dy, pressure: 255, density: 0 };
                assert_eq!(wind.below_motion_threshold(),
                    dx.abs_diff(126) <= 5 && dy.abs_diff(126) <= 5);
            }
        }
        for kind in [Fire, Gas, Steam, Cloud, Water, Sand, Stone, Dust, Mite, Seed] {
            for (cx, cy) in [(0, 0), (-7, 4), (6, -14), (22, 8)] {
                for velocity in [0, 55, 95, 120, 121, 126, 128, 131, 132, 157, 197, 255] {
                    let make = || {
                        let mut u = Universe::new(7, 5);
                        u.climate.wind_x.fill(cx);
                        u.climate.wind_y.fill(cy);
                        u.cells[17] = Cell { species: kind, ra: 110, rb: 0, clock: 0 };
                        u.winds[17] = Wind { dx: 128, dy: velocity, pressure: 244, density: 0 };
                        u
                    };
                    let (mut a, mut b) = (make(), make());
                    a.apply_wind::<true, false, false>();
                    b.apply_wind::<true, true, false>();
                    assert_eq!(a.cells, b.cells, "{kind:?} at {velocity}, climate {cx},{cy}");
                    assert_eq!(a.temperatures, b.temperatures);
                    assert_eq!(a.birth, b.birth);
                    if kind == Fire && cy == 0 {
                        assert_eq!(b.cells[17].species == Fire, (121..=131).contains(&velocity));
                    }
                    if kind == Gas && cx == 6 && velocity == 126 {
                        assert_eq!(b.cells[21].species, Gas);
                    }
                }
            }
        }
    }

    #[test]
    fn wind_spans_follow_live_destinations_weather_and_short_tails() {
        use super::super::Species::*;
        for h in [15, 16, 17, 31, 32, 33, 65, 81] {
            for calm in [false, true] {
                let make = || {
                    let mut u = Universe::new(9, h);
                    u.generation = 255;
                    u.climate.wind_x.fill(17);
                    u.climate.wind_y.fill(-21);
                    u.winds.fill(Wind { dx: 128, dy: 126, pressure: 255, density: 0 });
                    for x in 0..9 {
                        for y in 0..h {
                            let i = u.get_index(x, y);
                            if !calm && (x + y) % 3 != 0 {
                                u.winds[i].dx = if x % 2 == 0 { 236 } else { 16 };
                                u.winds[i].dy = 223;
                            }
                            let kind = match (x, y) {
                                (0, 15) => Water,
                                (1, 16) => Gas,
                                (2, 31) => Steam,
                                (3, 32) => Cloud,
                                (4, _) if y % 3 == 0 => Wall,
                                (6, _) if y < 51 => Sand,
                                (7, _) if y == h - 1 => Gas,
                                (_, 0) => Fire,
                                _ => Empty,
                            };
                            u.cells[i] = Cell { species: kind, ra: 91, rb: 0, clock: 0 };
                            u.temperatures[i] = (x * 9 + y) as i16;
                            u.birth[i] = i as u16;
                        }
                    }
                    u
                };
                let (mut a, mut b) = (make(), make());
                for _ in 0..4 {
                    a.apply_wind::<true, false, false>();
                    if calm { b.apply_wind::<true, true, true>(); }
                    else { b.apply_wind::<true, true, false>(); }
                    assert_eq!(a.cells, b.cells, "height {h}, calm {calm}");
                    assert_eq!(a.birth, b.birth);
                    assert_eq!(a.temperatures, b.temperatures);
                    assert_eq!(a.simulation_random_state(), b.simulation_random_state());
                    for u in [&mut a, &mut b] {
                        u.generation = u.generation.wrapping_add(1);
                        u.marks.clear();
                    }
                }
            }
        }
    }

    #[test]
    fn wind_moves_a_stale_particle_once_per_pass() {
        let mut u=Universe::new(8,1);
        u.winds.fill(Wind{dx:126,dy:246,pressure:0,density:0});
        u.cells[0]=Cell{species:Species::Sand,ra:110,rb:0,clock:1};
        u.apply_wind::<true, true, false>();
        assert_eq!(u.cells[1].species,Species::Sand);
        assert_eq!(u.cells.iter().filter(|c|c.species==Species::Sand).count(),1);
    }
}
