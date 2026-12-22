use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=super::super::climate::DAY_TICKS;
const END:u32=21;
#[derive(Clone)]
struct Seen {
    first:u32,
    last:u32,
    host:usize,
    sides:[Option<usize>;2],
    original_above:Species,
    visits:u32,
}
#[derive(Default)]
struct Data {
    enabled:bool,
    visits:u64,
    blocked:BTreeSet<usize>,
    rows:BTreeMap<usize,Seen>,
}
thread_local!{static DATA:RefCell<Data>=RefCell::new(Data::default());}
pub(crate) fn on()->bool {DATA.with(|p|p.borrow().enabled)}
fn reserve(enabled:bool) {DATA.with(|p|*p.borrow_mut()=Data{enabled,..Data::default()});}
pub(crate) fn blocked(u:&Universe,k:usize,id:Option<usize>,seed_temp:i16,claimed:[bool;2]) {
    let id=id.expect("real tracked stock shared seed");
    let t=u.life_trial.as_ref().unwrap();
    assert_eq!(t.records[id].species,Species::Seed);
    assert!(t.records[id].finish.is_none());
    assert_ne!(u.cells[k-1].species,Species::Empty);
    assert_eq!(u.cells[k].species,Species::Plant);
    let h=u.height as usize;
    let test=[k.checked_sub(h),(k+h<u.cells.len()).then_some(k+h)];
    let mut dest=[None;2];
    for (a,j) in test.iter().enumerate() {
        if let Some(j)=*j {
            if !claimed[a] && u.cells[j].species==Species::Empty &&
                botany::test_r114_actual_unguarded_bed(u,j,seed_temp) &&
                botany::test_r114_actual_unguarded_bed(u,j,u.temperatures[j]) {
                dest[a]=Some(j);
            }
        }
    }
    DATA.with(|p|{
        let mut z=p.borrow_mut(); assert!(z.enabled);
        z.visits+=1;z.blocked.insert(id);
        if dest.iter().all(Option::is_none){return;}
        let tick=u.simulation_ticks;
        let r=z.rows.entry(id).or_insert(Seen{first:tick,last:tick,host:k,sides:dest,
            original_above:u.cells[k-1].species,visits:0});
        assert!(tick>=r.first && tick>=r.last);
        r.visits+=1;r.last=tick;
    });
}
fn wn(u:&Universe)->[u32;2]{let s=u.ecology_stats();[s[25],s[26]]}
fn snap(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let r=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
      "track":u.life_trial,"miteBirth":u.animal_birth_observation(),"grassBirth":u.grass_seed_birth_observation(),
      "germ":u.grass_germination_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&r).unwrap()))
}
fn actual_juvenile_at(u:&Universe,id:usize,tick:u32)->[bool;2] {
    let t=u.life_trial.as_ref().unwrap();
    let child=t.records.iter().enumerate().find(|(_,q)|q.species==Species::Plant&&q.parent==Some(id)&&!q.arrival);
    let Some((owner,ch))=child else{return [false,false];};
    if !(ch.birth+7*DAY..ch.birth+8*DAY).contains(&tick) {return [false,false];}
    let h=u.height as usize;
    let edges=|i:usize|[(i%h<h-1).then_some(i+1),i.checked_sub(h),
        (i+h<u.cells.len()).then_some(i+h),if i%h>0{Some(i-1)}else{None}];
    let body:Vec<_>=t.positions.iter().enumerate().filter_map(|(i,o)|
        (*o==Some(owner)&&u.cells[i].species==Species::Plant).then_some(i)).collect();
    let mut pending:Vec<_>=body.iter().copied().filter(|&i|edges(i)[..3].iter().flatten()
       .any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic))).collect();
    let root=!pending.is_empty();
    let mut connected=BTreeSet::new();
    let mut edible=false;
    while let Some(i)=pending.pop() {
        if !connected.insert(i) {continue;}
        let near=edges(i);
        if u.cells[i].ra>=46 && near.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Species::Mite|Species::Fungus)) {
            edible=true;
        }
        pending.extend(near.iter().flatten().copied().filter(|&j|
            !connected.contains(&j) && u.cells[j].species==Species::Plant && t.positions[j]==Some(owner)));
    }
    [root,edible]
}
fn trace(u:&Universe,start:u32,aged:&BTreeMap<usize,[bool;2]>)->Value {
    let t=u.life_trial.as_ref().unwrap();
    DATA.with(|p|{
        let z=p.borrow();let mut rows=Vec::new();
        for (&id,r) in &z.rows {
            let s=&t.records[id];
            assert!(r.first>=start && r.last>=r.first&&s.birth<=r.first);
            let child=t.records.iter().enumerate().find(|(_,q)|q.species==Species::Plant&&q.parent==Some(id)&&!q.arrival);
            if let Some((_,q))=child {assert!(q.birth>=r.first);}
            rows.push(json!({"id":id,"parent":s.parent,"arrival":s.arrival,"first":r.first,"last":r.last,"host":r.host,
                "sides":r.sides,"above":r.original_above,"visits":r.visits,"stockEnd":s.finish,
                "stockChild":child.map(|(i,q)|[i as u32,q.birth]),"stockDaySeven":aged.get(&id)}));
        }
        json!({"visits":z.visits,"blockedDistinct":z.blocked.len(),"possibleDistinct":rows.len(),"rows":rows})
    })
}
fn fixture(k:&str)->(Scenario,usize) {
    use Species::*;
    let mut a=Scenario::new(13,16);let x=7;let y=8;
    a.u.seed_initial_simulation(73815);
    a.set_with(x,y-1,Seed,29,botany::pack(1,1));
    a.set_with(x,y,Plant,74,botany::pack(2,1));
    a.set_with(x,y+1,Soil,8,4);
    a.set(x+1,y,Wall);
    a.set_with(x-1,y+1,Soil,if k=="no-mineral"{0}else{8},4);
    if k=="no-bed" {a.set(x-1,y+1,Empty);}
    if matches!(k,"possible-organic"|"dry-organic") {
        a.set_with(x-1,y+1,Organic,botany::pack(if k=="dry-organic"{0}else{3},4),1);
    }
    if k=="side-hazard" {a.set(x-2,y,Fire);}
    if k=="too-deep" {for yy in y-4..y{a.set_with(x-1,yy,Soil,8,4);}}
    a.u.temperatures.fill(18);
    if k=="frozen" {let j=a.idx(x-1,y+1);a.u.temperatures[j]=0;}
    a.u.test_shared_bed=true;
    Trial::start(&mut a.u,false);
    let old=a.idx(x,y-1);
    assert!(crate::shared_bed::try_park(&mut a.u,old));
    assert_eq!(a.u.shared_bed_checkpoint().len(),3);
    if k!="old-upper-open" {a.set(x,y-1,Wall);}
    a.u.life_trial.as_ref().unwrap().audit(&a.u);
    let target=a.idx(x-1,y);
    (a,target)
}
#[test]
fn r114_real_existing_bank_observer_guard(){
    let mut rows=Vec::new();
    for k in ["possible","possible-organic","dry-organic","no-bed","no-mineral","side-hazard","too-deep","frozen","old-upper-open"]{
        let(mut a,j)=fixture(k);let(mut b,_)=fixture(k);let before=wn(&a.u);
        assert_eq!(snap(&a.u),snap(&b.u));
        reserve(false);crate::shared_bed::step(&mut a.u);
        reserve(true);crate::shared_bed::step(&mut b.u);
        assert_eq!(snap(&a.u),snap(&b.u));assert_eq!(wn(&a.u),before);assert_eq!(wn(&b.u),before);
        let r=trace(&b.u,0,&BTreeMap::new());
        let eligible=matches!(k,"possible"|"possible-organic");
        assert_eq!(r["possibleDistinct"],json!(usize::from(eligible)));
        if eligible{assert_eq!(r["rows"][0]["sides"],json!([Some(j),None::<usize>]));}
        rows.push(json!({"label":k,"observed":r,"byteExact":true,"actualLedger":before}));
    }
    reserve(false);
    println!("R114_GUARD {}",json!(rows));
}
fn open(label:&str)->(Scenario,Value) {
    let dir=PathBuf::from(env::var("R114_LAYOUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    assert_eq!(m["label"].as_str(),Some(label));
    let n=m["size"].as_u64().unwrap() as usize;
    let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
    use sha2::{Digest,Sha256};
    assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in raw.chunks_exact(4).enumerate() {
        let species=match c[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,
            19=>Species::Seed,22=>Species::Soil,_=>panic!("unknown pinned opening material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks((m["absoluteDay"].as_u64().unwrap() as u32)*DAY);
    let stats=s.u.ecology_stats();
    assert_eq!((stats[25],stats[26],stats[Species::Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
    Trial::start(&mut s.u,false);
    (s,m)
}
#[test]
#[ignore]
fn r114_real_ordinary_bank_exit_census() {
    let label=env::var("R114_CASE").unwrap();let arm=env::var("R114_ARM").unwrap();
    assert!(matches!(arm.as_str(),"off"|"on"));
    let (mut s,m)=open(&label);
    let start=s.u.simulation_ticks;
    let initial=wn(&s.u);
    let mut days=Vec::new();let mut aged=BTreeMap::new();
    reserve(arm=="on");
    for day in 0..=END {
        if day>0 {s.run(DAY);}
        let u=&s.u;
        assert_eq!(wn(u),initial);
        u.life_trial.as_ref().unwrap().audit(u);
        let present=DATA.with(|p|p.borrow().rows.keys().copied().collect::<Vec<_>>());
        for id in present {
            let r=actual_juvenile_at(u,id,u.simulation_ticks);
            if r[0] {assert!(aged.insert(id,r).is_none());}
        }
        let stats=u.ecology_stats();
        days.push(json!({"d":day,"tick":u.simulation_ticks,"state":snap(u),"wn":initial,
          "parked":u.shared_bed.count_parked_grass_seeds(),"plants":stats[Species::Plant as usize],
          "seeds":stats[Species::Seed as usize],"fungi":stats[Species::Fungus as usize],"mites":stats[Species::Mite as usize]}));
    }
    let out=json!({"case":label,"arm":arm,"initialWN":initial,"initialTick":start,"days":days,"layout":m,"evidence":trace(&s.u,start,&aged)});
    fs::write(env::var("R114_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&out).unwrap())).unwrap();
    println!("R114_CASE {}",json!({"case":label,"arm":arm,"initial":out["days"][0]["state"]}));
    reserve(false);
}
