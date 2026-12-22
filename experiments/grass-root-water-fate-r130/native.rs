use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const PHASE:u32=DAY/8;
const END:u32=42;
const CONTACT:usize=0;
const WET:usize=1;
const DIRECT:usize=2;
const CAPILLARY:usize=3;
const STEAM:usize=4;
const RECEIVED:usize=5;
const DONATED:usize=6;
const INSIDE:usize=7;
const K:usize=8;

#[derive(Default)]
struct Survey { active:BTreeMap<usize,History>, deaths:Vec<Exit> }
#[derive(Default)]
struct History { bins:VecDeque<Bin>, last:[Option<u32>;K] }
struct Bin { p:u32, values:[u32;K] }
#[derive(Serialize)]
struct Exit {
    owner:usize,cell:usize,tick:u32,origin:u8,age:u32,mature:bool,suitable:bool,light:u8,
    tissue_water:u8,energy_before:u8,direct_soil_at_end:bool,
    previous_16:[u32;K],current_partial:[u32;K],last_events:[Option<u32>;K],
}
thread_local!{static TRACE:RefCell<Option<Survey>>=const{RefCell::new(None)};}
fn log(s:&mut Survey,owner:usize,at:u32,k:usize,v:u32){
    let p=at/PHASE;let w=s.active.entry(owner).or_default();
    while w.bins.front().is_some_and(|b|b.p+16<p){w.bins.pop_front();}
    if w.bins.back().map(|b|b.p)!=Some(p){w.bins.push_back(Bin{p,values:[0;K]});}
    w.bins.back_mut().unwrap().values[k]+=v;w.last[k]=Some(at);
}
pub(crate) fn contact(u:&Universe,plant:usize,soil:usize){
    TRACE.with(|z|if let Some(s)=z.borrow_mut().as_mut(){
        let Some(t)=u.life_trial.as_ref()else{return;};let o=t.positions[plant].expect("live root owner");
        assert_eq!(u.cells[plant].species,Species::Plant);assert_eq!(u.cells[soil].species,Species::Soil);
        assert!(u.temperatures[soil]>0);
        let now=u.simulation_ticks;log(s,o,now,CONTACT,1);
        if u.cells[soil].rb>0{log(s,o,now,WET,1);}
    });
}
pub(crate) fn paid(u:&Universe,plant:usize,soil:usize,capillary:bool){
    TRACE.with(|z|if let Some(s)=z.borrow_mut().as_mut(){
        let Some(t)=u.life_trial.as_ref()else{return;};let o=t.positions[plant].expect("actual receiving owner");
        assert_eq!(u.cells[soil].species,Species::Soil);assert!(u.temperatures[soil]>0);
        assert!(u.cells[soil].rb<crate::soil::CAPACITY);
        log(s,o,u.simulation_ticks,if capillary{CAPILLARY}else{DIRECT},1);
    });
}
pub(crate) fn tissue_flow(u:&Universe,from:usize,to:usize,v:u8){
    TRACE.with(|z|if let Some(s)=z.borrow_mut().as_mut(){
        let Some(t)=u.life_trial.as_ref()else{return;};
        let (a,b)=(t.positions[from].expect("paying grown plant"),t.positions[to].expect("receiving grown plant"));
        assert_eq!(v,1);
        if a==b{log(s,a,u.simulation_ticks,INSIDE,v as u32);}
        else {log(s,a,u.simulation_ticks,DONATED,v as u32);log(s,b,u.simulation_ticks,RECEIVED,v as u32);}
    });
}
pub(crate) fn steam(u:&Universe,from:usize,to:usize){
    TRACE.with(|z|if let Some(s)=z.borrow_mut().as_mut(){
        let Some(t)=u.life_trial.as_ref()else{return;};let a=t.positions[from].expect("evaporating owner");
        assert_eq!(u.cells[from].species,Species::Plant);
        assert_eq!(u.cells[to].species,Species::Steam);
        log(s,a,u.simulation_ticks,STEAM,1);
    });
}
fn origin(t:&Trial,i:usize)->u8{
    let a=&t.records[i];
    if a.arrival{return 3;}
    if let Some(j)=a.parent{
        let b=&t.records[j];
        if b.species==Species::Seed && b.parent.is_none() && !b.arrival{return 1;}
        return 2;
    }
    0
}
pub(crate) fn end(u:&Universe,i:usize,mature:bool,suitable:bool,light:u8,w:u8){
    TRACE.with(|z|if let Some(s)=z.borrow_mut().as_mut(){
        let Some(t)=u.life_trial.as_ref()else{return;};let a=t.positions[i].expect("real exhausting plant");
        let r=&t.records[a];if r.parts[0]!=1{return;}
        assert_eq!(r.species,Species::Plant);assert!(r.finish.is_none());
        let now=u.simulation_ticks;let phase=now/PHASE;
        let mut full=[0u32;K];let mut partial=[0u32;K];let mut last=[None;K];
        if let Some(prior)=s.active.remove(&a){
            for k in prior.bins{
                if k.p==phase{partial=k.values;}
                else if k.p+16>=phase{for j in 0..K{full[j]+=k.values[j];}}
            }
            last=prior.last;
        }
        let h=u.height as usize;
        let anchor=[if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
         if i+h<u.cells.len(){Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}];
        let direct=anchor.iter().flatten().any(|&j|u.cells[j].species==Species::Soil&&u.temperatures[j]>0);
        s.deaths.push(Exit{owner:a,cell:i,tick:now,origin:origin(t,a),age:now-r.birth,
            mature,suitable,light,tissue_water:w,energy_before:u.cells[i].ra,direct_soil_at_end:direct,
            previous_16:full,current_partial:partial,last_events:last});
    });
}
fn digest(u:&Universe)->String{
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
      "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
      "grassBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
      "arrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn read_stock(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R130_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));let n=m["n"].as_u64().unwrap() as usize;
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("stock cells")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let q=s.u.ecology_stats();
    assert_eq!([q[25],q[26],q[Seed as usize],q[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m)
}
#[test]
#[ignore]
fn r130_native_plant_water_fate(){
    let label=env::var("R130_CASE").unwrap();let arm=env::var("R130_ARM").unwrap();
    let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
    let (mut s,m)=read_stock(&label);
    let initial=s.u.simulation_ticks;let w=s.u.ecology_stats()[25..=26].to_vec();
    TRACE.with(|t|*t.borrow_mut()=on.then(Survey::default));
    let mut proof=Vec::new();
    for day in 0..=END{
        if day>0{s.run(DAY);}
        let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);
        assert!(!tr.no_expiry);assert_eq!(u.simulation_ticks,initial+day*DAY);
        assert_eq!(&u.ecology_stats()[25..=26],w.as_slice());
        proof.push((u.simulation_ticks,digest(u),u.simulation_random_state(),w.clone()));
    }
    let tr=s.u.life_trial.as_ref().unwrap();
    let logs=TRACE.with(|t|t.borrow_mut().take()).map(|s|{
        let endpoints=tr.records.iter().enumerate().filter_map(|(i,r)|{
            if r.species==Species::Plant&&r.finish.is_some_and(|(_,why)|why==Outcome::Exhausted){Some(i)}else{None}
        }).collect::<BTreeSet<_>>();
        assert_eq!(s.deaths.iter().map(|r|r.owner).collect::<BTreeSet<_>>(),endpoints);
        assert_eq!(s.deaths.len(),endpoints.len());
        for r in &s.deaths{
            let t=&tr.records[r.owner];assert_eq!(t.finish,Some((r.tick,Outcome::Exhausted)));
            assert_eq!(t.endpoint.unwrap().0,r.cell);assert_eq!(t.birth+r.age,r.tick);
        }
        s.deaths
    });
    let q=json!({"case":label,"arm":arm,"opening":m,"stockNormalAges":!tr.no_expiry,"points":proof,"exits":logs});
    fs::write(env::var("R130_RESULT").unwrap(),serde_json::to_vec(&q).unwrap()).unwrap();
}

fn enabled(){TRACE.with(|z|*z.borrow_mut()=Some(Survey::default()));}
fn fixed(plant_w:u8,ground_w:u8)->Scenario{
    let mut s=Scenario::new(6,8);
    s.set_with(2,3,Species::Plant,50,crate::botany::pack(plant_w,1));
    s.set_with(2,4,Species::Soil,3,ground_w);
    s.u.temperatures.fill(18);
    s
}
fn start(s:&mut Scenario){Trial::start(&mut s.u,false);let j=s.idx(2,3);lifecycle::born(&mut s.u,j);enabled();}
fn take(k:usize,owner:usize)->u32{
    TRACE.with(|z|z.borrow().as_ref().unwrap().active.get(&owner).and_then(|x|x.bins.back()).map_or(0,|x|x.values[k]))
}
fn pay_ledger(s:&Scenario)->Vec<u32>{s.u.ecology_stats()[25..=26].to_vec()}
#[test]
#[ignore]
fn r130_actual_stock_root_routes_guard(){
    use Species::*;
    let mut results=Vec::new();
    let mut s=fixed(0,2);start(&mut s);let w=pay_ledger(&s);let i=s.idx(2,3);let soil=s.idx(2,4);
    crate::botany::transport(&mut s.u);
    assert_eq!(s.u.cells[soil].rb,1);assert_eq!(crate::botany::water(s.u.cells[i].rb),1);
    assert_eq!([take(CONTACT,0),take(WET,0),take(DIRECT,0),take(CAPILLARY,0)],[1,1,1,0]);
    assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_direct","wn":w,"paid":1,"leftRealSoil":1}));
    let tick=(DAY..2*DAY).step_by(8).find(|&t|crate::climate::daylight(t)>=crate::botany::LIGHT_MIN
       &&crate::botany::transpiration_window(i,(t/8) as usize)).unwrap();
    s.u.simulation_ticks=tick;
    crate::botany::step_cell(&mut s.u,2,3,crate::climate::daylight(tick));
    assert_eq!(s.count(Steam),1);assert_eq!(take(STEAM,0),1);assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_vapor","wn":w,"sent":1,"tick":tick}));
    let mut s=fixed(0,0);s.set_with(2,5,Soil,3,2);s.u.temperatures.fill(18);
    start(&mut s);let w=pay_ledger(&s);let deep=s.idx(2,5);let i=s.idx(2,3);
    crate::botany::transport(&mut s.u);
    assert_eq!(s.u.cells[deep].rb,1);assert_eq!(crate::botany::water(s.u.cells[i].rb),1);
    assert_eq!([take(CONTACT,0),take(WET,0),take(DIRECT,0),take(CAPILLARY,0)],[1,0,0,1]);
    assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_contiguous","wn":w,"paid":1,"leftRealSource":1}));
    let mut s=fixed(0,0);
    s.set_with(1,3,Plant,55,crate::botany::pack(4,1));s.set_with(1,4,Soil,4,0);
    s.u.temperatures.fill(18);start(&mut s);let w=pay_ledger(&s);
    let (a,b)=(s.idx(1,3),s.idx(2,3));
    crate::botany::transport(&mut s.u);
    assert_eq!([crate::botany::water(s.u.cells[a].rb),crate::botany::water(s.u.cells[b].rb)],[3,1]);
    assert_eq!([take(DONATED,0),take(RECEIVED,1),take(INSIDE,0)],[1,1,0]);assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_two_owners","wn":w,"from":0,"to":1,"actual":1}));
    let mut s=fixed(4,0);
    s.set_with(2,2,Soil,3,2);s.u.temperatures.fill(18);start(&mut s);let w=pay_ledger(&s);
    let (parent,shoot)=(s.idx(2,3),s.idx(2,2));
    let (mut aw,mut n,mut e)=(4,1,55);
    assert!(crate::sprout::extend(&mut s.u,parent,3,&mut aw,&mut n,&mut e));
    s.u.cells[parent].rb=crate::botany::pack(aw,n);s.u.cells[parent].ra=e;
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[shoot],Some(0));
    assert_eq!(pay_ledger(&s),w);
    crate::botany::transport(&mut s.u);
    assert_eq!(take(INSIDE,0),1);assert_eq!(take(DONATED,0),0);assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_same_owner","wn":w,"owner":0,"actual":1}));
    let mut s=fixed(0,0);
    s.set_with(2,4,Organic,crate::botany::pack(2,3),0);s.u.temperatures.fill(18);
    start(&mut s);let w=pay_ledger(&s);let i=s.idx(2,3);s.u.cells[i].ra=1;
    let tick=(DAY..DAY+64).step_by(8).find(|&t|(t as usize/8+i)%8==0).unwrap();
    s.u.simulation_ticks=tick;
    crate::botany::step_cell(&mut s.u,2,3,crate::climate::daylight(tick));
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[0].finish,Some((tick,Outcome::Exhausted)));
    let d=TRACE.with(|z|z.borrow_mut().take().unwrap());
    assert_eq!(d.deaths.len(),1);
    let r=&d.deaths[0];assert!(!r.direct_soil_at_end);assert_eq!(r.previous_16,[0;K]);assert_eq!(r.current_partial,[0;K]);
    assert_eq!(pay_ledger(&s),w);
    results.push(json!({"name":"actual_lit_terminal_without_soil","wn":w,"terminal":r}));
    fs::write(env::var("R130_RESULT").unwrap(),serde_json::to_vec(&results).unwrap()).unwrap();
}
