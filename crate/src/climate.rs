//! Closed, particle-count-conserving water cycle. Day/night sunlight and a
//! simplified altitude gradient, not a quantitative atmospheric model.
use super::{Species, Universe};
use rand::Rng;

// Distinguish cool evaporated moisture from the existing hot steam.
pub const HUMID_VAPOR: u8 = 128;
// Cloud rb stores age in climate steps. The high bit distinguishes fine
// condensate from a ready-made brush cloud or a low, trapped droplet.
pub(super) const MIST:u8=128;
pub(super) const DRIZZLE_AGE:u8=20;
pub(super) const SHOWER_AGE:u8=112;
pub const DAY_TICKS:u32=9600;
pub const DAYS_PER_SEASON:u32=10;
pub const SEASONS_PER_YEAR:u32=4;
pub const YEAR_DAYS:u32=DAYS_PER_SEASON*SEASONS_PER_YEAR;
pub const YEAR_TICKS:u32=DAY_TICKS*YEAR_DAYS;
const TWILIGHT_TICKS:u32=800;

/// The calendar is derived from simulation time, so pausing, saving and
/// restoring preserve it without adding a second clock to the save format.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Season { Spring, Summer, Autumn, Winter }
impl Season {
    pub fn index(self)->u8 {match self {Season::Spring=>0,Season::Summer=>1,Season::Autumn=>2,Season::Winter=>3}}
    pub fn from_index(i:usize)->Season {match i%4 {0=>Season::Spring,1=>Season::Summer,2=>Season::Autumn,_=>Season::Winter}}
    pub fn temperature_offset(self)->i16 {match self {Season::Spring=>0,Season::Summer=>8,Season::Autumn=>0,Season::Winter=>-16}}
    /// Full-sun half-width. Together with the twilight shoulders this gives
    /// 12/16/12/8 hours of light for spring/summer/autumn/winter.
    fn daylight_radius(self)->u32 {match self {Season::Spring=>1600,Season::Summer=>2400,Season::Autumn=>1600,Season::Winter=>800}}

}
fn calendar_day(ticks:u32)->u64 {(ticks as u64 + DAY_TICKS as u64/2)/DAY_TICKS as u64}
pub fn season_at(ticks:u32)->Season {
    Season::from_index(((calendar_day(ticks)/DAYS_PER_SEASON as u64)%SEASONS_PER_YEAR as u64) as usize)
}
pub fn day_of_year(ticks:u32)->u32 {(calendar_day(ticks)%YEAR_DAYS as u64) as u32}
pub fn year_number(ticks:u32)->u32 {(calendar_day(ticks)/YEAR_DAYS as u64) as u32+1}
pub fn day_length(ticks:u32)->u32 {2*(season_at(ticks).daylight_radius()+TWILIGHT_TICKS)}

// Tick zero is noon. Seasons change the full-sun plateau while keeping the
// same four-hour twilight shoulders, so dawn/dusk remain gradual.
pub fn daylight(ticks:u32)->u8 {
    let p=ticks%DAY_TICKS;
    let d=p.min(DAY_TICKS-p);
    let full=season_at(ticks).daylight_radius();
    if d<=full {100}
    else if d>=full+TWILIGHT_TICKS {0}
    else {(((full+TWILIGHT_TICKS-d)*100/TWILIGHT_TICKS) as u8)}
}
pub fn ambient_at_time(y:usize,h:usize,ticks:u32)->i16 {
    ambient_at(y,h)+season_at(ticks).temperature_offset() - ((100-daylight(ticks)) as i16 * 6 / 100)
}
pub fn water_target(y:usize,h:usize,ticks:u32)->i16 {
    match season_at(ticks) {
        // Preserve the established spring water cycle. The sun only moves
        // exposed water toward these ceilings when there is sufficient light.
        Season::Spring => 30,
        Season::Summer => 32,
        Season::Autumn => 24,
        Season::Winter => (ambient_at_time(y,h,ticks)-4).min(0),
    }
}

pub fn ambient_at(y: usize, h: usize) -> i16 {
    if h <= 1 { return 20; }
    8 + (12 * y / (h - 1)) as i16
}

/// Keep fractional light until a consumer needs whole percentages.
/// The 1% loss per fungal cell must not round to zero in dim conditions.
#[derive(Clone,Copy)]
pub struct Sunlight(u32);
impl Sunlight {
    pub fn new(percent:u8)->Self { Self((percent as u32)<<16) }
    pub fn percent(self)->u8 { ((self.0+32768)>>16) as u8 }
    pub fn shade(&mut self, material:Species, _u:&Universe) {
        let loss=match material {
            Species::Empty | Species::Gas | Species::Steam => return,
            Species::Water => {
                #[cfg(test)]
                let pct=_u.habitat.transmission.unwrap_or(92);
                #[cfg(not(test))]
                let pct=92;
                self.0=(self.0*pct+50)/100;
                return;
            }
            // Three layers of loose earth still transmit about 41% at noon.
            Species::Soil => {
                self.0=(self.0*74+50)/100;
                return;
            }
            s if super::porosity::porous(s) => {
                self.0=(self.0*99+50)/100;
                return;
            }
            Species::Cloud => 18,
            _ => 100,
        };
        self.0=self.0.saturating_sub(loss<<16);
    }
}

/// Sunlight reaching one cell, walking down the column with the same rules.
pub fn light_at(u: &Universe, x: usize, y: usize) -> u8 {
    let h = u.height as usize;
    let mut light = Sunlight::new(daylight(u.simulation_ticks));
    for yy in 0..y.min(h) {
        light.shade(u.cells[x * h + yy].species,u);
        if light.0 == 0 { return 0; }
    }
    light.percent()
}

// Find an actual air outlet above a porous mat. A solid roof, occupied
// outlet or map boundary seals it. Don't overwrite tissue to emit vapor.
pub(super) fn outlet(u:&Universe,i:usize,y:usize)->Option<usize> {
    for j in (i-y..i).rev() {
        match u.cells[j].species {
            s if super::porosity::porous(s)=>continue,
            Species::Empty=>return Some(j),
            _=>return None,
        }
    }
    None
}

// A sunlit pool shares the incoming energy with its mixed surface layer.
// Use only contiguous liquid below the outlet. The upper four cells warm
// like a puddle. Four more add up to two extra units of thermal inertia.
// Externally heated water (40 C and up) keeps its heat-driven rate.
fn pool_interval(u:&Universe,i:usize,remaining:usize,temp:i16,interval:i32)->i32 {
    if temp>=40 || remaining<=4 {return interval;}
    let depth=u.cells[i+1..i+remaining.min(8)].iter()
        .take_while(|c| c.species==Species::Water).count()+1;
    interval*(2+depth.saturating_sub(4) as i32)/2
}

// One draw per exposed cell every 8 ticks (1,200 draws/day). Residual heat still
// drives weak evaporation at night. Use the air above the porous cover.
fn surface_interval(temp:i16, light:u8, humidity:u8, soil:bool)->i32 {
    let base=match temp {
        60.. => 16,
        40.. => 96,
        25.. => 512,
        15.. if soil => 768,
        15.. => 640,
        _ => 2048,
    };
    let energy=if temp>=60 {100} else {6+94*i32::from(light)/100};
    // Soil only dries in daylight. A sunlit, warm, wet bank has
    // more exposed pore area, but no overnight flux. Two half-step
    // units keep fractions until after the energy adjustment.
    let half_steps=2*base*(100+3*i32::from(humidity))/energy;
    if soil {half_steps*2/5} else {half_steps/2}
}

// A leaf can take exactly one warm droplet in contact with its top.
#[cfg(test)]
fn leaf_interception(u:&mut Universe,i:usize,y:usize,h:usize)->bool {
    use super::botany::{water,MAX_WATER};
    if y+1>=h || u.temperatures[i]<=0 || u.temperatures[i+1]<=0 {return false;}
    let leaf=u.cells[i+1];
    if !matches!(leaf.species,Species::Plant|Species::TreeLeaf) || water(leaf.rb)>=MAX_WATER {
        return false;
    }
    u.cells[i+1].rb+=1;
    u.cells[i]=super::EMPTY_CELL;
    u.temperatures[i]=super::thermal::AMBIENT;
    u.habitat.absorbed+=1;
    true
}

pub fn step(u: &mut Universe) {
    #[cfg(not(test))]
    run::<{!cfg!(feature="scalar-depth")}>(u);
    #[cfg(test)]
    run::<{!cfg!(feature="scalar-depth")}>(u,&mut |_,_,_,_|{});
}

fn run<const DEPTH:bool>(u:&mut Universe,
    #[cfg(test)] observe_light:&mut impl FnMut(usize,usize,Species,u8)) {
    u.marks.clear();
    let w = u.width as usize;
    let h = u.height as usize;
    let sun=daylight(u.simulation_ticks);
    let season=season_at(u.simulation_ticks);
    for x in 0..w {
        let mut column=Sunlight::new(sun);
        for y in 0..h {
            let light=column.percent();
            let i = x*h+y;
            let species = u.cells[i].species;
            match species {
                Species::Empty | Species::Gas => continue,
                Species::Steam if u.cells[i].rb == HUMID_VAPOR => {
                    let t = &mut u.temperatures[i];
                    let diff = *t - ambient_at_time(y,h,u.simulation_ticks);
                    // Moist air approaches the local atmospheric temperature.
                    if diff != 0 { *t -= if diff.abs() < 8 { diff.signum() } else { diff / 8 }; }
                    // Condensation needs both a saturated parcel and a reason to
                    // cool: rising into the cold upper air, or being trapped
                    // under a solid lid where it cools in place. Humid air
                    // reaches its dew point earlier than dry air.
                    let dew = super::weather::Climate::dew_point(u.climate.humidity_at(x,y),season);
                    // Only a real lid traps moisture. A leaf is not a lid: if
                    // plant tissue counted, every transpired unit would condense
                    // straight back onto the plant and a drought could never
                    // kill anything.
                    let trapped = y > 0 && matches!(u.cells[i-1].species,
                        Species::Wall | Species::Stone | Species::Soil |
                        Species::Sand | Species::Ice);
                    if *t <= dew && (y < h/3 || trapped) {
                        // Only delay warm condensate with more than one
                        // weather interval of open descent. Check once at
                        // condensation, not on every subsequent cloud step.
                        let fall=super::weather::INTERVAL as usize;
                        let high=*t>0 && !trapped && h-y>fall &&
                            u.cells[i+1..=i+fall].iter().all(|c| matches!(c.species,
                                Species::Empty|Species::Gas|Species::Steam|Species::Cloud));
                        u.cells[i].species = Species::Cloud;
                        u.cells[i].rb = if high {MIST} else {0};
                    }
                },
                Species::Steam => {},
                Species::Cloud => {
                    let mist=u.cells[i].rb&MIST!=0 && u.temperatures[i]>0;
                    let age=((u.cells[i].rb & !MIST)+1).min(MIST-1);
                    u.cells[i].rb = if mist {MIST|age} else {age};
                    // A big cloud rains sooner than a lone wisp: droplets grow
                    // by collecting neighbours, so density is the trigger.
                    let mut packed = 0u16;
                    for (dx,dy) in [(-1i32,0i32),(1,0),(0,-1),(0,1)].iter() {
                        let nx=dx+ x as i32; let ny=dy+ y as i32;
                        if nx>=0&&ny>=0&&(nx as usize)<w&&(ny as usize)<h &&
                            u.cells[nx as usize*h+ny as usize].species==Species::Cloud { packed+=1; }
                    }
                    let threshold = 8u8 + (12/(1+packed)) as u8;
                    // A cloud releases existing water, never creates it. The
                    // same droplet becomes snow when the cloud is at or below
                    // freezing; ice still counts as the same conserved unit.
                    // Thick clouds coalesce directly. Sparse high droplets
                    // wait for the regional weather pass to start a shower.
                    if (!mist || packed>=2) && age >= threshold &&
                        (y+1 == h || u.cells[i+1].species != Species::Cloud) {
                        let freezing=u.temperatures[i]<=0;
                        u.cells[i].species = if freezing {Species::Ice}else{Species::Water};
                        u.cells[i].rb = 0;
                        u.climate.precipitation += 1;
                        if freezing {u.climate.snow += 1;}
                        // The air this drop falls through is saturated.
                        u.climate.soak(x, y, 95);
                    }
                },
                Species::Water => {
                    #[cfg(test)]
                    if u.habitat.uptake && leaf_interception(u,i,y,h) {continue;}
                    // Read the post-update cell above: an outlet can open
                    // earlier in this same column. Under water there is no
                    // exposure, and below 35% no solar heating. Once light
                    // rounds to zero, further attenuation cannot raise it.
                    if DEPTH && light<35 && y>0 && u.cells[i-1].species==Species::Water {
                        if light!=0 {column.shade(Species::Water,u);}
                        continue;
                    }
                    let exposed=y>0&&matches!(u.cells[i-1].species,
                        Species::Empty|Species::Gas|Species::Steam|Species::Cloud);
                    let target=water_target(y,h,u.simulation_ticks);
                    if season==Season::Winter&&exposed {
                        // Allow exposed ponds to lose heat even in daytime.
                        // The normal heat solver propagates that gradient, and
                        // a frozen surface insulates liquid left underneath.
                        if u.temperatures[i]>target {u.temperatures[i]-=1;}
                    } else if light>=35 {
                        let t=&mut u.temperatures[i];
                        if *t>=0&&*t<target {*t+=1;}
                    }
                    let temp=u.temperatures[i];
                    if (6..100).contains(&temp) {
                        if let Some(j)=outlet(u,i,y) {
                            let falling=y+1<h && matches!(u.cells[i+1].species,
                                Species::Empty|Species::Gas|Species::Steam|Species::Cloud|Species::Oil|Species::Fungus);
                            let interval=if falling {
                                // Keep the same chances per descent on tall maps.
                                let chance=if temp>=25 {8} else if temp>=15 {16}
                                    else if light>=35 {32} else {80};
                                chance*h.div_ceil(super::weather::INTERVAL as usize) as i32
                            } else {
                                let interval=surface_interval(temp,light,u.climate.humidity_at(x,j-x*h),false);
                                pool_interval(u,i,h-y,temp,interval)
                            };
                            if u.rng.gen_range(0..interval)==0 {
                                u.cells[i].species=Species::Steam;
                                u.cells[i].rb=HUMID_VAPOR;
                                u.temperatures[i]-=2;
                            }
                        }
                    }
                    if sun==0 && y>0 && u.cells[i-1].species==Species::Empty &&
                        u.temperatures[i]>ambient_at_time(y,h,u.simulation_ticks)+2 {
                        u.temperatures[i]-=1;
                    }
                },
                Species::Plant | Species::Seed | Species::Fungus => {
                    #[cfg(test)]
                    observe_light(x,y,species,light);
                    super::botany::step_cell(u,x,y,light);
                },
                Species::TreeSeed | Species::TreeRoot | Species::TreeStem | Species::TreeLeaf => {
                    #[cfg(test)]
                    observe_light(x,y,species,light);
                    super::woodland::step(u,x,y,light);
                }
                Species::Soil => {
                    // Sunlit ground absorbs solar energy while evaporation keeps
                    // open water cooler. That horizontal contrast is what gives
                    // the weather field something to blow along.
                    if light >= 35 && y > 0 && u.cells[i-1].species == Species::Empty {
                        let target = ambient_at_time(y,h,u.simulation_ticks) + 4;
                        if u.temperatures[i] < target { u.temperatures[i] += 1; }
                    }
                    // Moisture evaporates from sunlit soil into a free air cell.
                    if light >= 35 && y > 0 && u.cells[i].rb > 0 &&
                        u.temperatures[i] >= 15 {
                        if let Some(j)=outlet(u,i,y) {
                            let interval=surface_interval(u.temperatures[i],light,u.climate.humidity_at(x,j-x*h),true);
                            if u.rng.gen_range(0..interval)==0 {
                                u.cells[i].rb -= 1;
                                u.temperatures[i] -= 1;
                                u.cells[j] = super::Cell { species: Species::Steam, ra: 110, rb: HUMID_VAPOR, clock: u.generation };
                                u.temperatures[j] = u.temperatures[i];
                            }
                        }
                    }
                },
                Species::Ice => {
                    if light >= 35 && u.temperatures[i] < 2 { u.temperatures[i] += 1; }
                },
                _ => {}
            }
            // Use the post-update material, including litter and changing
            // cloud droplets, just like the light field and spot probe.
            column.shade(u.cells[i].species,u);
        }
    }
    u.marks.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cell, Wind};
    fn cell(s: Species) -> Cell { Cell { species:s, ra:111, rb:0, clock:0 } }
    fn count(u: &Universe, s: Species) -> usize { u.cells.iter().filter(|c| c.species == s).count() }

    #[test]
    fn fungus_transmits_ninety_nine_percent_per_layer() {
        let mut u=Universe::new(1,450);
        for c in &mut u.cells { *c=cell(Species::Fungus); }
        for (tick,sun) in [(0,100.0f64),(2000,50.0),(4800,0.0)] {
            u.simulation_ticks=tick;
            let field=u.light_field();
            for y in [0usize,1,10,13,50,100,200,300,449] {
                let expected=(sun*0.99f64.powi(y as i32)).round() as u8;
                assert_eq!(field[y],expected,"tick {tick}, depth {y}");
                assert_eq!(u.spot_report(0,y as i32)[1],expected as i32);
            }
        }
        u.simulation_ticks=0;
        u.cells[13]=cell(Species::Stone);
        assert_eq!(u.light_field()[14],0);
        assert_eq!(light_at(&u,0,449),0);
    }

    #[test]
    fn litter_transmits_light_to_a_germinating_seed() {
        for (cover, expected) in [(Species::Organic,99),(Species::Wall,0)] {
            let mut u=Universe::new(1,3);
            u.seed_initial_simulation(16);
            u.cells[0]=super::super::Cell{species:cover,ra:16,rb:0,clock:0};
            u.cells[1]=super::super::Cell{species:Species::Seed,ra:30,rb:0,clock:0};
            u.cells[2]=super::super::Cell{species:Species::Soil,ra:6,rb:3,clock:0};
            assert_eq!(light_at(&u,0,1),expected);
            assert_eq!(u.light_field()[1],expected);
            for _ in 0..32 {
                step(&mut u);
                if u.cells[1].species==Species::Plant {break;}
            }
            assert_eq!(u.cells[1].species,Species::Plant,"germination also works at zero light");
        }
    }

    #[test]
    fn plant_pass_light_matches_static_layered_cover() {
        for (cover, expected) in [
            (Species::Organic, [99,98]),
            (Species::Wood, [99,98]),
            (Species::Wall, [0,0]),
        ] {
            for (depth,want) in expected.iter().copied().enumerate() {
                let depth=depth+1;
                let mut u=Universe::new(1,(depth+2) as i32);
                u.seed_initial_simulation(16);
                for i in 0..depth {u.cells[i]=cell(cover);}
                u.cells[depth]=Cell{species:Species::Plant,ra:80,rb:36,clock:0};
                u.cells[depth+1]=Cell{species:Species::Soil,ra:6,rb:3,clock:0};
                assert_eq!(u.light_field()[depth],want);
                assert_eq!(light_at(&u,0,depth),want);
                let mut fed=None;
                run::<true>(&mut u,&mut |x,y,s,l|{
                    if (x,y,s)==(0,depth,Species::Plant) {fed=Some(l);}
                });
                assert_eq!(fed,Some(want),"{cover:?}, depth {depth}");
            }
        }
    }

    #[test]
    fn plant_pass_light_uses_post_transition_rain_and_freezing_sky() {
        // A low-reserve plant does not push the droplet aside. A
        // stronger shoot can later occupy the just-released water cell;
        // this changes the current-grid reading but not the earlier input.
        for (temp, energy, reserves, post, fed_light, after) in [
            (18,10,0,Species::Water,92,92),
            (-2,10,0,Species::Ice,0,0),
            (18,80,36,Species::Plant,92,99),
        ] {
            let mut u=Universe::new(1,3);
            u.seed_initial_simulation(16);
            u.cells[0]=Cell{species:Species::Cloud,ra:120,rb:19,clock:0};
            u.temperatures[0]=temp;
            u.cells[1]=Cell{species:Species::Plant,ra:energy,rb:reserves,clock:0};
            u.cells[2]=Cell{species:Species::Soil,ra:6,rb:3,clock:0};
            assert_eq!(u.light_field()[1],82);
            assert_eq!(light_at(&u,0,1),82);
            let mut fed=None;
            run::<true>(&mut u,&mut |x,y,s,l|{
                if (x,y,s)==(0,1,Species::Plant){fed=Some(l);}
            });
            assert_eq!(u.cells[0].species,post);
            assert_eq!(fed,Some(fed_light));
            assert_eq!(u.light_field()[1],after);
            assert_eq!(light_at(&u,0,1),after);
        }
    }

    #[test]
    fn daily_light_and_temperature_cycle() {
        assert_eq!(daylight(0),100);
        assert_eq!(daylight(2000),50);
        assert_eq!(daylight(4800),0);
        assert_eq!(daylight(7600),50);
        assert_eq!(daylight(DAY_TICKS),100);
        assert_eq!(ambient_at_time(99,100,4800),14);
        let mut u=Universe::new(1,3);
        u.cells[2]=cell(Species::Water);
        u.restore_simulation_ticks(4800);
        u.temperatures[2]=25;
        step(&mut u);
        assert_eq!(u.temperatures[2],24);
        assert_eq!(u.cells[2].species,Species::Water);
        u.tick();assert_eq!(u.simulation_ticks(),4801);
    }

    #[test]
    fn seasonal_clock_changes_light_and_temperature() {
        let spring=0;
        let summer=DAYS_PER_SEASON*DAY_TICKS;
        let autumn=2*DAYS_PER_SEASON*DAY_TICKS;
        let winter=3*DAYS_PER_SEASON*DAY_TICKS;
        assert_eq!(season_at(spring),Season::Spring);
        assert_eq!(season_at(summer),Season::Summer);
        assert_eq!(season_at(autumn),Season::Autumn);
        assert_eq!(season_at(winter),Season::Winter);
        assert_eq!(season_at(YEAR_TICKS),Season::Spring);
        assert_eq!(year_number(YEAR_TICKS),2);
        assert!(day_length(summer)>day_length(spring));
        assert!(day_length(spring)>day_length(winter));
        assert!(daylight(summer+2000)>daylight(spring+2000));
        assert!(ambient_at_time(99,100,summer)>ambient_at_time(99,100,spring));
        assert!(ambient_at_time(99,100,winter)<ambient_at_time(99,100,spring));
        assert!(water_target(99,100,winter)<=0,"winter water was kept above freezing");
        assert!(water_target(99,100,summer)>water_target(99,100,winter)+10);
    }

    #[test]
    fn thin_high_cloud_waits_and_releases_only_mature_local_drops() {
        let mut u=Universe::new(256,180);
        u.temperatures.fill(8);
        for x in [1,3,5,200] {
            let i=x*180;
            u.cells[i]=Cell{species:Species::Steam,ra:110,rb:HUMID_VAPOR,clock:0};
        }
        step(&mut u);
        assert_eq!(u.cells[180].rb,MIST);
        for _ in 0..DRIZZLE_AGE {step(&mut u);}
        assert_eq!(count(&u,Species::Cloud),4);
        u.cells[180].rb=MIST|SHOWER_AGE;
        u.cells[5*180].rb=MIST|1;
        super::super::weather::step(&mut u);
        step(&mut u);
        for x in [1,3] {assert_eq!(u.cells[x*180].species,Species::Water);}
        for x in [5,200] {assert_eq!(u.cells[x*180].species,Species::Cloud);}
        assert_eq!(u.climate.precipitation,2);
        assert_eq!(u.ecology_stats()[25],4);
    }

    #[test]
    fn showers_cross_established_banks_but_stop_at_young_regions() {
        for source in [0,4] {
            let mut u=Universe::new(600,300);
            u.temperatures.fill(8);
            let mut add=|x:usize,y:usize,age:u8| {
                u.cells[x*300+y]=Cell{species:Species::Cloud,ra:110,rb:MIST|age,clock:0};
            };
            for r in 0usize..5 {
                let age=match r.abs_diff(source) {
                    0=>SHOWER_AGE,
                    3=>SHOWER_AGE/2-1,
                    _=>SHOWER_AGE/2,
                };
                add(r*128,0,age);
                add(r*128+2,0,DRIZZLE_AGE-1);
                add(r*128,128,SHOWER_AGE/2);
            }
            super::super::weather::step(&mut u);
            step(&mut u);
            for r in 0usize..5 {
                let expected=if r.abs_diff(source)<=2 {Species::Water} else {Species::Cloud};
                assert_eq!(u.cells[r*128*300].species,expected);
                assert_eq!(u.cells[(r*128+2)*300].species,Species::Cloud);
                assert_eq!(u.cells[r*128*300+128].species,Species::Cloud);
            }
            assert_eq!(u.climate.precipitation,3);
            assert_eq!(u.ecology_stats()[25],15);
        }
    }

    #[test]
    fn lone_high_condensate_drains_even_without_neighbours() {
        let mut u=Universe::new(1,180);
        u.temperatures.fill(8);
        u.cells[0]=Cell{species:Species::Steam,ra:110,rb:HUMID_VAPOR,clock:0};
        step(&mut u);
        assert_eq!(u.cells[0].rb,MIST);
        let period=super::super::weather::INTERVAL/8;
        for n in 1..=u32::from(SHOWER_AGE)+period {
            if n%period==0 {super::super::weather::step(&mut u);}
            step(&mut u);
            if n<=u32::from(SHOWER_AGE) {assert_eq!(u.cells[0].species,Species::Cloud);}
        }
        assert_eq!(u.cells[0].species,Species::Water);
        assert_eq!(u.climate.precipitation,1);
        assert_eq!(u.ecology_stats()[25],1);
    }

    #[test]
    fn fine_cloud_freezes_and_low_condensation_keeps_its_old_timing() {
        let mut u=Universe::new(2,180);
        u.temperatures.fill(8);
        u.cells[0]=Cell{species:Species::Cloud,ra:110,rb:MIST|DRIZZLE_AGE,clock:0};
        u.temperatures[0]=-1;
        u.cells[180]=Cell{species:Species::Steam,ra:110,rb:HUMID_VAPOR,clock:0};
        u.cells[214]=cell(Species::Stone);
        step(&mut u);
        assert_eq!(u.cells[0].species,Species::Ice);
        assert_eq!(u.cells[180].species,Species::Cloud);
        assert_eq!(u.cells[180].rb,0);
        for _ in 0..DRIZZLE_AGE {step(&mut u);}
        assert_eq!(u.cells[180].species,Species::Water);
        assert_eq!(u.ecology_stats()[25],2);
    }

    #[test]
    fn winter_cloud_releases_snow_without_losing_water() {
        let mut u=Universe::new(3,5);
        let i=u.get_index(1,1);
        u.cells[i]=Cell{species:Species::Cloud,ra:110,rb:20,clock:0};
        u.temperatures[i]=-5;
        u.restore_simulation_ticks(3*DAYS_PER_SEASON*DAY_TICKS);
        let before=u.ecology_stats()[25];
        step(&mut u);
        assert_eq!(u.cells[i].species,Species::Ice);
        assert_eq!(u.climate.precipitation,1);
        assert_eq!(u.climate.snow,1);
        assert_eq!(u.ecology_stats()[25],before);
    }

    #[test]
    fn unsupported_frozen_rain_settles_and_floats_on_a_pond() {
        let mut u=Universe::new(1,32);
        u.restore_simulation_ticks(30*DAY_TICKS+DAY_TICKS/2);
        u.temperatures.fill(-8);
        u.cells[0]=Cell{species:Species::Cloud,ra:110,rb:20,clock:0};
        u.cells[31]=cell(Species::Wall);
        step(&mut u);
        assert_eq!(u.cells[0].species,Species::Ice);
        for _ in 0..40 { u.tick(); }
        assert_eq!(u.cells[30].species,Species::Ice);
        assert_eq!(u.ecology_stats()[25],1);
        u.cells[31]=cell(Species::Water);
        u.temperatures[31]=1;
        u.tick();
        assert_eq!(u.cells[30].species,Species::Ice);
        assert_eq!(u.cells[31].species,Species::Water);
        assert_eq!(u.ecology_stats()[25],2);
    }

    #[test]
    fn liquid_and_ice_displace_gas_without_deleting_it() {
        for s in [Species::Water,Species::Ice] {
            let mut u=Universe::new(1,2);
            u.cells[0]=cell(s);
            u.cells[1]=cell(Species::Gas);
            u.temperatures[0]=-1;
            u.temperatures[1]=18;
            u.tick();
            assert_eq!(u.cells[1].species,s);
            assert_eq!(u.cells[0].species,Species::Gas);
            assert_eq!(&u.temperatures[..],&[18,-1]);
        }
    }

    #[test]
    fn tall_maps_deliver_rain_and_still_allow_evaporation() {
        for h in [300,450] {
            let mut landed=0;
            for seed in 1..=32 {
                let mut u=Universe::new(1,h);
                u.seed_initial_simulation(seed);
                u.cells[0]=Cell{species:Species::Cloud,ra:110,rb:20,clock:0};
                u.cells[h as usize-1]=cell(Species::Wall);
                step(&mut u);
                assert_eq!(u.cells[0].species,Species::Water);
                for _ in 0..h-2 {u.tick();}
                assert_eq!(u.ecology_stats()[25],1);
                if u.cells[h as usize-2].species!=Species::Water {continue;}
                landed+=1;
                // Allow repeated noon exposures at the slower surface rate.
                for _ in 0..12*surface_interval(25,100,0,false) {
                    step(&mut u);
                    if count(&u,Species::Steam)>0 {break;}
                }
                assert_eq!(count(&u,Species::Steam),1);
                assert_eq!(u.ecology_stats()[25],1);
            }
            println!("RAIN height={h} landed={landed}/32");
            assert!((8..32).contains(&landed),"height {h} landed {landed}/32");
        }
    }

    #[test]
    fn evaporation_requires_an_open_outlet_above_the_mat() {
        for source in [Species::Water,Species::Soil] {
            let mut u=Universe::new(1,5);
            u.cells[1]=cell(Species::Fungus);
            u.cells[2]=cell(Species::Fungus);
            u.cells[3]=Cell{species:source,ra:6,rb:1,clock:0};
            u.cells[4]=cell(Species::Wall);
            assert_eq!(outlet(&u,3,3),Some(0));
            u.cells[0]=cell(Species::Stone);
            assert_eq!(outlet(&u,3,3),None);
            u.cells[0]=super::super::EMPTY_CELL;
            let total=u.ecology_stats()[25];
            // Isolate the evaporation path from feeding and transpiration.
            u.temperatures[1]=0;u.temperatures[2]=0;
            for _ in 0..12*surface_interval(15,98,0,source==Species::Soil) {
                step(&mut u);
                if count(&u,Species::Steam)>0 {break;}
            }
            assert_eq!(count(&u,Species::Steam),1);
            assert_eq!(count(&u,Species::Fungus),2);
            assert_eq!(u.ecology_stats()[25],total);
        }
    }

    #[test]
    fn altitude_gradient_and_shade() {
        assert_eq!(ambient_at(0,100),8);
        assert_eq!(ambient_at(99,100),20);
        let mut u = Universe::new(2,4);
        u.cells[2] = cell(Species::Water);
        u.cells[4] = cell(Species::Wall);
        u.cells[6] = cell(Species::Water);
        step(&mut u);
        assert_eq!(u.temperatures[2],21);
        assert_eq!(u.temperatures[6],20);
    }

    #[test]
    fn submerged_water_matches_full_climate_across_light_and_season_edges() {
        for tick in [0,2120,2128,4800,30*DAY_TICKS,30*DAY_TICKS+4800] {
            let make=|| {
                let mut u=Universe::new(4,450);
                u.seed_initial_simulation(73);
                u.restore_simulation_ticks(tick);
                u.cells.fill(cell(Species::Water));
                for (i,t) in u.temperatures.iter_mut().enumerate() {*t=(i%43) as i16-3;}
                for i in [0,450,464,511,899,900,977,1350,1420] {
                    u.cells[i]=cell(Species::Empty);
                }
                u.cells[463]=cell(Species::Fungus);
                u.cells[978]=cell(Species::Cloud);
                u.cells[978].rb=20;
                u.cells[1421]=cell(Species::Ice);
                u
            };
            let (mut base,mut fast)=(make(),make());
            for _ in 0..16 {
                run::<false>(&mut base,&mut |_,_,_,_|{});
                run::<true>(&mut fast,&mut |_,_,_,_|{});
                assert_eq!(base.cells,fast.cells);
                assert_eq!(base.temperatures,fast.temperatures);
                assert_eq!(base.simulation_random_state(),fast.simulation_random_state());
                assert_eq!(base.weather_checkpoint(),fast.weather_checkpoint());
            }
        }
    }

    #[test]
    fn pool_inertia_stops_at_gaps_column_edges_and_external_heat() {
        let mut u=Universe::new(2,10);
        u.cells.fill(cell(Species::Water));
        for (i,expected) in [(0,1800),(2,1800),(5,900),(6,600),(8,600),(9,600)] {
            assert_eq!(pool_interval(&u,i,10-i,25,600),expected);
        }
        assert_eq!(pool_interval(&u,0,10,40,96),96);
        for s in [Species::Empty,Species::Soil,Species::Fungus,Species::Ice] {
            u.cells[4]=cell(s);
            assert_eq!(pool_interval(&u,0,10,25,600),600);
        }
    }

    #[test]
    fn evaporation_responds_to_surface_heat_light_and_humidity() {
        let warm=surface_interval(30,100,0,false);
        assert!(warm>=400 && warm<=800);
        assert!(surface_interval(15,100,0,false)>warm);
        assert!(surface_interval(60,100,0,false)<warm);
        assert!(surface_interval(30,0,0,false)>surface_interval(30,50,0,false));
        assert!(surface_interval(30,50,0,false)>warm);
        assert!(surface_interval(30,100,90,false)>warm);
        assert!((400..=800).contains(&surface_interval(24,100,0,true)));
        assert!(surface_interval(24,100,90,true)>surface_interval(24,100,0,true));
    }

    #[test]
    #[ignore = "full day release regression on a planted bed"]
    fn lake_flux_in_grass() {
        let mut u=Universe::new(64,64);
        u.seed_initial_simulation(73);
        u.confirm_calm_wind();
        for x in 0..64 {
            for y in 54..64 { u.paint(x,y,1,Species::Soil); }
            for y in (50..54).rev() { u.paint(x,y,1,Species::Water); }
            if x%4==0 {u.paint(x,49,1,Species::Seed);}
        }
        let ledger=u.ecology_stats()[25..=26].to_vec();
        let (mut rain,mut wet,mut peak,mut previous)=(0,0,0,0);
        let mut shower=false;
        let window=super::super::weather::INTERVAL;
        for tick in (8..=DAY_TICKS).step_by(8) {
            for _ in 0..8 {u.tick();}
            if tick%window==0 {previous=0;}
            let drops=u.climate.precipitation-previous;
            previous=u.climate.precipitation;
            rain+=drops;
            shower|=drops>0;
            if tick%window==0 {
                wet+=u32::from(shower);
                shower=false;
            }
            let stats=u.ecology_stats();
            peak=peak.max(stats[Species::Plant as usize]);
            assert_eq!(stats[25..=26],ledger);
        }
        let grass=u.ecology_stats()[Species::Plant as usize];
        println!("GRASS_FLUX rain={rain} wet={wet} peak={peak} grass={grass}");
        assert!(rain>0 && rain<=256 && wet<=55 && peak>=32 && grass>=16);
    }

    #[test]
    #[ignore = "multi-day release regression on full-sized maps"]
    fn lake_flux_over_a_day() {
        for (w,h) in [(32,40),(32,300),(32,450),(300,300),(450,450)] {
            let mut u=Universe::new(w,h);
            u.seed_initial_simulation(73);
            u.confirm_calm_wind();
            for x in 0..w {
                for y in h-10..h { u.paint(x,y,1,Species::Water); }
            }
            let mut air=0;
            let mut streak=0;
            let mut total_visible=0;
            let days=if w>=300 {3} else {1};
            for day in 1..=days {
                let start_air=air;
                let (mut rain,mut wet,mut peak,mut clear,mut longest)=(0,0,0,0,0);
                let mut previous=0;
                let mut shower=false;
                let (mut visible,mut longest_visible,mut peak_drops)=(0,0,0);
                let (mut dry,mut longest_dry)=(0,0);
                let window=super::super::weather::INTERVAL;
                for tick in (8..=DAY_TICKS).step_by(8) {
                    for _ in 0..8 { u.tick(); }
                    // The weather pass clears precipitation before the climate
                    // pass on tick 64. Include that tick in the completed window.
                    if tick%window==0 { previous=0; }
                    let drops=u.climate.precipitation-previous;
                    previous=u.climate.precipitation;
                    rain+=drops;
                    shower|=drops>0;
                    let stats=u.ecology_stats();
                    assert_eq!(stats[25],(w*10) as u32);
                    // Count actual falling water at least seven cells above the
                    // initial surface, including drops released in earlier windows.
                    let aloft=u.cells.chunks_exact(h as usize).map(|column|
                        column[..h as usize-16].iter().filter(|c| c.species==Species::Water).count()
                    ).sum::<usize>();
                    peak_drops=peak_drops.max(aloft);
                    if aloft>0 {visible+=1;streak+=1;dry=0;} else {streak=0;dry+=1;}
                    longest_dry=longest_dry.max(dry);
                    longest_visible=longest_visible.max(streak);
                    air=stats[20]+stats[21];
                    peak=peak.max(air);
                    if tick%window==0 {
                        if shower { wet+=1;clear=0; } else { clear+=1; }
                        longest=longest.max(clear);
                        shower=false;
                    }
                }
                // Only standing/falling water, vapor and cloud in this fixture.
                let evap=rain+air-start_air;
                println!("LAKE_FLUX {w}x{h} day={day} evap={evap} rain={rain} wet={wet} longest_clear={longest} peak={peak} visible={visible} streak={longest_visible} peak_drops={peak_drops} dry={longest_dry} end_air={air}");
                if w>=300 && day==1 {
                    assert!(evap<w as u32 && visible>0 && visible<600);
                    assert!(rain>=evap/3 && longest_dry>=120 && wet<40);
                }
                assert!(rain>0 && evap<=3*w as u32 && peak<2*w as u32);
                assert!(wet<=90 && longest>=8);
                if w==32 { assert!(wet<=50); }
                total_visible+=visible;
                if w==300 {assert!(longest_visible<=136);}
                if w==450 {assert!(longest_visible<=113);}
            }
            // Three-day baselines before neighbouring banks joined showers.
            if w==300 {assert!(total_visible<1179);}
            if w==450 {assert!(total_visible<1693);}
        }
    }

    #[test]
    fn lake_evaporates_forms_clouds_rains_without_changing_water_count() {
        let w = 32usize;
        let h = 40usize;
        let mut u = Universe::new(w as i32,h as i32);
        for wind in u.winds.iter_mut() {
            *wind = Wind { dx:126, dy:126, pressure:0, density:0 };
        }
        for x in 0..w {
            for y in 30..h { u.cells[x*h+y] = cell(Species::Water); }
        }
        let total = count(&u,Species::Water);
        let (mut vapor,mut cloud,mut rain) = (false,false,false);
        for _ in 0..1600 {
            u.tick();
            vapor |= count(&u,Species::Steam)>0;
            cloud |= count(&u,Species::Cloud)>0;
            if cloud {
                rain |= (0..w).any(|x| (0..h/3).any(|y| u.cells[x*h+y].species==Species::Water));
            }
            assert_eq!(count(&u,Species::Water)+count(&u,Species::Ice)+count(&u,Species::Steam)+count(&u,Species::Cloud),total);
        }
        assert!(vapor && cloud && rain, "vapor={} cloud={} rain={}",vapor,cloud,rain);
    }
}
