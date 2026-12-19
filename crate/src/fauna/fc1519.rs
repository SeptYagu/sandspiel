//! Bounded native experiment ledger. No effect on simulation state or RNG.
use super::*;
use std::cell::{Cell as Flag,RefCell};
use std::collections::BTreeMap;
std::thread_local! {
    static ACTIVE:Flag<bool>=Flag::new(true);
    static OBSERVE:Flag<bool>=Flag::new(false);
    static EVENTS:RefCell<BTreeMap<usize,(u64,u32,u32)>>=RefCell::new(BTreeMap::new());
}
pub(crate) fn enabled()->bool {ACTIVE.with(|v|v.get())}
pub(crate) fn set(v:bool){ACTIVE.with(|a|a.set(v));OBSERVE.with(|a|a.set(true));EVENTS.with(|e|e.borrow_mut().clear());}
pub(crate) fn events()->BTreeMap<usize,(u64,u32,u32)> {EVENTS.with(|e|e.borrow().clone())}
type Before=(usize,Cell,u16,i16,Cell,u16,i16,Option<usize>);
pub(super) fn before(u:&Universe,i:usize,k:usize,j:usize,d0:i32,d1:i32)->Option<Before>{
    if !OBSERVE.with(|a|a.get()){return None}
    let t=u.life_trial.as_ref().unwrap();
    assert!(t.positions[j].is_none() && u.cells[j].species==Species::Empty && d1>d0);
    assert_eq!(u.cells[k].species,Species::Plant);
    Some((t.positions[i].unwrap(),u.cells[i],u.birth[i],u.temperatures[i],u.cells[k],u.birth[k],u.temperatures[k],t.positions[k]))
}
pub(super) fn after(u:&Universe,i:usize,k:usize,j:usize,d0:i32,d1:i32,s:Option<Before>){
    if let Some((id,a,age,temp,plant,p_age,p_temp,p_id))=s{
        let t=u.life_trial.as_ref().unwrap();
        assert!(u.cells[i].species==Species::Empty && t.positions[i].is_none() && t.positions[j]==Some(id));
        assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb,u.birth[j],u.temperatures[j]),(a.species,a.ra,a.rb,age,temp));
        assert_eq!((u.cells[k],u.birth[k],u.temperatures[k],t.positions[k]),(plant,p_age,p_temp,p_id));
        EVENTS.with(|e|{let mut m=e.borrow_mut();let entry=m.entry(id).or_insert((0,u.simulation_ticks,u.simulation_ticks));
            if entry.0==0 && m_id_is_founder(t,id) {println!("FC-ESC id={} tick={} from={} via={} to={} d0={} d1={}",id,u.simulation_ticks,i,k,j,d0,d1);}
            entry.0+=1;entry.2=u.simulation_ticks;});
    }
}
fn m_id_is_founder(t:&crate::lifetime::Trial,id:usize)->bool{t.records[id].parent.is_none()}
