//! Lifecycle time is measured against the simulated calendar, not rendering FPS.
//! A birth stamp is independent of stored resources, energy and update marks.
use super::{Species,Universe};

// Keep the cause at the actual branch, including when a plant loses its
// last functioning organ. Only the test build retains per-individual events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test,derive(serde::Serialize,serde::Deserialize))]
pub enum Outcome {
    Expired, Exhausted, Detached, Hazard, Temperature, LeafFall,
    Eaten,
    #[cfg(test)] Overwritten,
    #[cfg(any(test,feature="physical-quarter-bank-runtime"))] Germinated,
    #[cfg(test)] SeedSet,
}

pub const TICKS_PER_PHASE:u32=super::climate::DAY_TICKS/8;
const STAMP_PERIOD:u32=u16::MAX as u32;
#[derive(Clone,Copy)]
struct Profile { mature:u16, senescent:u16, limit:u16, variation:u16 }
fn profile(s:Species)->Option<Profile> {
    // First-pass calibration for existing one-cell organisms. Values are
    // eighths of a day. Future woody plants need a separately calibrated profile.
    let (mature,senescent,limit,variation)=match s {
        Species::Mite=>(2,32,48,16),
        Species::Predator=>(4,64,96,32),
        Species::Seed=>(0,320,640,160),
        Species::Plant=>(4,192,256,32),
        Species::Fungus=>(2,12,24,8),
        Species::TreeSeed=>(0,960,1440,320),
        Species::TreeRoot|Species::TreeStem|Species::TreeLeaf=>(48,2400,3200,640),
        _=>return None,
    };
    Some(Profile{mature,senescent,limit,variation})
}
pub fn stamp(ticks:u32)->u16 {((ticks/TICKS_PER_PHASE)%STAMP_PERIOD+1) as u16}
pub fn age(ticks:u32,birth:u16)->u16 {
    if birth==0 {0}
    else {((stamp(ticks) as u32+STAMP_PERIOD-birth as u32)%STAMP_PERIOD) as u16}
}
pub fn born(u:&mut Universe,i:usize) {
    #[cfg(feature="physical-plant-operation-links")] u.plant_links.invalidate(i);
    u.birth[i]=stamp(u.simulation_ticks);
}
pub fn clear(u:&mut Universe,i:usize) {
    #[cfg(feature="physical-plant-operation-links")] u.plant_links.invalidate(i);
    u.birth[i]=0;
}
pub fn ensure(u:&mut Universe,i:usize) {
    if u.birth[i]==0 {born(u,i);}
}
#[repr(u8)]
pub enum Stage {Young, Mature, Old, Expired}
fn variation(birth:u16,p:Profile)->u16 {
    ((birth as u32).wrapping_mul(0x97f4_a7c1) >> 16) as u16 % p.variation
}
#[cfg(test)]
pub fn assigned_limit_ticks(species:Species, tick:u32)->u32 {
    let p=profile(species).unwrap();
    (p.limit+variation(stamp(tick),p)) as u32*TICKS_PER_PHASE-tick%TICKS_PER_PHASE
}

pub fn stage(s:Species,ticks:u32,birth:u16)->Stage {
    let Some(p)=profile(s) else {return Stage::Mature;};
    let time=age(ticks,birth);
    // Cohort-specific variation survives movement and restore; don't read
    // the current coordinates or consume random draws on every age check.
    let jitter=variation(birth,p);
    if time>=p.limit+jitter {Stage::Expired}
    else if time>=p.senescent+jitter {Stage::Old}
    else if time>=p.mature {Stage::Mature}
    else {Stage::Young}
}

// Production has no bypass flag or extra per-cell storage. Test universes
// may suppress expiry, but still pay the full cost of being old.
pub fn stage_at(u: &Universe, i: usize) -> Stage {
    let value = stage(u.cells[i].species, u.simulation_ticks, u.birth[i]);
    #[cfg(test)]
    if u.life_trial.as_ref().map_or(false, |t| t.no_expiry) && matches!(value, Stage::Expired) {
        return Stage::Old;
    }
    value
}

#[cfg(test)]
pub fn design_mean_ticks(s: Species) -> u64 {
    let p = profile(s).expect("no lifetime for species");
    (2 * p.limit as u64 + p.variation as u64 - 1) * TICKS_PER_PHASE as u64 / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn falling_seeds_carry_their_birth_stamp_and_undo_restores_it(){
        use super::super::SandApi;
        let mut u=Universe::new(3,4);
        u.paint(1,1,1,Species::Seed);
        u.restore_simulation_ticks(7*TICKS_PER_PHASE);
        let initial=u.get_index(1,1);
        let dest=u.get_index(1,2);
        assert_eq!(age(u.simulation_ticks,u.birth[initial]),7);
        let seed=u.cells[initial];
        SandApi{x:1,y:1,universe:&mut u}.move_to(0,1,seed,false);
        assert_eq!(u.birth[initial],0);
        assert_eq!(age(u.simulation_ticks,u.birth[dest]),7);
        u.push_undo();
        u.reset();
        assert!(u.birth.iter().all(|&b|b==0));
        assert!(u.pop_undo());
        assert_eq!(age(u.simulation_ticks,u.birth[dest]),7);
        assert_eq!(u.cells[dest].species,Species::Seed);
    }
    #[test]
    fn life_clock_wrap_does_not_make_an_older_animal_young(){
        let before=(STAMP_PERIOD-1)*TICKS_PER_PHASE;
        let birth=stamp(before);
        assert_eq!(age(before,birth),0);
        assert_eq!(age(before+2*TICKS_PER_PHASE,birth),2);
        assert!(matches!(stage(Species::Mite,before,birth),Stage::Young));
        assert!(matches!(stage(Species::Mite,before+2*TICKS_PER_PHASE,birth),Stage::Mature));
        assert!(matches!(stage(Species::Mite,before+64*TICKS_PER_PHASE,birth),Stage::Expired));
    }
}

// Established plants and sheltered animals spend four reserves per
// cold day (1200 ecology passes), or five when old. Seedlings keep
// their own costs.
pub(super) fn dormant_cost(stage:&Stage,phase:u32)->u8 {
    let daily=if matches!(stage,Stage::Old) {5} else {4};
    u8::from(phase%(super::climate::DAY_TICKS/8/daily)==0)
}

pub fn tracks_life(s:Species)->bool {profile(s).is_some()}
pub fn on_change(u:&mut Universe,i:usize,s:Species) {
    #[cfg(test)]
    if let Some(trial)=&mut u.life_trial {
        trial.replace(i,u.cells[i],u.temperatures[i],s,u.simulation_ticks);
    }
    if tracks_life(s) {born(u,i);} else {clear(u,i);}
}
