//! Rare establishment from a local seed/spore bank or visiting animals.
//! One staggered visit per site per eighth-day. Never draw from the
//! particle RNG: a failed opportunity must not redirect rain or wind.
use super::{botany::{self,pack,water,nutrient},climate,lifecycle,Cell,Species,Universe};
use Species::*;

const VISIT:usize=(climate::DAY_TICKS/8/8) as usize;

/// This observation is deliberately not in world, backup or undo formats.
/// Reopening or rewinding starts a new interval rather than replaying events.
#[derive(Default)]
pub(super) struct ArrivalObservation {
    start:u32,
    counts:[u32;5],
}
impl ArrivalObservation {
    pub(super) fn reset(&mut self,start:u32){*self=Self{start,counts:[0;5]};}
    fn record(&mut self,s:Species){
        let i=match s {Seed=>0,Fungus=>1,TreeSeed=>2,Mite=>3,Predator=>4,_=>return};
        self.counts[i]=self.counts[i].saturating_add(1);
    }
    pub(super) fn export(&self,tick:u32)->Vec<u32>{
        let [seed,fungus,tree,mite,predator]=self.counts;
        vec![self.start,tick,seed,fungus,tree,mite,predator]
    }
}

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
    fertile_wet:u8,
}

fn patch(u:&Universe,x:i32,y:i32,check_fertile:bool)->Patch {
    let mut p=Patch::default();
    for dx in -4i32..=4 {
        if x+dx<0 || x+dx>=u.width {continue;}
        let span=4-dx.abs();
        for b in (y-span).max(0)..=(y+span).min(u.height-1) {
            let pos=u.get_index(x+dx,b);let c=u.cells[pos];
            match c.species {
                Organic if nutrient(c.ra)>0=>p.litter+=1,
                Soil if check_fertile&&c.ra>=2&&c.rb>0&&u.temperatures[pos]>0=>p.fertile_wet+=1,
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
        Organic=>u.cells[i].ra=pack(left,n-1),
        _=>{u.cells[i].rb=pack(left,n-1);u.cells[i].ra-=12;}
    }
    true
}

fn establish(u:&mut Universe,i:usize,roll:u32) {
    let h=u.height as usize;
    let y=i%h;
    if y==0 || u.cells[i-1].species!=Empty || !(5..=37).contains(&u.temperatures[i-1]) {return;}
    let base=u.cells[i].species;
    if !matches!(base,Organic|Soil|Plant|TreeLeaf|TreeStem) || u.temperatures[i]<=0 {return;}
    let ground=matches!(base,Organic|Soil);
    // Keep the historical test-only original profile as an actual comparator.
    // Gameplay always uses generous_ecology(); no new gameplay setting.
    let p=patch(u,(i/h) as i32,y as i32,ground&&roll%4==0&&u.generous_ecology());
    let s=match roll%4 {
        // A sparse bare, fertile and hydrated bed can support a paid
        // independent grass arrival before any plants have made litter.
        // The original litter route, arrival odds, blockers and payment stay.
        0 if ground && (p.litter>=3 || p.fertile_wet>=4) && p.seeds==0 && p.grass<4=>Seed,
        1 if ground && p.litter>=3 && p.fungi<2=>Fungus,
        2 if base==Soil && p.grass>=4 && p.trees==0 && p.stems==0=>TreeSeed,
        3 if p.leaves>=3 && p.stems>0 && p.predators==0=>Predator,
        3 if p.grass>=4 && p.mites<2=>Mite,
        _=>return,
    };
    let site=i-1;
    let x=(i/h) as i32;
    for dx in -1..=1 {
        if x+dx<0 || x+dx>=u.width {continue;}
        for b in y.saturating_sub(2)..=y {
            if matches!(u.cells[u.get_index(x+dx,b as i32)].species,Fire|Lava|Acid) {return;}
        }
    }
    if !pay(u,i,s) && !(base==Plant && y+1<h && matches!(u.cells[i+1].species,Soil|Organic)
        && pay(u,i+1,s)) {return;}
    let (energy,reserve)=match s {
        Seed|TreeSeed=>(25,0),
        Fungus=>(30,1),
        _=>(40,1),
    };
    #[cfg(test)]
    super::lifetime::arrive(u,site,s);
    u.cells[site]=Cell{species:s,ra:energy,rb:reserve,clock:u.generation};
    lifecycle::born(u,site);
    u.colony_arrivals.record(s);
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
    fn actual_natural_arrivals_are_neither_births_nor_restored_individuals(){
        for (slot,s) in [Seed,Fungus,TreeSeed,Mite,Predator].iter().copied().enumerate(){
            let (mut u,i,roll)=bed(s);
            u.restore_simulation_ticks(2416);
            let before=[2416,2416,0,0,0,0,0];
            assert_eq!(u.natural_colony_arrivals(),before);
            u.paint(1,1,1,Seed);
            assert_eq!(u.natural_colony_arrivals(),before);
            u.push_undo();
            let rng=u.simulation_random_state();
            let w=u.ecology_stats()[25..27].to_vec();
            let birth=u.animal_birth_observation();
            let grass=u.grass_seed_birth_observation();
            u.cells[i-1].species=Wall;
            establish(&mut u,i,roll);
            assert_eq!(u.natural_colony_arrivals(),before);
            u.cells[i-1].species=Empty;
            establish(&mut u,i,roll);
            let mut expected=before;expected[2+slot]=1;
            assert_eq!(u.cells[i-1].species,s);
            assert_eq!(u.natural_colony_arrivals(),expected);
            assert_eq!(u.natural_colony_arrivals(),expected);
            assert_eq!(u.simulation_random_state(),rng);
            assert_eq!(&u.ecology_stats()[25..27],w.as_slice());
            assert_eq!(u.animal_birth_observation(),birth);
            assert_eq!(u.grass_seed_birth_observation(),grass);
            assert_ne!(u.undo_edit_checkpoint(),0);
            assert_eq!(u.cells[i-1].species,Empty);
            assert_eq!(u.natural_colony_arrivals(),before);
            assert_ne!(u.redo_edit_checkpoint(),0);
            assert_eq!(u.cells[i-1].species,s);
            assert_eq!(u.natural_colony_arrivals(),before);
            u.restore_simulation_ticks(12345);
            assert_eq!(u.natural_colony_arrivals(),[12345,12345,0,0,0,0,0]);
            u.reset();
            assert_eq!(u.natural_colony_arrivals(),[12345,12345,0,0,0,0,0]);
        }
        println!("ARRIVAL_ORIGINAL_FIVE_NATIVE count_after_real_commit no_paint_or_parent no_fake_restore");
    }
}

#[cfg(test)]
#[test]
fn r357_fertile_seed_arrival_paid_default_boundaries(){
    use super::lifetime::Trial;
    fn fixture(kind:u8,seed:u32)->(Universe,usize){
        let mut u=Universe::new(11,8);u.seed_initial_simulation(seed);u.temperatures.fill(20);
        let i=u.get_index(5,5);
        u.cells[i]=Cell{species:if kind==10{Organic}else{Soil},ra:if kind==10{pack(4,4)}else if kind==7{1}else{4},rb:if kind==10{0}else{4},clock:0};
        let offsets:[i32;4]=[-2,-1,1,2];let count=if kind==1{2}else if matches!(kind,7|10){4}else{3};
        for &dx in offsets.iter().take(count){let j=u.get_index(5+dx,5);u.cells[j]=Cell{species:if kind==8{Organic}else{Soil},ra:if kind==8{pack(3,3)}else{4},rb:if kind==8||kind==2{0}else{4},clock:0};if kind==3{u.temperatures[j]=0;}}
        if kind==4{u.cells[i-1]=Cell{species:Wall,ra:0,rb:0,clock:0};}
        if kind==5{let j=u.get_index(6,4);u.cells[j]=Cell{species:Seed,ra:25,rb:0,clock:0};lifecycle::born(&mut u,j);}
        if kind==6{for dx in offsets{let j=u.get_index(5+dx,3);u.cells[j]=Cell{species:Plant,ra:70,rb:pack(2,1),clock:0};lifecycle::born(&mut u,j);}}
        if kind==9{let j=u.get_index(6,4);u.cells[j]=Cell{species:Fire,ra:100,rb:0,clock:0};}
        if kind==11{u.temperatures[i-1]=4;}
        Trial::start(&mut u,false);(u,i)
    }
    let mut counts=[[0u32;3];2];
    for generous in [false,true]{for seed in 1..=32u32{for kind in 0..12u8{
        let(mut u,i)=fixture(kind,seed);u.test_generous_ecology=generous;let matter=u.ecology_stats()[25..=26].to_vec();let rng=u.simulation_random_state();let donor=u.cells[i];let before=u.cells.clone();let old_birth=u.birth.clone();let before_temp=u.temperatures.clone();let old_trial=u.life_trial.clone();
        let begin=u.natural_colony_arrivals();let grass=u.grass_seed_birth_observation();let animals=u.animal_birth_observation();
        establish(&mut u,i,0);
        assert_eq!(&u.ecology_stats()[25..=26],matter.as_slice());assert_eq!(u.simulation_random_state(),rng);u.life_trial.as_ref().unwrap().audit(&u);
        assert_eq!(u.grass_seed_birth_observation(),grass);assert_eq!(u.animal_birth_observation(),animals);assert_eq!(u.temperatures,before_temp);
        if kind==8||(generous&&matches!(kind,0|10)){
            counts[generous as usize][usize::from(kind==8)]+=1;
            assert_eq!(u.cells[i-1].species,Seed);let got=u.cells[i];
            if donor.species==Soil{assert_eq!(got.ra+1,donor.ra);assert_eq!(got.rb,donor.rb);}else{assert_eq!(nutrient(got.ra)+1,nutrient(donor.ra));assert_eq!(water(got.ra),water(donor.ra));assert_eq!(got.rb,donor.rb);}
            assert_eq!(u.cells[i-1].rb,0);let t=u.life_trial.as_ref().unwrap();let id=t.positions[i-1].unwrap();assert_eq!(t.records[id].parent,None);assert_eq!(t.surviving_founders(Seed),0);
            let mut wanted=begin;wanted[2]+=1;assert_eq!(u.natural_colony_arrivals(),wanted);
            for (j,c) in before.iter().enumerate(){if j!=i&&j!=i-1{assert_eq!(u.cells[j],*c);assert_eq!(u.birth[j],old_birth[j]);}}
        }else{counts[generous as usize][2]+=1;assert_eq!(u.cells,before);assert_eq!(u.birth,old_birth);assert_eq!(u.life_trial,old_trial);assert_eq!(u.natural_colony_arrivals(),begin);}
    }}}
    assert_eq!(counts,[[0,32,352],[64,32,288]]);
    println!("R358B_PAID_CURRENT_FERTILE_ARRIVAL fixtures_per_profile=384 old_fertile=0 old_litter=32 old_neutral=352 current_fertile=64 current_litter=32 current_neutral=288 structural_mineral_no_birth_no_rng=true");
}
