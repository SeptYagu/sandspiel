//! Accepted stock branch budget and actual physical offspring proof, test only.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,Species,Universe};
use self::Species::{Empty,Plant,Seed,Soil,Stone,Wall};
use serde::Serialize;
use std::cell::RefCell;
#[derive(Default)]
struct Observe{enabled:bool,listed:bool,events:Vec<Proof>}
thread_local!{static STATE:RefCell<Observe>=RefCell::new(Observe::default());}
pub(crate) fn configure(enabled:bool){STATE.with(|a|*a.borrow_mut()=Observe{enabled,listed:true,events:Vec::new()});}
pub(crate) fn enabled()->bool{STATE.with(|a|a.borrow().enabled)}
#[derive(Serialize)]
pub(crate) struct Proof {
    at:u32,src:usize,dst:usize,height:usize,from:usize,child:Option<usize>,
    stock:Species,out:Species,eligible:bool,reallocated:bool,
    source_birth:u32,source_founder:bool,source_from_opening_seed:bool,
    same_crown_owner:Option<bool>,rooted_crown:bool,rooted_source:bool,ground:Option<Species>,
    age_stamp:u16,e:u8,w:u8,n:u8,remaining_e:u8,remaining_w:u8,remaining_n:u8,
}
pub(crate) fn before(u:&Universe,i:usize,j:usize,stock:Species,eligible:bool,small:bool,e:u8,w:u8,n:u8)->Option<Proof>{
    if !STATE.with(|a|a.borrow().listed){return None;}
    let t=u.life_trial.as_ref()?;
    let owner=t.positions[i]?;
    let mother=&t.records[owner];
    let from_opening=mother.parent.is_some_and(|id| {
        let old=&t.records[id];
        old.species==Seed&&!old.arrival&&old.parent.is_none()&&old.birth==0&&
        old.finish==Some((mother.birth,lifecycle::Outcome::Germinated))
    });
    let h=u.height as usize;let y=i%h;
    let crown=if y>0 {t.positions[i-1]}else{None};
    let rooted_source=y+1<h&&u.cells[i+1].species==Soil&&u.temperatures[i+1]>0;
    let rooted_crown=rooted_source&&y>0&&u.cells[i-1].species==Plant;
    assert!(u.cells[i].species==Plant&&u.cells[j].species==Empty&&n>=1&&e>=65);
    if eligible{
        assert!(i.abs_diff(j)==h&&y>0&&y+1<h&&stock==Plant&&w>=1);
        assert!(u.cells[i+1].species==Soil&&u.cells[i-1].species==Plant&&u.cells[i-1].ra>=46);
        assert!(rooted_source&&rooted_crown);
    }
    assert!(!small||eligible);
    Some(Proof{at:u.simulation_ticks,src:i,dst:j,height:h,from:owner,child:None,stock,out:stock,eligible,reallocated:small,
        source_birth:mother.birth,source_founder:mother.parent.is_none()&&!mother.arrival,source_from_opening_seed:from_opening,
        same_crown_owner:crown.map(|x|x==owner),rooted_crown,rooted_source,
        ground:(y+1<h).then(||u.cells[i+1].species),
        age_stamp:u.birth[i],e,w,n,remaining_e:0,remaining_w:0,remaining_n:0})
}
pub(crate) fn after(u:&Universe,p:Option<Proof>,e:u8,w:u8,n:u8){
    let Some(mut p)=p else{return;};
    let c=u.cells[p.dst];let src=u.cells[p.src];let t=u.life_trial.as_ref().unwrap();
    assert_eq!((src.species,u.birth[p.src],t.positions[p.src]),(Plant,p.age_stamp,Some(p.from)));
    assert_eq!(n+1,p.n);
    if p.reallocated {
        assert_eq!((c.species,e+12,w,c.ra,c.rb),(Seed,p.e,p.w,12,0));
        assert!(e>=53&&w>=1&&u.cells[p.src-1].species==Plant&&u.cells[p.src+1].species==Soil);
    } else {
        assert_eq!((c.species,e+30,w+botany::water(c.rb),c.ra,botany::nutrient(c.rb)),(p.stock,p.e,p.w,30,0));
    }
    let owner=t.positions[p.dst].unwrap();
    if c.species==Seed {
        assert_ne!(owner,p.from);assert_eq!(t.records[owner].parent,Some(p.from));
        assert_eq!(t.records[owner].birth,u.simulation_ticks);
        assert_eq!(u.birth[p.dst],lifecycle::stamp(u.simulation_ticks));
        p.child=Some(owner);
    }else{assert_eq!(owner,p.from);assert_eq!(u.birth[p.dst],p.age_stamp);}
    p.out=c.species;p.remaining_e=e;p.remaining_w=w;p.remaining_n=n;
    STATE.with(|o|o.borrow_mut().events.push(p));
}
pub(super) fn print_receipt(_u:&Universe){
    STATE.with(|o|{
        let o=o.borrow();
        println!("GSB_BUD_COUNT {}",o.events.len());
        for p in &o.events{println!("GSB_BUD {}",serde_json::to_string(p).unwrap());}
    });
}
#[test]
fn grass_paid_side_bud_0934_micro(){
    fn trial(case:usize,rng:u32,enabled:bool)->(Scenario,bool,u32) {
        let mut s=Scenario::new(9,9);s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        let (src,top,left)=(s.idx(4,4),s.idx(4,3),s.idx(3,4));
        s.set_with(4,4,Plant,90,botany::pack(3,1));s.set_with(4,5,Soil,4,3);s.set(5,4,Wall);
        if case==3 {s.set(4,5,Stone);s.set_with(5,4,Soil,4,3);}
        if case==6 {s.set(3,4,Stone);}
        Trial::start(&mut s.u,false);
        if case!=1{
            super::grow(&mut s.u,src,top,Plant,false);
            s.set_with(4,3,Plant,63,botany::pack(2,1));lifecycle::born(&mut s.u,top);
        }
        lifecycle::born(&mut s.u,src);
        s.u.simulation_ticks=2*super::DAY_TICKS;
        s.u.temperatures.fill(20);
        botany::transport(&mut s.u);
        assert!(s.u.rooted_plants[src]);
        // The real graph is unchanged if a later woody pass reuses this
        // scratch before climate steps the standing grass.
        s.u.rooted_plants.fill(false);
        s.u.cells[src].ra=90;s.u.cells[src].rb=botany::pack(if case==5 {0}else{3},1);
        if case==4{s.u.cells[top].ra=39;}
        if case==7{s.u.birth[top]=lifecycle::stamp(super::DAY_TICKS);}
        let owner=s.u.life_trial.as_ref().unwrap().positions[src].unwrap();
        let before=s.u.ecology_stats();let foot=s.u.cells[src+1];let crown=s.u.cells[top];
        configure(enabled);
        let light=if case==2{0}else{80};
        botany::step_cell(&mut s.u,4,4,light);
        let x=STATE.with(|o|o.borrow().events.iter().any(|i|i.reallocated));
        assert_eq!(&s.u.ecology_stats()[25..=26],&before[25..=26]);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[src],Some(owner));
        if x{
            assert_eq!(case,0);assert_eq!(s.u.cells[left].species,Seed);
            assert_eq!((s.u.cells[src].ra,s.u.cells[src].rb),(77,botany::pack(3,0)));
            assert_eq!((s.u.cells[src+1],s.u.cells[top]),(foot,crown));
            let t=s.u.life_trial.as_ref().unwrap();let seed=t.positions[left].unwrap();
            assert_eq!(t.records[seed].parent,Some(owner));assert_eq!(t.positions[top],Some(owner));
        }
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        (s,x,before[26])
    }
    fn state(u:&Universe)->Vec<(Species,u8,u8,u8,i16,u16)>{
        u.cells.iter().enumerate().map(|(i,c)|(c.species,c.ra,c.rb,c.clock,u.temperatures[i],u.birth[i])).collect()
    }
    let mut changed=0;let mut default_seed=0;
    for n in 1..=64u32{
        let (a,_,an)=trial(0,n,false);let (b,done,bn)=trial(0,n,true);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());assert_eq!(an,bn);
        if done {changed+=1;assert_eq!(a.u.cells[a.idx(3,4)].species,Plant);}
        else {assert_eq!(state(&a.u),state(&b.u));default_seed+=usize::from(a.u.cells[a.idx(3,4)].species==Seed);}
    }
    assert!(changed>=3&&default_seed>=3,"fixtures must exercise real paid reroute and preserve real stock seeds");
    for case in 1..=7 {
        for seed in [9,19,29,39,49,59,69,79] {
            let(a,_,_)=trial(case,seed,false);let(b,changed,_)=trial(case,seed,true);
            assert!(!changed);assert_eq!(state(&a.u),state(&b.u));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        }
    }
}
