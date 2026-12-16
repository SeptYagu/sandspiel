//! Local porous ground: one free water particle equals one stored water unit.
//! Soil ra is fertility (0..MAX_FERTILITY); rb is stored water (0..CAPACITY).
//! Organic rb is accumulated decomposition progress. No extra per-cell array.
use super::{Cell, Species, Universe, EMPTY_CELL};

pub const CAPACITY: u8 = 6;
pub const INITIAL_FERTILITY: u8 = 4;
pub const MAX_FERTILITY: u8 = 15;
/// Decomposition progress at which litter turns back into soil. Shared with
/// the fungal digester so "the fungus eats faster" means the same clock.
pub const DECAY_DONE: u8 = 96;
#[cfg(test)]
const HUMUS_FERTILITY: u8 = 12;

pub(super) fn absorb(u: &mut Universe, soil: usize, water: usize) {
    debug_assert!(u.cells[soil].rb < CAPACITY);
    let n = u.cells[soil].rb as i32 + 1;
    u.temperatures[soil] = ((u.temperatures[soil] as i32 * n + u.temperatures[water] as i32) / (n + 1)) as i16;
    u.cells[soil].rb += 1;
    u.cells[water] = EMPTY_CELL;
    u.temperatures[water] = super::thermal::AMBIENT;
}

fn transfer(u: &mut Universe, from: usize, to: usize) {
    u.cells[from].rb -= 1;
    u.cells[to].rb += 1;
}

fn release(u: &mut Universe, from: usize, to: usize) {
    u.cells[from].rb -= 1;
    u.cells[to] = Cell { species: Species::Water, ra: 110, rb: 0, clock: u.generation };
    u.temperatures[to] = u.temperatures[from];
}

pub fn step(u: &mut Universe) {
    step_rows(u,0..u.height as usize);
}

pub(super) fn step_rows(u:&mut Universe,rows:std::ops::Range<usize>) {
    let w = u.width as usize;
    let h = u.height as usize;
    // Work from the bottom up: an absorbed/transported unit cannot cascade
    // through a whole column during a single hydrology step.
    for y in rows.clone().rev() {
        for k in 0..w {
            let x = if (u.thermal_tick / 8) % 2 == 0 { k } else { w-1-k };
            let i = x*h+y;
            if !matches!(u.cells[i].species,Species::Organic|Species::Soil) {continue;}
            let above = if y>0 { Some(i-1) } else { None };
            let below = if y+1<h { Some(i+1) } else { None };
            let left = if x>0 { Some(i-h) } else { None };
            let right = if x+1<w { Some(i+h) } else { None };
            let neighbours = [above, left, right, below];

            if u.cells[i].species == Species::Organic {
                let t = u.temperatures[i];
                if t >= 5 && t <= 45 && (super::botany::water(u.cells[i].ra)>0 || neighbours.iter().flatten().any(|&j|
                    (u.cells[j].species == Species::Soil && u.cells[j].rb > 0) ||
                    u.cells[j].species == Species::Water)) {
                    // Ambient decay is deliberately slow: litter has to persist
                    // for days so a colony can actually reach it, otherwise
                    // damp ground destroys its own food faster than it can be
                    // used. A colony next to it works several times faster.
                    // Staggering by column keeps the pass cheap and avoids every
                    // litter cell advancing on the same tick.
                    if (u.simulation_ticks/8 + x as u32) % 8 == 0 {
                        let fungal = neighbours.iter().flatten().any(|&j| u.cells[j].species==Species::Fungus);
                        #[cfg(test)]
                        let slow_background = fungal && u.habitat.ambient_litter_experiment;
                        #[cfg(not(test))]
                        let slow_background = false;
                        #[cfg(test)]
                        if slow_background {u.habitat.ambient_litter_pulses+=1;}
                        u.cells[i].rb = u.cells[i].rb.saturating_add(if fungal && !slow_background {3} else {1});
                    }
                    if u.cells[i].rb >= DECAY_DONE {
                        u.cells[i].species = Species::Soil;
                        let reserves=u.cells[i].ra;
                        u.cells[i].ra = super::botany::nutrient(reserves).min(MAX_FERTILITY);
                        u.cells[i].rb = super::botany::water(reserves).min(CAPACITY);
                    }
                }
                continue;
            }

            // Frozen ground retains its existing water but does not transport it.
            if u.temperatures[i] <= 0 { continue; }

            // Gravity-fed infiltration, followed by slower sideways absorption.
            if u.cells[i].rb < CAPACITY {
                let source = above.filter(|&j| u.cells[j].species == Species::Water)
                    .or_else(|| if u.cells[i].rb < CAPACITY-1 {
                        [left,right].iter().flatten().copied().find(|&j| u.cells[j].species == Species::Water)
                    } else { None });
                if let Some(j) = source { absorb(u,i,j); continue; }
            }

            let m = u.cells[i].rb;
            if m == 0 { continue; }

            // Downward percolation distinguishes two regimes: water held below
            // field capacity only moves when the layer below is two units
            // drier (so light rain stays in the rooting layer), while a
            // saturated layer drains freely and recharges deeper groundwater.
            if let Some(j) = below {
                if u.cells[j].species == Species::Soil && u.temperatures[j] > 0 &&
                    u.cells[j].rb < CAPACITY &&
                    (m == CAPACITY || m >= u.cells[j].rb.saturating_add(2)) {
                    transfer(u,i,j); continue;
                }
                if m == CAPACITY && u.cells[j].species == Species::Empty {
                    release(u,i,j); continue;
                }
            }
            let mut moved = false;
            for j in [left,right].iter().flatten().copied() {
                if u.cells[j].species == Species::Soil && u.temperatures[j] > 0 &&
                    m >= u.cells[j].rb.saturating_add(2) {
                    transfer(u,i,j); moved = true; break;
                }
            }
            if moved { continue; }

            // A saturated exposed bank can feed a spring or surface runoff.
            if m == CAPACITY {
                for j in [left,right].iter().flatten().copied() {
                    if u.cells[j].species == Species::Empty && y+1<h &&
                        u.cells[j+1].species == Species::Empty {
                        release(u,i,j); break;
                    }
                }
            }
        }
    }

    // Capillary rise: without it every unit sinks below the reach of shallow
    // roots and ordinary planting fails no matter how much water is added.
    // This pass runs top-down (so a unit climbs at most one cell per pass) and
    // only every other hydrology step, i.e. slower than gravity infiltration.
    if (u.thermal_tick / 8) % 2 == 0 {
        for x in 0..w {
            for y in rows.start..rows.end.saturating_sub(1) {
                let i = x*h+y;
                if u.cells[i].species != Species::Soil || u.temperatures[i] <= 0 { continue; }
                let below = i+1;
                if u.cells[below].species != Species::Soil || u.temperatures[below] <= 0 { continue; }
                if u.cells[below].rb >= u.cells[i].rb.saturating_add(2) {
                    u.cells[i].rb += 1;
                    u.cells[below].rb -= 1;
                }
            }
        }
    }

    // Slowly redistribute fertility through wet horizontal soil. Each bond is
    // processed once; no fertilizer is generated by this redistribution.
    for x in 0..w.saturating_sub(1) {
        for y in rows.clone() {
            let a=x*h+y;
            let b=(x+1)*h+y;
            if u.cells[a].species == Species::Soil && u.cells[b].species == Species::Soil &&
                u.cells[a].rb > 0 && u.cells[b].rb > 0 &&
                u.temperatures[a] > 0 && u.temperatures[b] > 0 {
                let diff=u.cells[a].ra as i16-u.cells[b].ra as i16;
                if diff >= 2 { u.cells[a].ra -= 1; u.cells[b].ra += 1; }
                else if diff <= -2 { u.cells[a].ra += 1; u.cells[b].ra -= 1; }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::Wind;
    fn cell(s:Species,ra:u8,rb:u8)->Cell { Cell {species:s,ra,rb,clock:0} }
    fn water_total(u:&Universe)->usize {
        u.cells.iter().map(|c| match c.species {
            Species::Water|Species::Ice|Species::Steam|Species::Cloud=>1,
            Species::Soil=>c.rb as usize,
            _=>0
        }).sum()
    }

    #[test]
    fn light_rain_soaks_in_and_stays_in_the_rooting_layer() {
        let mut u=Universe::new(3,5);
        u.cells.fill(cell(Species::Wall,0,0));
        u.cells[6]=cell(Species::Water,110,0);
        u.cells[7]=cell(Species::Soil,4,0);
        u.cells[8]=cell(Species::Soil,4,0);
        step(&mut u);
        assert_eq!(u.cells[7].rb,1);
        assert_eq!(u.cells[6].species,Species::Empty);
        // Below field capacity the unit stays where a shallow root can reach
        // it instead of draining into the bedrock.
        step(&mut u);
        assert_eq!(u.cells[8].rb,0);
        assert_eq!(u.cells[7].rb,1);
        assert_eq!(water_total(&u),1);
    }

    #[test]
    fn capillary_rise_wets_a_dry_surface_and_saturated_banks_run_off() {
        let mut u=Universe::new(1,3);
        u.cells[0]=cell(Species::Soil,4,0);
        u.cells[1]=cell(Species::Soil,4,CAPACITY);
        u.cells[2]=cell(Species::Wall,0,0);
        let total=water_total(&u);
        for _ in 0..16 { step(&mut u); assert_eq!(water_total(&u),total); }
        assert!(u.cells[0].rb>0,"dry surface was never refilled");
        assert_eq!(u.cells[0].rb as usize+u.cells[1].rb as usize,total);

        let mut r=Universe::new(2,2);
        r.cells[0]=cell(Species::Soil,4,CAPACITY);
        r.cells[1]=EMPTY_CELL;
        r.cells[2]=EMPTY_CELL;
        r.cells[3]=EMPTY_CELL;
        let total=water_total(&r);
        step(&mut r);
        assert!(r.cells.iter().any(|c|c.species==Species::Water));
        assert_eq!(water_total(&r),total);
    }

    #[test]
    fn experimental_ambient_decay_reduces_only_unfed_fungal_bonus() {
        fn litter(neighbour:Species,experiment:bool,rb:u8,t:i16,w:u8)->Universe {
            let mut u=Universe::new(2,2);
            u.cells.fill(cell(Species::Wall,0,0));
            u.cells[0]=cell(Species::Organic,super::super::botany::pack(w,7),rb);
            u.cells[1]=cell(neighbour,0,0);
            u.temperatures.fill(t);
            u.habitat.ambient_litter_experiment=experiment;
            u
        }
        for (neighbour,t,w,baseline,candidate) in [
            (Species::Fungus,16,3,3,1),
            (Species::Wall,16,3,1,1),
            (Species::Fungus,0,3,0,0),
            (Species::Fungus,16,0,0,0),
        ] {
            let mut a=litter(neighbour,false,0,t,w);
            let mut b=litter(neighbour,true,0,t,w);
            step(&mut a);
            step(&mut b);
            assert_eq!(a.cells[0].rb,baseline);
            assert_eq!(b.cells[0].rb,candidate);
            assert_eq!((baseline!=candidate) as u32,b.habitat.ambient_litter_pulses);
            assert_eq!(a.cells[0].ra,b.cells[0].ra);
        }
        let mut finished=litter(Species::Fungus,true,DECAY_DONE-1,16,3);
        step(&mut finished);
        assert_eq!(finished.cells[0].species,Species::Soil);
        assert_eq!((finished.cells[0].ra,finished.cells[0].rb),(7,3));
    }

    #[test]
    fn moist_litter_becomes_fertile_soil_and_nutrients_spread() {
        let mut u=Universe::new(2,2);
        u.cells[0]=cell(Species::Organic,super::super::botany::pack(0,12),0);
        u.cells[1]=cell(Species::Soil,4,1);
        u.cells[2]=cell(Species::Wall,0,0);
        u.cells[3]=cell(Species::Wall,0,0);
        for _ in 0..(DECAY_DONE as usize + 8) { step(&mut u); }
        assert_eq!(u.cells[0].species,Species::Soil);
        assert_eq!(u.cells[0].ra,HUMUS_FERTILITY);
        assert_eq!(water_total(&u),1);
        // Isolate horizontal nutrient exchange from vertical drainage.
        let mut wet=Universe::new(2,1);
        wet.cells[0]=cell(Species::Soil,HUMUS_FERTILITY,1);
        wet.cells[1]=cell(Species::Soil,2,1);
        let total=wet.cells[0].ra+wet.cells[1].ra;
        step(&mut wet);
        assert_eq!(wet.cells[0].ra+wet.cells[1].ra,total);
        assert_eq!(wet.cells[1].ra,3);
        assert_eq!(water_total(&wet),2);
    }

    #[test]
    fn exposed_wet_soil_returns_water_to_atmosphere() {
        let mut u=Universe::new(1,2);
        u.cells[1]=cell(Species::Soil,4,4);
        let total=water_total(&u);
        // Allow repeated exposure at noon under the reduced surface rate.
        for _ in 0..12*640 {
            super::super::climate::step(&mut u);
            assert_eq!(water_total(&u),total);
            if u.cells[0].species==Species::Steam { break; }
        }
        assert_eq!(u.cells[0].species,Species::Steam);
        assert_eq!(u.cells[1].rb,3);
    }

    #[test]
    fn rainfall_and_groundwater_long_run_mass_balance() {
        let (w,h)=(24usize,32usize);
        let mut u=Universe::new(w as i32,h as i32);
        for wind in u.winds.iter_mut() { *wind=Wind {dx:126,dy:126,pressure:0,density:0}; }
        for x in 0..w {
            for y in 24..h {u.cells[x*h+y]=cell(Species::Soil,4,0);}
            // Deep rainfall: enough water to recharge several soil layers.
            for y in 8..24 {u.cells[x*h+y]=cell(Species::Water,110,0);}
        }
        let total=water_total(&u);
        let mut wet=false;
        let mut deep=false;
        let mut vapor=false;
        for _ in 0..1600 {
            u.tick();
            wet |= u.cells.iter().any(|c|c.species==Species::Soil&&c.rb>0);
            deep |= (0..w).any(|x|u.cells[x*h+28].rb>0 && u.cells[x*h+28].species==Species::Soil);
            vapor |= u.cells.iter().any(|c|c.species==Species::Steam);
            assert_eq!(water_total(&u),total);
        }
        assert!(wet && deep && vapor,"wet={} deep={} vapor={}",wet,deep,vapor);
    }
}
