use super::*;
use serde_json::{Value,json};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};
const FIVE:u32=5*crate::climate::DAY_TICKS;
const DAY:u32=crate::climate::DAY_TICKS;
const NCLASS:usize=7;

#[derive(Default)]
struct Phase {
    warm_soil:BTreeSet<usize>,
    positive_soil:BTreeSet<usize>,
    paid:u32,
    dry:u32,
    capacity:u32,
    internal_vertical:u32,
    internal_horizontal:u32,
    exported:u32,
    received:u32,
    post_count:u32,
    post_mineral:u32,
}
impl Phase {
    fn evidence(&self)->Value {
        json!({"warmSites":self.warm_soil.len(),"positiveSites":self.positive_soil.len(),
          "soilDebits":self.paid,"dryGateContacts":self.dry,"capacityGateContacts":self.capacity,
          "sameParentVertical":self.internal_vertical,"sameParentHorizontal":self.internal_horizontal,
          "recipientForeign":self.received,"exportForeign":self.exported,
          "postTransportOwnTissues":self.post_count,"postTransportOwnN":self.post_mineral})
    }
    fn class(&self)->usize {
        if self.post_count==0 {6}
        else if self.paid>0 && self.post_mineral>0 {4}
        else if self.post_mineral>0 {5}
        else if self.warm_soil.is_empty() {0}
        else if self.positive_soil.is_empty() {1}
        else if self.dry>0 && self.capacity==0 && self.paid==0 {2}
        else {3}
    }
}
#[derive(Default)]
struct DayTrace {
    passes_with_n:u32,
    before_choice_n0:[u32;NCLASS],
    real_paid_clone:u32,
    real_paid_seed:u32,
    first:BTreeMap<usize,Value>,
}
#[derive(Default)]
struct Survey {
    controlled:bool,
    tick:Option<u32>,
    phase:BTreeMap<usize,Phase>,
    rows:BTreeMap<usize,BTreeMap<u32,DayTrace>>,
    act_clones:u32,
    act_seeds:u32,
}
thread_local! {static TRACK:RefCell<Option<Survey>>=const{RefCell::new(None)};}
pub(crate) fn active()->bool {TRACK.with(|r|r.borrow().is_some())}
fn start(on:bool,controlled:bool) {
    TRACK.with(|r|*r.borrow_mut()=on.then(||Survey{controlled,..Survey::default()}));
}
fn finish()->Option<Survey>{TRACK.with(|r|r.borrow_mut().take())}
impl Survey {
    fn phase_at(&mut self,t:u32) {
        if self.tick!=Some(t) {self.tick=Some(t);self.phase.clear();}
    }
}
fn ids(u:&Universe,i:usize)->Option<usize>{
    let t=u.life_trial.as_ref()?;let id=t.positions[i]?;
    (t.records[id].species==Species::Plant && t.records[id].finish.is_none()).then_some(id)
}
fn early(u:&Universe,i:usize,controlled:bool)->Option<(usize,u32)>{
    let id=ids(u,i)?;let t=u.life_trial.as_ref().unwrap();let x=&t.records[id];
    if x.arrival || u.simulation_ticks<x.birth || u.simulation_ticks-x.birth>=FIVE{return None;}
    let wanted=if controlled{x.parent.is_none()}else{x.parent.is_some_and(|p|{
        let a=&t.records[p];a.species==Species::Seed && !a.arrival && a.parent.is_none() && a.finish==Some((x.birth,Outcome::Germinated))
    })};
    wanted.then_some((id,(u.simulation_ticks-x.birth)/DAY))
}
pub(crate) fn stock_bond(u:&Universe,a:usize,b:usize,vertical:bool,pre:(u8,u8),post:(u8,u8)){
    if pre==post{return;}
    TRACK.with(|r|{
        let mut r=r.borrow_mut();let Some(v)=r.as_mut()else{return;};
        assert_eq!(u16::from(pre.0)+u16::from(pre.1),u16::from(post.0)+u16::from(post.1));
        let (paid,recv)=if post.0>pre.0{assert_eq!(post.0-pre.0,1);(b,a)}else{assert_eq!(post.1-pre.1,1);(a,b)};
        let pa=early(u,paid,v.controlled);let re=early(u,recv,v.controlled);
        if pa.is_none()&&re.is_none(){return;}
        v.phase_at(u.simulation_ticks);
        if ids(u,paid)==ids(u,recv) {
            let z=v.phase.entry(pa.unwrap().0).or_default();
            if vertical{z.internal_vertical+=1;}else{z.internal_horizontal+=1;}
        }else{
            if let Some((owner,_))=pa{v.phase.entry(owner).or_default().exported+=1;}
            if let Some((owner,_))=re{v.phase.entry(owner).or_default().received+=1;}
        }
    });
}
pub(crate) fn stock_contact(u:&Universe,i:usize,j:usize,w:u8,pre:(u8,u8),after:u8){
    TRACK.with(|r|{
        let mut r=r.borrow_mut();let Some(v)=r.as_mut()else{return;};
        let Some((owner,_))=early(u,i,v.controlled)else{return;};
        let src=u.cells[j];
        assert_eq!(src.species,Species::Soil);assert!(u.temperatures[j]>0);
        assert_eq!(botany::water(u.cells[i].rb),w);assert_eq!(botany::nutrient(u.cells[i].rb),after);
        let paid=after.saturating_sub(pre.1);
        assert_eq!(after,pre.1+paid);assert_eq!(src.ra+paid,pre.0);assert!(paid<=1);
        v.phase_at(u.simulation_ticks);
        let f=v.phase.entry(owner).or_default();
        f.warm_soil.insert(j);
        if pre.0>0{
            f.positive_soil.insert(j);
            if paid>0{f.paid+=u32::from(paid);}
            else if w==0 && pre.1<4 {f.dry+=1;}
            else if pre.1>=4 {f.capacity+=1;}
        }
    });
}
pub(crate) fn after_transport(u:&Universe,plants:&[usize]){
    TRACK.with(|r|{
        let mut r=r.borrow_mut();let Some(v)=r.as_mut()else{return;};
        v.phase_at(u.simulation_ticks);
        for &i in plants{
            if u.cells[i].species!=Species::Plant{continue;}
            let Some((owner,_))=early(u,i,v.controlled)else{continue;};
            let f=v.phase.entry(owner).or_default();
            f.post_count+=1;f.post_mineral+=u32::from(botany::nutrient(u.cells[i].rb));
        }
    });
}
pub(crate) fn stock_decision(u:&Universe,i:usize,e:u8,w:u8,n:u8){
    TRACK.with(|r|{
        let mut r=r.borrow_mut();let Some(v)=r.as_mut()else{return;};
        let Some((owner,age_day))=early(u,i,v.controlled)else{return;};
        let d=v.rows.entry(owner).or_default().entry(age_day).or_default();
        if n>0{d.passes_with_n+=1;return;}
        let read=if v.tick==Some(u.simulation_ticks){v.phase.get(&owner)}else{None};
        let c=read.map_or(6,Phase::class);
        d.before_choice_n0[c]+=1;
        d.first.entry(c).or_insert_with(||json!({"site":i,"tick":u.simulation_ticks,"actualE":e,"actualW":w,"actualN":n,
          "lastCompleteTransportOfSameTick":read.map(Phase::evidence)}));
    });
}
pub(crate) fn stock_paid_branch(u:&Universe,i:usize,j:usize,s:Species){
    TRACK.with(|r|{
        let mut r=r.borrow_mut();let Some(v)=r.as_mut()else{return;};
        let Some((owner,day))=early(u,i,v.controlled)else{return;};
        let t=u.life_trial.as_ref().unwrap();let child=t.positions[j].expect("actual independent grain or actual clonal tissue");
        assert_eq!(u.cells[j].species,s);
        let row=v.rows.entry(owner).or_default().entry(day).or_default();
        if s==Species::Seed{
            assert_eq!(t.records[child].parent,Some(owner));assert_ne!(child,owner);
            row.real_paid_seed+=1;v.act_seeds+=1;
        }else{
            assert_eq!(s,Species::Plant);assert_eq!(child,owner);
            row.real_paid_clone+=1;v.act_clones+=1;
        }
    });
}

fn proof_state(u:&Universe)->Value {
    json!({"cells":u.cells,"temperatures":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
      "trial":u.life_trial.as_ref().unwrap(),"ticks":[u.simulation_ticks,u.thermal_tick as u32,u.generation as u32],
      "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"sharedBed":u.shared_bed_checkpoint(),
      "seedBirth":u.grass_seed_birth_observation(),"germination":u.grass_germination_observation(),
      "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
      "water":u.water_flow_observation(),"mineral":u.grass_mineral_flow_observation(),
      "ambient":u.natural_colony_arrivals()})
}
fn guarded_fixture(case:u8,on:bool)->(Value,Option<Survey>){
    use Species::*;
    let mut s=Scenario::new(11,10);
    let (x,y)=(5,4);let i=s.idx(x,y);
    s.u.seed_initial_simulation(6255794);
    let n=if case==3{4}else if case==4{4}else{0};
    s.set_with(x,y,Plant,90,botany::pack(0,n));
    let bed=if case==5{Organic}else{Soil};
    let mineral=if case==2{0}else{3};
    let w=if case==1{0}else{3};
    s.set_with(x,y+1,bed,if case==5{botany::pack(w,mineral)}else{mineral},if case==5{0}else{w});
    s.set(x,y+2,Wall);
    if case==4{s.set_with(x,y-1,Plant,45,0);}
    s.u.temperatures.fill(18);
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    if case==4{lifecycle::born(&mut s.u,i-1);}
    s.u.restore_simulation_ticks(5376);
    let before=s.u.ecology_stats()[25..=26].to_vec();
    start(on,true);
    botany::transport(&mut s.u);
    if case==1||case==2||case==5{
        assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Mature));
        botany::step_cell(&mut s.u,x,y,100);
    }
    let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
    let info=json!({"state":proof_state(&s.u),"ledger":before,"owner":t.positions[i].unwrap(),
        "other":if case==4{t.positions[i-1]}else{None},"physicalSoilMinerals":s.u.cells[i+1].ra});
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
    (info,finish())
}
fn guarded_live_family(on:bool)->(Value,Option<Survey>){
    use Species::*;
    let (x,y)=(5,4);
    let mut found=None;
    for rng in 0..48{
        let mut s=Scenario::new(11,10);
        s.u.seed_initial_simulation(rng);
        s.set_with(x,y,Plant,90,botany::pack(2,4));
        s.set_with(x,y+1,Soil,8,4);s.set(x,y+2,Wall);
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);
        let i=s.idx(x,y);lifecycle::born(&mut s.u,i);s.u.restore_simulation_ticks(16);
        botany::step_cell(&mut s.u,x,y,100);
        if s.u.cells[i-1].species==Plant {
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!(t.positions[i],t.positions[i-1]);assert_eq!(s.count(Plant),2);
            found=Some(s);break;
        }
    }
    let mut s=found.expect("genuine normally produced original clonal tissue");
    let i=s.idx(x,y);
    let before=s.u.ecology_stats()[25..=26].to_vec();
    let original=botany::nutrient(s.u.cells[i].rb);
    assert!(original>0&&botany::nutrient(s.u.cells[i-1].rb)==0);
    start(on,true);botany::transport(&mut s.u);
    let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
    (json!({"state":proof_state(&s.u),"ledger":before,"owner":t.positions[i].unwrap()}),finish())
}

#[test]
#[ignore]
fn r173_original_stock_mineral_paths_guard() {
    let checks=[4usize,2,1,5,4,0];
    let mut raw=Vec::new();
    for case in 0..=6{
        let produce=|on|if case==6{guarded_live_family(on)}else{guarded_fixture(case,on)};
        let (off,no)=produce(false);let (on,tr)=produce(true);
        assert_eq!(off,on);assert!(no.is_none());
        let t=tr.unwrap();let id=on["owner"].as_u64().unwrap() as usize;
        let f=t.phase.get(&id).expect("whole actual parent has an observed living tissue");
        if case<=5{assert_eq!(f.class(),checks[case as usize]);}
        if case==0 {
            assert_eq!(f.paid,1);assert_eq!(on["physicalSoilMinerals"],json!(2));
        }else if case==1 {
            assert_eq!(f.dry,1);assert_eq!(f.paid,0);
            assert_eq!(t.rows[&id][&0].before_choice_n0[2],1);
        }else if case==2 {
            assert!(f.positive_soil.is_empty()&&f.paid==0);
            assert_eq!(t.rows[&id][&0].before_choice_n0[1],1);
        }else if case==3 {
            assert_eq!(f.capacity,1);assert_eq!(f.paid,0);
        }else if case==4 {
            let other=on["other"].as_u64().unwrap() as usize;
            assert_ne!(other,id);assert_eq!(f.exported,1);assert_eq!(t.phase[&other].received,1);
        }else if case==5 {
            assert!(f.warm_soil.is_empty()&&f.paid==0);
            assert_eq!(t.rows[&id][&0].before_choice_n0[0],1);
        }else{
            assert_eq!(f.internal_vertical,1);assert_eq!(f.exported,0);assert_eq!(f.received,0);
        }
        raw.push(json!({"case":case,"originalModeExact":true,"ledger":on["ledger"],"phase":f.evidence(),
          "decisions":t.rows.get(&id).and_then(|v|v.get(&0)).map(|d|d.before_choice_n0)}));
    }
    std::fs::write(std::env::var("R173_RESULT").unwrap(),serde_json::to_vec(&json!({"observerDidNotChangeRules":true,"cases":raw})).unwrap()).unwrap();
}
