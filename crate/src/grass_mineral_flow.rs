//! Selected real grass mineral allocations only; no effect on physics or saves.
#[derive(Clone, Copy)]
pub(super) enum Event { SoilToReserve, ReserveToTissue, CoverToTissue, ReserveToSeed }

struct Segment { start: u32, end: Option<u32>, counts: [u32; 4] }

#[derive(Default)]
pub(super) struct Observation(Option<Segment>);

impl Observation {
    pub(super) fn start(&mut self, tick: u32) {
        self.0 = Some(Segment { start: tick, end: None, counts: [0; 4] });
    }
    pub(super) fn stop(&mut self, tick: u32) {
        if let Some(segment) = &mut self.0 {
            if tick >= segment.start && segment.end.is_none() { segment.end = Some(tick); }
        }
    }
    pub(super) fn clear(&mut self) { self.0 = None; }
    #[inline]
    pub(super) fn record(&mut self, event: Event) {
        if let Some(Segment { end: None, counts, .. }) = &mut self.0 {
            let count = &mut counts[event as usize];
            *count = count.saturating_add(1);
        }
    }
    pub(super) fn export(&self, tick: u32) -> Vec<u32> {
        let Some(segment) = &self.0 else { return Vec::new(); };
        let end = segment.end.unwrap_or(tick);
        if end < segment.start || end > tick { return Vec::new(); }
        let mut result = Vec::with_capacity(7);
        result.extend([segment.start, end, u32::from(segment.end.is_none())]);
        result.extend(segment.counts);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::super::{botany, lifecycle, scenarios::Scenario, sprout, Species::*, Universe};
    use super::super::botany::pack;

    fn physical_equal(a:&Universe,b:&Universe) {
        assert_eq!(a.cells,b.cells);
        assert_eq!(a.temperatures,b.temperatures);
        assert_eq!(a.birth,b.birth);
        assert_eq!(a.winds,b.winds);
        assert_eq!(a.burns,b.burns);
        assert_eq!(a.simulation_ticks,b.simulation_ticks);
        assert_eq!(a.simulation_random_state(),b.simulation_random_state());
        assert_eq!(a.ecology_stats(),b.ecology_stats());
        assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
        assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint());
        assert_eq!(a.grass_seed_birth_observation(),b.grass_seed_birth_observation());
        assert_eq!(a.water_flow_observation(),b.water_flow_observation());
    }

    // Each expected bin has an actual commit fixture, rather than direct calls to record().
    fn fixture(case:usize, rng:u32)->Scenario {
        let mut s=Scenario::new(7,8);
        s.u.seed_initial_simulation(rng);
        if matches!(case,1|3|4) {s.u.restore_simulation_ticks(if case==4 {9672}else{9600});}
        let i=s.idx(3,4);
        let born=lifecycle::stamp(0);
        match case {
            0|6=>{
                s.set_with(3,4,Plant,62,pack(1,0));
                s.set_with(3,5,Soil,4,4);
                if case==6 {let j=s.idx(3,5);s.u.temperatures[j]=0;}
            }
            1|3=>{
                let plant_energy=if case==1 {70}else{90};
                s.set_with(3,4,Plant,plant_energy,pack(0,1));
                s.set_with(3,5,Soil,0,0);
                s.u.birth[i]=born;
            }
            2|5=>{
                s.set_with(3,4,if case==2 {Plant}else{TreeStem},55,pack(0,0));
                s.set_with(3,3,Soil,2,2);
            }
            4=>{
                s.set_with(3,4,Plant,90,pack(1,0));
                s.set_with(3,5,Plant,85,pack(1,0));
                s.set_with(3,6,Soil,5,3);
                s.u.birth[i]=born;
            }
            7=>{
                s.set_with(3,4,Plant,55,pack(1,1));
                s.set(3,3,Water);
            }
            _=>unreachable!()
        }
        s
    }

    fn apply(s:&mut Scenario,case:usize) {
        let p=s.idx(3,4);
        match case {
            0|6=>botany::transport_at(&mut s.u,&[p]),
            1|3|4=>botany::step_cell(&mut s.u,3,4,100),
            2|5|7=>{
                let mut w=botany::water(s.u.cells[p].rb);
                let mut n=botany::nutrient(s.u.cells[p].rb);
                let mut e=s.u.cells[p].ra;
                assert!(sprout::extend(&mut s.u,p,4,&mut w,&mut n,&mut e));
                s.u.cells[p].rb=pack(w,n);s.u.cells[p].ra=e;
            }
            _=>unreachable!()
        }
    }

    fn ordinary_seed_for(case:usize)->u32 {
        if !matches!(case,1|3) {return 7123;}
        (1..=64u32).find(|&seed|{
            let mut s=fixture(case,seed);
            apply(&mut s,case);
            let i=s.idx(3,3);
            s.u.cells[i].species==if case==1 {Plant}else{Seed}
        }).expect("No actual ordinary branch in fixed bounded stock set")
    }

    #[test]
    fn grass_mineral_flow_counts_real_transfers_without_changing_world() {
        for case in 0..8 {
            let seed=ordinary_seed_for(case);
            let (mut off,mut on)=(fixture(case,seed),fixture(case,seed));
            let i=on.idx(3,4);let bed=on.idx(3,5);
            let before=off.u.ecology_stats();
            let tick=on.u.simulation_ticks;
            assert!(off.u.grass_mineral_flow_observation().is_empty());
            on.u.start_grass_mineral_flow_observation();
            assert_eq!(on.u.grass_mineral_flow_observation(),vec![tick,tick,1,0,0,0,0]);
            physical_equal(&off.u,&on.u);
            apply(&mut off,case);
            apply(&mut on,case);
            physical_equal(&off.u,&on.u);
            assert_eq!(on.u.ecology_stats()[25..=26],before[25..=26]);
            let expected=match case {
                0=>{
                    assert_eq!(on.u.cells[bed].ra,3);
                    assert_eq!(botany::nutrient(on.u.cells[i].rb),1);
                    [1,0,0,0]
                }
                1|7=>{
                    assert_eq!(on.u.cells[i-1].species,Plant);
                    assert_eq!(botany::nutrient(on.u.cells[i].rb),0);
                    [0,1,0,0]
                }
                2=>{
                    assert_eq!(on.u.cells[i-1].species,Plant);
                    assert_eq!(botany::nutrient(on.u.cells[i-1].rb),1);
                    [0,0,1,0]
                }
                3=>{
                    assert_eq!(on.u.cells[i-1].species,Seed);
                    assert_eq!(botany::nutrient(on.u.cells[i].rb),0);
                    [0,0,0,1]
                }
                4=>{
                    assert_eq!(on.u.cells[i].species,Seed);
                    assert_eq!(on.u.cells[i-1].species,Empty);
                    [0,0,0,0]
                }
                5=>{
                    assert_eq!(on.u.cells[i-1].species,TreeStem);
                    [0,0,0,0]
                }
                6=>{
                    assert_eq!(on.u.cells[bed].ra,4);
                    [0,0,0,0]
                }
                _=>unreachable!()
            };
            let mut receipt=vec![tick,tick,1];
            receipt.extend(expected);
            assert_eq!(on.u.grass_mineral_flow_observation(),receipt);
            println!("GRASS_MINERAL_NATIVE case={case} rng={seed} counts={expected:?}");
        }
    }

    #[test]
    fn grass_mineral_flow_freezes_and_is_discarded_on_restore() {
        let mut s=fixture(0,7123);
        let t=s.u.simulation_ticks;
        s.u.push_undo();
        s.u.start_grass_mineral_flow_observation();
        apply(&mut s,0);
        s.u.stop_grass_mineral_flow_observation();
        let frozen=vec![t,t,0,1,0,0,0];
        assert_eq!(s.u.grass_mineral_flow_observation(),frozen);
        let bed=s.idx(3,5);
        s.u.simulation_ticks+=8;
        apply(&mut s,0);
        assert_eq!(s.u.cells[bed].ra,2,"a second real nutrient transfer happened");
        assert_eq!(s.u.grass_mineral_flow_observation(),frozen);
        s.u.start_grass_mineral_flow_observation();
        assert_eq!(s.u.grass_mineral_flow_observation(),vec![t+8,t+8,1,0,0,0,0]);
        assert_ne!(s.u.undo_edit_checkpoint(),0);
        assert!(s.u.grass_mineral_flow_observation().is_empty());
        s.u.start_grass_mineral_flow_observation();
        assert_ne!(s.u.redo_edit_checkpoint(),0);
        assert!(s.u.grass_mineral_flow_observation().is_empty());
        s.u.start_grass_mineral_flow_observation();
        s.u.reset();
        assert!(s.u.grass_mineral_flow_observation().is_empty());
        s.u.start_grass_mineral_flow_observation();
        s.u.restore_simulation_ticks(t+64);
        assert!(s.u.grass_mineral_flow_observation().is_empty());
        println!("GRASS_MINERAL_NATIVE freeze_restore_no_state_write");
    }
}
