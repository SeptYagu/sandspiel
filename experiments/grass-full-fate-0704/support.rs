//! Evidence only. No field on Universe, model write, oracle import or RNG.
use super::{Outcome,Trial};
use super::super::{Species,Universe};
use serde::Serialize;
use std::{cell::{Cell,RefCell},collections::{BTreeMap,BTreeSet}};

#[derive(Clone,Debug,Serialize)]
struct View{at:usize,kind:String,ra:u8,rb:u8,temp:i16,birth:u16,owner:Option<usize>}
#[derive(Debug,Serialize)]
struct Event{seq:usize,tick:u32,phase:&'static str,op:&'static str,swap:bool,
    before:[Option<View>;2],after:[Option<View>;2]}
#[derive(Serialize)]
struct End{at:u32,child:View,bed:View,lower:Option<View>,living:bool,outcome:Option<(u32,Outcome)>}
#[derive(Serialize)]
struct Window{id:usize,birth:u32,child:usize,host:Option<usize>,bed:usize,lower:Option<usize>,
    entry:Vec<View>,events:Vec<Event>,end:Vec<End>}
#[derive(Default)]
struct State{windows:BTreeMap<usize,Window>,open:BTreeSet<usize>,seq:usize}
thread_local! {
    static ENABLED:Cell<bool>=Cell::new(false);
    static OPEN:Cell<bool>=Cell::new(false);
    static PHASE:Cell<(u32,&'static str)>=Cell::new((0,"setup"));
    static STATE:RefCell<State>=RefCell::new(State::default());
}
pub(super) fn configure(on:bool) {
    ENABLED.with(|x|x.set(on));OPEN.with(|x|x.set(false));
    PHASE.with(|x|x.set((0,"setup")));STATE.with(|x|*x.borrow_mut()=State::default());
}
#[inline]
pub(crate) fn phase(at:u32, tag:&'static str) {
    if ENABLED.with(Cell::get){PHASE.with(|x|x.set((at,tag)));}
}
fn view(u:&Universe,i:usize)->View {
    let c=u.cells[i];View{at:i,kind:format!("{:?}",c.species),ra:c.ra,rb:c.rb,temp:u.temperatures[i],
        birth:u.birth[i],owner:u.life_trial.as_ref().and_then(|t|t.positions[i])}
}
pub(super) fn register(u:&Universe,id:usize,child:usize,host:Option<usize>,bed:usize,lower:Option<usize>){
    if !ENABLED.with(Cell::get){return;}
    STATE.with(|x|{
        let mut s=x.borrow_mut();
        let entry=[Some(child),host,Some(bed),lower].iter().copied().flatten().map(|p|view(u,p)).collect();
        let w=Window{id,birth:u.simulation_ticks,child,host,bed,lower,entry,events:vec![],end:vec![]};
        assert!(s.windows.insert(id,w).is_none());
        assert!(s.open.insert(id));
    });
    OPEN.with(|x|x.set(true));
}
pub(crate) struct Pending {ids:Vec<usize>,src:usize,dst:Option<usize>,before:[Option<View>;2],op:&'static str,swap:bool}
#[inline]
fn before(u:&Universe,src:usize,dst:Option<usize>,op:&'static str,swap:bool)->Option<Pending>{
    if !OPEN.with(Cell::get){return None;}
    let t=u.life_trial.as_ref()?;
    STATE.with(|x|{
        let s=x.borrow();
        let ids=s.open.iter().copied().filter(|&id|{
            let w=&s.windows[&id];
            [Some(src),dst].iter().copied().flatten().any(|i|
                i==w.child || i==w.bed || Some(i)==w.lower || Some(i)==w.host || t.positions[i]==Some(id))
        }).collect::<Vec<_>>();
        if ids.is_empty(){return None;}
        Some(Pending{ids,src,dst,before:[Some(view(u,src)),dst.map(|i|view(u,i))],op,swap})
    })
}
#[inline]
pub(crate) fn before_move(u:&Universe,src:usize,dst:usize,swap:bool)->Option<Pending>{
    before(u,src,Some(dst),"native_move",swap)
}
#[inline]
pub(crate) fn before_write(u:&Universe,i:usize,next:Species,op:&'static str)->Option<Pending>{
    if !OPEN.with(Cell::get) || u.cells[i].species==next ||
        u.life_trial.as_ref().is_some_and(|t|t.moving){return None;}
    before(u,i,None,op,false)
}
#[inline]
pub(crate) fn commit(u:&Universe,p:Option<Pending>){
    let Some(p)=p else{return;};
    let (tick,phase)=PHASE.with(Cell::get);
    let after=[Some(view(u,p.src)),p.dst.map(|i|view(u,i))];
    STATE.with(|x|{
      let mut s=x.borrow_mut();s.seq+=1;let seq=s.seq;
      for id in p.ids{
        let events=&mut s.windows.get_mut(&id).unwrap().events;
        assert!(events.len()<128,"too many transitions to make a bounded claim");
        events.push(Event{seq,tick,phase,op:p.op,swap:p.swap,before:p.before.clone(),after:after.clone()});
      }
    });
}
pub(super) fn end_tick(u:&Universe){
    if !OPEN.with(Cell::get){return;}
    STATE.with(|x|{
        let mut s=x.borrow_mut();let t=u.life_trial.as_ref().unwrap();
        let now=u.simulation_ticks;
        let due=s.open.iter().copied().filter(|&id|{
            let birth=s.windows[&id].birth;
            now==birth+8 || now==birth+16
        }).collect::<Vec<_>>();
        for id in due{
            let w=s.windows.get_mut(&id).unwrap();let r=&t.records[id];
            w.end.push(End{at:now,child:view(u,w.child),bed:view(u,w.bed),lower:w.lower.map(|j|view(u,j)),
                living:r.living(),outcome:r.finish});
            if now==w.birth+16{s.open.remove(&id);}
        }
        OPEN.with(|x|x.set(!s.open.is_empty()));
    });
}
pub(super) fn print_receipt(){
    STATE.with(|x|{
        let s=x.borrow();println!("GFS_SUPPORT_COUNT {}",s.windows.len());
        for item in s.windows.values(){println!("GFS_SUPPORT {}",serde_json::to_string(item).unwrap());}
    });
}

// Native positive/negative mechanics, not incidence in the meadow matrix.
#[test]
fn grass_stock_support_1304_micro(){
    use super::super::{scenarios::Scenario,botany,species,SandApi};
    use self::Species::{Empty,Soil,Organic,Plant,Seed,Fungus,Wall};
    for fixture in ["cascade","stable","owner","rewrite"] {
        let mut s=Scenario::new(8,8);
        let (m,c,b,l,z)=(s.idx(1,2),s.idx(4,2),s.idx(4,3),s.idx(4,4),s.idx(4,5));
        s.set(1,2,Seed);Trial::start(&mut s.u,false);
        super::germinate(&mut s.u,m,None);s.set(1,2,Plant);
        super::grow(&mut s.u,m,c,Seed,true);s.set(4,2,Seed);
        s.u.simulation_ticks=8;super::germinate(&mut s.u,c,None);s.set(4,2,Plant);
        s.set_with(4,3,Organic,0x14,0);s.set_with(4,4,Organic,0x21,0);
        if fixture=="stable" {s.set(4,5,Wall);}
        assert_eq!(s.u.cells[z].species,if fixture=="stable"{Wall}else{Empty});
        let id=s.u.life_trial.as_ref().unwrap().positions[c].unwrap();
        super::grass_first_root_0734::configure(true);
        super::grass_first_root_0734::direct(&s.u,c);
        phase(16,"particles");
        match fixture {
          "cascade" | "stable" => {
            let l0=s.u.cells[l];species::update_organic(l0,SandApi{universe:&mut s.u,x:4,y:4});
            let b0=s.u.cells[b];species::update_organic(b0,SandApi{universe:&mut s.u,x:4,y:3});
          },
          "owner" => {
            let c0=s.u.cells[c];SandApi{universe:&mut s.u,x:4,y:2}.move_to(1,0,c0,false);
          },
          "rewrite" => {
            let mut replacement=s.u.cells[b];replacement.species=Fungus;
            SandApi{universe:&mut s.u,x:4,y:3}.set(0,0,replacement);
          },
          _=>unreachable!(),
        }
        s.u.simulation_ticks=16;phase(16,"ecology");
        botany::transport(&mut s.u);
        super::grass_first_root_0734::close_step(&s.u);
        end_tick(&s.u);
        STATE.with(|x|{
            let state=x.borrow();let w=&state.windows[&id];
            assert_eq!(w.events.iter().map(|e|e.tick).collect::<BTreeSet<_>>(),
                       if fixture=="stable"{BTreeSet::new()}else{BTreeSet::from([16])});
            assert_eq!(w.end[0].living,fixture=="stable");
            match fixture{
              "cascade"=>{
                assert_eq!(w.events.len(),2);
                assert_eq!(w.events[0].before[0].as_ref().unwrap().at,l);
                assert_eq!(w.events[0].after[0].as_ref().unwrap().kind,"Empty");
                assert_eq!(w.events[1].before[0].as_ref().unwrap().at,b);
                assert_eq!(w.events[1].after[1].as_ref().unwrap().at,l);
                assert_eq!(w.events[1].after[1].as_ref().unwrap().kind,"Organic");
              },
              "stable"=>assert_eq!(w.end[0].bed.kind,"Organic"),
              "owner"=>assert_eq!(w.events[0].after[1].as_ref().unwrap().owner,Some(id)),
              "rewrite"=>assert_eq!(w.events[0].op,"particle_write"),
              _=>unreachable!(),
            }
        });
        if fixture!="stable"{assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((16,Outcome::Detached)));}
        assert!(matches!(s.u.cells[z].species,Empty|Wall|Organic|Soil));
    }
}
