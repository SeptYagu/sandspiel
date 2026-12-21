//! Opt-in gross observation of selected real water transitions.
//! Never serialized or consulted by the simulation rules.
#[derive(Copy, Clone)]
pub(super) enum Event {
    AboveIn, SideIn, CoverIn, SeepOut, SurfaceVapor, FallingVapor, SoilVapor,
}

#[derive(Default)]
pub(super) struct Observation {
    segment: Option<(u32, [u32; 7])>,
}

impl Observation {
    pub(super) fn start(&mut self, tick: u32) { self.segment = Some((tick, [0; 7])); }
    pub(super) fn stop(&mut self) { self.segment = None; }
    #[inline]
    pub(super) fn active(&self) -> bool { self.segment.is_some() }
    #[inline]
    pub(super) fn record(&mut self, event: Event) {
        if let Some((_, bins)) = &mut self.segment {
            let bin = &mut bins[event as usize];
            *bin = bin.saturating_add(1);
        }
    }
    pub(super) fn export(&self, tick: u32) -> Vec<u32> {
        let Some((start, bins)) = self.segment else { return Vec::new(); };
        if tick < start { return Vec::new(); }
        let mut out = Vec::with_capacity(9);
        out.extend([start, tick]);
        out.extend(bins);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::{SandApi, Species::*, Universe, climate, porosity, soil};
    use super::super::scenarios::Scenario;

    fn physical_equal(a:&Universe,b:&Universe) {
        assert_eq!(a.cells,b.cells);
        assert_eq!(a.temperatures,b.temperatures);
        assert_eq!(a.birth,b.birth);
        assert_eq!(a.winds,b.winds);
        assert_eq!(a.burns,b.burns);
        assert_eq!(a.ecology_stats(),b.ecology_stats());
        assert_eq!(a.ecology_water_ledger(),b.ecology_water_ledger());
        assert_eq!(a.weather_summary(),b.weather_summary());
        assert_eq!(a.simulation_ticks,b.simulation_ticks);
        assert_eq!(a.simulation_random_state(),b.simulation_random_state());
        assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
        assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint());
        assert_eq!(a.natural_colony_arrivals(),b.natural_colony_arrivals());
    }

    fn fixture(case:usize)->(Scenario,usize){
        let mut s=Scenario::new(7,8);
        s.u.seed_initial_simulation(5519);
        let y=4; let p=s.idx(3,y);
        match case {
            0=>{s.set(3,3,Water);s.set_with(3,y,Soil,4,2);}
            1=>{s.set(2,y,Water);s.set_with(3,y,Soil,4,2);}
            2=>{s.set(3,1,Water);s.set(3,2,Organic);s.set(3,3,Organic);s.set_with(3,y,Soil,4,2);}
            3=>{s.set_with(3,y,Soil,4,6);}
            4|5|7=>{
                s.set(3,y,Water);s.u.temperatures[p]=78;
                if case!=5{s.set(3,y+1,Stone);}
                if case==7{s.set(3,y-1,Wall);}
            }
            6=>{s.set_with(3,y,Soil,4,2);s.u.temperatures[p]=78;}
            8=>{s.set(3,3,Water);s.set_with(3,y,Soil,4,6);}
            9=>{s.set(3,3,Water);s.set_with(3,y,Soil,4,2);s.u.temperatures[p]=0;}
            _=>unreachable!(),
        }
        if case==8 {s.set_with(3,5,Soil,4,6);s.set(2,4,Stone);s.set(4,4,Stone);}
        (s,p)
    }

    #[test]
    fn water_flow_observation_counts_only_actual_commits() {
        for case in 0..10 {
            let (mut a,p)=fixture(case);
            let (mut b,q)=fixture(case);
            assert_eq!(p,q);
            let before=a.u.ecology_stats();
            assert!(a.u.water_flow_observation().is_empty());
            a.u.start_water_flow_observation();
            assert_eq!(a.u.water_flow_observation(),vec![0;9]);
            if case==2 {
                let j=a.idx(3,1);
                for waited in 0..2 {
                    for w in [&mut a,&mut b] {
                        let c=w.u.cells[j];
                        assert!(porosity::flow(&mut SandApi{x:3,y:1,universe:&mut w.u},c,0,1,false));
                    }
                    physical_equal(&a.u,&b.u);
                    if waited==0 {
                        assert_eq!(a.u.cells[j].species,Water);
                        assert_eq!(a.u.water_flow_observation(),vec![0;9]);
                    } else { assert_eq!(a.u.cells[j].species,Empty); }
                }
            } else if matches!(case,0|1|3|8|9) {
                soil::step_rows(&mut a.u,4..5);
                soil::step_rows(&mut b.u,4..5);
            } else {
                for _ in 0..2048 {
                    climate::step(&mut a.u);
                    climate::step(&mut b.u);
                    physical_equal(&a.u,&b.u);
                    if a.u.ecology_stats()[Steam as usize]>0 {break;}
                }
            }
            physical_equal(&a.u,&b.u);
            assert_eq!(&before[25..27],&a.u.ecology_stats()[25..27]);
            let mut expected=vec![0;9];
            if case<7 {expected[case+2]=1;}
            assert_eq!(a.u.water_flow_observation(),expected,"case {case}");
            assert!(b.u.water_flow_observation().is_empty());
            if case<=2 {assert_eq!(a.u.cells[p].rb,3);}
            if case==3 { assert_eq!(a.u.cells[p].rb,5);assert_eq!(a.u.cells[p+1].species,Water);}
            if case==6 { assert_eq!(a.u.cells[p].rb,1);assert_eq!(a.u.cells[p-1].species,Steam);}
            a.u.start_water_flow_observation();
            assert_eq!(a.u.water_flow_observation(),vec![0;9]);
            a.u.restore_simulation_ticks(900);
            assert!(a.u.water_flow_observation().is_empty());
            a.u.start_water_flow_observation();
            assert_eq!(a.u.water_flow_observation(),vec![900,900,0,0,0,0,0,0,0]);
            a.u.reset();
            assert!(a.u.water_flow_observation().is_empty());
            println!("WATER_FLOW_NATIVE case={case} bins={:?} exact_state_and_budget=true", &expected[2..]);
        }
    }
}
