//! Coarse weather field: relative humidity, cloud cover and the wind that the
//! temperature field itself drives.
//!
//! Nothing here invents water. Evaporation still happens cell by cell in the
//! climate pass; this module only reads what is already in the air and decides
//! how it is organised: how humid a block is, how much of it is cloud, and
//! which way the air is moving because one block is warmer than the next.
use super::{Species, Universe};

/// Coarse block size. A 16x16 block is 1/256 of a 300 map, so the pass costs
/// a single scan every `INTERVAL` ticks instead of a solver per tick.
pub const BLOCK: usize = 16;
/// Ticks between weather updates. 64 ticks is 1/150 of a day.
pub const INTERVAL: u32 = 64;

/// Vapor fraction that counts as fully saturated: about an eighth of a
/// block's air being vapor. A block is never all vapor, so 100/air would
/// never report humidity at all.
const RH_SATURATION: u32 = 800;
/// Wind per degree of horizontal temperature contrast, before smoothing.
const WIND_GAIN: i32 = 10;
/// Cap so a hot fire does not become a hurricane in the weather field.
const WIND_MAX: i32 = 80;

#[derive(Clone, Default)]
pub struct Climate {
    pub blocks_w: usize,
    pub blocks_h: usize,
    /// Relative humidity per block, 0..100.
    pub humidity: Vec<u8>,
    /// Cloud cover per block, 0..100.
    pub cloud: Vec<u8>,
    /// Wind per block in the same biased units as `Wind` (126 = calm), so the
    /// particle pass can add it to the GPU field without rescaling.
    pub wind_x: Vec<i16>,
    pub wind_y: Vec<i16>,
    /// Cloud cells that released precipitation since the last update.
    pub precipitation: u32,
    /// Share of those droplets that fell as ice.
    pub snow: u32,
    /// Total cloud cells in the world, so rain can be reported as the share of
    /// the cloud deck that is actually precipitating.
    pub cloud_cells: u32,
    /// Air cells per block, so the summary can weight humid air instead of
    /// averaging over solid ground that can never be humid.
    pub air: Vec<u32>,
    /// Columns whose lowest air cell sits in this block. Surface humidity is
    /// averaged over these blocks only: a weather station measures the air
    /// just above the ground, not the whole sky.
    pub surface_air: Vec<u32>,
}

impl Climate {
    pub fn new(width: usize, height: usize) -> Climate {
        let bw = (width + BLOCK - 1) / BLOCK;
        let bh = (height + BLOCK - 1) / BLOCK;
        Climate {
            blocks_w: bw,
            blocks_h: bh,
            humidity: vec![0; bw * bh],
            cloud: vec![0; bw * bh],
            wind_x: vec![0; bw * bh],
            wind_y: vec![0; bw * bh],
            precipitation: 0,
            snow: 0,
            cloud_cells: 0,
            air: vec![0; bw * bh],
            surface_air: vec![0; bw * bh],
        }
    }

    // [version, precipitation, snow, clouds, then six values per column-
    // major coarse block]. Independent of the GPU texture and its driver.
    pub fn checkpoint(&self)->Vec<i32> {
        let mut result=vec![1,self.precipitation as i32,self.snow as i32,self.cloud_cells as i32];
        for b in 0..self.humidity.len(){
            result.extend_from_slice(&[self.humidity[b] as i32,self.cloud[b] as i32,
                self.wind_x[b] as i32,self.wind_y[b] as i32,self.air[b] as i32,self.surface_air[b] as i32]);
        }
        result
    }

    pub fn restore_checkpoint(&mut self, state:&[i32], area:usize)->bool {
        let count=self.blocks_w*self.blocks_h;
        if state.len()!=4+6*count || state[0]!=1 ||
            !(0..=area.saturating_mul((INTERVAL/8) as usize) as i32).contains(&state[1]) ||
            !(0..=state[1]).contains(&state[2]) || !(0..=area as i32).contains(&state[3]) {
            return false;
        }
        let blocks=state[4..].chunks_exact(6);
        if blocks.clone().any(|d|!(0..=100).contains(&d[0])||!(0..=100).contains(&d[1])||
            !(-WIND_MAX..=WIND_MAX).contains(&d[2])||!(-WIND_MAX..=WIND_MAX).contains(&d[3])||
            !(0..=(BLOCK*BLOCK) as i32).contains(&d[4])||!(0..=BLOCK as i32).contains(&d[5])) {
            return false;
        }
        self.precipitation=state[1] as u32;self.snow=state[2] as u32;self.cloud_cells=state[3] as u32;
        for (b,d) in blocks.enumerate(){
            self.humidity[b]=d[0] as u8;self.cloud[b]=d[1] as u8;
            self.wind_x[b]=d[2] as i16;self.wind_y[b]=d[3] as i16;
            self.air[b]=d[4] as u32;self.surface_air[b]=d[5] as u32;
        }
        true
    }

    fn block_of(&self, x: usize, y: usize) -> usize {
        (x / BLOCK) * self.blocks_h + (y / BLOCK)
    }

    /// Wind this block adds to the GPU field. Calm blocks add nothing.
    pub fn wind_at(&self, x: usize, y: usize) -> (i16, i16) {
        if self.wind_x.is_empty() { return (0, 0); }
        let i = self.block_of(x.min(self.blocks_w * BLOCK - 1), y.min(self.blocks_h * BLOCK - 1));
        (self.wind_x[i], self.wind_y[i])
    }

    /// Diagnostic: block humidity, air and wind, for tracing the field.
    /// Diagnostic view of one block: humidity, air, wind x, wind y, cloud.
    #[cfg(test)]
    pub fn surface_debug(&self, b: usize) -> Vec<i32> {
        if b >= self.humidity.len() { return vec![]; }
        vec![self.humidity[b] as i32, self.air[b] as i32, self.wind_x[b] as i32, self.wind_y[b] as i32, self.cloud[b] as i32]
    }

    /// Rain wets the air it falls through, so a shower reads as humid at the
    /// surface instead of dry air sitting under a wet cloud.
    pub fn soak(&mut self, x: usize, y: usize, value: u8) {
        let b = self.block_of(x, y);
        if value > self.humidity[b] { self.humidity[b] = value; }
    }

    pub fn cloud_at(&self, x: usize, y: usize) -> u8 {
        if self.cloud.is_empty() { return 0; }
        self.cloud[self.block_of(x.min(self.blocks_w * BLOCK - 1), y.min(self.blocks_h * BLOCK - 1))]
    }

    pub fn humidity_at(&self, x: usize, y: usize) -> u8 {
        if self.humidity.is_empty() { return 0; }
        self.humidity[self.block_of(x.min(self.blocks_w * BLOCK - 1), y.min(self.blocks_h * BLOCK - 1))]
    }

    /// Dew point approximation: humid air condenses while still warm, dry air
    /// only when it is genuinely cold. This is what makes "saturation" matter
    /// instead of a fixed altitude rule.
    pub fn dew_point(humidity: u8, season: super::climate::Season) -> i16 {
        // Use an independent seasonal reference, not the temperature of the
        // parcel being tested. Otherwise T <= T - spread can never trigger
        // ordinary cooling-driven condensation below near-total saturation.
        8 + (humidity.min(100) as i16 * 16) / 100 + season.temperature_offset()
    }
}

// Temporary counts do not belong in the saved climate or undo stack.
#[derive(Default)]
pub(super) struct Scratch {
    vapor:Vec<u32>,
    cloud:Vec<u32>,
    mean_temp:Vec<i32>,
    air_heat:Vec<i32>,
    mist:Vec<usize>,
    oldest:Vec<u8>,
}

/// Recompute the coarse field. One pass over the grid every `INTERVAL` ticks.
pub fn step(u: &mut Universe) {
    let w = u.width as usize;
    let h = u.height as usize;
    if w == 0 || h == 0 { return; }
    let (bw, bh) = (u.climate.blocks_w, u.climate.blocks_h);
    if bw == 0 || bh == 0 { return; }

    use super::climate::{MIST,DRIZZLE_AGE,SHOWER_AGE};
    // A shower spans eight weather blocks per axis. Rebuild from cell
    // ages each pass so restoring a world needs no extra transient state.
    const REGION:usize=8*BLOCK;
    let rows=h.div_ceil(REGION);
    let region=|i:usize| (i/h/REGION)*rows+(i%h)/REGION;
    let Scratch{vapor,cloud,mean_temp,air_heat,mist,oldest}=&mut u.weather_work;
    mist.clear();
    oldest.resize(w.div_ceil(REGION)*rows,0);
    oldest.fill(0);
    air_heat.resize(bw*bh,0);
    air_heat.fill(0);
    vapor.resize(bw*bh,0);
    cloud.resize(bw*bh,0);
    mean_temp.resize(bw,0);
    vapor.fill(0);
    cloud.fill(0);
    mean_temp.fill(0);
    let air=&mut u.climate.air;
    air.fill(0);
    // The first ground cell in each column is that column's driving surface.
    // Averaging whole blocks would drown the land/water contrast in sky, and
    // using it only at the ground row would leave the air above without a
    // gradient, so every block inherits the surface below its columns.
    let surface_air=&mut u.climate.surface_air;
    surface_air.fill(0);

    for x in 0..w {
        let bx = x / BLOCK;
        let mut surface=None;
        for y in 0..h {
            let i = x * h + y;
            let b = bx * bh + y / BLOCK;
            let c = u.cells[i];
            if matches!(c.species,Species::Empty|Species::Gas|Species::Cloud) ||
                (c.species==Species::Steam && c.rb==super::climate::HUMID_VAPOR) {
                air_heat[b]+=u.temperatures[i] as i32;
            }
            match c.species {
                Species::Steam if c.rb == super::climate::HUMID_VAPOR => { vapor[b] += 1; air[b] += 1; }
                Species::Cloud => {
                    cloud[b] += 1;
                    air[b] += 1;
                    if c.rb>=MIST+DRIZZLE_AGE && u.temperatures[i]>0 {
                        mist.push(i);
                        let age=&mut oldest[region(i)];
                        *age=(*age).max(c.rb & !MIST);
                    }
                }
                Species::Empty | Species::Gas => { air[b] += 1; }
                _ => {}
            }
            if surface.is_none() && !matches!(c.species, Species::Empty | Species::Gas | Species::Steam | Species::Cloud) {
                surface=Some(u.temperatures[i] as i32);
                if y > 0 { surface_air[bx * bh + (y - 1) / BLOCK] += 1; }
            }
        }
        mean_temp[bx]+=surface.unwrap_or(20);
    }
    // Group contiguous, established banks in the same altitude band.
    // Propagate a real shower in both directions, stopping at clear or
    // young regions. Never cross a row boundary or change stored ages.
    if !mist.is_empty() && oldest.len()>rows {
        for r in rows..oldest.len() {
            if oldest[r]>=SHOWER_AGE/2 && oldest[r-rows]>=SHOWER_AGE {
                oldest[r]=SHOWER_AGE;
            }
        }
        for r in (rows..oldest.len()).rev() {
            if oldest[r]>=SHOWER_AGE && oldest[r-rows]>=SHOWER_AGE/2 {
                oldest[r-rows]=SHOWER_AGE;
            }
        }
    }
    for &i in mist.iter() {
        if oldest[region(i)]>=SHOWER_AGE {
            // The climate pass still requires an exposed cloud base.
            u.cells[i].rb &= !MIST;
        }
    }
    // Horizontal land/sea contrast stays separate from vertical air heat.
    for (bx,t) in mean_temp.iter_mut().enumerate() {
        *t/=(w-bx*BLOCK).min(BLOCK) as i32;
    }
    u.climate.cloud_cells = cloud.iter().sum();

    // Cloud cover and humidity.
    let capacity=match super::climate::season_at(u.simulation_ticks) {
        super::climate::Season::Summer=>1000,
        super::climate::Season::Autumn=>850,
        super::climate::Season::Winter=>600,
        super::climate::Season::Spring=>RH_SATURATION,
    };
    for b in 0..bw * bh {
        // Cover is the share of this block's air that is cloud, not of its
        // whole area: a thin cloud over a tall sky would otherwise round to
        // zero and the panel would report a clear sky while it is clouding
        // over. Rounded half up so one cloud cell in a small sky reads as 1%.
        let sky = air[b].max(1);
        u.climate.cloud[b] = (((cloud[b] * 200 + sky) / (2 * sky)).min(100)) as u8;
        // Warm air carries more vapor before the same parcel reads as humid.
        // This is still the model's vapor fraction, not a thermodynamic RH,
        // but the seasonal capacity prevents winter from behaving like summer.
        // Spring saturation is 1/8. Other seasons scale that reference
        // by capacity/800. At 10% vapor: spring 80, summer 64, winter 100.
        let saturated=(vapor[b]*RH_SATURATION*RH_SATURATION/(sky*capacity)).min(100) as u8;
        if air[b]>0 {air_heat[b]/=air[b] as i32;}
        // A block that is already raining reads as very humid.
        u.climate.humidity[b] = saturated.max(u.climate.cloud[b].min(100));
    }

    // Humid air aloft keeps the ground damp. One downward mixing pass makes a
    // raining sky read as humid at the surface instead of dry air sitting under
    // a wet cloud; it is a coarse stand-in for turbulent mixing.
    for by in (1..bh).rev() {
        for bx in 0..bw {
            let above = u.climate.humidity[bx * bh + by - 1] as u32;
            let here = &mut u.climate.humidity[bx * bh + by];
            let mixed = (above * 3 / 4) as u8;
            if mixed > *here { *here = mixed; }
        }
    }

    // All blocks above a surface share the horizontal temperature contrast.
    for bx in 0..bw {
        let here = mean_temp[bx];
        let left = if bx > 0 { mean_temp[bx-1] } else { here };
        let right = if bx+1 < bw { mean_temp[bx+1] } else { here };
        let target_x = ((right - left) * WIND_GAIN / 2).clamp(-WIND_MAX, WIND_MAX) as i16;
        for by in 0..bh {
            let b = bx * bh + by;
            // Positive y points down. A hot lower block drives upward
            // motion. Ignore the normal altitude gradient (12 C over the
            // map), small temperature noise and completely solid blocks.
            let above=if by>0 && air[b-1]>0 {b-1}else{b};
            let below=if by+1<bh && air[b+1]>0 {b+1}else{b};
            let pairs=below-above;
            let target_y=if air[b]==0 || pairs==0 {0} else {
                let delta=air_heat[above]-air_heat[below];
                let lapse=(12*BLOCK*pairs).div_ceil(h.saturating_sub(1).max(1)) as i32;
                let excess=(delta.abs()-lapse-2).max(0);
                (delta.signum()*excess*WIND_GAIN/(2*pairs as i32)).clamp(-WIND_MAX,WIND_MAX)
            };
            u.climate.wind_x[b] = ((u.climate.wind_x[b] as i32 * 3 + target_x as i32) / 4) as i16;
            u.climate.wind_y[b] = ((u.climate.wind_y[b] as i32 * 3 + target_y) / 4) as i16;
            // Keep the smoothed field usable: the particle thresholds start at
            // 5 units, so a field that rounds to zero everywhere would never
            // move a cloud.
            if target_x != 0 && u.climate.wind_x[b] == 0 {
                u.climate.wind_x[b] = target_x.signum();
            }
        }
    }

    u.climate.precipitation = 0;
    u.climate.snow = 0;
}

/// Readouts for the panel: cloud cover %, humidity %, wind (bias 126),
/// precipitation intensity 0..100, vapor cells, and the snow share 0..100.
/// Vector of the strongest block in the field, in `summary` units (bias 126).
/// The block average cancels opposing flows, so a calm mean does not mean calm
/// air: a lake breeze shows up as a strong peak next to the shore.
pub fn peak_wind_vector(u: &Universe) -> [i32; 2] {
    let c = &u.climate;
    let mut best = [0i32, 0i32];
    let mut best_mag = 0i32;
    for b in 0..c.wind_x.len() {
        let (x, y) = (c.wind_x[b] as i32, c.wind_y[b] as i32);
        let mag = x.abs() + y.abs();
        if mag > best_mag {
            best_mag = mag;
            best = [x, y];
        }
    }
    best
}

/// Magnitude of the strongest circulation anywhere in the field.
pub fn peak_wind(u: &Universe) -> i32 {
    let [x, y] = peak_wind_vector(u);
    x.abs() + y.abs()
}

pub fn summary(u: &Universe) -> [i32; 7] {
    let vapor=u.cells.iter().filter(|x|x.species==Species::Steam).count() as i32;
    summary_with_vapor(u,vapor)
}

pub(super) fn summary_with_vapor(u:&Universe,vapor:i32)->[i32;7] {
    let c = &u.climate;
    if c.cloud.is_empty() { return [0, 0, 126, 126, 0, 0, 0]; }
    let n = c.cloud.len() as i32;
    let cloud: i32 = c.cloud.iter().map(|v| *v as i32).sum::<i32>() / n;
    // Report the dampest air that is actually touching the ground. Averaging
    // over the whole column drowns a lake shore in the dry sky above it, and
    // averaging over every surface block reports a bone-dry world as soon as
    // one puddle evaporates.
    let humidity: i32 = c.humidity.iter().zip(c.surface_air.iter())
        .filter(|(_, a)| **a > 0)
        .map(|(h, _)| *h as i32)
        .max()
        .unwrap_or(-1);
    let wx: i32 = c.wind_x.iter().map(|v| *v as i32).sum::<i32>() / n;
    let wy: i32 = c.wind_y.iter().map(|v| *v as i32).sum::<i32>() / n;
    // Share of the cloud deck that is precipitating, so a drizzle does not read
    // as a downpour. Snow is reported separately so the panel can distinguish
    // a winter shower from rain without inventing a second water cycle.
    let precipitation = if c.cloud_cells == 0 { 0 } else {
        (c.precipitation as i32 * 100 / c.cloud_cells as i32).min(100)
    };
    let snow = if c.precipitation == 0 { 0 } else {
        (c.snow as i32 * 100 / c.precipitation as i32).min(100)
    };
    [cloud, humidity, 126 + wx, 126 + wy, precipitation, vapor, snow]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, Wind};

    fn calm(u: &mut Universe) {
        for wind in u.winds.iter_mut() {
            *wind = Wind { dx: 126, dy: 126, pressure: 0, density: 0 };
        }
    }

    /// A ground surface whose temperature differs left from right. Wind is
    /// driven by the surface, so a world of pure air has nothing to drive it.
    fn heated(u: &mut Universe, warm_left: bool) {
        let (w, h) = (u.width as usize, u.height as usize);
        for x in 0..w {
            let warm = if warm_left { x < w / 2 } else { x >= w / 2 };
            let i = u.get_index(x as i32, (h - 1) as i32);
            u.cells[i] = Cell { species: Species::Soil, ra: 4, rb: 4, clock: 0 };
            u.temperatures[i] = if warm { 40 } else { 10 };
        }
    }

    #[test]
    fn surface_air_flows_toward_the_warmer_block() {
        let mut u = Universe::new(64, 64);
        calm(&mut u);
        heated(&mut u, false);
        for _ in 0..8 { step(&mut u); }
        // x=24 is in the cool half next to the warm half, so it must flow +x.
        let (to_warm, _) = u.climate.wind_at(24, 32);
        assert!(to_warm > 3, "no inflow next to a warm block: {}", to_warm);

        let mut v = Universe::new(64, 64);
        calm(&mut v);
        heated(&mut v, true);
        for _ in 0..8 { step(&mut v); }
        // Mirror image: the warm half is on the left, so inflow goes -x.
        let (to_warm_left, _) = v.climate.wind_at(40, 32);
        assert!(to_warm_left < -3, "wind did not reverse with the heat: {}", to_warm_left);
    }

    #[test]
    fn uniform_surfaces_have_no_spurious_wind_at_partial_blocks() {
        for width in [32,33,40,48,300,304,448,450] {
            let mut u=Universe::new(width,33);
            step(&mut u);
            assert_eq!(peak_wind(&u),0,"width {}",width);
            for x in 0..width {
                let i=u.get_index(x,32);
                u.cells[i].species=Species::Stone;
                u.temperatures[i]=48;
            }
            step(&mut u);
            assert_eq!(peak_wind(&u),0,"width {}",width);
        }
    }

    #[test]
    fn vertical_air_contrast_reverses_without_spurious_surface_wind() {
        for w in [16,17,33] {
            for (top,base,direction) in [(20,20,0),(10,40,-1),(40,10,1),(10,16,0)] {
                let mut u=Universe::new(w,32);
                for (i,t) in u.temperatures.iter_mut().enumerate() {
                    *t=if i%32<16 {top}else{base};
                }
                for _ in 0..8 {step(&mut u);}
                for x in [0,w as usize-1] {
                    for y in [0,31] {
                        let (a,b)=u.climate.wind_at(x,y);
                        assert_eq!(a,0);
                        assert_eq!(b.signum(),direction);
                        if direction!=0 {assert!(b.abs()>14);}
                    }
                }
            }
        }
    }

    #[test]
    fn seasonal_saturation_capacity_is_a_denominator() {
        for (day,expected) in [(0,80),(10,64),(20,75),(30,100)] {
            let mut u=Universe::new(16,16);
            u.restore_simulation_ticks(day*crate::climate::DAY_TICKS);
            for c in &mut u.cells[10..] {c.species=Species::Wall;}
            u.cells[0]=Cell{species:Species::Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:0};
            let water=u.ecology_stats()[25];
            step(&mut u);
            assert_eq!(u.climate.humidity_at(0,0),expected);
            assert_eq!(u.ecology_stats()[25],water);
        }
    }

    #[test]
    fn humidity_and_cloud_cover_follow_the_air_not_the_terrain() {
        let mut u = Universe::new(32, 32);
        calm(&mut u);
        for x in 0..16 {
            for y in 10..20 {
                let i = u.get_index(x, y);
            u.cells[i] = Cell { species: Species::Steam, ra: 110, rb: super::super::climate::HUMID_VAPOR, clock: 0 };
            }
        }
        step(&mut u);
        let wet = u.climate.humidity_at(4, 12);
        let dry = u.climate.humidity_at(28, 12);
        assert!(wet > dry, "humid air was not detected: {} vs {}", wet, dry);
        assert_eq!(u.climate.cloud_at(4, 12), 0, "vapor is not cloud yet");
    }

    #[test]
    fn dew_point_rises_with_humidity_and_varies_by_season() {
        use super::super::climate::Season;
        assert!(Climate::dew_point(90,Season::Spring) > Climate::dew_point(30,Season::Spring));
        assert!(Climate::dew_point(0,Season::Spring) < 10);
        assert!(Climate::dew_point(50,Season::Winter) < Climate::dew_point(50,Season::Spring));
        let dew=Climate::dew_point(50,Season::Spring);
        assert!(10 <= dew && 20 > dew, "a moderately humid parcel must condense as it cools");
    }
}
