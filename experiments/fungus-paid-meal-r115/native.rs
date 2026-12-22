use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet};
use std::{env,fs,path::PathBuf};
const DAY:u32=super::super::climate::DAY_TICKS;
const END:u32=35;
#[derive(Default)]
struct Data {
    on:bool,switch:bool,tallies:[u64;4],meals:[u32;6],first:BTreeMap<usize,u32>,
    potentially:BTreeSet<usize>,benefiting:BTreeSet<usize>,samples:Vec<[u32;10]>,first_opportunity:Option<[u32;6]>,
}
thread_local!{static DATA:RefCell<Data>=RefCell::new(Data::default());}
pub(crate) fn watching()->bool {DATA.with(|p|p.borrow().on)}
pub(crate) fn active()->bool {DATA.with(|p|p.borrow().switch)}
fn mode(on:bool,switch:bool){DATA.with(|p|*p.borrow_mut()=Data{on,switch,..Data::default()});}
pub(crate) fn digest(u:&Universe,i:usize,j:usize,eligible:bool,n:u8,a:u8,b:u8,e:u8,f:u8) {
    assert_eq!(u.cells[i].species,Species::Fungus);assert_eq!(u.cells[j].species,Species::Organic);
    let life=u.life_trial.as_ref().unwrap();let owner=life.positions[i].unwrap();
    assert_eq!(life.records[owner].species,Species::Fungus);
    assert!(life.records[owner].finish.is_none());
    let tick=u.simulation_ticks;
    DATA.with(|p|{
        let mut z=p.borrow_mut();assert!(z.on);
        assert_eq!(n,if z.switch&&eligible{8}else{4});
        z.tallies[0]+=1;z.tallies[1]+=u64::from(eligible);
        z.tallies[2]+=u64::from(n==8);z.tallies[3]+=u64::from(b-a);
        z.first.entry(owner).or_insert(tick);
        if eligible{z.potentially.insert(owner);z.first_opportunity.get_or_insert([tick,owner as u32,i as u32,j as u32,a as u32,e as u32]);}
        if n==8{assert_eq!(b-a,8);assert_eq!(f-e,16);z.benefiting.insert(owner);}
        if z.samples.len()<64 {z.samples.push([tick,owner as u32,i as u32,j as u32,n as u32,a as u32,b as u32,e as u32,f as u32,u32::from(eligible)]);}
    });
}
pub(crate) fn bite(a:Species,b:Species){
    use Species::*;
    let q=match(a,b){
        (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,
        _=>return
    };
    DATA.with(|p|{let mut z=p.borrow_mut();if z.on{z.meals[q]+=1;}});
}
fn report(u:&Universe,start:u32)->Value{
    let t=u.life_trial.as_ref().unwrap();
    DATA.with(|p|{
        let z=p.borrow();
        let rows:Vec<_>=z.first.iter().map(|(&id,&tm)|{
            let a=&t.records[id];
            assert!(tm>=start&&tm>=a.birth&&tm<=u.simulation_ticks);
            let censor=a.finish.is_none();
            let duration=a.finish.map_or(u.simulation_ticks,|r|r.0)-tm;
            json!([id,tm,duration,censor,a.arrival,a.parent,z.benefiting.contains(&id),z.potentially.contains(&id),a.finish])
        }).collect();
        json!({"tallies":z.tallies,"meals":z.meals,"samples":z.samples,"ids":rows,
            "eligibleOwnerCount":z.potentially.len(),"realPaidLargerOwnerCount":z.benefiting.len(),"firstOpportunity":z.first_opportunity})
    })
}
fn fixture(seed:u32,k:&str)->(Scenario,usize,usize) {
    use Species::*;
    let mut a=Scenario::new(12,16);let x=5;let y=8;
    a.u.seed_initial_simulation(seed);
    a.set_with(x,y,Fungus,if k=="healthy"{55}else{26},botany::pack(1,0));
    a.set_with(x,y+1,Soil,6,3);
    a.set_with(x-1,y,Organic,botany::pack(if k=="dry-litter"{0}else{2},4),if k=="near-end"{90}else{12});
    a.u.temperatures.fill(18);
    let i=a.idx(x,y);let j=a.idx(x-1,y);
    if k=="frozen-litter"{a.u.temperatures[j]=0;}
    Trial::start(&mut a.u,false);
    (a,i,j)
}
fn once(u:&mut Universe,on:bool)->Value{
    mode(true,on);
    botany::step_cell(u,5,8,80);
    u.life_trial.as_ref().unwrap().audit(u);
    report(u,0)
}
#[test]
fn r115_actual_fungal_paid_meal_guard(){
    let mut proof=Vec::new();
    for (k,will_digest,eligible) in [("positive",true,true),("dry-litter",true,false),("near-end",true,false),
        ("healthy",true,false),("frozen-litter",false,false),("no-winning-roll",false,false)]{
        let seed=(5..1024).find(|&s|{
            let(mut a,_,_)=fixture(s,k);let q=once(&mut a.u,false);
            q["tallies"][0]==json!(usize::from(will_digest))&&q["tallies"][1]==json!(usize::from(eligible))
        }).expect("true ordinary native digestion draw");
        let(mut a,i,j)=fixture(seed,k);let(mut b,_,_)=fixture(seed,k);let before=wn(&a.u);
        assert_eq!(snap(&a.u),snap(&b.u));
        let ar=once(&mut a.u,false);let br=once(&mut b.u,true);
        assert_eq!(wn(&a.u),before);assert_eq!(wn(&b.u),before);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(br["tallies"][2],json!(usize::from(eligible)));
        let values=if eligible{
            let diff=[i,j];
            for k in 0..a.u.cells.len(){if !diff.contains(&k){assert_eq!(a.u.cells[k],b.u.cells[k]);}}
            assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(a.u.birth,b.u.birth);
            assert_eq!(a.u.cells[i].rb,b.u.cells[i].rb);assert_eq!(a.u.cells[j].ra,b.u.cells[j].ra);
            assert_eq!(a.u.cells[i].ra+8,b.u.cells[i].ra);
            assert_eq!(a.u.cells[j].rb+4,b.u.cells[j].rb);
            assert_eq!(a.u.life_trial.as_ref().unwrap().positions,b.u.life_trial.as_ref().unwrap().positions);
            json!([[a.u.cells[i].ra,a.u.cells[j].rb],[b.u.cells[i].ra,b.u.cells[j].rb]])
        }else{assert_eq!(snap(&a.u),snap(&b.u));Value::Null};
        proof.push(json!({"label":k,"seed":seed,"stock":ar,"changed":br,"sameRng":true,"actualLedger":before,"e-progress":values}));
    }
    mode(false,false);
    println!("R115_GUARD {}",json!(proof));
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
fn open(label:&str)->(Scenario,Value) {
    let dir=PathBuf::from(env::var("R115_LAYOUT").unwrap());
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
fn r115_actual_ordinary_fungal_screen(){
    use Species::*;
    let label=env::var("R115_CASE").unwrap();let arm=env::var("R115_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"larger"));
    let(mut s,m)=open(&label);let start=s.u.simulation_ticks;
    let initial=wn(&s.u);
    let mut days=Vec::new();let mut durable=BTreeMap::new();
    mode(true,arm=="larger");
    for day in 0..=END{
        if day>0{s.run(DAY);}
        let u=&s.u;let life=u.life_trial.as_ref().unwrap();
        assert_eq!(wn(u),initial);life.audit(u);
        let n=u.ecology_stats();
        for (id,z) in life.records.iter().enumerate() {
            if z.species!=Plant || z.arrival || !(z.birth+7*DAY..z.birth+8*DAY).contains(&u.simulation_ticks) {continue;}
            let Some(seed)=z.parent else{continue;};
            let v=&life.records[seed];
            if v.species!=Seed || v.arrival || v.birth<start || !v.parent.is_some_and(|p|life.records[p].species==Plant) {continue;}
            let check=actual_juvenile_at(u,seed,u.simulation_ticks);
            if check[0] {assert!(durable.insert(id,json!([id,seed,z.birth,u.simulation_ticks,check[1]])).is_none());}
        }
        let foliage=u.cells.iter().filter(|c|c.species==Plant&&c.ra>=46).count();
        let meals=DATA.with(|p|p.borrow().meals);
        days.push(json!({"d":day,"t":u.simulation_ticks,"state":snap(u),"wn":initial,"seedPhysical":n[Seed as usize],
          "foliage":foliage,"fungi":n[Fungus as usize],"mites":n[Mite as usize],"meals":meals,
          "trueGrassSeeds":life.records.iter().filter(|r|r.birth>=start&&r.species==Seed&&!r.arrival&&r.parent.is_some_and(|j|life.records[j].species==Plant)).count()}));
    }
    let life=s.u.life_trial.as_ref().unwrap();
    let births:Vec<_>=life.records.iter().enumerate().filter(|(_,r)|r.species==Fungus&&!r.arrival&&r.birth>=start&&r.parent.is_some_and(|j|life.records[j].species==Fungus))
        .map(|(id,r)|json!([id,r.parent,r.birth,r.finish])).collect();
    let mites=life.records.iter().filter(|r|r.birth>=start&&r.species==Mite&&!r.arrival&&r.parent.is_some_and(|j|life.records[j].species==Mite)).count();
    let a=json!({"case":label,"arm":arm,"initialWN":initial,"initialTick":start,"layout":m,"days":days,"durable":durable.values().collect::<Vec<_>>(),
         "trueFungalBirths":births,"trueMiteBirths":mites,"events":report(&s.u,start),"normalAge":!life.no_expiry});
    fs::write(env::var("R115_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&a).unwrap())).unwrap();
    println!("R115_CASE {}",json!({"case":label,"arm":arm,"initial":a["days"][0]["state"]}));
    mode(false,false);
}
