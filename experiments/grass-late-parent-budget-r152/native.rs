use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=45;
#[derive(Clone)]
struct Bin {h:[u32;64],b:[u32;64], paid_leaves:u32}
impl Default for Bin {fn default()->Self{Self{h:[0;64],b:[0;64],paid_leaves:0}}}
#[derive(Default)]
struct Survey {
    controlled:bool, start:u32, by_owner:BTreeMap<usize,BTreeMap<u32,Bin>>,
    emitted:Vec<(usize,usize,u32,usize,u8)>
}
thread_local!{static TRACE:RefCell<Option<Survey>>=const{RefCell::new(None)};}
fn select(t:&Trial,owner:usize,controlled:bool)->bool {
    let r=&t.records[owner];
    r.species==Species::Plant && !r.arrival && if controlled {r.parent.is_none()} else {
       r.parent.is_some_and(|i|{let p=&t.records[i];p.species==Seed && p.parent.is_none() && !p.arrival})
    }
}
fn mask(flags:[bool;6])->usize {
    flags.iter().enumerate().fold(0,|bits,(index,&ok)|bits|(usize::from(!ok)<<index))
}
pub(crate) fn at_decision(u:&Universe,i:usize,x:usize,y:usize,h:usize,suitable:bool,lit:bool,
                head_age:bool,branch_age:bool,e:u8,n:u8,phase:usize,generous:bool, ns:[Option<usize>;4]){
    if !branch_age{return;}
    TRACE.with(|t|if let Some(m)=t.borrow_mut().as_mut(){
        let Some(q)=u.life_trial.as_ref() else{return;};
        let owner=q.positions[i].expect("actual settled reproductive-stage tissue");
        if !select(q,owner,m.controlled){return;}
        let crown=y>0&&y+1<h&&u.cells[i+1].species==Plant &&
            matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas);
        let time=(x+(u.simulation_ticks/DAY) as usize)%4==0
            && (phase+x*13)%(if generous{96}else{192})==0;
        let tip=[ns[3],ns[1],ns[2]].iter().flatten().any(|&j|u.cells[j].species==Species::Empty);
        let head=mask([head_age,suitable,lit,e>=12,crown,time]);
        let branch=mask([branch_age,suitable,lit,e>=(if generous{77}else{85}),n>0,tip]);
        let data=m.by_owner.entry(owner).or_default().entry((u.simulation_ticks-m.start)/DAY).or_default();
        data.h[head]+=1;
        // A committed head returns from step_cell before stock branch RNG.
        if head!=0{data.b[branch]+=1;}
    });
}
pub(crate) fn birth(u:&Universe,at:usize,route:u8){
    TRACE.with(|t|if let Some(m)=t.borrow_mut().as_mut(){
        let Some(q)=u.life_trial.as_ref() else{return;};
        assert_eq!(u.cells[at].species,Seed);
        let j=q.positions[at].expect("actual newly written seed");
        let rhs=&q.records[j];let owner=rhs.parent.expect("true seed parent");
        assert_eq!(rhs.species,Seed);
        assert_eq!(rhs.birth,u.simulation_ticks);
        if select(q,owner,m.controlled){m.emitted.push((owner,j,rhs.birth,at,route));}
    });
}
pub(crate) fn paid_leaf(u:&Universe,at:usize){
    TRACE.with(|t|if let Some(m)=t.borrow_mut().as_mut(){
        let Some(q)=u.life_trial.as_ref() else{return;};
        assert_eq!(u.cells[at].species,Plant);
        let o=q.positions[at].expect("real clonal leaf in exact paid branch");
        if select(q,o,m.controlled) {
           m.by_owner.entry(o).or_default().entry((u.simulation_ticks-m.start)/DAY).or_default().paid_leaves+=1;
        }
    });
}
fn observe(on:bool,controlled:bool,start:u32){TRACE.with(|t|*t.borrow_mut()=on.then(||Survey{controlled,start,..Survey::default()}));}
fn take()->Option<Survey>{TRACE.with(|t|t.borrow_mut().take())}

fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
     "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
     "track":u.life_trial,"bed":u.shared_bed_checkpoint(),"waterFlow":u.water_flow_observation(),
     "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
     "animalDeath":u.animal_death_observation(),"grassBirth":u.grass_seed_birth_observation(),
     "germ":u.grass_germination_observation(),"arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(1190394981u32,0,0,false), "f0-w-u"=>(2704511759,10,8,true),
          _=>panic!("invalid controlled fixture")};
       let (n,h,y)=(301,17,9);
       let mut s=Scenario::new(n,h);s.u.test_shared_bed=true;
       s.u.seed_initial_simulation(rng);
       s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
       for x in 0..n {s.set(x,16,Wall);}
       for k in 0..100 {s.set_with(1+3*k,y,Plant,55,crate::botany::pack(1,1));}
       if web{
          for patch in 0..10{
              let x=3+30*patch;s.set(x,y,Wood);
              s.set_with(x+6,y,Organic,crate::botany::pack(2,4),0);
              s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
          }
          for x in [35,185]{s.set(x,y-1,Predator);}
       }
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R152_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m,false)
}
fn closure(t:&Trial,m:&Survey)->BTreeMap<usize,Vec<(usize,u32)>>{
    let mut by:BTreeMap<usize,Vec<(usize,u32)>>=BTreeMap::new();
    let gold=t.records.iter().enumerate().filter_map(|(id,r)|{
        let o=r.parent?;
        if r.species==Seed && !r.arrival && select(t,o,m.controlled){
            by.entry(o).or_default().push((id,r.birth));
            Some((o,id,r.birth))
        }else{None}
    }).collect::<BTreeSet<_>>();
    let got=m.emitted.iter().map(|&(o,id,at,_,tag)|{assert!(tag<=1);(o,id,at)}).collect::<BTreeSet<_>>();
    assert_eq!(gold,got);assert_eq!(gold.len(),m.emitted.len());
    let head_a=m.emitted.iter().filter(|r|r.4==0).count() as u64;
    let head_b=m.by_owner.values().flat_map(|bins|bins.values()).map(|b|b.h[0] as u64).sum::<u64>();
    assert_eq!(head_a,head_b);
    by
}
#[test]
#[ignore]
fn r152_stock_parent_quiet_body(){
    let label=env::var("R152_CASE").unwrap();let arm=env::var("R152_ARM").unwrap();
    let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
    let (mut s,opening,controlled)=open(&label);
    let start=s.u.simulation_ticks;
    let w=s.u.ecology_stats()[25..=26].to_vec();
    s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
    observe(on,controlled,start);
    let mut proof=Vec::new();
    for day in 0..=END{
       if day>0{s.run(DAY);}
       let u=&s.u;let tr=u.life_trial.as_ref().unwrap();
       tr.audit(u);assert!(!tr.no_expiry);
       assert_eq!(u.simulation_ticks,start+day*DAY);
       assert_eq!(&u.ecology_stats()[25..=26],w.as_slice());
       proof.push((day,u.simulation_ticks,digest(u),u.simulation_random_state(),w.clone()));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let trace=take().map(|m|{
        let by=closure(t,&m);
        let owners=t.records.iter().enumerate().filter_map(|(id,r)|{
           if !select(t,id,controlled){return None;}
           let day=m.by_owner.get(&id).into_iter().flat_map(|v|v.iter())
               .map(|(d,b)|json!([d,b.h.as_slice(),b.b.as_slice(),b.paid_leaves])).collect::<Vec<_>>();
           Some(json!({"id":id,"planted":r.birth,"terminal":r.finish.map(|(v,k)|(v,format!("{:?}",k))),
               "children":by.get(&id).cloned().unwrap_or_default(),"days":day}))
        }).collect::<Vec<_>>();
        if controlled {assert_eq!(owners.len(),100);assert!(owners.iter().all(|r|!r["terminal"].is_null()));}
        json!({"owners":owners,"paidPhysicalBirths":m.emitted})
    });
    let out=json!({"case":label,"configuration":arm,"opening":opening,"checks":proof,"normalAge":true,"start":start,"survey":trace});
    fs::write(env::var("R152_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
fn owned_step(head:bool,rng:u32,stamp:u32,n:u8,light:u8,observer:bool)->(Scenario,Option<Survey>){
    let (mut s,x,y)=if head{(Scenario::new(1,4),0,1)}else{(Scenario::new(3,4),1,1)};
    s.u.seed_initial_simulation(rng);
    s.set_with(x,y,Plant,if head{40}else{100},botany::pack(2,n));
    if head {s.set_with(x,y+1,Plant,50,0);s.set_with(x,y+2,Species::Soil,1,1);}
    else {s.set_with(x,y+1,Species::Soil,2,1);s.set_with(2,3,Seed,30,0);}
    s.u.temperatures.fill(20);
    Trial::start(&mut s.u,false);
    let i=s.idx(x,y);
    lifecycle::born(&mut s.u,i);if head{lifecycle::born(&mut s.u,i+1);}
    s.u.restore_simulation_ticks(stamp);
    let before=s.u.ecology_stats()[25..=26].to_vec();
    observe(observer,true,0);
    botany::step_cell(&mut s.u,x,y,light);
    assert_eq!(s.u.ecology_stats()[25..=26],before[..]);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    (s,take())
}
#[test]
#[ignore]
fn r152_stock_reproduction_guard(){
    let checked=|head,rng,stamp,n,light|{
       let (a,_)=owned_step(head,rng,stamp,n,light,false);
       let (b,raw)=owned_step(head,rng,stamp,n,light,true);
       assert_eq!(digest(&a.u),digest(&b.u));
       let raw=raw.unwrap();
       closure(b.u.life_trial.as_ref().unwrap(),&raw);
       raw
    };
    let q=checked(true,0,5376,0,100);
    assert_eq!(q.emitted.len(),1);assert_eq!(q.emitted[0].4,0);
    let q2=checked(true,0,5384,0,100);
    assert!(q2.emitted.is_empty());
    assert_eq!(q2.by_owner.values().next().unwrap().get(&0).unwrap().h[32],1);
    let q3=checked(false,0,5376,0,100);
    assert!(q3.emitted.is_empty());
    assert_eq!(q3.by_owner.values().next().unwrap().get(&0).unwrap().b[16],1);
    let mut branches=0;let mut leaves=0;let mut missed=0;
    for rng in 0..128{
       let q=checked(false,rng,5376,3,100);
       let row=q.by_owner.values().next().unwrap().get(&0).unwrap();
       assert_eq!(row.b[0],1);
       if let Some(r)=q.emitted.first(){assert_eq!(q.emitted.len(),1);assert_eq!(r.4,1);branches+=1;}
       else if row.paid_leaves>0{leaves+=1;}else{missed+=1;}
    }
    assert!(branches>0&&leaves>0&&missed>0);
    let guard=json!({"native":true,"fixedPaidHead":1,"calendarOnlyNoHead":1,"mineralOnlyNoBranch":1,
        "rngOrdinaryPaidBranches":branches,"rngActualPaidClones":leaves,"rngNoBranch":missed,"exactOnOffPairs":131});
    fs::write(env::var("R152_RESULT").unwrap(),serde_json::to_vec(&guard).unwrap()).unwrap();
}
