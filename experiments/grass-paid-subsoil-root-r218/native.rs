use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};
thread_local!{static OBS:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};}
fn mode(x:bool){OBS.with(|r|*r.borrow_mut()=x.then(Vec::new));}
fn take()->Option<Vec<Value>>{OBS.with(|r|r.borrow_mut().take())}
pub(crate) fn enabled()->bool{OBS.with(|r|r.borrow().is_some())}
pub(crate) fn place(u:&mut Universe,i:usize,n:&mut u8,e:&mut u8){
    use Species::*;
    let h=u.height as usize;let x=i/h;let y=i%h;
    if *e<65||*n==0||x==0||x+1>=u.width as usize||y+2>=h{return;}
    let j=i+1;let k=i+2;
    let top=u.cells[j];let deep=u.cells[k];
    if top.species!=Soil||top.ra!=0||top.rb==0||top.rb>=botany::MAX_WATER||u.temperatures[j]<=0{return;}
    if deep.species!=Soil||deep.ra<2||deep.rb==0||u.temperatures[k]<=0{return;}
    if u.cells[j-h].species!=Soil||u.cells[j+h].species!=Soil{return;}
    // A previously created buried tip cannot extend down again in the same stable soil.
    if u.cells[i-h].species==Soil&&u.cells[i+h].species==Soil{return;}
    assert_eq!(u.cells[i].species,Plant);
    let old_e=*e;let old_n=*n;
    *n-=1;*e-=18;
    let owner=u.life_trial.as_ref().unwrap().positions[i].unwrap();
    super::grow(u,i,j,Plant,false);
    u.marks.write(j);
    u.cells[j]=Cell{species:Plant,ra:18,rb:botany::pack(top.rb,0),clock:u.generation.wrapping_add(1)};
    u.birth[j]=u.birth[i];
    u.grass_mineral_flow.record(crate::grass_mineral_flow::Event::ReserveToTissue);
    assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(owner));
    OBS.with(|o|o.borrow_mut().as_mut().unwrap().push(json!({"owner":owner,"shoot":i,"root":j,"deeper":k,
      "oldSoil":top,"oldDeep":deep,"energy":[old_e,*e],"reserve":[old_n,*n],"rootWater":top.rb,
      "unchangedTemp":u.temperatures[j],"clock":u.simulation_ticks})));
}
fn full_field_state(u:&Universe)->String{
    let data=json!({"seedBirth":u.grass_seed_birth_observation(),"grassGermination":u.grass_germination_observation(),"physical":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "weather":u.weather_checkpoint(),"parked":u.shared_bed_checkpoint(),"rng":u.simulation_random_state(),
       "actualLineage":u.life_trial.as_ref().unwrap(),"waterFlow":u.water_flow_observation(),
       "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
       "animalDeath":u.animal_death_observation(),"trueAmbients":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}

fn fixture(tag:&str,seed:u32)->(Scenario,usize,usize,usize){
    use Species::*;
    let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);s.u.temperatures.fill(20);
    let (x,y)=(4,3);let i=s.idx(x,y);let j=i+1;let k=i+2;
    let who=if tag=="lamp"{crate::climate::DAY_TICKS/2}else{8};
    s.u.restore_simulation_ticks(who);s.set_with(x,y,Plant,85,botany::pack(2,if tag=="no-N"{0}else{2}));
    s.set(x,y-1,if tag=="original-branch"{Empty}else{Gas});
    s.set(x-1,y,Stone);s.set(x+1,y,Stone);
    if tag=="buried"{s.set_with(x-1,y,Soil,3,3);s.set_with(x+1,y,Soil,3,3);}
    let w=match tag{"dry"=>0,"saturated"=>6,"wet-mirror"=>4,_=>2};
    s.set_with(x,y+1,Soil,if tag=="original-N"{3}else{0},w);
    if tag=="frozen"{s.u.temperatures[j]=0;}
    if tag=="no-floor"{s.set(x,y+2,Stone);}else{s.set_with(x,y+2,Soil,9,5);}
    s.set_with(x-1,y+1,Soil,4,3);s.set_with(x+1,y+1,Soil,4,3);
    let left=s.idx(x-1,y+1);let right=s.idx(x+1,y+1);
    // True physical shoulders remain present but cannot pay for the new root uptake in the guard.
    s.u.temperatures[left]=-1;s.u.temperatures[right]=-1;
    Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);s.u.start_grass_mineral_flow_observation();
    assert_eq!(s.u.life_trial.as_ref().unwrap().records.len(),1);
    assert_eq!(s.u.cells[j].species,Soil);
    (s,i,j,k)
}
fn one(s:&mut Scenario){
    let light=crate::climate::light_at(&s.u,4,3);
    s.u.marks.clear();botany::step_cell(&mut s.u,4,3,light);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
#[test]
#[ignore]
fn r218_real_subsoil_tip_existing_shoot(){
    use Species::*;
    let mut rows=Vec::new();
    for tag in ["positive","wet-mirror","dry","saturated","frozen","no-floor","no-N","buried","original-N","lamp","original-branch"]{
        let positive=matches!(tag,"positive"|"wet-mirror");
        let seed=if tag=="original-branch"{(1..250).find(|&v|{
            let(mut q,_,_,_)=fixture(tag,v);mode(false);one(&mut q);q.u.cells[q.idx(4,2)].species==Plant
        }).expect("stock actually produced an ordinary real paid shoot")}else{773143};
        let (mut a,i,j,k)=fixture(tag,seed);let (mut b,_,_,_)=fixture(tag,seed);
        let budget=a.u.ecology_stats()[25..=26].to_vec();assert_eq!(full_field_state(&a.u),full_field_state(&b.u));
        let sunny=crate::climate::light_at(&a.u,4,3);
        assert_eq!(sunny>=botany::LIGHT_MIN,tag!="lamp");
        mode(false);one(&mut a);assert!(take().is_none());
        mode(true);one(&mut b);let actual=take().unwrap();
        assert_eq!(&a.u.ecology_stats()[25..=26],budget.as_slice());
        assert_eq!(&b.u.ecology_stats()[25..=26],budget.as_slice());
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        let mut source=None;
        if positive{
           assert_eq!(actual.len(),1);
           assert_eq!(a.u.cells[j].species,Soil);
           assert_eq!(b.u.cells[j].species,Plant);
           assert_eq!(b.u.cells[j].ra,18);
           assert_eq!(botany::water(b.u.cells[j].rb),a.u.cells[j].rb);
           assert_eq!(botany::nutrient(b.u.cells[j].rb),0);
           assert_eq!(b.u.cells[i].ra+18,a.u.cells[i].ra);
           assert_eq!(b.u.cells[i].rb+16,a.u.cells[i].rb);
           assert_eq!(a.u.temperatures,b.u.temperatures);
           assert_eq!(a.u.birth[i],b.u.birth[i]);assert_eq!(b.u.birth[i],b.u.birth[j]);
           assert!(a.u.cells.iter().enumerate().all(|(id,c)|id==i||id==j||*c==b.u.cells[id]));
           let life=b.u.life_trial.as_ref().unwrap();
           assert_eq!(life.records.len(),1);assert_eq!(life.positions[i],life.positions[j]);
           assert_eq!(b.u.cells[i].species,Plant);assert_eq!(a.u.cells[k],b.u.cells[k]);
           let old=a.u.cells[k];a.u.simulation_ticks+=8;b.u.simulation_ticks+=8;
           a.u.marks.clear();b.u.marks.clear();
           botany::transport(&mut a.u);botany::transport(&mut b.u);
           let new=b.u.cells[k];assert_eq!(old,a.u.cells[k]);
           assert_eq!((new.species,new.ra+1,new.rb+1),(Soil,old.ra,old.rb));
           assert_eq!(botany::nutrient(b.u.cells[j].rb),1);
           assert!(b.u.rooted_plants[j]&&b.u.rooted_plants[i]);
           assert_eq!(b.u.cells[i].species,Plant);assert_eq!(b.u.cells[j].species,Plant);
           let life=b.u.life_trial.as_ref().unwrap();life.audit(&b.u);
           assert_eq!(life.records.len(),1);assert_eq!(life.positions[i],life.positions[j]);
           assert_eq!(&a.u.ecology_stats()[25..=26],budget.as_slice());
           assert_eq!(&b.u.ecology_stats()[25..=26],budget.as_slice());
           source=Some(json!([old,new]));
        }else{
           assert!(actual.is_empty());
           assert_eq!(full_field_state(&a.u),full_field_state(&b.u));
           if tag=="original-branch"{assert_eq!(a.u.cells[a.idx(4,2)].species,Plant);}
        }
        rows.push(json!({"mode":tag,"native":true,"positive":positive,"budget":budget,"actual":actual,"deepRealTransfer":source}));
    }
    let x=json!({"cases":rows,"noSpeciesOrState":true,"notFieldEvidence":true,"notRelease":true});
    fs::write(env::var("R218_RESULT").unwrap(),serde_json::to_vec(&x).unwrap()).unwrap();
}
