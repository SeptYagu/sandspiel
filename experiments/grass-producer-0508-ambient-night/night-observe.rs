// Native-only birth/fate/physiology witness; shipping behavior does not inspect it.
use super::*;
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Saved {debits:u32, zero:u32, last:u32,pending_zero:Option<u32>,rooted_wake:Option<u32>,paid_zero_wake:Option<(u32,u32)>}
#[derive(Default)]
struct Trace {kept:BTreeMap<(usize,usize),Saved>}
thread_local! {static TRACE:RefCell<Option<Trace>>=RefCell::new(None);}

pub(super) fn begin(){TRACE.with(|t|*t.borrow_mut()=Some(Trace::default()));}
fn cohort(t:&Trial,id:usize)->Option<u8> {
    let r=&t.records[id];
    if r.species!=Plant||r.arrival{return None;}
    let Some(seed)=r.parent else {return Some(0);};
    let seed=&t.records[seed];
    if seed.species!=Seed||seed.arrival||seed.finish!=Some((r.birth,Outcome::Germinated)){return None;}
    let p=&t.records[seed.parent?];
    (p.species==Plant&&!p.arrival&&p.parent.is_none()).then_some(1)
}
pub(crate) fn kept(u:&Universe,i:usize) {
    TRACE.with(|tr|{
        let mut tr=tr.borrow_mut();let Some(tr)=tr.as_mut()else{return;};
        let Some(t)=u.life_trial.as_ref()else{return;};
        let Some(id)=t.positions[i]else{return;};
        if cohort(t,id).is_none(){return;}
        let q=tr.kept.entry((id,i)).or_default();
        q.debits+=1;q.last=u.simulation_ticks;
        if u.cells[i].ra==1 {
            // The already-due debit would make this exact cell zero now in the
            // matched instantaneous state. Other tissue may still survive.
            q.zero+=1;
            if t.records[id].parts[0]==1 {q.pending_zero=Some(u.simulation_ticks);}
        }
    });
}
pub(crate) fn wake(u:&Universe,i:usize,before:(u8,u8),after:(u8,u8)) {
    TRACE.with(|tr|{
        let mut tr=tr.borrow_mut();let Some(tr)=tr.as_mut()else{return;};
        let Some(t)=u.life_trial.as_ref()else{return;};
        let Some(id)=t.positions[i]else{return;};
        let Some(q)=tr.kept.get_mut(&(id,i))else{return;};
        if after.1<=before.1||u.simulation_ticks<=q.last||u.simulation_ticks-q.last>DAY_TICKS{return;}
        let h=u.height as usize;let x=i/h;let y=i%h;
        let rooted=[(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
            (x+1<u.width as usize).then(||i+h)].iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)&&u.temperatures[j]>0);
        if !rooted{return;}
        q.rooted_wake.get_or_insert(u.simulation_ticks);
        if let Some(old)=q.pending_zero {
            if before.0>after.0&&u.simulation_ticks-old<=DAY_TICKS {
                assert_eq!(before.0-after.0,1);
                q.paid_zero_wake.get_or_insert((old,u.simulation_ticks));
            }
        }
    });
}
pub(super) fn emit(u:&Universe) {
    TRACE.with(|tr|{
        let mut tr=tr.borrow_mut();let Some(tr)=tr.take()else{return;};
        let t=u.life_trial.as_ref().unwrap();
        let (mut events,mut avoided,mut touched,mut wakes,mut paid)=(0u64,0u64,
            [BTreeSet::new(),BTreeSet::new()],[BTreeSet::new(),BTreeSet::new()],[BTreeSet::new(),BTreeSet::new()]);
        for ((id,pos),q) in tr.kept {
            let group=cohort(t,id).unwrap() as usize;
            events+=u64::from(q.debits);avoided+=u64::from(q.zero);
            touched[group].insert(id);
            if q.rooted_wake.is_some(){wakes[group].insert(id);}
            if let Some((old,tick))=q.paid_zero_wake {
                let r=&t.records[id];
                assert!(r.finish.map_or(true,|d|d.0>=tick),"wake did not involve a dead original owner");
                paid[group].insert(id);
                println!("GRASS20_PAID_WAKE {}",json!({"id":id,"generation":group,"pos":pos,
                    "night_zero_tick":old,"wake_tick":tick,"same_owner_living_then":true}));
            }
        }
        println!("GRASS20_REST {}",json!({"actual_debits_saved":events,"immediate_cell_zeroes_skipped":avoided,
            "touched":[touched[0].len(),touched[1].len()],"rooted_same_owner_photo":[wakes[0].len(),wakes[1].len()],
            "paid_wake_after_actual_last_part_zero_risk":[paid[0].len(),paid[1].len()]}));
    });
}
