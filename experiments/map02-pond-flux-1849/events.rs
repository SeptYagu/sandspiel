//! Whole-board gross transitions at actual commits, no water identity.
use super::{Cell,Species,Universe};
use self::Species::{Empty,Soil,Steam,Water};
use std::cell::{Cell as Switch,RefCell};
mod driver;
type Event=[u32;10];
type Bins=[[u64;6];3];
type First=[[Option<Event>;6];3];
type Side=[[u64;2];3];
struct Log {
    h:usize,bands:[(usize,usize);2], counts:Bins, examples:First, side:Side,
}
thread_local! {
    static ARMED:Switch<bool>=Switch::new(false);
    static LOG:RefCell<Option<Log>>=RefCell::new(None);
}
fn begin(h:usize,bands:[(usize,usize);2]){
    assert!(bands[0].1<bands[1].0);
    set(false);
    LOG.with(|l|*l.borrow_mut()=Some(Log{h,bands,counts:[[0;6];3],examples:[[None;6];3],side:[[0;2];3]}));
}
fn set(mode:bool){ARMED.with(|s|s.set(mode));}
fn snapshot()->(Bins,First,Side){
    LOG.with(|l|{let l=l.borrow();let v=l.as_ref().unwrap();(v.counts,v.examples,v.side)})
}
fn write(cause:impl FnOnce(usize)->(usize,Event)) {
    if !ARMED.with(Switch::get){return;}
    LOG.with(|l|{
        let mut l=l.borrow_mut();let z=l.as_mut().unwrap();
        let (kind,e)=cause(z.h);
        let col=e[1] as usize/z.h;
        let zone=z.bands.iter().position(|&(a,b)|(a..=b).contains(&col)).unwrap_or(2);
        z.counts[zone][kind]+=1;
        if kind==1 {z.side[zone][if e[1]<e[2]{0}else{1}]+=1;}
        z.examples[zone][kind].get_or_insert(e);
    });
}
// Receipt [native tick, source index, receiver index, before species,
// after source species, receiver species, source/tank pre and post units, pre/after fertility].
// Ingress measures receiver units, evaporation measures source reserve units.
pub(crate) fn ingress(u:&Universe,to:usize,from:usize,pre:(Cell,Cell)) {
    write(|h|{
        let (source,stock)=pre;
        let donor_now=u.cells[from];let stock_now=u.cells[to];
        assert_eq!(h,u.height as usize);
        assert_eq!((source.species,stock.species,donor_now.species,stock_now.species),(Water,Soil,Empty,Soil));
        assert_eq!((stock_now.rb,stock_now.ra),(stock.rb+1,stock.ra));
        let (sx,sy,dx,dy)=(from/h,from%h,to/h,to%h);
        let k=if sx==dx&&sy+1==dy{0}else if sx.abs_diff(dx)==1&&sy==dy{1}
              else{assert_eq!(sx,dx);assert!(sy+1<dy);2};
        (k,[u.simulation_ticks,from as u32,to as u32,Water as u32,Empty as u32,Soil as u32,
            stock.rb as u32,stock_now.rb as u32,stock.ra as u32,stock_now.ra as u32])
    });
}
pub(crate) fn evaporated(u:&Universe,from:usize,to:usize,k:usize,before:Cell) {
    write(|h|{
        let now=u.cells[from];let out=u.cells[to];
        assert_eq!(out.species,Steam);
        assert_eq!(out.rb,super::climate::HUMID_VAPOR);
        let (pre,after)=match k{
            3|4=>{
                assert_eq!((from,before.species,now.species),(to,Water,Steam));(1,0)
            }
            5=>{
                assert_eq!((before.species,now.species),(Soil,Soil));
                assert_eq!((from/h,now.ra),(to/h,before.ra));
                assert!(from%h>to%h);
                assert_eq!(before.rb,now.rb+1);(before.rb,now.rb)
            }
            _=>panic!("unsupported logging category"),
        };
        (k,[u.simulation_ticks,from as u32,to as u32,before.species as u32,now.species as u32,Steam as u32,
            pre as u32,after as u32,if k==5{before.ra as u32}else{0},if k==5{now.ra as u32}else{0}])
    });
}

