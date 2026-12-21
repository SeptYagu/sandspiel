//! Optional sectional read only. Do not invoke from a simulation tick.
use super::{lifecycle::{self,Stage},Species,Universe};

pub(super) fn count(u:&Universe)->[u32;5] {
    let mut ages=[0;5];
    for (i,c) in u.cells.iter().enumerate() {
        if c.species!=Species::Plant {continue;}
        let slot=if u.birth[i]==0 {4} else {
            match lifecycle::stage_at(u,i) {
                Stage::Young=>0,Stage::Mature=>1,Stage::Old=>2,Stage::Expired=>3,
            }
        };
        ages[slot]+=1;
    }
    ages
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell,Species::{Empty,Plant,Seed,Soil,TreeLeaf}};

    #[test]
    fn grass_stage_census_shared_clock_without_writes(){
        let now=41*crate::climate::DAY_TICKS+4*lifecycle::TICKS_PER_PHASE;
        let mut u=Universe::new(6,5);
        u.seed_initial_simulation(184092);
        u.restore_simulation_ticks(now);
        let stamp=lifecycle::stamp(now);
        assert_eq!(stamp,333);
        let born=[stamp,stamp-3,stamp-4,stamp-40,stamp-230,stamp-300,0];
        let expected=[2,2,1,1,1];
        for (i,&birth) in born.iter().enumerate() {
            u.cells[i+1]=Cell{species:Plant,ra:60,rb:17,clock:0};
            u.birth[i+1]=birth;
        }
        for (d,&species) in [Seed,TreeLeaf,Soil,Empty].iter().enumerate() {
            u.cells[d+10]=Cell{species,ra:0,rb:0,clock:0};
            u.birth[d+10]=stamp;
        }
        let before=(u.cells.clone(),u.birth.clone(),u.temperatures.clone(),u.simulation_random_state(),
                    u.weather_checkpoint(),u.shared_bed_checkpoint(),u.grass_seed_birth_observation(),u.simulation_ticks());
        assert_eq!(u.ecology_grass_stages(),expected.to_vec());
        assert_eq!(u.ecology_grass_stages(),expected.to_vec());
        assert_eq!(u.ecology_stats()[Plant as usize],7);
        assert_eq!(u.life_stage_at(0,4),vec![40,1]);
        assert_eq!((u.cells.clone(),u.birth.clone(),u.temperatures.clone(),u.simulation_random_state(),
                    u.weather_checkpoint(),u.shared_bed_checkpoint(),u.grass_seed_birth_observation(),u.simulation_ticks()),before);
        let mut wrap=Universe::new(3,3);
        wrap.restore_simulation_ticks(u16::MAX as u32*lifecycle::TICKS_PER_PHASE + 2*lifecycle::TICKS_PER_PHASE);
        let edge=lifecycle::stamp(wrap.simulation_ticks());
        assert_eq!(edge,3);
        for (i,&birth) in [edge,65534,65305,65238,0].iter().enumerate(){
            wrap.cells[i]=Cell{species:Plant,ra:55,rb:17,clock:0};wrap.birth[i]=birth;
        }
        assert_eq!(count(&wrap),[1,1,1,1,1]);
        println!("GRASS_STAGE_NATIVE 2,2,1,1,1 total=7, wrap=1,1,1,1,1 untouched");
    }
}
