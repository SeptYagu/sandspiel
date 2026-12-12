//! Resource-limited herbaceous plants and decomposers.
//! Living Plant/Seed/Fungus: ra = energy, rb = nutrient:4 | water:4.
//! Organic: ra holds total mineral units and stored water; rb is decay age.
//! Each living cell contains one structural nutrient unit in addition to its
//! reserves. No water/nutrient is created by growth, seed dispersal or decay.
use super::{Cell,Species,Universe};
use rand::Rng;
pub const MAX_WATER:u8=4;
pub const MAX_RESERVE:u8=14;
pub fn water(p:u8)->u8 {p&15}
pub fn nutrient(p:u8)->u8 {p>>4}
pub fn pack(w:u8,n:u8)->u8 {(n<<4)|w}
pub fn initial_ra(s:Species)->Option<u8> {
    match s {
        Species::Soil=>Some(super::soil::INITIAL_FERTILITY),
        Species::Plant=>Some(55),
        Species::Seed=>Some(30),
        Species::Fungus=>Some(55),
        Species::Mite|Species::Predator=>Some(65),
        Species::Organic=>Some(pack(0,12)),
        _=>None
    }
}
fn new_cell(s:Species,energy:u8,resources:u8,g:u8)->Cell {Cell{species:s,ra:energy,rb:resources,clock:g}}
fn die(u:&mut Universe,i:usize) {
    let c=u.cells[i];
    u.cells[i]=new_cell(Species::Organic,pack(water(c.rb),nutrient(c.rb)+1),0,u.generation);
}
fn near(x:usize,y:usize,w:usize,h:usize)->[Option<usize>;4] {
    let i=x*h+y;
    [if y+1<h {Some(i+1)}else{None},if x>0 {Some(i-h)}else{None},
     if x+1<w {Some(i+h)}else{None},if y>0 {Some(i-1)}else{None}]
}
fn move_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool) {
    if u.cells[a].species!=Species::Plant||u.cells[b].species!=Species::Plant{return;}
    let (mut aw,mut an)=(water(u.cells[a].rb),nutrient(u.cells[a].rb));
    let (mut bw,mut bn)=(water(u.cells[b].rb),nutrient(u.cells[b].rb));
    // In vertical bonds, b is below a: favor upward delivery. Horizontal
    // bonds equalize. Energy equalizes in either direction.
    if bw>0 && aw<MAX_WATER && (if vertical {bw>=aw}else{bw>=aw+2}) {bw-=1;aw+=1;}
    else if !vertical&&aw>=bw+2&&bw<MAX_WATER {aw-=1;bw+=1;}
    if bn>0 && an<MAX_RESERVE && (if vertical {bn>=an}else{bn>=an+2}) {bn-=1;an+=1;}
    else if !vertical&&an>=bn+2&&bn<MAX_RESERVE {an-=1;bn+=1;}
    u.cells[a].rb=pack(aw,an);u.cells[b].rb=pack(bw,bn);
    let d=u.cells[a].ra as i16-u.cells[b].ra as i16;
    let e=(d/4) as i16;
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;
}
pub fn transport(u:&mut Universe) {
    let (w,h)=(u.width as usize,u.height as usize);
    // The exposed base acts as a local root interface; internal tissue
    // transports reserves. No global search or per-plant identity.
    for x in 0..w {for y in 0..h {
        let i=x*h+y;
        if u.cells[i].species!=Species::Plant {continue;}
        if y+1<h {move_reserves(u,i,i+1,true);}
        if x+1<w {move_reserves(u,i,i+h,false);}
        for j in near(x,y,w,h).iter().flatten().copied() {
            if u.cells[j].species!=Species::Soil||u.temperatures[j]<=0 {continue;}
            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));
            if a<MAX_WATER && u.cells[j].rb>0 {u.cells[j].rb-=1;a+=1;}
            if b<MAX_RESERVE && u.cells[j].ra>0 && b<2 && a>0 {u.cells[j].ra-=1;b+=1;}
            u.cells[i].rb=pack(a,b);
        }
    }}
}
pub fn step_cell(u:&mut Universe,x:usize,y:usize,light:u8) {
    let (w,h)=(u.width as usize,u.height as usize);
    let i=x*h+y;
    let c=u.cells[i];
    // New offspring must not grow again in the same ecology step.
    if c.clock==u.generation.wrapping_add(1) {return;}
    let ns=near(x,y,w,h);
    let t=u.temperatures[i];
    let danger=t < -12 || t>55 || ns.iter().flatten().any(|&j|
        matches!(u.cells[j].species,Species::Fire|Species::Lava));
    if danger {die(u,i);return;}
    let suitable=t>=5&&t<=40;
    match c.species {
        Species::Seed=>{
            // Seeds are dormant rather than consuming reserves in dry soil.
            if suitable&&light>=35&&y+1<h&&u.cells[i+1].species==Species::Soil&&
                u.cells[i+1].rb>0&&u.cells[i+1].ra>0 {
                u.cells[i+1].rb-=1;
                u.cells[i+1].ra-=1;
                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+1,nutrient(c.rb)+1),u.generation.wrapping_add(1));
            }
        },
        Species::Plant=>{
            let (mut a,mut n)=(water(c.rb),nutrient(c.rb));
            // Dark hours use a reduced respiration rate so a healthy plant
            // can survive a night; shade during daytime is still costly.
            let night=super::climate::daylight(u.simulation_ticks)==0;
            let cost=if !suitable {4} else if night {
                if u.simulation_ticks%128==0 {1}else{0}
            } else {1};
            let mut e=c.ra.min(100).saturating_sub(cost);
            let air=ns.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);
            // Photosynthesis draws on sunlight and real absorbed water.
            // Transpiration creates exactly one cool-vapor particle per unit.
            if suitable&&light>=35&&a>0&&e<=76 {
                if let Some(j)=air {
                    a-=1;e=(e+24).min(100);
                    u.cells[j]=new_cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation.wrapping_add(1));
                    u.temperatures[j]=t;
                }
            }
            if e==0 {die(u,i);return;}
            if suitable&&light>=35&&e>=65&&n>0&&u.rng.gen_range(0..6)==0 {
                // Grow upward first, then branch into an unoccupied side.
                let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);
                if let Some(j)=target {
                    // Some mature shoots disperse seeds instead of a branch.
                    let species=if e>=85&&u.rng.gen_range(0..4)==0{Species::Seed}else{Species::Plant};
                    n-=1;e-=30;
                    u.cells[j]=new_cell(species,if species==Species::Seed{30}else{20},0,u.generation.wrapping_add(1));
                    u.temperatures[j]=t;
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);
        },
        Species::Fungus=>{
            // Decomposition is fueled by organic substrate, not mineral soil.
            let mut e=c.ra.min(100).saturating_sub(1);
            let moist=ns.iter().flatten().any(|&j|
                (u.cells[j].species==Species::Soil&&u.cells[j].rb>0)||u.cells[j].species==Species::Water);
            if suitable&&moist {
                if let Some(j)=ns.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Wood) {
                    if u.rng.gen_range(0..16)==0 {
                        // One wood cell becomes litter; no water is introduced.
                        u.cells[j]=new_cell(Species::Organic,pack(0,4),0,u.generation.wrapping_add(1));
                        e=(e+24).min(100);
                    }
                }
                if e>=65&&u.rng.gen_range(0..8)==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Organic&&nutrient(u.cells[j].ra)>0) {
                        let p=u.cells[j].ra;
                        u.cells[j]=new_cell(Species::Fungus,35,pack(water(p),nutrient(p)-1),u.generation.wrapping_add(1));
                        e-=25;
                    }
                }
            }
            if e==0 {die(u,i);}else{u.cells[i].ra=e;}
        },_=>{}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn totals(u:&Universe)->(usize,usize) {
        u.cells.iter().fold((0,0),|(w,n),c|match c.species {
            Species::Water|Species::Ice|Species::Steam|Species::Cloud=>(w+1,n),
            Species::Soil=>(w+c.rb as usize,n+c.ra as usize),
            Species::Plant|Species::Seed|Species::Fungus=>(w+water(c.rb)as usize,n+1+nutrient(c.rb)as usize),
            Species::Organic=>(w+water(c.ra)as usize,n+nutrient(c.ra)as usize),
            _=>(w,n)
        })
    }
    #[test]
    fn healthy_plant_survives_dark_half_cycle(){
        let mut u=Universe::new(1,1);
        u.cells[0]=new_cell(Species::Plant,90,0,0);
        for t in (2400..=7200).step_by(8) {
            u.restore_simulation_ticks(t);
            u.generation=u.generation.wrapping_add(2);
            step_cell(&mut u,0,0,0);
        }
        assert_eq!(u.cells[0].species,Species::Plant);
        assert!(u.cells[0].ra>=50 && u.cells[0].ra<90);
    }

    #[test]
    fn germination_requires_moist_fertile_ground_and_light(){
        let mut u=Universe::new(3,4);
        let i=5;
        u.cells[i]=new_cell(Species::Seed,30,0,0);
        u.cells[i+1]=new_cell(Species::Soil,4,0,0);
        step_cell(&mut u,1,1,100);assert_eq!(u.cells[i].species,Species::Seed);
        u.cells[i+1].rb=2;
        step_cell(&mut u,1,1,0);assert_eq!(u.cells[i].species,Species::Seed);
        let before=totals(&u);
        step_cell(&mut u,1,1,100);
        assert_eq!(u.cells[i].species,Species::Plant);
        assert_eq!(totals(&u),before);
    }
    #[test]
    fn plant_transpires_grows_and_dies_without_losing_resources(){
        let mut u=Universe::new(3,4);
        let i=6;
        u.cells[i]=new_cell(Species::Plant,70,pack(2,3),0);
        u.cells[i+1]=new_cell(Species::Soil,4,4,0);
        let before=totals(&u);
        step_cell(&mut u,1,2,100);
        assert!(u.cells.iter().any(|c|c.species==Species::Steam));
        for _ in 0..100{
            // Advance generation for independent ecological updates.
            u.generation=u.generation.wrapping_add(2);
            transport(&mut u);
            for x in 0..3 {for y in 0..4{
                if u.cells[x*4+y].species==Species::Plant{step_cell(&mut u,x,y,100);}
            }}
            assert_eq!(totals(&u),before);
            if u.cells.iter().filter(|c|c.species==Species::Plant).count()>1{break;}
        }
        assert!(u.cells.iter().filter(|c|c.species==Species::Plant).count()>1);
        for _ in 0..120{u.generation=u.generation.wrapping_add(2);for x in 0..3{for y in 0..4{
            if u.cells[x*4+y].species==Species::Plant{step_cell(&mut u,x,y,0);}
        }}}
        assert!(!u.cells.iter().any(|c|c.species==Species::Plant));
        assert_eq!(totals(&u),before);
    }
    #[test]
    fn dead_plant_and_litter_return_to_soil(){
        let mut u=Universe::new(2,2);
        u.cells[0]=new_cell(Species::Plant,1,pack(1,3),0);
        u.cells[1]=new_cell(Species::Soil,4,1,0);
        let before=totals(&u);
        step_cell(&mut u,0,0,0);
        assert_eq!(u.cells[0].species,Species::Organic);
        for _ in 0..32{super::super::soil::step(&mut u);}
        assert_eq!(u.cells[0].species,Species::Soil);
        assert_eq!(totals(&u),before);
    }
}
