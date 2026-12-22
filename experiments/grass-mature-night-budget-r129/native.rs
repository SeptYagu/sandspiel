use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
use crate::lifecycle::Stage;
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
const LIGHT:u8=crate::botany::LIGHT_MIN;

#[derive(Default)]
struct Survey {
    night:Option<(u32,u32,u32)>,
    windows:BTreeMap<(usize,usize),Window>,
    deaths:Vec<Endpoint>,
    lit_owners:BTreeSet<usize>,
    lit_receipts:Vec<(usize,usize,u32,u32,u32,u8,u8,u8)>,
}
#[derive(Clone,Copy)]
struct Window {
    begin:u32, last:u32, previous_energy:u8, first_e:u8,
    spent:u32, possible_saved:u32, continuous:bool, e_consistent:bool,
}
#[derive(Serialize)]
struct Endpoint {
    id:usize,coord:usize,tick:u32,origin:u8,route:&'static str,
    mature:bool,direct:bool,tissue_water:u8,pore:u8,energy:u8,light:u8,sky:u8,temp:i16,maintenance:u8,
    begin:Option<u32>,first_e:Option<u8>,paid:u32,possible_saved:u32,
    continuity:bool,plain_energy_story:bool,dawn:Option<u32>,future_stock_payment:Option<u32>,
    conservative_bridge:bool,
}
thread_local!{static OBS:RefCell<Option<Survey>>=const{RefCell::new(None)};}

fn direct(u:&Universe,i:usize)->(bool,u8){
    let h=u.height as usize;let n=u.cells.len();
    let lower=if i%h+1<h{Some(i+1)}else{None};
    let sides=[lower,i.checked_sub(h),if i+h<n{Some(i+h)}else{None}];
    let mut found=false;let mut peak=0;
    for k in sides.iter().flatten().copied(){
        if u.cells[k].species==Species::Soil&&u.temperatures[k]>0{
            found=true;peak=peak.max(u.cells[k].rb);
        }
    }
    (found,peak)
}
fn boundary(t:u32)->(u32,u32,u32){
    let no=t/DAY;let base=no*DAY;
    let dusk=(base..base+DAY).step_by(8).find(|&x|crate::climate::daylight(x)<LIGHT).unwrap();
    let dawn=(dusk+8..base+DAY+8).step_by(8).find(|&x|crate::climate::daylight(x)>=LIGHT).unwrap();
    (no,dusk,dawn)
}
fn keeping(v:&mut Survey,time:u32)->(u32,u32){
    let id=time/DAY;
    if v.night.map(|n|n.0)!=Some(id){
        v.windows.clear();
        v.night=Some(boundary(time));
    }
    let (_,dusk,dawn)=v.night.unwrap();(dusk,dawn)
}
fn origin(t:&Trial,id:usize)->u8{
    let r=&t.records[id];
    if r.arrival {return 3;}
    if r.parent.is_none(){return 0;}
    if let Some(a)=r.parent{
        let a=&t.records[a];
        if a.species==Species::Seed && !a.arrival && a.parent.is_none(){return 1;}
    }
    2
}
pub(crate) fn paid_window(u:&Universe,i:usize,stage:&Stage,suitable:bool,light:u8,maint:u8,w:u8){
    OBS.with(|slot|{
      let mut m=slot.borrow_mut();let Some(v)=m.as_mut()else{return;};
      let Some(t)=u.life_trial.as_ref()else{return;};
      let Some(owner)=t.positions[i]else{return;};
      let now=u.simulation_ticks;let (ds,da)=keeping(v,now);
      let key=(owner,i);
      let mature=matches!(stage,Stage::Mature);
      let e=u.cells[i].ra.min(100);
      if now<ds||now>=da{
        if (da..=da+1600).contains(&now)&&light>=LIGHT&&suitable&&mature&&w>0&&direct(u,i).0{
            if let Some(q)=v.windows.remove(&key){
                if q.continuous&&q.e_consistent&&q.last+16>=da&&q.spent>0{
                    v.lit_owners.insert(owner);
                    v.lit_receipts.push((owner,i,da,now,q.spent,light,w,origin(t,owner)));
                }
            }
        }
        return;
      }
      let ok=mature&&suitable&&light<LIGHT&&w>0&&direct(u,i).0;
      if !ok{
        if let Some(o)=v.windows.get_mut(&key){o.continuous=false;}
        return;
      }
      assert!(maint<=1);
      let pred=e.saturating_sub(maint);
      let skipped=if maint==1&&(now/8)%80==40 {1}else{0};
      if let Some(q)=v.windows.get_mut(&key){
          q.continuous&=now>q.last&&now-q.last<=16;
          q.e_consistent&=e==q.previous_energy;
          q.last=now;q.previous_energy=pred;q.spent+=u32::from(maint);q.possible_saved+=skipped;
      }else{
          v.windows.insert(key,Window{begin:now,last:now,previous_energy:pred,first_e:e,spent:u32::from(maint),
              possible_saved:skipped,continuous:now-ds<=32,e_consistent:true});
      }
    });
}
pub(crate) fn end_window(u:&Universe,i:usize,stage:&Stage,suitable:bool,light:u8,maint:u8,w:u8){
    OBS.with(|slot|{
      let mut m=slot.borrow_mut();let Some(v)=m.as_mut()else{return;};
      let Some(t)=u.life_trial.as_ref()else{return;};
      let Some(owner)=t.positions[i]else{return;};
      let r=&t.records[owner];
      if r.parts[0]!=1{return;}
      assert_eq!(r.species,Species::Plant);assert!(r.finish.is_none());
      let tick=u.simulation_ticks;let (ds,da)=keeping(v,tick);
      let sky=crate::climate::daylight(tick);let temp=u.temperatures[i];let (warm,pore)=direct(u,i);
      let astro=suitable&&light<LIGHT&&sky<LIGHT&&(ds..da).contains(&tick);
      let stage_mature=matches!(stage,Stage::Mature);
      let route=if !suitable{"thermal"}else if light>=LIGHT{"lit"}else if astro{"astronomical"}else{"local_shade"};
      let win=v.windows.remove(&(owner,i));
      let future=if astro{Some(((da-1)/320).saturating_sub(tick/320))}else{None};
      let continuous=win.is_some_and(|x|x.continuous&&x.last==tick);
      let clean=win.is_some_and(|x|x.e_consistent);
      let saved=win.map_or(0,|x|x.possible_saved);
      let bridge=astro&&stage_mature&&warm&&w>0&&continuous&&clean&&future.is_some_and(|debt|saved>debt);
      v.deaths.push(Endpoint{
        id:owner,coord:i,tick,origin:origin(t,owner),route,mature:stage_mature,direct:warm,
        tissue_water:w,pore,energy:u.cells[i].ra,light,sky,temp,maintenance:maint,
        begin:win.map(|x|x.begin),first_e:win.map(|x|x.first_e),paid:win.map_or(0,|x|x.spent),possible_saved:saved,
        continuity:continuous,plain_energy_story:clean,dawn:if astro{Some(da)}else{None},future_stock_payment:future,
        conservative_bridge:bridge,
      });
    });
}
fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
      "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
      "grassBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
      "arrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn init(label:&str)->(Scenario,Value){
    use Species::*;
    if label.starts_with("f0-"){
        let (rng,d,tmp,web)=match label{"f0-s"=>(36859313,0,19,false),"f0-u"=>(876737321,10,25,true),_=>panic!("bad founder")};
        let mut s=Scenario::new(301,17);s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(rng);s.soil(0,10,301,16,4,crate::soil::INITIAL_FERTILITY);
        for x in 0..301{s.set(x,16,Wall);}
        for p in 0..100{s.set_with(1+3*p,9,Plant,55,crate::botany::pack(1,1));}
        if web{
            for p in 0..10{let x=3+30*p;s.set(x,9,Wood);s.set_with(x+6,9,Organic,crate::botany::pack(2,4),0);
                s.set(x+12,9,Water);s.set(x+18,8,Mite);}
            for x in [35,185]{s.set(x,8,Predator);}
        }
        s.u.temperatures.fill(tmp);
        s.u.restore_simulation_ticks(d*DAY);Trial::start(&mut s.u,false);
        for p in 0..100{let k=s.idx(1+3*p,9);lifecycle::born(&mut s.u,k);}
        assert_eq!(s.count(Plant),100);
        let a=s.u.ecology_stats();return(s,json!({"label":label,"f0":true,"n":301,"h":17,"openingTick":d*DAY,
            "evolution":rng,"W":a[25],"N":a[26],"wetMixed":web}));
    }
    let p=PathBuf::from(env::var("R129_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));let n=m["n"].as_u64().unwrap() as usize;
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
       let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("invalid v1 open")};
       s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
       s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let a=s.u.ecology_stats();
    assert_eq!([a[25],a[26],a[Seed as usize]].map(u64::from),["W","N","Seed"].map(|k|m[k].as_u64().unwrap()));
    (s,m)
}
#[test]
#[ignore]
fn r129_native_current_overnight_budget(){
    let label=env::var("R129_CASE").unwrap();let arm=env::var("R129_ARM").unwrap();
    let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("bad arm")};
    let (mut s,m)=init(&label);let opening=s.u.simulation_ticks;
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    OBS.with(|z|*z.borrow_mut()=on.then(Survey::default));
    let mut checkpoint=Vec::new();
    for d in 0..=END{
        if d>0{s.run(DAY);}
        let u=&s.u;let tt=u.life_trial.as_ref().unwrap();tt.audit(u);assert!(!tt.no_expiry);
        assert_eq!(u.simulation_ticks,opening+d*DAY);assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
        checkpoint.push((u.simulation_ticks,state(u),u.simulation_random_state(),budget.clone(),
           u.natural_colony_arrivals(),u.grass_seed_birth_observation()));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let trace=OBS.with(|z|z.borrow_mut().take()).map(|v|{
        let actual=v.deaths.iter().map(|r|r.id).collect::<BTreeSet<_>>();
        let official=t.records.iter().enumerate().filter_map(|(i,r)|{
            if r.species==Species::Plant && r.finish.is_some_and(|(_,a)|a==Outcome::Exhausted){Some(i)}else{None}
        }).collect::<BTreeSet<_>>();
        assert_eq!(actual,official);assert_eq!(v.deaths.len(),official.len());
        for r in &v.deaths{let a=&t.records[r.id];assert_eq!(a.finish,Some((r.tick,Outcome::Exhausted)));
           assert_eq!(a.endpoint.unwrap().0,r.coord);}
        json!({"deaths":v.deaths,"liveLitOwners":v.lit_owners,"liveLitReceipts":v.lit_receipts})
    });
    let q=json!({"case":label,"arm":arm,"normal":!t.no_expiry,"opening":m,"out":checkpoint,"trace":trace});
    fs::write(env::var("R129_RESULT").unwrap(),serde_json::to_vec(&q).unwrap()).unwrap();
}
fn fixture(e:u8,w:u8)->Scenario{
    let mut s=Scenario::new(11,9);s.u.test_shared_bed=true;
    s.set_with(5,4,Species::Plant,e,crate::botany::pack(w,0));s.set_with(5,5,Species::Soil,2,3);
    s.u.temperatures.fill(18);
    Trial::start(&mut s.u,false);
    let i=s.idx(5,4);lifecycle::born(&mut s.u,i);
    s
}
#[test]
#[ignore]
fn r129_actual_night_guard(){
    let mut result=Vec::new();
    for (name,e,w,shade,bridge) in [("real-valid-short-dawn",17,2,false,true),
        ("long-insufficient-night",5,2,false,false),("wn-dry-negative",17,0,false,false),
        ("daytime-physical-shade",1,2,true,false),("true-live-to-local-light",25,2,false,false)]{
        let mut s=fixture(e,w);let i=s.idx(5,4);let budget=s.u.ecology_stats()[25..=26].to_vec();
        let (_,ds,da)=boundary(DAY+2240);
        OBS.with(|z|*z.borrow_mut()=Some(Survey::default()));
        let (first,last)=if shade{(DAY+320,DAY+320)}else{(ds,da)};
        for tick in (first..=last).step_by(8){
            s.u.simulation_ticks=tick;s.u.thermal_tick=tick as u8;
            crate::botany::step_cell(&mut s.u,5,4,if shade{0}else{crate::climate::daylight(tick)});
            if s.u.cells[i].species!=Species::Plant{break;}
        }
        let d=OBS.with(|z|z.borrow_mut().take().unwrap());
        assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let living=name=="true-live-to-local-light";
        assert_eq!(d.deaths.len(),usize::from(!living),"{name}");
        assert_eq!(d.liveLit().len(),usize::from(living),"{name}");
        if let Some(x)=d.deaths.first(){assert_eq!(x.conservative_bridge,bridge,"{name}");if shade{assert_eq!(x.route,"local_shade");}}
        result.push(json!({"name":name,"targetAt":i,"deaths":d.deaths,"localLight":d.lit_receipts}));
    }
    fs::write(env::var("R129_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
impl Survey {fn liveLit(&self)->&BTreeSet<usize>{&self.lit_owners}}
