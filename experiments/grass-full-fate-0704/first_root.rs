//! Test-only committed G2 birth route and next two stock root passes.
use super::{Outcome,Trial};
use super::super::{Species,Universe};
use self::Species::{Empty,Soil,Organic,Plant,Seed,Water,Steam,Cloud,Fungus};
use serde::Serialize;
use std::{cell::RefCell,collections::BTreeMap};
#[derive(Clone,Serialize)]
struct CellRead{at:usize,kind:String,ra:u8,rb:u8,temp:i16,owner:Option<usize>}
#[derive(Serialize)]
struct Step {tick:u32, tick_offset:u32, skipped_empty_pass:bool, living:bool, expected_parts:usize,
    at_birth:CellRead, original_host:Option<CellRead>, original_bed:CellRead,
    host_rooted:Option<bool>, tissues:Vec<Tissue>, prior_outcome:Option<(u32,Outcome)>}
#[derive(Serialize)]
struct Tissue{at:usize,rooted:bool,below_or_sides:Vec<CellRead>}
#[derive(Serialize)]
struct Birth {id:usize,seed:usize,mother:usize,tick:u32,route:&'static str,
    child:CellRead,host:Option<CellRead>,bed:CellRead,lower:Option<CellRead>,lower_sides:Vec<CellRead>,
    bed_movable_at_commit:bool,passes:Vec<Step>}
#[derive(Default)]
struct State {enabled:bool,births:BTreeMap<usize,Birth>,due:BTreeMap<u32,Vec<usize>>}
thread_local!{static AUDIT:RefCell<State>=RefCell::new(State::default());}
pub(super) fn configure(enabled:bool){
    AUDIT.with(|v|*v.borrow_mut()=State{enabled,..State::default()});
    super::grass_support_1304::configure(enabled);
}
fn read(u:&Universe,t:&Trial,i:usize)->CellRead {
    let c=u.cells[i];CellRead{at:i,kind:format!("{:?}",c.species),ra:c.ra,rb:c.rb,temp:u.temperatures[i],owner:t.positions[i]}
}
fn near(u:&Universe,i:usize)->[Option<usize>;3] {
    let h=u.height as usize;let(x,y)=(i/h,i%h);
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),(x+1<u.width as usize).then(||i+h)]
}
fn pedigree(t:&Trial,id:usize)->Option<(usize,usize)> {
    fn parent_seed(t:&Trial,id:usize)->Option<usize>{
        let p=&t.records[id];
        if p.species!=Plant||p.arrival{return None;}
        let a=p.parent?;let s=&t.records[a];
        (s.species==Seed&&!s.arrival&&s.finish==Some((p.birth,Outcome::Germinated))).then_some(a)
    }
    let seed=parent_seed(t,id)?;let mother=t.records[seed].parent?;
    let initial=&t.records[parent_seed(t,mother)?];
    (initial.parent.is_none()&&initial.birth==0).then_some((seed,mother))
}
fn birth(u:&Universe,i:usize,host:Option<usize>){
    AUDIT.with(|o|{
        let mut s=o.borrow_mut();if !s.enabled{return;}
        let Some(t)=u.life_trial.as_ref()else{return;};
        let Some(id)=t.positions[i]else{return;};
        let Some((seed,mother))=pedigree(t,id)else{return;};
        let h=u.height as usize;
        let bed=host.unwrap_or(i)+1;
        assert_eq!(t.records[id].birth,u.simulation_ticks);
        assert_eq!(u.cells[i].species,Plant);
        assert!(i/h==bed/h&&matches!(u.cells[bed].species,Soil|Organic));
        if let Some(x)=host{assert_eq!(x,i+1);assert_eq!(u.cells[x].species,Plant);}
        let lower=(bed%h+1<h).then(||bed+1);
        let low=lower.map(|i|read(u,t,i));
        let sides:Vec<CellRead>=lower.map(|j| near(u,j)[1..].iter().flatten().map(|&k|read(u,t,k)).collect()).unwrap_or_default();
        let movable=match u.cells[bed].species {
            Soil=>lower.is_some_and(|j|matches!(u.cells[j].species,Empty|Water|Steam|Cloud|Fungus)||
                (u.cells[bed].rb==0&&near(u,j)[1..].iter().flatten().any(|&k|u.cells[k].species==Empty))),
            Organic=>lower.is_some_and(|j|matches!(u.cells[j].species,Empty|Fungus)),
            _=>false,
        };
        assert!(s.births.insert(id,Birth{id,seed,mother,tick:u.simulation_ticks,route:if host.is_some(){"parked"}else{"direct"},
            child:read(u,t,i),host:host.map(|j|read(u,t,j)),bed:read(u,t,bed),lower:low,lower_sides:sides,
            bed_movable_at_commit:movable,passes:Vec::new()}).is_none());
        for offset in [8u32,16] {s.due.entry(u.simulation_ticks+offset).or_default().push(id);}
        super::grass_support_1304::register(u,id,i,host,bed,lower);
    });
}
pub(crate) fn direct(u:&Universe,i:usize){birth(u,i,None);}
pub(crate) fn parked(u:&Universe,i:usize,host:usize){birth(u,i,Some(host));}
fn passes(u:&Universe,places:Option<(&[usize],&[bool])>){
    AUDIT.with(|a|{
        let mut s=a.borrow_mut();if !s.enabled{return;}
        let Some(ids)=s.due.remove(&u.simulation_ticks)else{return;};
        let t=u.life_trial.as_ref().unwrap();
        let relevant=ids.iter().copied().collect::<std::collections::BTreeSet<_>>();
        let mut tissues:BTreeMap<usize,Vec<Tissue>>=BTreeMap::new();
        if let Some((places,rooted))=places {
            for &at in places {
                let Some(k)=t.positions[at]else{continue;};
                if !relevant.contains(&k)||u.cells[at].species!=Plant{continue;}
                let f=near(u,at);
                assert!(rooted[at]||!f.iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)));
                tissues.entry(k).or_default().push(Tissue{at,rooted:rooted[at],
                    below_or_sides:f.iter().flatten().map(|&j|read(u,t,j)).collect()});
            }
        }
        for id in ids{
            let origin=s.births.get_mut(&id).unwrap();
            let current=&t.records[id];
            let parts=tissues.remove(&id).unwrap_or_default();
            assert_eq!(parts.len(),current.parts[0],"young owner was not observed by actual root pass");
            assert!(places.is_some()||!current.living(),"lost a real root opportunity");
            let offset=u.simulation_ticks-origin.tick;
            assert!(matches!(offset,8|16));
            let h=origin.host.as_ref().map(|x|x.at);
            let host_rooted=places.and_then(|(_,rooted)|h.map(|i|u.cells[i].species==Plant&&rooted[i]));
            origin.passes.push(Step{tick:u.simulation_ticks,tick_offset:offset,skipped_empty_pass:places.is_none(),
                living:current.living(),expected_parts:current.parts[0],at_birth:read(u,t,origin.child.at),
                original_host:h.map(|i|read(u,t,i)),original_bed:read(u,t,origin.bed.at),
                host_rooted,tissues:parts,prior_outcome:current.finish});
        }
    });
}
pub(crate) fn root_pass(u:&Universe,plants:&[usize],rooted:&[bool]){passes(u,Some((plants,rooted)));}
pub(super) fn close_step(u:&Universe){passes(u,None);}
pub(super) fn print_receipt(u:&Universe){
    AUDIT.with(|x|{
        let a=x.borrow();
        assert!(a.due.keys().all(|&n|n>u.simulation_ticks));
        println!("GFR_FIRST_COUNT {}",a.births.len());
        for b in a.births.values(){println!("GFR_FIRST {}",serde_json::to_string(b).unwrap());}
    });
}

#[test]
fn first_root_0734_micro_checker(){
    use super::super::{scenarios::Scenario,botany};
    for route in ["direct","parked"] {
        let mut s=Scenario::new(8,8);
        let (g,p,h,b)=(s.idx(1,3),s.idx(4,2),s.idx(4,3),s.idx(4,4));
        s.set(1,3,Seed);Trial::start(&mut s.u,false);
        super::germinate(&mut s.u,g,None);s.set(1,3,Plant);
        super::grow(&mut s.u,g,p,Seed,true);s.set(4,2,Seed);
        s.u.simulation_ticks=8;super::germinate(&mut s.u,p,None);s.set(4,2,Plant);
        if route=="direct"{s.set_with(4,3,Soil,4,2);}
        else{
            s.set_with(4,3,Plant,55,0);
            s.u.life_trial.as_mut().unwrap().register(h,Plant,8,None);
            s.set_with(4,4,Soil,4,2);
        }
        configure(true);
        if route=="direct"{direct(&s.u,p);}else{parked(&s.u,p,h);}
        let id=s.u.life_trial.as_ref().unwrap().positions[p].unwrap();
        s.u.simulation_ticks=16;botany::transport(&mut s.u);close_step(&s.u);
        AUDIT.with(|o|{
            let a=o.borrow();let q=&a.births[&id];assert_eq!(q.route,route);
            assert!(q.passes[0].tissues[0].rooted);
            assert_eq!(q.bed.at,if route=="direct"{h}else{b});
        });
        if route=="direct"{s.set(4,3,Empty);}
        else{super::lost(&mut s.u,h,Outcome::Eaten);s.set(4,3,Empty);}
        s.u.simulation_ticks=24;botany::transport(&mut s.u);close_step(&s.u);
        AUDIT.with(|o|{
            let a=o.borrow();let q=&a.births[&id];
            assert!(!q.passes[1].tissues[0].rooted);
            assert_eq!(q.passes[1].original_bed.kind,if route=="direct"{"Empty"}else{"Soil"});
            if route=="parked"{assert_eq!(q.passes[1].original_host.as_ref().unwrap().kind,"Empty");}
        });
        assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((24,Outcome::Detached)));
    }
}

