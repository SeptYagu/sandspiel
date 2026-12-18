//! Rare establishment from a local seed/spore bank or visiting animals.
//! One staggered visit per site per eighth-day. Never draw from the
//! particle RNG: a failed opportunity must not redirect rain or wind.
use super::{botany::{self,pack,water,nutrient},climate,lifecycle,Cell,Species,Universe};
use Species::*;

const VISIT:usize=(climate::DAY_TICKS/8/8) as usize;

fn draw(position:u64,tick:u32,i:usize)->u32 {
    let mut z=position ^ ((tick as u64)<<32) ^ i as u64;
    z=z.wrapping_add(0x9e3779b97f4a7c15);
    z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
    (z^(z>>31)) as u32
}

#[derive(Default)]
struct Patch {
    litter:u8, grass:u8, leaves:u8, stems:u8,
    seeds:u8, trees:u8, fungi:u8, mites:u8, predators:u8,
    wet_seed_bed:u8, wet_tree_bed:u8, fungus_food:u8, mite_food:u8,
}

fn patch(u:&Universe,x:i32,y:i32,food_clusters:bool)->Patch {
    let mut p=Patch::default();
    for dx in -4i32..=4 {
        if x+dx<0 || x+dx>=u.width {continue;}
        let span=4-dx.abs();
        for b in (y-span).max(0)..=(y+span).min(u.height-1) {
            let j=u.get_index(x+dx,b);
            let c=u.cells[j];
            if food_clusters {
                let warm=u.temperatures[j]>0;
                let soil=warm&&c.species==Soil&&c.ra>0&&c.rb>0;
                let litter=warm&&c.species==Organic&&water(c.ra)>0&&nutrient(c.ra)>0;
                p.wet_seed_bed+=u8::from(soil||litter);
                p.wet_tree_bed+=u8::from(soil);
                p.fungus_food+=u8::from(c.species==Wood||botany::fungus_can_colonize_litter(u,j)||
                    botany::fungus_can_digest_litter(u,j));
                p.mite_food+=u8::from(super::fauna::food(Mite,c.species));
            }
            match c.species {
                Organic if nutrient(c.ra)>0=>p.litter+=1,
                Plant if c.ra>=40=>p.grass+=1,
                TreeLeaf if c.ra>=20=>p.leaves+=1,
                TreeStem=>p.stems+=1,
                Seed=>p.seeds+=1,
                TreeSeed=>p.trees+=1,
                Fungus=>p.fungi+=1,
                Mite=>p.mites+=1,
                Predator=>p.predators+=1,
                _=>{}
            }
        }
    }
    p
}

// A seed still needs a moist fertile bed after paying its structural
// mineral. Animals can use a shoot's surplus but never consume its body.
fn pay(u:&mut Universe,i:usize,s:Species)->bool {
    let c=u.cells[i];
    let seed=matches!(s,Seed|TreeSeed);
    let (w,n)=match c.species {
        Soil=>(c.rb,c.ra),
        Organic=>(water(c.ra),nutrient(c.ra)),
        Plant|TreeStem|TreeLeaf if !seed && c.ra>=48=>(water(c.rb),nutrient(c.rb)),
        _=>return false,
    };
    if u.temperatures[i]<=0 || w==0 || n<=u8::from(seed) {return false;}
    let left=w-u8::from(!seed);
    match c.species {
        Soil=>{u.cells[i].ra=n-1;u.cells[i].rb=left;}

        Organic=>{#[cfg(test)] super::litter_flux::used(u,i,2);u.cells[i].ra=pack(left,n-1);},
        _=>{u.cells[i].rb=pack(left,n-1);u.cells[i].ra-=12;}
    }
    true
}

#[cfg(test)]
fn fungal_local_inputs(u:&Universe,site:usize,base:usize,before_payment:bool)->[bool;2] {
    let h=u.height as usize;
    let x=site/h;
    let y=site%h;
    let neighbors=[
        (y>0).then(||site-1), (y+1<h).then(||site+1),
        (x>0).then(||site-h), (x+1<u.width as usize).then(||site+h)
    ];
    let mut food=false;
    let mut drink=false;
    for j in neighbors.iter().flatten().copied() {
        let c=u.cells[j];
        // The funding base loses one mineral and one water unit for a
        // fungal arrival. Count only food/water still available afterward.
        let will_pay=before_payment && j==base;
        let usable_litter=botany::fungus_can_colonize_litter(u,j) && (!will_pay || nutrient(c.ra)>1);
        food |= c.species==Wood || usable_litter || botany::fungus_can_digest_litter(u,j);
        let available=if c.species==Soil {c.rb} else {water(c.ra)};
        drink |= botany::fungus_water_source(u,j) && (!will_pay || available>1);
    }
    [food,drink]
}

#[cfg(test)]
fn funded_fungal_site(u:&Universe,base:usize)->bool {
    let h=u.height as usize;
    let y=base%h;
    let x=base/h;
    if y==0 || u.cells[base-1].species!=Empty ||
        !(5..=37).contains(&u.temperatures[base-1]) || u.temperatures[base]<=0 {return false;}
    let c=u.cells[base];
    let pays=match c.species {
        Soil=>c.ra>0 && c.rb>0,
        Organic=>nutrient(c.ra)>0 && water(c.ra)>0,
        _=>false,
    };
    pays && (x.saturating_sub(1)..=(x+1).min(u.width as usize-1)).all(|boundary_x|
        (y.saturating_sub(2)..=y).all(|boundary_y|
            !matches!(u.cells[boundary_x*h+boundary_y].species,Fire|Lava|Acid)))
}

#[cfg(test)]
fn try_fungal_cluster(u:&mut Universe,base:usize,roll:u32,mode:u8) {
    let h=u.height as usize;
    let x=base/h;
    let y=base%h;
    if !funded_fungal_site(u,base) {return;}
    let p=patch(u,x as i32,y as i32,true);
    if p.fungus_food<3 || p.fungi>=2 {return;}
    u.habitat.fungal_arrival_counts[0]+=1;
    let mut candidates=[
        Some(base),(x>0).then(||base-h),(x+1<u.width as usize).then(||base+h),
    ];
    if roll&4!=0 {candidates.swap(1,2);}
    let choice=if mode==1 {Some(base)} else {
        candidates.iter().flatten().copied().find(|&i|
            funded_fungal_site(u,i) && fungal_local_inputs(u,i-1,i,true)==[true,true] &&
            (i==base || patch(u,(i/h) as i32,y as i32,true).fungi<2))
    };
    if let Some(i)=choice {
        assert!(pay(u,i,Fungus));
        if mode==2 {assert_eq!(fungal_local_inputs(u,i-1,i,false),[true,true]);}
        u.habitat.fungal_arrival_counts[if i==base {1}else{2}]+=1;
        place(u,i,Fungus);
    } else {u.habitat.fungal_arrival_counts[3]+=1;}
}

fn establish(u:&mut Universe,i:usize,roll:u32) {
    #[cfg(test)]
    if let Some(mode @ 1..=2)=u.habitat.fungal_arrival_trial {
        if roll%4==1 {try_fungal_cluster(u,i,roll,mode);return;}
    }
    let h=u.height as usize;
    let y=i%h;
    if y==0 || u.cells[i-1].species!=Empty || !(5..=37).contains(&u.temperatures[i-1]) {return;}
    let base=u.cells[i].species;
    if !matches!(base,Organic|Soil|Plant|TreeLeaf|TreeStem) || u.temperatures[i]<=0 {return;}
    #[cfg(test)]
    let food_clusters=u.habitat.food_cluster_arrivals;
    #[cfg(not(test))]
    let food_clusters=false;
    #[cfg(test)]
    let dense_prey=u.habitat.dense_prey_arrivals;
    #[cfg(not(test))]
    let dense_prey=false;
    let p=patch(u,(i/h) as i32,y as i32,food_clusters);
    let ground=matches!(base,Organic|Soil);
    let s=if food_clusters {match roll%4 {
        0 if ground && (p.litter>=3||p.wet_seed_bed>=4) && p.seeds==0 && p.grass<4=>Seed,
        1 if ground && p.fungus_food>=3 && p.fungi<2=>Fungus,
        2 if base==Soil && (p.grass>=4||p.wet_tree_bed>=4) && p.trees==0 && p.stems==0=>TreeSeed,
        3 if dense_prey && p.mites>=5 && p.predators==0=>Predator,
        3 if !dense_prey && p.leaves>=3 && p.stems>0 && p.predators==0=>Predator,
        3 if p.mite_food>=4 && p.mites<2=>Mite,
        _=>return,
    }} else {match roll%4 {
        0 if ground && p.litter>=3 && p.seeds==0 && p.grass<4=>Seed,
        1 if ground && p.litter>=3 && p.fungi<2=>Fungus,
        2 if base==Soil && p.grass>=4 && p.trees==0 && p.stems==0=>TreeSeed,
        3 if p.leaves>=3 && p.stems>0 && p.predators==0=>Predator,
        3 if p.grass>=4 && p.mites<2=>Mite,
        _=>return,
    }};
    let x=(i/h) as i32;
    for dx in -1..=1 {
        if x+dx<0 || x+dx>=u.width {continue;}
        for b in y.saturating_sub(2)..=y {
            if matches!(u.cells[u.get_index(x+dx,b as i32)].species,Fire|Lava|Acid) {return;}
        }
    }
    if !pay(u,i,s) && !(base==Plant && y+1<h && matches!(u.cells[i+1].species,Soil|Organic)
        && pay(u,i+1,s)) {return;}
    place(u,i,s);
}

fn place(u:&mut Universe,i:usize,s:Species) {
    let site=i-1;
    let (energy,reserve)=match s {
        Seed|TreeSeed=>(25,0),
        Fungus=>(30,1),
        _=>(40,1),
    };
    #[cfg(test)]
    {
        super::lifetime::arrive(u,site,s);
        if s==Fungus && u.habitat.fungal_arrival_trial.is_some() {
            let local=fungal_local_inputs(u,site,i,false);
            super::lifetime::fungal_landing(u,site,local);
        }
    }
    u.cells[site]=Cell{species:s,ra:energy,rb:reserve,clock:u.generation};
    lifecycle::born(u,site);
}

// Cool, damp litter redistributes real moisture from below. Leave at
// least one unit in the donor. Ice and a dry subsoil stop the transfer.
fn wick(u:&mut Universe,i:usize) {
    let h=u.height as usize;
    if i%h+1>=h || u.temperatures[i]<=0 || u.temperatures[i+1]<=0 {return;}
    let w=water(u.cells[i].ra);
    if w>=botany::MAX_WATER {return;}
    let donor=u.cells[i+1];
    match donor.species {
        Soil if donor.rb>=w+2=>u.cells[i+1].rb-=1,
        Organic if water(donor.ra)>=w+2=>u.cells[i+1].ra-=1,
        _=>return,
    }
    u.cells[i].ra+=1;
}

pub(super) fn step(u:&mut Universe) {
    #[cfg(test)]
    if u.habitat.closed {return;}
    let phase=(u.simulation_ticks/8) as usize;
    for i in (phase%VISIT..u.cells.len()).step_by(VISIT) {
        if !matches!(u.cells[i].species,Organic|Soil|Plant|TreeStem|TreeLeaf) {continue;}
        if u.cells[i].species==Organic {wick(u,i);}
        let r=draw(u.rng.position,u.simulation_ticks,i);
        // Each route has a 1/64 chance per visit before habitat checks.
        if r&15==0 {establish(u,i,r>>4);}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::lifetime::Trial;

    fn bed(s:Species)->(Universe,usize,u32) {
        let mut u=Universe::new(11,8);
        let i=u.get_index(5,5);
        let mut put=|dx:i32,dy:i32,species:Species,ra:u8,rb:u8| {
            let j=u.get_index(5+dx,5+dy);
            u.cells[j]=Cell{species,ra,rb,clock:0};
            u.temperatures[j]=20;
        };
        put(0,0,Soil,4,4);
        let route=match s {
            Seed|Fungus=>{
                for dx in -1..=1 {put(dx,0,Organic,pack(3,5),0);}
                u32::from(s==Fungus)
            }
            Mite|TreeSeed=>{
                for dx in [-2,-1,1,2] {put(dx,0,Plant,80,pack(2,1));}
                if s==Mite {3}else{2}
            }
            Predator=>{
                put(1,0,TreeStem,70,pack(2,1));
                for dy in -3..= -1 {put(1,dy,TreeLeaf,70,pack(2,1));}
                3
            }
            _=>unreachable!(),
        };
        u.temperatures[i-1]=20;
        (u,i,route)
    }

    #[test]
    fn five_arrivals_require_free_sites_and_conserve_material() {
        for s in [Seed,Fungus,TreeSeed,Mite,Predator] {
            let (mut u,i,route)=bed(s);
            let ledger=u.ecology_stats()[25..=26].to_vec();
            u.temperatures[i-1]=0;
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,Empty);
            u.temperatures[i-1]=20;
            let before=u.cells[i];
            if before.species==Soil {u.cells[i].rb=0;}else{u.cells[i].ra=pack(0,5);}
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,Empty);
            u.cells[i]=before;
            u.cells[i-1].species=Wall;
            establish(&mut u,i,route);
            assert_eq!(u.cells[i],before);
            assert_eq!(u.cells[i-1].species,Wall);
            u.cells[i-1].species=Empty;
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,s);
            assert_ne!(u.birth[i-1],0);
            assert_eq!(u.ecology_stats()[25..=26],ledger);
            let after=u.cells.clone();
            establish(&mut u,i,route);
            assert_eq!(u.cells,after);
        }
    }

    #[test]
    fn patch_limits_exclude_sparse_grass_and_crowded_predators() {
        let (mut u,i,r)=bed(TreeSeed);
        u.cells[i+8].species=Empty;
        establish(&mut u,i,r);
        assert_eq!(u.cells[i-1].species,Empty);
        let (mut u,i,r)=bed(Predator);
        u.cells[i-8].species=Predator;
        establish(&mut u,i,r);
        assert_eq!(u.cells[i-1].species,Empty);
    }

    #[test]
    fn damp_litter_draws_from_below_without_crossing_frozen_layers() {
        let (mut u,i,_)=bed(Seed);
        u.cells[i].ra=pack(0,4);
        u.cells[i+1]=u.cells[i];
        u.cells[i+2]=Cell{species:Soil,ra:3,rb:5,clock:0};
        let ledger=u.ecology_stats()[25..=26].to_vec();
        u.temperatures[i+1]=0;
        wick(&mut u,i+1);
        assert_eq!(u.cells[i+2].rb,5);
        u.temperatures[i+1]=20;
        for _ in 0..12 {wick(&mut u,i+1);wick(&mut u,i);}
        assert!(water(u.cells[i].ra)>0 && u.cells[i+2].rb>0);
        assert_eq!(u.ecology_stats()[25..=26],ledger);
    }

    #[test]
    fn arrivals_use_seeded_opportunities_and_do_not_replace_founders() {
        let mut counts=[0;5];
        for (k,s) in [Seed,Fungus,TreeSeed,Mite,Predator].iter().copied().enumerate() {
            for seed in 0..128 {
                let (mut u,i,_)=bed(s);
                u.seed_initial_simulation(seed);
                if s!=Predator {Trial::start(&mut u,true);}
                let rng=u.simulation_random_state();
                let ledger=u.ecology_stats()[25..=26].to_vec();
                // Sample one isolated opportunity at the center, without
                // aging, depleting, or growing the synthetic surroundings.
                for visit in 0..8 {
                    u.simulation_ticks=((visit*VISIT+i%VISIT)*8) as u32;
                    step(&mut u);
                    if u.cells[i-1].species!=Empty {break;}
                }
                assert_eq!(u.simulation_random_state(),rng);
                assert_eq!(u.ecology_stats()[25..=26],ledger);
                if u.cells[i-1].species==s {
                    counts[k]+=1;
                    if let Some(t)=&u.life_trial {assert_eq!(t.surviving_founders(s),0);}
                }
            }
        }
        for count in counts {assert!(count>0 && count<64,"arrival counts {:?}",counts);}
        println!("COLONIZATION seed fungus treeSeed mite predator {:?}",counts);
    }

    #[test]
    fn food_clusters_cover_every_existing_food_and_producer_bed() {
        for (food,want,route,n) in [
            (Organic,Fungus,1,3),(Wood,Fungus,1,3),
            (Plant,Mite,3,4),(Seed,Mite,3,4),(TreeSeed,Mite,3,4),
            (TreeLeaf,Mite,3,4),(Fungus,Mite,3,4),(Mite,Predator,3,5),
            (Soil,Seed,0,3),(Soil,TreeSeed,2,3),(Organic,Seed,0,3)
        ] {
            let mut u=Universe::new(12,11);
            let x=6;let y=6;
            let i=u.get_index(x,y);
            u.habitat.food_cluster_arrivals=true;
            u.habitat.dense_prey_arrivals=true;
            u.cells[i]=Cell{species:Soil,ra:5,rb:4,clock:0};
            u.temperatures[i]=20;u.temperatures[i-1]=20;
            let locations=[x-2,x-1,x+1,x+2,x+3].map(|a|u.get_index(a,y));
            for (k,&j) in locations.iter().take(n).enumerate() {
                let (ra,rb)=match food {Organic=>(pack(2,4),0),Soil=>(5,4),_=>(80,pack(2,1))};
                if k+1<n {u.cells[j]=Cell{species:food,ra,rb,clock:0};u.temperatures[j]=20;}
            }
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,Empty,"too little {:?} for {:?}",food,want);
            let last=locations[n-1];
            let (ra,rb)=match food {Organic=>(pack(2,4),0),Soil=>(5,4),_=>(80,pack(2,1))};
            u.cells[last]=Cell{species:food,ra,rb,clock:0};u.temperatures[last]=20;
            let old=u.cells[i];
            u.cells[i].rb=0;
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,Empty,"dry site {:?}",want);
            u.cells[i]=old;
            let ledger=u.ecology_stats()[25..=26].to_vec();
            let arr_state=u.simulation_random_state();
            establish(&mut u,i,route);
            assert_eq!(u.cells[i-1].species,want,"food {:?}",food);
            assert_eq!(u.ecology_stats()[25..=26],ledger);
            assert_eq!(u.simulation_random_state(),arr_state);
            let after=u.cells.clone();
            establish(&mut u,i,route);
            assert_eq!(u.cells,after);
        }
    }
}

#[cfg(test)]
mod fungal_landing_test {
    use super::*;
    use super::super::lifetime::Trial;

    fn setup(mode:u8)->(Universe,usize) {
        let mut u=Universe::new(13,11);
        u.habitat.fungal_arrival_trial=Some(mode);
        for v in &mut u.temperatures {*v=20;}
        let base=put(&mut u,6,6,Soil,4,3);
        for x in [3,9,10] {put(&mut u,x,6,Wood,0,0);}
        (u,base)
    }

    fn put(u:&mut Universe,x:i32,y:i32,species:Species,ra:u8,rb:u8)->usize {
        let i=u.get_index(x,y);
        u.cells[i]=Cell{species,ra,rb,clock:0};
        i
    }

    #[test]
    fn food_cluster_without_access_does_not_spawn() {
        for mode in [1,2] {
            let (mut u,base)=setup(mode);
            Trial::start(&mut u,true);
            let before=u.cells.clone();
            let ledger=u.ecology_stats()[25..=26].to_vec();
            assert_eq!(fungal_local_inputs(&u,base-1,base,true),[false,true]);
            establish(&mut u,base,1);
            assert_eq!(u.ecology_stats()[25..=26],ledger);
            if mode==1 {
                assert_eq!(u.cells[base-1].species,Fungus);
            } else {
                assert_eq!(u.cells,before);
                assert_eq!(u.habitat.fungal_arrival_counts,[1,0,0,1]);
            }
        }
    }

    #[test]
    fn relocation_requires_accessible_food_and_water_after_payment() {
        for supply in [1,3] {
            let (mut u,base)=setup(2);
            let alt=put(&mut u,7,6,Soil,4,supply);
            put(&mut u,8,5,Wood,0,0);
            Trial::start(&mut u,false);
            let before=u.cells.clone();
            let ledger=u.ecology_stats()[25..=26].to_vec();
            let rng=u.simulation_random_state();
            assert_eq!(fungal_local_inputs(&u,alt-1,alt,true),[true,supply>1]);
            establish(&mut u,base,1);
            assert_eq!(u.cells[base-1].species,Empty);
            assert_eq!(u.ecology_stats()[25..=26],ledger);
            assert_eq!(u.simulation_random_state(),rng);
            if supply>1 {
                assert_eq!(u.cells[alt-1].species,Fungus);
                assert_eq!((u.cells[alt].ra,u.cells[alt].rb),(3,2));
                assert_eq!(u.habitat.fungal_arrival_counts,[1,0,1,0]);
            } else {
                assert_eq!(u.cells,before);
                assert_eq!(u.habitat.fungal_arrival_counts,[1,0,0,1]);
            }
        }
    }

    #[test]
    fn nearby_founder_is_never_replaced() {
        let (mut u,base)=setup(2);
        put(&mut u,7,6,Soil,4,3);
        let occupied=put(&mut u,7,5,Fungus,60,pack(2,1));
        put(&mut u,8,5,Wood,0,0);
        Trial::start(&mut u,false);
        let before=u.cells.clone();
        establish(&mut u,base,1);
        assert_eq!(u.cells,before);
        assert_eq!(u.cells[occupied].species,Fungus);
        assert_eq!(u.habitat.fungal_arrival_counts,[1,0,0,1]);
    }
}
