#[cfg(test)]
extern crate serde;
#[cfg(test)]
extern crate serde_json;
#[cfg(test)]
extern crate sha2;
extern crate cfg_if;
extern crate js_sys;
extern crate rand;
extern crate rand_xoshiro;
extern crate wasm_bindgen;
extern crate web_sys;

mod species;
mod undo;
mod thermal;
mod climate;
mod soil;
mod porosity;
mod sprout;
mod shared_bed;
mod ecology_work;
mod colonization;
mod dispatch;
mod botany;
mod birth_observation;
mod grass_observation;
mod grass_stage_census;
mod death_observation;
mod fauna;
mod lifecycle;
#[cfg(feature="physical-plant-operation-links")]
mod plant_links;
mod woodland;
mod weather;
mod water_ledger;
mod water_flow_observation;
mod grass_mineral_flow;
mod brush_line;
mod mineral_ledger;
mod utils;
#[cfg(test)]
mod scenarios;
#[cfg(test)]
mod bench;
#[cfg(test)]
mod replay;
#[cfg(test)]
mod lifetime;

use rand::{Rng, RngCore, SeedableRng};
use rand_xoshiro::SplitMix64;
use species::Species;
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;
// use web_sys::console;

#[wasm_bindgen]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(test,derive(serde::Serialize,serde::Deserialize))]
pub struct Wind {
    dx: u8,
    dy: u8,
    pressure: u8,
    density: u8,
}

impl Wind {
    // Gas and fire have the lowest threshold and need strictly more
    // than five units on at least one axis. Pressure is read separately
    // by the particle rules, even when this movement pass does nothing.
    #[inline]
    fn below_motion_threshold(self) -> bool {
        (121..=131).contains(&self.dx) && (121..=131).contains(&self.dy)
    }
}

#[wasm_bindgen]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test,derive(serde::Serialize,serde::Deserialize))]
pub struct Cell {
    species: Species,
    ra: u8,
    rb: u8,
    clock: u8,
}

impl Cell {
    pub fn update(&self, api: SandApi) {
        self.species.update(*self, api);
    }
}

static EMPTY_CELL: Cell = Cell {
    species: Species::Empty,
    ra: 0,
    rb: 0,
    clock: 0,
};

// SplitMix64 advances by one fixed step for each scalar draw. Keep its
// seed-position alongside the upstream generator so snapshots can resume
// without replaying all prior draws or depending on its private layout.
#[derive(Clone)]
struct SimulationRandom {
    inner: SplitMix64,
    position: u64,
}
impl SimulationRandom {
    fn new(position: u64) -> Self {
        Self {inner: SplitMix64::from_seed(position.to_le_bytes()),position}
    }
    #[inline]
    fn direction_sample(&mut self) -> i32 {
        self.gen_range(0..1000i32)
    }
    fn advance(&mut self) {
        self.position=self.position.wrapping_add(0x9e3779b97f4a7c15);
    }
}
impl RngCore for SimulationRandom {
    fn next_u32(&mut self) -> u32 {self.advance();self.inner.next_u32()}
    fn next_u64(&mut self) -> u64 {self.advance();self.inner.next_u64()}
    fn fill_bytes(&mut self, dst: &mut [u8]) {
        let mut chunks=dst.chunks_exact_mut(8);
        for c in &mut chunks {c.copy_from_slice(&self.next_u64().to_le_bytes());}
        let tail=chunks.into_remainder();
        if !tail.is_empty() {
            let n=tail.len();
            if n<=4 {tail.copy_from_slice(&self.next_u32().to_le_bytes()[..n]);}
            else {tail.copy_from_slice(&self.next_u64().to_le_bytes()[..n]);}
        }
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(),rand::Error> {
        self.fill_bytes(dst);Ok(())
    }
}

#[wasm_bindgen]
pub struct Universe {
    width: i32,
    height: i32,
    cells: Vec<Cell>,
    temperatures: Vec<i16>,
    birth: Vec<u16>,
    #[cfg(feature="physical-plant-operation-links")] plant_links:plant_links::Links,
    shared_bed: shared_bed::Bank,
    shared_bed_keys: Vec<usize>,
    #[cfg(test)]
    test_shared_bed: bool,
    #[cfg(any(test,feature="physical-quarter-bank-runtime"))]
    test_quarters: botany::quarter_bridge::Kernel,
    birth_observation: birth_observation::BirthObservation,
    colony_arrivals: colonization::ArrivalObservation,
    water_flow: water_flow_observation::Observation,
    grass_mineral_flow: grass_mineral_flow::Observation,
    grass_observation: grass_observation::GrassGerminationObservation,
    grass_seed_birth_observation: grass_observation::GrassSeedBirthObservation,
    death_observation: death_observation::DeathObservation,
    thermal_tick: u8,
    simulation_ticks: u32,
    undo_stack: VecDeque<undo::Snapshot>,
    redo_stack: VecDeque<undo::Snapshot>,
    undo_bytes: usize,
    undo_budget: usize,
    next_undo_id: u32,
    winds: Vec<Wind>,
    burns: Vec<Wind>,
    // Exact bounding box of this tick's source writes, in GL texels.
    // World columns form texture rows. Upper coordinates are exclusive.
    fluid_source: Option<[u32; 4]>,
    // Last worker submission only. Never part of saves or undo history.
    wind_species: Vec<u8>,
    wind_dirty: Option<[u32; 4]>,
    calm_gpu: bool,
    generation: u8,
    rng: SimulationRandom,
    climate: weather::Climate,
    rooted_plants: Vec<bool>,
    root_queue: Vec<usize>,
    ecology_work: ecology_work::Work,
    marks: dispatch::Marks,
    weather_work: weather::Scratch,
    ambient: Vec<i16>,
    #[cfg(test)]
    life_trial: Option<lifetime::Trial>,
    #[cfg(test)]
    test_animal_cost_stride: u32,
    #[cfg(test)]
    test_dry_cost_grace: bool,
    #[cfg(test)]
    test_dry_grace_payments: u32,
    #[cfg(test)]
    test_generous_ecology: bool,
    #[cfg(test)]
    test_partial_leaf_grazing: bool,
    #[cfg(test)]
    test_plant_day_cost_stride: usize,
    #[cfg(test)]
    test_root_contiguous_reach: bool,
    #[cfg(test)]
    test_predator_sight: i32,
    #[cfg(test)]
    test_predator_route: bool,
    #[cfg(test)]
    test_fauna_tally: [u32; 6],
    #[cfg(test)]
    habitat: lifetime::Habitat,
}

pub struct SandApi<'a> {
    x: i32,
    y: i32,
    universe: &'a mut Universe,
}

impl<'a> SandApi<'a> {
    pub fn get(&mut self, dx: i32, dy: i32) -> Cell {
        if dx > 2 || dx < -2 || dy > 2 || dy < -2 {
            panic!("oob set");
        }
        let nx = self.x + dx;
        let ny = self.y + dy;
        if nx < 0 || nx > self.universe.width - 1 || ny < 0 || ny > self.universe.height - 1 {
            return Cell {
                species: Species::Wall,
                ra: 0,
                rb: 0,
                clock: self.universe.generation,
            };
        }
        self.universe.get_cell(nx, ny)
    }
    pub fn set(&mut self, dx: i32, dy: i32, v: Cell) {
        if dx > 2 || dx < -2 || dy > 2 || dy < -2 {
            panic!("oob set");
        }
        let nx = self.x + dx;
        let ny = self.y + dy;

        if nx < 0 || nx > self.universe.width - 1 || ny < 0 || ny > self.universe.height - 1 {
            return;
        }
        let i = self.universe.get_index(nx, ny);
        self.write_cell::<true>(i,dx!=0 || dy!=0,v);
    }

    // A move has checked both positions and carries its own temperatures.
    // Keep replacement, lifetime and destination marks common to both paths.
    #[inline]
    fn write_cell<const INITIALIZE_HEAT: bool>(&mut self, i: usize, mark: bool, v: Cell) {
        // Self writes and vacancies cannot be processed twice in this scan.
        if mark && v.species!=Species::Empty {
            self.universe.marks.write(i);
        }
        if self.universe.cells[i].species != v.species {
            lifecycle::on_change(self.universe,i,v.species);
            if INITIALIZE_HEAT { self.universe.temperatures[i] = thermal::initial(v.species); }
        }
        self.universe.cells[i] = v;
        if v.species == Species::Soil && v.ra > soil::MAX_FERTILITY {
            self.universe.cells[i].ra = soil::INITIAL_FERTILITY;
        }
        self.universe.cells[i].clock = self.universe.generation.wrapping_add(1);
    }
    // Move the particle together with its heat.
    pub fn move_to(&mut self, dx: i32, dy: i32, cell: Cell, swap: bool) {
        let nx = self.x + dx;
        let ny = self.y + dy;
        if nx < 0 || ny < 0 || nx >= self.universe.width || ny >= self.universe.height || (dx == 0 && dy == 0) { return; }
        let src = self.universe.get_index(self.x, self.y);
        let dst = self.universe.get_index(nx, ny);
        #[cfg(feature="physical-plant-operation-links")] {self.universe.plant_links.invalidate(src);self.universe.plant_links.invalidate(dst);}
        let mut old = self.universe.cells[dst];
        let mut cell=cell;
        porosity::clear_wait(&mut cell);
        porosity::clear_wait(&mut old);
        let a = self.universe.temperatures[src];
        let b = self.universe.temperatures[dst];
        #[cfg(test)]
        if let Some(trial) = &mut self.universe.life_trial {
            trial.transfer(src, dst, swap);
            trial.moving=true;
        }
        let birth_src=self.universe.birth[src];
        let birth_dst=self.universe.birth[dst];
        let replacement=if swap { old } else { EMPTY_CELL };
        if cfg!(feature="scalar-transfers") {
            self.set(0, 0, replacement);
            self.set(dx, dy, cell);
        } else {
            assert!((-2..=2).contains(&dx) && (-2..=2).contains(&dy), "oob set");
            self.write_cell::<false>(src,false,replacement);
            self.write_cell::<false>(dst,true,cell);
        }
        #[cfg(test)]
        if let Some(trial)=&mut self.universe.life_trial {trial.moving=false;}
        self.universe.temperatures[src] = b;
        self.universe.temperatures[dst] = a;
        if swap&&lifecycle::tracks_life(old.species){self.universe.birth[src]=birth_dst;}
        if lifecycle::tracks_life(cell.species){self.universe.birth[dst]=birth_src;}
    }
    pub fn get_fluid(&mut self) -> Wind {
        let idx = self.universe.get_index(self.x, self.y);

        self.universe.winds[idx]
    }
    pub fn set_fluid(&mut self, v: Wind) {
        let idx = self.universe.get_index(self.x, self.y);

        self.universe.burns[idx] = v;
        let (s, t) = (self.y as u32, self.x as u32);
        let bounds = self.universe.fluid_source.get_or_insert([s, t, s+1, t+1]);
        bounds[0] = bounds[0].min(s);
        bounds[1] = bounds[1].min(t);
        bounds[2] = bounds[2].max(s+1);
        bounds[3] = bounds[3].max(t+1);
    }

    pub fn fresh_cell(&mut self, species: Species) -> Cell {
        let ra=match botany::initial_ra(species) {
            Some(ra)=>ra,
            None=>100+self.universe.rng.gen_range(0..50u8),
        };
        Cell {species,ra,rb:0,clock:0}
    }

    pub fn rand_int(&mut self, n: i32) -> i32 {
        self.universe.rng.gen_range(0..n)
    }

    pub fn once_in(&mut self, n: i32) -> bool {
        self.rand_int(n) == 0
    }
    pub fn rand_dir(&mut self) -> i32 {
        (self.universe.rng.direction_sample() % 3) - 1
    }
    pub fn rand_dir_2(&mut self) -> i32 {
        let i = self.universe.rng.direction_sample();
        if (i % 2) == 0 {
            -1
        } else {
            1
        }
    }

    pub fn rand_vec(&mut self) -> (i32, i32) {
        let i = self.rand_int(2000);
        match i % 9 {
            0 => (1, 1),
            1 => (1, 0),
            2 => (1, -1),
            3 => (0, -1),
            4 => (-1, -1),
            5 => (-1, 0),
            6 => (-1, 1),
            7 => (0, 1),
            _ => (0, 0),
        }
    }

    pub fn rand_vec_8(&mut self) -> (i32, i32) {
        let i = self.rand_int(8);
        match i {
            0 => (1, 1),
            1 => (1, 0),
            2 => (1, -1),
            3 => (0, -1),
            4 => (-1, -1),
            5 => (-1, 0),
            6 => (-1, 1),
            _ => (0, 1),
        }
    }
}

#[cfg(feature="physical-quarter-bank-runtime")]
#[wasm_bindgen]
impl Universe {
    // Feature-only research interface, not the normal save/renderer.
    // Explicit activation admits only the already tested W1/W2 policy.
    // Existing worlds and ordinary feature builds never activate implicitly.
    pub fn activate_quarter_bank_research(&mut self)->bool{
        if !self.undo_stack.is_empty()||!self.redo_stack.is_empty(){return false;}
        botany::quarter_bridge::activate_runtime(self)
    }
    pub fn quarter_bank_research_active(&self)->bool{self.test_quarters.mode!=0}
    pub fn quarter_bank_research_checkpoint(&self)->Vec<u32>{
        botany::quarter_bridge::runtime_words(self).unwrap_or_default()
    }
    pub fn restore_quarter_bank_research_checkpoint(&mut self,words:Vec<u32>)->bool{
        botany::quarter_bridge::restore_runtime_words(self,&words)
    }
}

#[wasm_bindgen]
impl Universe {
    pub fn reset(&mut self) {
        #[cfg(feature="physical-quarter-bank-runtime")] {self.test_quarters=Default::default();}
        #[cfg(feature="physical-plant-operation-links")] self.plant_links.reset();
        self.colony_arrivals.reset(self.simulation_ticks);
        self.water_flow.stop();
        self.grass_mineral_flow.clear();
        self.shared_bed=Default::default();
        self.grass_observation.reset(self.simulation_ticks);
        self.grass_seed_birth_observation.reset(self.simulation_ticks);
        self.birth_observation.reset(self.simulation_ticks);
        self.death_observation.reset(self.simulation_ticks);
        self.fluid_source=None;
        for x in 0..self.width {
            for y in 0..self.height {
                let idx = self.get_index(x, y);
                self.cells[idx] = EMPTY_CELL;
                self.birth[idx]=0;
                self.temperatures[idx] = thermal::AMBIENT;
                self.winds[idx] = Wind { dx:126,dy:126,pressure:0,density:0 };
                self.burns[idx] = Wind { dx:0,dy:0,pressure:0,density:0 };
            }
        }
        self.climate=weather::Climate::new(self.width as usize,self.height as usize);
    }
    pub fn tick(&mut self) {
        self.tick_dispatch::<true>();
    }

    pub fn seed_initial_simulation(&mut self, seed: u32) {
        if self.simulation_ticks == 0 {
            self.rng = SimulationRandom::new(0x734f6b8900000000 | seed as u64);
        }
    }
    pub fn simulation_ticks(&self) -> u32 { self.simulation_ticks }
    pub fn grass_germination_observation(&self)->Vec<u32>{
        self.grass_observation.export(self.simulation_ticks)
    }
    pub fn restore_grass_germination_observation(&mut self,values:Vec<u32>)->bool{
        if let Some(next)=grass_observation::GrassGerminationObservation::decode(&values,self.simulation_ticks){
            self.grass_observation=next;
            return true;
        }
        false
    }
    pub fn grass_seed_birth_observation(&self) -> Vec<u32> {
        self.grass_seed_birth_observation.export(self.simulation_ticks)
    }
    pub fn restore_grass_seed_birth_observation(&mut self, values:Vec<u32>) -> bool {
        if let Some(next)=grass_observation::GrassSeedBirthObservation::decode(&values,self.simulation_ticks) {
            self.grass_seed_birth_observation=next;
            true
        } else { false }
    }
    pub fn animal_birth_observation(&self) -> Vec<u32> { self.birth_observation.export(self.simulation_ticks) }
    pub fn restore_animal_birth_observation(&mut self, values:Vec<u32>) -> bool {
        if let Some(next)=birth_observation::BirthObservation::decode(&values,self.simulation_ticks) {
            self.birth_observation=next;
            true
        } else {false}
    }
    pub fn animal_death_observation(&self) -> Vec<u32> { self.death_observation.export(self.simulation_ticks) }
    pub fn restore_animal_death_observation(&mut self, values:Vec<u32>) -> bool {
        if let Some(next)=death_observation::DeathObservation::decode(&values,self.simulation_ticks) {
            self.death_observation=next;
            true
        } else {false}
    }
    /// Between-reset natural colonization counts, never a saved or inferred history.
    /// Start, sampled tick, grass seed, fungus, tree seed, mite, predator.
    pub fn natural_colony_arrivals(&self) -> Vec<u32> {
        self.colony_arrivals.export(self.simulation_ticks)
    }

    /// Start a new opt-in measurement without changing any simulated state.
    pub fn start_water_flow_observation(&mut self) {
        self.water_flow.start(self.simulation_ticks);
    }

    /// Empty when inactive. Otherwise start tick, current tick, seven gross counts.
    pub fn water_flow_observation(&self) -> Vec<u32> {
        self.water_flow.export(self.simulation_ticks)
    }

    /// Start a new unsaved observation of four selected physical mineral allocations.
    pub fn start_grass_mineral_flow_observation(&mut self) {
        self.grass_mineral_flow.start(self.simulation_ticks);
    }

    /// Freeze the current observation without advancing the world.
    pub fn stop_grass_mineral_flow_observation(&mut self) {
        self.grass_mineral_flow.stop(self.simulation_ticks);
    }

    /// Empty when no observation; otherwise start, end or live tick, active flag, four counts.
    pub fn grass_mineral_flow_observation(&self) -> Vec<u32> {
        self.grass_mineral_flow.export(self.simulation_ticks)
    }

    pub fn restore_simulation_ticks(&mut self, ticks:u32) {
        #[cfg(feature="physical-quarter-bank-runtime")] assert!(self.test_quarters.mode==0,"active research Bank requires complete layer restore");
        #[cfg(feature="physical-plant-operation-links")] self.plant_links.reset();
        self.colony_arrivals.reset(ticks);
        self.water_flow.stop();
        self.grass_mineral_flow.clear();
        self.grass_observation.reset(ticks);
        self.grass_seed_birth_observation.reset(ticks);
        self.birth_observation.reset(ticks);
        self.death_observation.reset(ticks);
        self.simulation_ticks=ticks;
        self.thermal_tick=ticks as u8;
    }
    /// Portable RNG position represented as two exact JavaScript integers,
    /// alongside dispatch parity. Weather and GPU fluid are not in this state.
    pub fn simulation_random_state(&self) -> Vec<u32> {
        vec![self.rng.position as u32,(self.rng.position>>32) as u32,self.generation as u32]
    }
    pub fn restore_simulation_random_state(&mut self, lo:u32, hi:u32, generation:u8) {
        self.rng=SimulationRandom::new((hi as u64)<<32 | lo as u64);
        self.generation=generation & !1;
    }
    pub fn weather_checkpoint(&self)->Vec<i32> { self.climate.checkpoint() }
    pub fn restore_weather_checkpoint(&mut self,state:Vec<i32>)->bool {
        self.climate.restore_checkpoint(&state,self.cells.len())
    }
    pub fn daylight(&self)->u8 {climate::daylight(self.simulation_ticks)}
    /// Current light reaching each cell, column-major, before that cell's
    /// attenuation. One WASM call per visible light-overlay refresh.
    pub fn light_field(&self) -> Vec<u8> {
        let h=self.height as usize;
        let sun=self.daylight();
        let mut field=Vec::with_capacity(self.cells.len());
        for column in self.cells.chunks_exact(h) {
            let mut light=climate::Sunlight::new(sun);
            for cell in column {
                field.push(light.percent());
                light.shade(cell.species,self);
            }
        }
        field
    }

    /// [season 0..3, day of year 0..39, year 1.., daylight %, day length ticks,
    ///  seasonal temperature offset]. Derived from the saved simulation clock.
    pub fn season_state(&self)->Vec<i32> {
        let season=climate::season_at(self.simulation_ticks);
        vec![season.index() as i32,climate::day_of_year(self.simulation_ticks) as i32,
            climate::year_number(self.simulation_ticks) as i32,climate::daylight(self.simulation_ticks) as i32,
            climate::day_length(self.simulation_ticks) as i32,season.temperature_offset() as i32]
    }
    pub fn ecology_stats(&self)->Vec<u32> {
        // 0..24: species counts; 25,26: modeled water and mineral units.
        let mut s=vec![0u32;31];
        for c in self.cells.iter() {
            let k=c.species as usize;
            if k<25{s[k]+=1;} else if k<=28 {s[k+2]+=1;}
            let (w,n)=mineral_ledger::modeled_units(*c);
            s[25]+=w;s[26]+=n;
        }
        self.shared_bed.count_into(&mut s);
        s
    }
    /// Optional read-only modeled water breakdown in eight disjoint compartments.
    pub fn ecology_water_ledger(&self) -> Vec<u32> { water_ledger::census(self) }
    /// Optional read-only modeled mineral inventory, separate from the tick loop.
    pub fn ecology_mineral_ledger(&self) -> Vec<u32> { mineral_ledger::census(self) }
    /// Horizontal modeled vegetation occupancy. Grass and foliage may share
    /// a column; the union counts that column once. No writes or RNG draws.
    pub fn ecology_vegetation_cover(&self) -> Vec<u32> {
        let height = self.height as usize;
        if height == 0 || self.width <= 0 { return vec![]; }
        let (mut grass, mut leaves, mut either) = (0u32, 0u32, 0u32);
        // The cell layout is column-major.
        for column in self.cells.chunks_exact(height) {
            let (mut g, mut l) = (false, false);
            for c in column {
                g |= c.species == Species::Plant;
                l |= c.species == Species::TreeLeaf;
                if g && l { break; }
            }
            grass += u32::from(g);
            leaves += u32::from(l);
            either += u32::from(g || l);
        }
        vec![self.width as u32, grass, leaves, either]
    }

    pub fn shared_bed_checkpoint(&self)->Vec<u32>{self.shared_bed.checkpoint()}
    pub fn restore_shared_bed_checkpoint(&mut self,words:Vec<u32>)->bool{
        #[cfg(feature="physical-quarter-bank-runtime")] if self.test_quarters.mode!=0{return false;}
        let Some(bank)=shared_bed::Bank::decode(&words,self.cells.len(),self.height as usize) else {return false;};
        #[cfg(feature="physical-plant-operation-links")] self.plant_links.reset();
        self.shared_bed=bank;true
    }
    pub fn birth_stamps(&self) -> *const u16 {self.birth.as_ptr()}
    pub fn life_stage_at(&self,x:i32,y:i32)->Vec<i32> {
        if x<0||y<0||x>=self.width||y>=self.height {return vec![-1,-1];}
        let i=self.get_index(x,y);
        let c=self.cells[i].species;
        if !lifecycle::tracks_life(c) {return vec![-1,-1];}
        let birth=self.birth[i];
        vec![lifecycle::age(self.simulation_ticks,birth) as i32,lifecycle::stage_at(self,i) as i32]
    }
    pub fn temperatures(&self) -> *const i16 { self.temperatures.as_ptr() }

    pub fn initialize_temperatures(&mut self) {
        for (cell, temp) in self.cells.iter().zip(self.temperatures.iter_mut()) {
            *temp = thermal::initial(cell.species);
        }
    }

    pub fn species_at(&self, x: i32, y: i32) -> Species {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return Species::Wall; }
        self.get_cell(x, y).species
    }

    pub fn animal_energy_at(&self,x:i32,y:i32)->i16 {
        if !fauna::is_animal(self.species_at(x,y)) {return -1;}
        self.get_cell(x,y).ra as i16
    }
    pub fn animal_water_at(&self,x:i32,y:i32)->i16 {
        if !fauna::is_animal(self.species_at(x,y)) {return -1;}
        botany::water(self.get_cell(x,y).rb) as i16
    }
    pub fn animal_nutrients_at(&self,x:i32,y:i32)->i16 {
        if !fauna::is_animal(self.species_at(x,y)) {return -1;}
        botany::nutrient(self.get_cell(x,y).rb) as i16
    }
    pub fn migrate_legacy_animals(&mut self) {
        for c in self.cells.iter_mut() {
            if c.species==Species::Mite {c.ra=65;c.rb=0;}
        }
    }
    pub fn plant_energy_at(&self, x:i32,y:i32)->i16 {
        if self.species_at(x,y)!=Species::Plant { return -1; }
        self.get_cell(x,y).ra as i16
    }

    pub fn plant_water_at(&self,x:i32,y:i32)->i16 {
        if self.species_at(x,y)!=Species::Plant { return -1; }
        botany::water(self.get_cell(x,y).rb) as i16
    }

    pub fn plant_nutrients_at(&self,x:i32,y:i32)->i16 {
        if self.species_at(x,y)!=Species::Plant { return -1; }
        botany::nutrient(self.get_cell(x,y).rb) as i16
    }

    // Pre-ecology plant registers represented animation/burning, not resources.
    // Migration preserves species and position without inventing stored water.
    pub fn migrate_legacy_biology(&mut self) {
        for c in self.cells.iter_mut() {
            if let Some(ra)=botany::initial_ra(c.species) {
                if c.species!=Species::Soil { c.ra=ra; c.rb=0; }
            }
        }
    }

    pub fn soil_moisture_at(&self, x: i32, y: i32) -> i16 {
        if self.species_at(x,y) != Species::Soil { return -1; }
        self.get_cell(x,y).rb as i16
    }

    pub fn soil_fertility_at(&self, x: i32, y: i32) -> i16 {
        if self.species_at(x,y) != Species::Soil { return -1; }
        self.get_cell(x,y).ra as i16
    }

    /// Strongest wind anywhere in the field, so a lake breeze is visible even
    /// when the block average cancels out.
    pub fn wind_peak(&self) -> i32 { weather::peak_wind(self) }

    /// Direction of the strongest wind, in the same units as `weather_summary`
    /// (bias 126), so the panel can name the breeze the player can see.
    pub fn wind_peak_vector(&self) -> Vec<i32> {
        let [x, y] = weather::peak_wind_vector(self);
        vec![126 + x, 126 + y]
    }

    /// Relative humidity of the air block at a cell, 0..100.
    pub fn humidity_at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return 0; }
        self.climate.humidity_at(x as usize, y as usize)
    }

    /// Relative humidity expanded to one value per cell, for the data layer.
    /// Solid cells still read their block value, so the layer masks them
    /// instead of pretending dry ground is dry air.
    pub fn weather_field(&self) -> Vec<u8> {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut out = Vec::with_capacity(w * h);
        for x in 0..w {
            for y in 0..h {
                out.push(self.climate.humidity_at(x, y));
            }
        }
        out
    }

    /// Weather readout for the panel: cloud cover %, the dampest surface air
    /// (%), wind x and y (bias 126), the share of the cloud deck precipitating
    /// (0..100) and the vapor cell count.
    // The panel already knows the steam count from the same census.
    pub fn weather_from_census(&self,vapor:u32)->Vec<i32> {
        weather::summary_with_vapor(self,vapor as i32).to_vec()
    }
    pub fn weather_summary(&self) -> Vec<i32> {
        weather::summary(self).to_vec()
    }

    pub fn temperature_at(&self, x: i32, y: i32) -> i16 {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return thermal::AMBIENT; }
        self.temperatures[self.get_index(x, y)]
    }

    /// Optional read-only age census of live grass cells, not individual plants.
    /// [young, mature, old, expired pending update, no birth stamp]
    pub fn ecology_grass_stages(&self) -> Vec<u32> {grass_stage_census::count(self).to_vec()}

    /// Snapshot counts by one deterministic readiness gate per visible Grass Seed.
    /// The bank count is separate: parked seeds are not projected or disturbed.
    pub fn grass_seed_conditions(&self) -> Vec<u32> {
        let mut counts=botany::visible_seed_conditions(self).to_vec();
        counts.push(self.shared_bed.count_parked_grass_seeds());
        counts
    }

    /// Optional screen overlay, not a simulation pass. The visible seed
    /// gate is shared with the census and spot checker; the parked layer
    /// has no visible position and is intentionally absent.
    pub fn grass_seed_condition_map(&self) -> Vec<u8> {
        botany::visible_seed_condition_map(self)
    }

    /// One compact report for the ecology panel so the browser never has to
    /// re-implement simulation rules to explain a spot.
    /// [species, light, temperature, soil water, soil fertility,
    ///  cell water, cell nutrients, cell energy, growth blocker, age phase, life stage, reachable grass root water]
    pub fn spot_report(&self, x: i32, y: i32) -> Vec<i32> {
        let mut report = vec![-1i32; 12];
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return report; }
        let (ux, uy) = (x as usize, y as usize);
        let i = self.get_index(x, y);
        let c = self.cells[i];
        let light = climate::light_at(self, ux, uy);
        report[0] = c.species as i32;
        report[1] = light as i32;
        report[2] = self.temperatures[i] as i32;
        let soil = if c.species == Species::Soil {
            Some(i)
        } else if uy + 1 < self.height as usize && self.cells[i+1].species == Species::Soil {
            Some(i + 1)
        } else { None };
        if let Some(j) = soil {
            report[3] = self.cells[j].rb as i32;
            report[4] = self.cells[j].ra as i32;
        }
        if matches!(c.species, Species::Plant | Species::Seed | Species::Fungus | Species::Mite | Species::Predator) || woodland::organism(c.species) {
            report[5] = botany::water(c.rb) as i32;
            report[6] = botany::nutrient(c.rb) as i32;
            report[7] = c.ra as i32;
        }
        report[8] = botany::blocker(self, ux, uy, light) as i32;
        if c.species==Species::Plant {report[11]=botany::grass_root_water(self,ux,uy);}
        if lifecycle::tracks_life(c.species) {
            report[9]=lifecycle::age(self.simulation_ticks,self.birth[i]) as i32;
            report[10]=lifecycle::stage_at(self,i) as i32;
        }

        report
    }

    /// Apply a gentle, time-limited heat dose. `delta` is the change at the
    /// brush centre; the edge receives about half so the spot has no hard rim
    /// and repeated strokes do not pile up a full dose over overlapping cells.
    pub fn heat_brush(&mut self, x: i32, y: i32, size: i32, delta: i16) {
        let radius = size.max(1) as f32 / 2.0;
        let r = radius.ceil() as i32;
        let r2 = (radius * radius).max(1.0);
        for dx in -r..=r {
            for dy in -r..=r {
                let d2 = (dx * dx + dy * dy) as f32;
                if d2 > r2 { continue; }
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= self.width || ny >= self.height { continue; }
                let falloff = 0.5 + 0.5 * (1.0 - d2 / r2);
                let amount = (delta as f32 * falloff).round() as i16;
                let amount = if amount == 0 && delta != 0 { delta.signum() } else { amount };
                let i = self.get_index(nx, ny);
                self.temperatures[i] = self.temperatures[i]
                    .saturating_add(amount)
                    .max(thermal::MIN)
                    .min(thermal::MAX);
            }
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn cells(&self) -> *const Cell {
        self.cells.as_ptr()
    }

    /// The wind shader samples only Cell.species. Compare at submission
    /// time so direct restores, brush edits and all simulation writes count.
    pub fn pack_wind_species(&mut self) -> *const u8 {
        let stride = self.height as usize;
        self.wind_species.resize(self.cells.len(), 0);
        let mut left = stride;
        let mut right = 0;
        let mut top = self.width as usize;
        let mut bottom = 0;
        for (y, (row, cache)) in self.cells.chunks(stride.max(1))
            .zip(self.wind_species.chunks_mut(stride.max(1))).enumerate()
        {
            let mut first = stride;
            let mut last = 0;
            let end = row.len() / 8 * 8;
            let (mut lo, mut hi) = (0, end);
            // Stop probing at the first mixed span on each side so dense
            // textures retain the original gather loop in the middle.
            if !cfg!(feature = "scalar-wind") {
                while hi - lo >= 32
                    && dispatch::unchanged_wind_span(&row[lo..], &cache[lo..])
                {
                    lo += 32;
                }
                while hi - lo > 32
                    && dispatch::unchanged_wind_span(&row[hi-32..], &cache[hi-32..])
                {
                    hi -= 32;
                }
            }
            for (k, (group, old)) in row[lo..hi].chunks_exact(8)
                .zip(cache[lo..hi].chunks_exact_mut(8)).enumerate()
            {
                let ids = [
                    group[0].species as u8, group[1].species as u8,
                    group[2].species as u8, group[3].species as u8,
                    group[4].species as u8, group[5].species as u8,
                    group[6].species as u8, group[7].species as u8,
                ];
                if *old != ids[..] {
                    old.copy_from_slice(&ids);
                    let start = lo + k * 8;
                    first = first.min(start);
                    last = start + 8;
                }
            }
            for x in end..row.len() {
                let id = row[x].species as u8;
                if cache[x] != id {
                    cache[x] = id;
                    first = first.min(x);
                    last = x + 1;
                }
            }
            if last > 0 {
                left = left.min(first);
                right = right.max(last);
                top = top.min(y);
                bottom = y + 1;
            }
        }
        // GL offset and dimensions, not exclusive endpoints.
        self.wind_dirty = if right == 0 { None } else {
            Some([left as u32, top as u32, (right-left) as u32, (bottom-top) as u32])
        };
        self.wind_species.as_ptr()
    }

    pub fn wind_species_rect(&self) -> *const u32 {
        self.wind_dirty.as_ref().map_or(std::ptr::null(), |r| r.as_ptr())
    }

    pub fn winds(&mut self) -> *const Wind {
        // The JS solver asks for this view before every GPU write.
        self.calm_gpu=false;
        self.winds.as_ptr()
    }

    pub fn confirm_calm_wind(&mut self) {
        // Even the lightest particle needs >5 units. Use the actual GPU
        // bytes, since RGBA8 quantization of still air can vary.
        self.calm_gpu = self.winds.iter().all(|wind| wind.below_motion_threshold());
    }

    // CPU weather affects particles directly. Only set_fluid injects
    // momentum, pressure or smoke into the separate WebGL solver.
    pub fn has_fluid_source(&self)->bool { self.fluid_source.is_some() }

    // The JS solver snapshots these four words before the next tick.
    pub fn fluid_source_bounds(&self) -> *const u32 {
        self.fluid_source.as_ref().map_or(std::ptr::null(), |r| r.as_ptr())
    }

    pub fn burns(&self) -> *const Wind {
        self.burns.as_ptr()
    }
    pub fn paint(&mut self, x: i32, y: i32, size: i32, species: Species) {
        let size = size;
        let radius: f64 = (size as f64) / 2.0;

        let floor = (radius + 1.0) as i32;
        let ciel = (radius + 1.5) as i32;

        for dx in -floor..ciel {
            for dy in -floor..ciel {
                if (((dx * dx) + (dy * dy)) as f64) > (radius * radius) {
                    continue;
                };
                let px = x + dx;
                let py = y + dy;
                let i = self.get_index(px, py);

                if px < 0 || px > self.width - 1 || py < 0 || py > self.height - 1 {
                    continue;
                }
                if self.get_cell(px, py).species == Species::Empty || species == Species::Empty {
                    self.write_brush_cell(i,size,species);
                }
            }
        }
    }

    /// Read-only preflight. An all-blocked or already-erased line is no edit.
    pub fn can_paint_straight(&self,x0:i32,y0:i32,x1:i32,y1:i32,size:i32,species:Species)->bool {
        brush_line::visit(self.width,self.height,(x0,y0),(x1,y1),size,|x,y| {
            (self.get_cell(x,y).species==Species::Empty) != (species==Species::Empty)
        })
    }

    /// Apply the same material brush once to each cell of a round line.
    /// The caller owns the one ordinary undo/history checkpoint.
    pub fn paint_straight(&mut self,x0:i32,y0:i32,x1:i32,y1:i32,size:i32,species:Species)->u32 {
        let mut changed=0u32;
        brush_line::visit(self.width,self.height,(x0,y0),(x1,y1),size,|x,y| {
            let i=self.get_index(x,y);
            if (self.cells[i].species==Species::Empty) != (species==Species::Empty) {
                self.write_brush_cell(i,size,species);
                changed+=1;
            }
            false
        });
        changed
    }

    pub fn push_undo(&mut self) -> u32 {
        #[cfg(feature="physical-quarter-bank-runtime")] if self.test_quarters.mode!=0{return 0;}
        self.clear_redo();
        self.next_undo_id = self.next_undo_id.wrapping_add(1).max(1);
        let id=self.next_undo_id;
        // Evict before allocating, even when every block has changed.
        let reserve=undo::Snapshot::full_cost(self);
        while self.undo_stack.len()>=50 || self.undo_bytes+reserve>self.undo_budget {
            let Some(old)=self.undo_stack.pop_back() else {break};
            self.undo_bytes-=old.released();
        }
        let (state,bytes)=undo::Snapshot::capture(self,id);
        self.undo_bytes+=bytes;
        self.undo_stack.push_front(state);
        id
    }

    /// Restore an edit checkpoint. GPU fluid history is intentionally cleared
    /// by the caller, but time, temperatures and modeled climate rewind.
    pub fn pop_undo_checkpoint(&mut self) -> u32 {
        #[cfg(feature="physical-quarter-bank-runtime")] if self.test_quarters.mode!=0{return 0;}
        if self.undo_stack.is_empty() {return 0;}
        self.clear_redo();
        let state=self.undo_stack.pop_front().unwrap();
        self.undo_bytes-=state.released();
        self.restore_edit_snapshot(state)
    }

    fn restore_edit_snapshot(&mut self, state: undo::Snapshot) -> u32 {
        state.restore_arrays(self);
        #[cfg(feature="physical-plant-operation-links")] self.plant_links.reset();
        self.shared_bed=state.shared_bed;
        self.thermal_tick = state.thermal_tick;
        self.simulation_ticks = state.simulation_ticks;
        self.colony_arrivals.reset(self.simulation_ticks);
        self.water_flow.stop();
        self.grass_mineral_flow.clear();
        self.generation = state.generation;
        self.rng = state.rng;
        self.climate = state.climate;
        self.birth_observation = state.birth_observation;
        self.grass_observation = state.grass_observation;
        self.grass_seed_birth_observation = state.grass_seed_birth_observation;
        self.death_observation = state.death_observation;
        self.winds.fill(Wind { dx:126,dy:126,pressure:0,density:0 });
        self.fluid_source=None;
        self.burns.fill(Wind { dx:0,dy:0,pressure:0,density:0 });
        state.id
    }

    fn clear_redo(&mut self) {
        while let Some(old)=self.redo_stack.pop_back(){self.undo_bytes-=old.released();}
    }

    fn exchange_edit(&mut self, redo: bool) -> u32 {
        #[cfg(feature="physical-quarter-bank-runtime")] if self.test_quarters.mode!=0{return 0;}
        if if redo { self.redo_stack.is_empty() } else { self.undo_stack.is_empty() } {
            return 0;
        }
        let reserve=undo::Snapshot::full_cost(self);
        while self.undo_bytes.saturating_add(reserve)>self.undo_budget {
            // Never evict the next requested checkpoint. Lose the farthest
            // retained checkpoints first, before allocating a new one.
            let old=if self.undo_stack.len()>(if redo {0} else {1}) {
                self.undo_stack.pop_back()
            } else if self.redo_stack.len()>(if redo {1} else {0}) {
                self.redo_stack.pop_back()
            } else {return 0;};
            self.undo_bytes-=old.unwrap().released();
        }
        self.next_undo_id=self.next_undo_id.wrapping_add(1).max(1);
        let target=if redo{self.redo_stack.front()}else{self.undo_stack.front()};
        let (current,bytes)=undo::Snapshot::capture_against(self,self.next_undo_id,target);
        self.undo_bytes+=bytes;
        let state=if redo {
            self.undo_stack.push_front(current);
            self.redo_stack.pop_front().unwrap()
        } else {
            self.redo_stack.push_front(current);
            self.undo_stack.pop_front().unwrap()
        };
        self.undo_bytes-=state.released();
        self.restore_edit_snapshot(state)
    }

    pub fn undo_edit_checkpoint(&mut self)->u32 { self.exchange_edit(false) }
    pub fn redo_edit_checkpoint(&mut self)->u32 { self.exchange_edit(true) }
    pub fn redo_depth(&self)->usize { self.redo_stack.len() }
    pub fn top_undo_checkpoint(&self)->u32 {self.undo_stack.front().map_or(0,|s|s.id)}
    pub fn top_redo_checkpoint(&self)->u32 {self.redo_stack.front().map_or(0,|s|s.id)}
    pub fn has_edit_checkpoint(&self,id:u32)->bool {
        self.has_undo(id)||self.redo_stack.iter().any(|s|s.id==id)
    }

    pub fn pop_undo(&mut self) -> bool {
        self.pop_undo_checkpoint()!=0
    }

    pub fn flush_undos(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.undo_bytes=0;
    }

    pub fn undo_history_bytes(&self)->usize { self.undo_bytes }
    pub fn undo_depth(&self)->usize { self.undo_stack.len() }
    pub fn has_undo(&self,id:u32)->bool {self.undo_stack.iter().any(|s|s.id==id)}
    pub fn set_undo_budget_mib(&mut self,mib:usize) {
        self.undo_budget=mib.clamp(16,64)*1024*1024;
        while self.undo_bytes>self.undo_budget && self.undo_stack.len()+self.redo_stack.len()>1 {
            let old=if self.undo_stack.len()>1 {self.undo_stack.pop_back()} else {self.redo_stack.pop_back()}.unwrap();
            self.undo_bytes-=old.released();
        }
    }

    pub fn new(width: i32, height: i32) -> Universe {
        let cells = (0..width * height).map(|_i| EMPTY_CELL).collect();
        let winds: Vec<Wind> = (0..width * height)
            .map(|_i| Wind {
                dx: 126,
                dy: 126,
                pressure: 0,
                density: 0,
            })
            .collect();

        let burns: Vec<Wind> = (0..width * height)
            .map(|_i| Wind {
                dx: 0,
                dy: 0,
                pressure: 0,
                density: 0,
            })
            .collect();
        let rng = SimulationRandom::new(0x734f6b89de5f83cc);
        Universe {
            width,
            height,
            cells,
            temperatures: vec![thermal::AMBIENT; (width * height) as usize],
            birth:vec![0;(width*height) as usize],
            #[cfg(feature="physical-plant-operation-links")] plant_links:plant_links::Links::new(width as usize,height as usize),
            shared_bed:Default::default(),
            shared_bed_keys:Vec::new(),
            #[cfg(test)] test_shared_bed:false,
            #[cfg(any(test,feature="physical-quarter-bank-runtime"))] test_quarters:Default::default(),
            birth_observation: Default::default(),
            grass_observation: Default::default(),
            grass_seed_birth_observation: Default::default(),
            colony_arrivals: Default::default(),
            water_flow: Default::default(),
            grass_mineral_flow: Default::default(),
            death_observation: Default::default(),
            thermal_tick: 0,
            simulation_ticks: 0,
            undo_stack: VecDeque::with_capacity(50),
            redo_stack: VecDeque::new(),
            undo_bytes:0,
            undo_budget:16*1024*1024,
            next_undo_id: 0,
            burns,
            fluid_source:None,
            wind_species:Vec::new(),
            wind_dirty:None,
            calm_gpu:false,
            winds,
            generation: 0,
            rng,
            climate: weather::Climate::new(width as usize, height as usize),
            rooted_plants: Vec::new(),
            root_queue: Vec::new(),
            ecology_work: Default::default(),
            marks: dispatch::Marks::new((width*height) as usize),
            weather_work: Default::default(),
            ambient: Vec::new(),
            #[cfg(test)]
            life_trial: None,
            #[cfg(test)]
            test_animal_cost_stride:0, // use the same maintenance interval as play
            #[cfg(test)]
            test_dry_cost_grace:true,
            #[cfg(test)]
            test_dry_grace_payments:0,
            #[cfg(test)]
            test_generous_ecology:true,
            #[cfg(test)]
            test_partial_leaf_grazing:true,
            #[cfg(test)]
            test_plant_day_cost_stride:1,
            #[cfg(test)]
            test_root_contiguous_reach:true,
            #[cfg(test)]
            test_predator_sight:fauna::SIGHT,
            #[cfg(test)]
            test_predator_route:true,
            #[cfg(test)]
            test_fauna_tally:[0;6],
            #[cfg(test)]
            habitat: lifetime::Habitat {part_grass:true,budget:fauna::SEARCH_LIMIT,..Default::default()},
        }
    }
}

//private methods
impl Universe {

    fn write_brush_cell(&mut self,i:usize,size:i32,species:Species) {
        self.temperatures[i] = thermal::initial(species);
        lifecycle::on_change(self,i,species);
        self.cells[i] = Cell {
            species: species,
            ra: if let Some(ra) = botany::initial_ra(species) { ra } else { 60
                + (size as u8)
                + (self.rng.gen::<f32>() * 30.) as u8
                + ((self.generation % 127) as i8 - 60).abs() as u8 },
            rb: 0,
            clock: self.generation,
        }
    }

    fn get_index(&self, x: i32, y: i32) -> usize {
        (x * self.height + y) as usize
    }

    fn get_cell(&self, x: i32, y: i32) -> Cell {
        let i = self.get_index(x, y);
        return self.cells[i];
    }

    fn tick_dispatch<const SKIP: bool>(&mut self) {
        self.tick_engine::<SKIP,true,true,{dispatch::SPAN}>();
    }

    fn tick_engine<const SKIP:bool,const FAST:bool,const LOCAL:bool,const SPAN:usize>(&mut self) {
        // Only set_fluid writes the injection field. For thin sources far
        // apart, avoid clearing the untouched gaps between successive rows.
        if let Some([left, top, right, bottom]) = self.fluid_source.take() {
            if FAST {
                let stride = self.height as usize;
                let begin = top as usize * stride + left as usize;
                let end = (bottom as usize - 1) * stride + right as usize;
                let zero = Wind { dx:0, dy:0, pressure:0, density:0 };
                let cols = (right - left) as usize;
                if bottom - top >= 4 && cols <= stride / 4 {
                    for row in self.burns[begin..end].chunks_mut(stride) {
                        row[..cols].fill(zero);
                    }
                } else {
                    self.burns[begin..end].fill(zero);
                }
            }
        }
        self.marks.clear();
        if LOCAL && self.calm_gpu {
            // Climate wind is added only to these three airborne materials.
            // Keep live reads and the original scan order for moving cells.
            if self.has_weather_wind() {
                self.apply_wind::<true, true, true>();
            }
        } else if LOCAL && SKIP && !cfg!(feature = "unfiltered-wind") {
            self.apply_wind::<true, true, false>();
        } else {
            self.apply_wind::<SKIP, false, false>();
        }
        #[cfg(test)] bench::mark("wind");
        self.generation = self.generation.wrapping_add(1);
        self.marks.clear();
        for x in 0..self.width {
            let scanx = if self.thermal_tick % 2 == 0 {
                self.width - (1 + x)
            } else {
                x
            };

            self.particles::<SKIP, FAST, SPAN>(scanx);
        }

        self.generation = self.generation.wrapping_add(1);
        self.marks.clear();
        self.thermal_tick = self.thermal_tick.wrapping_add(1);
        self.simulation_ticks = self.simulation_ticks.saturating_add(1);
        #[cfg(test)] bench::mark("particles");
        if self.thermal_tick % 2 == 0 {
            thermal::run::<FAST>(self);
            #[cfg(test)] bench::mark("air_phase");
        }
        if self.simulation_ticks % weather::INTERVAL == 0 {
            weather::step(self);
            #[cfg(test)] bench::mark("weather");
        }
        if self.thermal_tick % 8 == 0 {
            if LOCAL {ecology_work::step(self);} else {
                soil::step(self);
                botany::transport(self);
                woodland::transport(self);
                climate::step(self);
                fauna::step(self);
            }
            #[cfg(any(test,feature="physical-quarter-bank-runtime"))] botany::quarter_bridge::step(self);
            shared_bed::step(self);
            colonization::step(self);
        }
    }

    fn has_weather_wind(&self) -> bool {
        self.climate.wind_x.iter().chain(&self.climate.wind_y).any(|&v| v != 0)
    }

    fn apply_wind<const SKIP: bool, const FILTER: bool, const CALM: bool>(&mut self) {
        let weather = CALM || (FILTER && self.has_weather_wind());
        const N: usize = 16;
        let h = self.height as usize;
        for x in 0..self.width {
            let start = x as usize * h;
            let mut y = 0;
            let mut misses = 0;
            while y < h {
                let mut end = h;
                if FILTER && !cfg!(feature = "scalar-wind") && y + N <= h {
                    // Only inspect live cells as the cursor reaches them.
                    // Empty (0) and Wall (1) cannot move even with weather
                    // wind. Never carry this decision across passes or ticks.
                    let group = &self.cells[start+y..start+y+N];
                    if group[0].species as u8 <= 1
                        && group.iter().fold(0u8, |a, c| a | c.species as u8) <= 1
                    {
                        y += N;
                        misses = 0;
                        continue;
                    }
                    // Dense columns stay scalar after three mixed spans.
                    misses += 1;
                    if misses < 3 { end = y + N; }
                }
                while y < end {
                    let i = start + y;
                    let row = y as i32;
                    y += 1;
                    let cell = self.cells[i];
                    if CALM {
                        if !matches!(cell.species, Species::Steam | Species::Cloud | Species::Gas) {
                            continue;
                        }
                    } else if SKIP && matches!(cell.species,
                        Species::Empty | Species::Wall | Species::Cloner | Species::Plant) {
                        continue;
                    }
                    let wind = self.winds[i];
                    if FILTER && !CALM && wind.below_motion_threshold()
                        && !(weather && matches!(cell.species, Species::Steam | Species::Cloud | Species::Gas))
                    {
                        continue;
                    }
                    Self::blow_wind(cell, wind, SandApi { universe: self, x, y: row });
                }
            }
        }
    }

    fn blow_wind(cell: Cell, mut wind: Wind, mut api: SandApi) {
        let u=&*api.universe;
        if u.marks.skip(u.get_index(api.x,api.y),cell.clock,u.generation) {return;}
        if matches!(cell.species, Species::Empty | Species::Plant) || woodland::tissue(cell.species) {
            return;
        }
        // Weather wind only pushes air-borne particles. Sand, water and solids
        // keep obeying the fluid solve, so the two fields never fight over the
        // same cell.
        if matches!(cell.species, Species::Steam | Species::Cloud | Species::Gas) {
            let (cx, cy) = api.universe.climate.wind_at(api.x as usize, api.y as usize);
            if cx != 0 { wind.dy = (wind.dy as i16 + cx).clamp(0, 252) as u8; }
            if cy != 0 { wind.dx = (wind.dx as i16 + cy).clamp(0, 252) as u8; }
        }
        let mut dx = 0;
        let mut dy = 0;

        let threshold = match cell.species {
            Species::Empty => 500,
            Species::Wall => 500,
            Species::Cloner => 500,

            Species::Stone => 70,
            Species::Wood => 70,

            Species::Lava => 60,
            Species::Ice => 60,

            Species::Fungus => 54,

            Species::Oil => 50,

            // Intentionally left out and covered by the default case
            // Species::Water => 40,
            // Species::Acid => 40,
            Species::Seed => 35,

            Species::Sand => 30,
            Species::Mite | Species::Predator => 70,
            Species::Rocket => 30,

            Species::Dust => 10,
            Species::Fire => 5,
            Species::Gas => 5,
            Species::Steam => 8,
            Species::Cloud => 14,
            Species::Soil => if cell.rb > 0 { 110 } else { 60 },
            Species::Organic => 42,
            /*
             Some hacked species values exist outside of the enum values.
             Making sure the default case is emitted allows "BELP" to have a defined wind threshold.
             Originally, threshold was a hardcoded value, so this preserves that original glitch behavior.
             See: https://sandspiel.club/#eMlYGC52XIto0NM1WjaJ
            */
            _ => 40,
        };

        let wx = (wind.dy as i32) - 126;
        let wy = (wind.dx as i32) - 126;

        if wx > threshold {
            dx = 1;
        }
        if wy > threshold {
            dy = 1;
        }
        if wx < -threshold {
            dx = -1;
        }
        if wy < -threshold {
            dy = -1;
        }
        if dx==0 && dy==0 { return; }
        let target=api.get(dx,dy).species;
        if target==Species::Fungus && matches!(cell.species,Species::Water|Species::Gas|Species::Steam|Species::Cloud|Species::Oil) {
            species::permeate(&mut api,cell,dx,dy);
            return;
        }
        if porosity::porous(target) && matches!(cell.species,Species::Water|Species::Gas|Species::Steam|Species::Cloud) {
            porosity::flow(&mut api,cell,dx,dy,true);
            return;
        }
        if target == Species::Empty {
            if dy == -1
                && api.get(dx, -2).species == Species::Empty
                && (cell.species == Species::Sand
                    || cell.species == Species::Water
                    || cell.species == Species::Lava
                    || cell.species == Species::Acid
                    || cell.species == Species::Mite
                    || cell.species == Species::Dust
                    || cell.species == Species::Oil
                    || cell.species == Species::Rocket)
            {
                dy = -2;
            }
            api.move_to(dx, dy, cell, false);
            return;
        }
    }
}

#[cfg(test)]
mod reset_tests {
    use super::*;
    #[test]
    fn wind_species_uploads_cover_live_edits_and_restore() {
        for stride in [1, 7, 8, 17, 31, 32, 33, 63, 64, 65, 300, 450] {
            let mut u=Universe::new(9,stride);
            let mut texture=vec![0u8;u.cells.len()];
            let mut apply=|u:&mut Universe| {
                u.pack_wind_species();
                if let Some([x,y,w,h])=u.wind_dirty {
                    assert!(w>0 && h>0 && x+w<=stride as u32 && y+h<=9);
                    for row in y..y+h {
                        let start=(row*stride as u32+x) as usize;
                        let range=start..start+w as usize;
                        texture[range.clone()].copy_from_slice(&u.wind_species[range]);
                    }
                }
                assert!(u.cells.iter().zip(&texture).all(|(c,id)|c.species as u8==*id));
                u.pack_wind_species();
                assert!(u.wind_species_rect().is_null());
            };
            apply(&mut u);
            for c in &mut u.cells { c.species = Species::Water; }
            apply(&mut u);
            for x in 0..32.min(stride as usize) {
                u.cells[x].species = Species::Gas;
                apply(&mut u);
                u.cells[x].species = Species::Water;
                apply(&mut u);
                u.cells[x].clock = 17;
                u.cells[x].rb = 121;
            }
            u.cells[0].ra=191;
            u.pack_wind_species();
            assert!(u.wind_species_rect().is_null());
            u.push_undo();
            u.cells.last_mut().unwrap().species=Species::Wall;
            apply(&mut u);
            u.cells[0].species=Species::Fire;
            u.cells[stride as usize*3].species=Species::Sand;
            apply(&mut u);
            assert!(u.pop_undo());
            apply(&mut u);
            u.paint(4,0,3,Species::Water);
            apply(&mut u);
            u.reset();
            apply(&mut u);
        }
    }

    #[test]
    fn source_bounds_cover_writes_and_expire_on_tick_reset_and_undo() {
        let mut u = Universe::new(31, 17);
        let zero = Wind { dx:0, dy:0, pressure:0, density:0 };
        let source = Wind { pressure:170, ..zero };
        assert!(u.fluid_source_bounds().is_null());
        u.push_undo();
        let write = |u: &mut Universe, x, y| {
            SandApi { x, y, universe:u }.set_fluid(source);
        };
        write(&mut u, 29, 1);
        assert_eq!(u.fluid_source, Some([1,29,2,30]));
        write(&mut u, 4, 16);
        write(&mut u, 13, 8);
        assert_eq!(u.fluid_source, Some([1,4,17,30]));
        u.tick();
        assert!(u.burns.iter().all(|&b| b == zero));
        assert!(!u.has_fluid_source());
        // Narrow bounds at the last column with a short final slice.
        for x in [0, 7, 20, 30] {
            write(&mut u, x, 15);
            write(&mut u, x, 16);
        }
        u.tick();
        assert!(u.burns.iter().all(|&b| b == zero));
        write(&mut u, 30, 16);
        u.tick();
        assert_eq!(u.burns.last(), Some(&zero));
        write(&mut u, 0, 0);
        assert!(u.pop_undo());
        assert!(u.fluid_source_bounds().is_null());
        assert!(u.burns.iter().all(|&b| b == zero));
        write(&mut u, 8, 3);
        u.reset();
        assert!(!u.has_fluid_source());
        assert!(u.burns.iter().all(|&b| b == zero));
    }

    #[test]
    fn coarse_weather_checkpoint_continues_matches_and_rejects_bad_restore_atomically() {
        let mut world=Universe::new(24,24);
        for x in 0..24 {world.paint(x,22,1,Species::Wall);}
        for x in 2..10 {world.paint(x,21,1,Species::Water);}
        for x in 12..20 {world.paint(x,19,1,Species::Cloud);}
        for _ in 0..185 {world.tick();}
        let checkpoint=world.weather_checkpoint();
        assert!(checkpoint[4..].iter().any(|&n|n!=0));
        let mut resumed=Universe::new(24,24);
        resumed.cells=world.cells.clone();resumed.temperatures=world.temperatures.clone();resumed.birth=world.birth.clone();
        resumed.restore_simulation_ticks(world.simulation_ticks());
        let r=world.simulation_random_state();
        resumed.restore_simulation_random_state(r[0],r[1],r[2] as u8);
        assert!(resumed.restore_weather_checkpoint(checkpoint.clone()));
        let mut invalid=checkpoint.clone();invalid[7]=200;
        assert!(!resumed.restore_weather_checkpoint(invalid));
        assert_eq!(resumed.weather_checkpoint(),checkpoint);
        for _ in 0..192{
            world.tick();resumed.tick();
            assert_eq!(world.cells,resumed.cells);
            assert_eq!(world.temperatures,resumed.temperatures);
            assert_eq!(world.weather_checkpoint(),resumed.weather_checkpoint());
        }
    }

    #[test]
    fn random_checkpoint_preserves_upstream_stream_and_dispatch_phase() {
        let seed=0x734f6b89de5f83cc;
        let mut baseline=SplitMix64::seed_from_u64(seed);
        let mut u=Universe::new(12,10);
        for i in 0..470 {
            if i%3==0 {assert_eq!(u.rng.next_u64(),baseline.next_u64());}
            else {assert_eq!(u.rng.next_u32(),baseline.next_u32());}
        }
        for x in 1..11 {u.paint(x,2,1,Species::Sand);u.paint(x,7,1,Species::Soil);}
        u.restore_simulation_ticks(241);
        u.generation=252; // cross old byte rollover in this continuation
        u.tick();
        let state=u.simulation_random_state();
        let mut loaded=Universe::new(12,10);
        loaded.cells=u.cells.clone();
        loaded.temperatures=u.temperatures.clone();
        loaded.restore_simulation_ticks(u.simulation_ticks());
        loaded.restore_simulation_random_state(state[0],state[1],state[2] as u8);
        for _ in 0..13 {
            u.tick();loaded.tick();
            assert_eq!(u.cells,loaded.cells);
            assert_eq!(u.temperatures,loaded.temperatures);
            assert_eq!(u.simulation_random_state(),loaded.simulation_random_state());
        }
    }
    #[test]
    fn undo_rewinds_weather_and_clock_and_empty_undo_keeps_world() {
        let mut u = Universe::new(4, 4);
        u.cells[3].species = Species::Stone;
        u.temperatures[3] = 28;
        u.simulation_ticks = 9599;
        u.climate.precipitation = 3;
        u.push_undo();
        u.reset();
        u.simulation_ticks = 9601;
        u.climate.precipitation = 0;
        assert!(u.pop_undo());
        assert_eq!(u.cells[3].species, Species::Stone);
        assert_eq!(u.temperatures[3], 28);
        assert_eq!(u.simulation_ticks, 9599);
        assert_eq!(u.climate.precipitation, 3);
        assert!(!u.pop_undo());
        assert_eq!(u.cells[3].species, Species::Stone);
        assert_eq!(u.simulation_ticks, 9599);
    }

    #[test]
    fn census_counts_stored_water_and_minerals() {
        let mut u=Universe::new(3,1);
        u.cells[0]=Cell{species:Species::Soil,ra:4,rb:3,clock:0};
        u.cells[1]=Cell{species:Species::Mite,ra:60,rb:botany::pack(2,2),clock:0};
        u.cells[2]=Cell{species:Species::Cloud,ra:110,rb:0,clock:0};
        let s=u.ecology_stats();
        assert_eq!(s[Species::Mite as usize],1);
        assert_eq!(s[Species::Cloud as usize],1);
        assert_eq!(s[25],6);assert_eq!(s[26],7);
    }

    #[test]
    fn season_state_is_derived_from_the_saved_clock() {
        let mut u=Universe::new(1,1);
        u.restore_simulation_ticks(3*climate::DAYS_PER_SEASON*climate::DAY_TICKS+climate::DAY_TICKS/2);
        let state=u.season_state();
        assert_eq!(state[0],3);
        assert_eq!(state[1],31);
        assert_eq!(state[2],1);
        assert_eq!(state[3],0);
        u.restore_simulation_ticks(climate::YEAR_TICKS);
        assert_eq!(u.season_state()[0],0);
        assert_eq!(u.season_state()[2],2);
    }

    #[test]
    fn new_and_reset_have_neutral_wind() {
        let mut u=Universe::new(3,3);
        assert!(u.winds.iter().all(|v|v.dx==126&&v.dy==126));
        u.winds[4].dx=255;
        u.reset();
        assert!(u.winds.iter().all(|v|v.dx==126&&v.dy==126));
    }
}


impl Universe {
    // Only the paired native trials can alter the pace of recruitment.
    #[inline]
    fn growth_interval(&self, normal:i32) -> i32 {
        #[cfg(test)]
        if self.habitat.growth {return normal-1;}
        normal
    }
    #[inline]
    fn brood_interval(&self, normal:i32) -> i32 {
        #[cfg(test)]
        if self.habitat.brood {return normal-1;}
        normal
    }
    pub(crate) fn generous_ecology(&self) -> bool {
        #[cfg(test)]
        {self.test_generous_ecology}
        #[cfg(not(test))]
        {true}
    }
}

#[cfg(test)]
mod vegetation_cover_tests {
    use super::*;
    #[test]
    fn vegetation_cover_counts_columns_without_overlap_or_roots() {
        let mut u = Universe::new(5, 4);
        assert_eq!(u.ecology_vegetation_cover(), vec![5,0,0,0]);
        for (x,y,s) in [
            (0,0,Species::Plant),(0,2,Species::Plant),(0,3,Species::TreeLeaf),
            (1,1,Species::TreeLeaf),(2,2,Species::TreeRoot),(3,0,Species::TreeStem),
            (4,3,Species::Plant)
        ] { let i = u.get_index(x,y); u.cells[i].species=s; }
        let before = u.cells.clone();
        assert_eq!(u.ecology_vegetation_cover(), vec![5,2,2,3]);
        assert!(u.cells.iter().zip(&before).all(|(a,b)| a.species==b.species && a.ra==b.ra && a.rb==b.rb && a.clock==b.clock));
        assert_eq!(u.simulation_ticks(),0);
    }
}

#[cfg(test)]
mod grass_seed_conditions_test {
    use super::{Species,climate,botany,lifecycle,scenarios::Scenario};
    use self::Species::{Fire,Organic,Plant,Seed,Soil,Wall};

    #[test]
    fn seed_conditions_read_real_visible_sites_and_keep_hidden_separate() {
        let mut s=Scenario::new(122,13);
        let t=120*climate::DAY_TICKS;let y=6;
        s.u.restore_simulation_ticks(t);
        s.u.seed_initial_simulation(70);
        for k in 0..8 {
          for slot in 0..=k {
            let x=2+3*(k*(k+1)/2+slot);let i=s.idx(x,y);
            s.set_with(x,y,Seed,30,botany::pack(1,1));
            lifecycle::born(&mut s.u,i);
            match k {
                1=>s.set(x,y+1,Wall),
                2 if slot==0=>s.set_with(x,y+1,Organic,botany::pack(0,4),0),
                2=>s.set_with(x,y+1,Soil,4,0),
                3 if slot==0=>s.set_with(x,y+1,Organic,botany::pack(4,0),0),
                3=>s.set_with(x,y+1,Soil,0,4),
                _=>s.set_with(x,y+1,Soil,4,4),
            }
            if k==4 {s.u.temperatures[i]=0;}
            if k==5 {for d in 1..=4 {s.set_with(x,y-d,Soil,4,4);}}
            if k==6 {s.set(x+1,y,Fire);}
            if k==7 {s.u.birth[i]=1;}
            if k==6&&slot==0 {s.u.birth[i]=1;} // current hard hazard takes priority
            if k==7&&slot==0 {s.u.temperatures[i]=0;} // non-lethal cold does not reset expiry
          }
        }
        let a=s.idx(112,y);let b=s.idx(115,y);
        for x in [112,115] {s.set_with(x,y,Plant,55,botany::pack(1,1));s.set_with(x,y+1,Soil,4,4);}
        let seed=u32::from_le_bytes([Seed as u8,30,0x11,0]);
        let organic=u32::from_le_bytes([Organic as u8,0x11,0,0]);
        let stamp=lifecycle::stamp(t) as u32;
        assert!(s.u.restore_shared_bed_checkpoint(vec![a as u32,seed,(stamp<<16)|20,b as u32,organic,20]));
        let bytes=s.u.cells.clone();let temp=s.u.temperatures.clone();let birth=s.u.birth.clone();
        let bank=s.u.shared_bed_checkpoint();let rng=s.u.simulation_random_state();let weather=s.u.weather_checkpoint();
        let held=s.u.grass_germination_observation();let resources=s.u.ecology_stats();
        assert_eq!(resources[Seed as usize],37);
        let codes=[0,5,1,2,4,7,8,9];
        let mut expected=vec![0u8;122*13];
        for k in 0..8 {for slot in 0..=k {
            let x=2+3*(k*(k+1)/2+slot);
            expected[s.idx(x,y)]=(k+1) as u8;
        }}
        for _ in 0..2 {
            assert_eq!(s.u.grass_seed_conditions(),vec![1,2,3,4,5,6,7,8,1]);
            assert_eq!(s.u.grass_seed_condition_map(),expected);
            assert_eq!(expected[a],0,"a host does not inherit a parked seed's colour");
            assert_eq!(expected[b],0,"a parked litter record is not a visible seed");
            for (k,&reason) in codes.iter().enumerate() {
                for slot in 0..=k {
                    let x=(2+3*(k*(k+1)/2+slot)) as i32;
                    let row=s.u.spot_report(x,y as i32);
                    assert_eq!((row[0],row[8]),(Seed as i32,reason),"physical seed at {x}");
                }
            }
            assert_eq!(s.u.spot_report(112,y as i32)[0],Plant as i32,"hidden seed is not the host");
        }
        assert_eq!(s.u.cells,bytes);assert_eq!(s.u.temperatures,temp);assert_eq!(s.u.birth,birth);
        assert_eq!(s.u.shared_bed_checkpoint(),bank);assert_eq!(s.u.simulation_random_state(),rng);
        assert_eq!(s.u.weather_checkpoint(),weather);assert_eq!(s.u.grass_germination_observation(),held);
        assert_eq!(s.u.simulation_ticks(),t);assert_eq!(s.u.ecology_stats(),resources);
        println!("GRASS_SEED_CONDITIONS_NATIVE visible_36_parked_1_exact_read_only");
        println!("GRASS_SEED_LOCATIONS_NATIVE exact_36_coordinates_eight_codes_parked_unmarked_read_only");
        println!("GRASS_SEED_SPOT_EXACT_NATIVE point36_same_eight_statuses_dry_and_mineral_litter_fire_before_expiry_unchanged");
    }
}
