//! Bounded counts of committed grass seed events, not a census.
use super::climate;
pub(super) type GrassGerminationObservation = GrassObservation<28>;
pub(super) type GrassSeedBirthObservation = GrassObservation<56>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GrassObservation<const DAYS:usize> {
    since: u32,
    rows: [Option<(u32, [u32; 2])>; DAYS],
}

impl<const DAYS:usize> Default for GrassObservation<DAYS> {
    fn default()->Self{Self{since:0,rows:[None;DAYS]}}
}

impl<const DAYS:usize> GrassObservation<DAYS> {
    pub(super) fn reset(&mut self, ticks:u32) {
        *self=Self{since:ticks,..Self::default()};
    }
    pub(super) fn record(&mut self, ticks:u32, second_route:bool){
        if ticks<self.since{self.reset(ticks);}
        let day=climate::calendar_day(ticks) as u32;
        let row=&mut self.rows[day as usize%DAYS];
        if row.as_ref().map(|r|r.0)!=Some(day){*row=Some((day,[0;2]));}
        if let Some((_,counts))=row{
            let index=usize::from(second_route);
            counts[index]=counts[index].saturating_add(1);
        }
    }
    // [first observed tick, day, first route, second route, ...].
    pub(super) fn export(&self,ticks:u32)->Vec<u32>{
        let since=self.since.min(ticks);
        let last=climate::calendar_day(ticks) as u32;
        let first=(climate::calendar_day(since) as u32).max(last.saturating_sub(DAYS as u32-1));
        let mut out=Vec::with_capacity(1+3*(last-first+1) as usize);
        out.push(since);
        for day in first..=last{
            let counts=self.rows[day as usize%DAYS].filter(|r|r.0==day).map_or([0;2],|r|r.1);
            out.extend([day,counts[0],counts[1]]);
        }
        out
    }
    pub(super) fn decode(input:&[u32],ticks:u32)->Option<Self>{
        let since=*input.first()?;
        if since>ticks{return None;}
        let last=climate::calendar_day(ticks) as u32;
        let first=(climate::calendar_day(since) as u32).max(last.saturating_sub(DAYS as u32-1));
        if input.len()!=1+3*(last-first+1) as usize{return None;}
        let mut next=Self{since,..Self::default()};
        for (day,row) in (first..=last).zip(input[1..].chunks_exact(3)){
            if row[0]!=day{return None;}
            next.rows[day as usize%DAYS]=Some((day,[row[1],row[2]]));
        }
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grass_germination_checkpoint_days_and_undo_are_exact(){
        let d=climate::DAY_TICKS;
        let mut u=super::super::Universe::new(4,4);
        u.restore_simulation_ticks(d/2-1);
        u.grass_observation.record(d/2-1,false);
        let first=u.grass_germination_observation();
        assert_eq!(first,vec![d/2-1,0,1,0]);
        u.push_undo();
        u.simulation_ticks=d/2;
        u.grass_observation.record(d/2,true);
        let second=u.grass_germination_observation();
        assert_eq!(second,vec![d/2-1,0,1,0,1,0,1]);
        assert!(!u.restore_grass_germination_observation(vec![d/2,2,0,8]));
        assert_eq!(u.grass_germination_observation(),second);
        assert_ne!(u.undo_edit_checkpoint(),0);
        assert_eq!(u.grass_germination_observation(),first);
        assert_ne!(u.redo_edit_checkpoint(),0);
        assert_eq!(u.grass_germination_observation(),second);
        let mut v=super::super::Universe::new(4,4);
        v.restore_simulation_ticks(d/2);
        assert_eq!(v.grass_germination_observation(),vec![d/2,1,0,0]);
        assert!(v.restore_grass_germination_observation(second.clone()));
        assert_eq!(v.grass_germination_observation(),second);
        let expired=u.grass_observation.export(30*d);
        assert_eq!(expired.len(),1+3*28);
        assert!(expired[1..].chunks_exact(3).all(|v|v[1..]==[0,0]));
    }
    #[test]
    fn grass_seed_births_observe_56_days_without_rebuilding_old_history() {
        let d=climate::DAY_TICKS;
        let mut u=super::super::Universe::new(4,4);
        u.restore_simulation_ticks(d/2-1);
        let zero=vec![d/2-1,0,0,0];
        assert_eq!(u.grass_seed_birth_observation(),zero);
        u.push_undo();
        u.grass_seed_birth_observation.record(d/2-1,false);
        u.simulation_ticks=d/2;
        u.grass_seed_birth_observation.record(d/2,true);
        let captured=vec![d/2-1,0,1,0,1,0,1];
        assert_eq!(u.grass_seed_birth_observation(),captured);
        assert_ne!(u.undo_edit_checkpoint(),0);
        assert_eq!(u.grass_seed_birth_observation(),zero);
        assert_ne!(u.redo_edit_checkpoint(),0);
        assert_eq!(u.grass_seed_birth_observation(),captured);
        assert!(!u.restore_grass_seed_birth_observation(vec![0,0,1,0]));
        assert_eq!(u.grass_seed_birth_observation(),captured);
        let at_35=u.grass_seed_birth_observation.export(35*d);
        assert_eq!(&at_35[..7],&captured[..]);
        let aged=u.grass_seed_birth_observation.export(56*d);
        assert_eq!(aged.len(),1+3*56);
        assert_eq!(aged[1],1);
        assert_eq!(aged[3],1);
        let expired=u.grass_seed_birth_observation.export(57*d);
        assert_eq!(expired[1],2);
        assert!(expired[1..].chunks_exact(3).all(|v|v[1..]==[0,0]));
        let mut v=super::super::Universe::new(4,4);
        v.restore_simulation_ticks(d/2);
        assert!(v.restore_grass_seed_birth_observation(captured.clone()));
        assert_eq!(v.grass_seed_birth_observation(),captured);
        assert_eq!(v.grass_germination_observation(),vec![d/2,1,0,0]);
    }
}
