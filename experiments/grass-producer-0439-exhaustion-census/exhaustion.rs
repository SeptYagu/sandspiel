// Native-only diagnostic. No writes to the Universe or stochastic draws.
use super::*;
use crate::Species::{Soil,Organic};
use serde_json::{json,Value};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque}};

#[derive(Clone,Copy)]
struct Payment {tick:u32,source:usize,before:u8}
#[derive(Clone,Copy,Ord,PartialOrd,Eq,PartialEq)]
struct Path {bridge:usize,tap:usize}
struct Receipt {
    obs:Value, death:u32, pos:usize, paths:Vec<Path>, last_sample:Option<u32>,
    wet:Option<Wet>, lost:Option<u32>, watched:bool,
}
#[derive(Clone,Copy)]
struct Wet {tick:u32,path:Path,water:u8,mineral:u8,occupant:Option<usize>}
#[derive(Default)]
struct Census {paid:BTreeMap<(usize,usize),Payment>, receipts:BTreeMap<usize,Receipt>}
thread_local! {static CENSUS:RefCell<Option<Census>>=RefCell::new(None);}

pub(super) fn begin() {
    CENSUS.with(|c|*c.borrow_mut()=if std::env::var("GRASS19_OBSERVE").as_deref()==Ok("1") {
        Some(Census::default())
    }else{None});
}
pub(super) fn cohort(t:&Trial,id:usize)->Option<(u8,Option<usize>,Option<usize>)> {
    let a=&t.records[id];
    if a.species!=Plant||a.arrival{return None;}
    let Some(seed)=a.parent else {return Some((0,None,None));};
    let s=&t.records[seed];
    if s.species!=Seed||s.arrival||s.finish!=Some((a.birth,Outcome::Germinated)){return None;}
    let mother=s.parent?;
    let m=&t.records[mother];
    (m.species==Plant&&!m.arrival&&m.parent.is_none()).then_some((1,Some(mother),Some(seed)))
}
fn faces(u:&Universe,i:usize)->[Option<usize>;4] {
    let h=u.height as usize;let x=i/h;let y=i%h;
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
     (x+1<u.width as usize).then(||i+h),y.checked_sub(1).map(|_|i-1)]
}
fn soil(u:&Universe,i:usize)->bool {u.cells[i].species==Soil&&u.temperatures[i]>0}
fn current_graph_rooted(u:&Universe,i:usize)->bool {
    let mut seen=BTreeSet::from([i]);let mut open=VecDeque::from([i]);
    while let Some(j)=open.pop_front(){
        let ns=faces(u,j);
        if ns[..3].iter().flatten().any(|&k|matches!(u.cells[k].species,Soil|Organic)){return true;}
        for &k in ns.iter().flatten() {
            if u.cells[k].species==Plant&&seen.insert(k){open.push_back(k);}
        }
    }
    false
}
fn directly_absorbable_paths(u:&Universe,i:usize)->Vec<Path> {
    let mut out=BTreeSet::new();
    // Stock transport looks in all 4 faces for warm Soil uptake, and one
    // existing connected warm cell below/beside a dry direct contact.
    for &j in faces(u,i).iter().flatten(){
        if !soil(u,j){continue;}
        out.insert(Path{bridge:j,tap:j});
        if u.cells[j].rb==0 {
            for k in faces(u,j)[..3].iter().flatten().copied(){
                if soil(u,k){out.insert(Path{bridge:j,tap:k});}
            }
        }
    }
    out.into_iter().collect()
}
fn pore_water(u:&Universe,paths:&[Path])->u32 {
    paths.iter().map(|p|p.tap).collect::<BTreeSet<_>>().iter().map(|&j|u32::from(u.cells[j].rb)).sum()
}
pub(crate) fn paid(u:&Universe,i:usize,source:usize) {
    CENSUS.with(|ctx|{
        let mut ctx=ctx.borrow_mut();
        let Some(c)=ctx.as_mut() else{return;};
        let Some(t)=u.life_trial.as_ref() else{return;};
        let Some(id)=t.positions[i] else{return;};
        if cohort(t,id).is_none(){return;}
        assert!(soil(u,source));
        let before=u.cells[source].rb+1;
        assert!((1..=crate::soil::CAPACITY).contains(&before));
        c.paid.insert((id,i),Payment{tick:u.simulation_ticks,source,before});
    });
}
pub(crate) fn depleted(u:&Universe,i:usize,wet:u8,light:u8,suitable:bool,lit:bool,stage:&lifecycle::Stage,maintenance:u8) {
    CENSUS.with(|ctx|{
        let mut ctx=ctx.borrow_mut();
        let Some(c)=ctx.as_mut()else{return;};
        let Some(t)=u.life_trial.as_ref()else{return;};
        let Some(id)=t.positions[i]else{return;};
        let Some((layer,mother,seed))=cohort(t,id)else{return;};
        let a=&t.records[id];
        if a.parts[0]!=1{return;}
        assert!(a.finish.is_none());
        let anchors=faces(u,i);
        let own_warm_soil=anchors[..3].iter().flatten().any(|&j|soil(u,j));
        let root_graph=current_graph_rooted(u,i);
        assert!(!own_warm_soil||root_graph);
        let paths=directly_absorbable_paths(u,i);
        let pore=pore_water(u,&paths);
        let last=c.paid.get(&(id,i)).copied();
        let at=u.simulation_ticks;
        let stage=match stage {
            lifecycle::Stage::Young=>"young",lifecycle::Stage::Mature=>"mature",
            lifecycle::Stage::Old=>"old",lifecycle::Stage::Expired=>panic!("age expiry never burns to exhaustion"),
        };
        let watch=wet==0&&own_warm_soil&&pore==0&&!paths.is_empty();
        let obs=json!({"id":id,"layer":layer,"mother":mother,"seed":seed,"route":a.grass_parked_birth,
            "tick":at,"birth":a.birth,"pos":i,"stage":stage,"stored_tissue_water":wet,
            "energy_before":u.cells[i].ra,"maintenance":maintenance,"true_light":light,
            "temperature":u.temperatures[i],"lit":lit,"suitable":suitable,
            "same_crown_warm_soil":own_warm_soil,"current_full_root_graph":root_graph,
            "true_reachable_pore_water":pore,"warm_paths":paths.len(),
            "last_paid_by_same_owner_at_position":last.map(|q|json!({"tick":q.tick,"site":q.source,"pore_before":q.before})),
            "watch_paths":if watch {paths.iter().map(|p|[p.bridge,p.tap]).collect::<Vec<_>>()}else{Vec::new()}});
        let removed=c.receipts.insert(id,Receipt{obs,death:at,pos:i,paths:if watch{paths}else{Vec::new()},
            last_sample:None,wet:None,lost:None,watched:watch});
        assert!(removed.is_none(),"duplicate actual terminal grass energy exhaustion");
    });
}
fn soil_site_sample(u:&Universe,x:&mut Receipt) {
    if !x.watched||x.wet.is_some()||x.lost.is_some()||u.simulation_ticks<=x.death||u.simulation_ticks>x.death+DAY_TICKS{return;}
    x.last_sample=Some(u.simulation_ticks);
    // These are continuous observed *coordinates*, not resurrected plants or
    // proven permanent Soil grain identities. Lose a path at its first invalid sample.
    x.paths.retain(|p|soil(u,p.bridge)&&soil(u,p.tap));
    if x.paths.is_empty(){x.lost=Some(u.simulation_ticks);return;}
    if let Some(p)=x.paths.iter().copied().find(|p|u.cells[p.tap].rb>0) {
        let occupant=u.life_trial.as_ref().and_then(|t|t.positions[x.pos]);
        x.wet=Some(Wet{tick:u.simulation_ticks,path:p,water:u.cells[p.tap].rb,
            mineral:u.cells[p.tap].ra,occupant});
    }
}
pub(crate) fn after_soil(u:&Universe) {
    CENSUS.with(|ctx|{
        let mut ctx=ctx.borrow_mut();
        let Some(c)=ctx.as_mut()else{return;};
        // Expired/completed observations are cheap to skip. No mutation of
        // soil, roots, physics or any live ecosystem object.
        for x in c.receipts.values_mut(){soil_site_sample(u,x);}
    });
}
pub(super) fn emit(u:&Universe) {
    CENSUS.with(|ctx|{
        let mut ctx=ctx.borrow_mut();let Some(c)=ctx.take()else{return;};
        let t=u.life_trial.as_ref().unwrap();
        for (id,e) in c.receipts {
            let a=&t.records[id];
            assert_eq!(a.finish,Some((e.death,Outcome::Exhausted)));
            assert_eq!(a.endpoint.unwrap().0,e.pos);
            let wet=e.wet.map(|z|{
                assert_ne!(z.occupant,Some(id),"a later wet coordinate is not this dead plant");
                json!({"tick":z.tick,"bridge":z.path.bridge,"site":z.path.tap,"water":z.water,
                    "mineral":z.mineral,"occupant_id":z.occupant})
            });
            println!("GRASS19_EXHAUSTION {}",json!({"obs":e.obs,"rewet":wet,
                "lost":e.lost,"last_sample":e.last_sample,"end_tick":u.simulation_ticks}));
        }
    });
}

#[test]
fn grass19_exhaustion_census_geometry_micro() {
    let mut s=Scenario::new(5,7);
    let i=2*7+2;
    s.set_with(2,2,Plant,1,botany::pack(0,2));
    s.set_with(2,3,Soil,3,0);
    s.set_with(2,4,Soil,3,0);
    s.u.temperatures[i+1]=10;s.u.temperatures[i+2]=10;
    assert!(current_graph_rooted(&s.u,i));
    let paths=directly_absorbable_paths(&s.u,i);
    assert!(paths.contains(&Path{bridge:i+1,tap:i+2}));assert_eq!(pore_water(&s.u,&paths),0);
    s.set(2,2,Organic);
    let mut open=Receipt{obs:Value::Null,death:0,pos:i,paths:paths.clone(),last_sample:None,wet:None,lost:None,watched:true};
    let mut cutoff=Receipt{obs:Value::Null,death:0,pos:i,paths,last_sample:None,wet:None,lost:None,watched:true};
    s.u.simulation_ticks=8;soil_site_sample(&s.u,&mut open);assert!(open.wet.is_none());
    s.u.cells[i+2].rb=1;
    s.u.simulation_ticks=16;soil_site_sample(&s.u,&mut open);
    let sample=open.wet.unwrap();assert_eq!((sample.tick,sample.path.tap,sample.water,sample.occupant),(16,i+2,1,None));
    s.u.temperatures[i+1]=0;s.u.simulation_ticks=24;soil_site_sample(&s.u,&mut cutoff);
    assert_eq!(cutoff.lost,Some(24));assert!(cutoff.wet.is_none());
    s.u.temperatures[i+1]=10;s.u.simulation_ticks=32;soil_site_sample(&s.u,&mut cutoff);
    assert!(cutoff.wet.is_none(),"a reconnected/frozen path is not continuous evidence");
    s.set(2,3,Species::Stone);
    s.set(2,2,Plant);
    assert!(!current_graph_rooted(&s.u,i));assert!(directly_absorbable_paths(&s.u,i).is_empty());
}
