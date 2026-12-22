use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=43;
#[derive(Default)]
struct Data {
    on:bool,enabled:bool,
    can:Vec<[u32;7]>,
    paid:Vec<[u32;7]>,
    eligible_by_owner:BTreeMap<usize,[u32;7]>,
    paid_by_owner:BTreeMap<usize,[u32;7]>,
    first:Option<[u32;7]>,
    latest:Option<[u32;7]>,
    total:[u32;2],
    meals:[u32;6],
}
thread_local!{static DATA:RefCell<Data>=RefCell::new(Data::default());}
pub(crate) fn on()->bool {DATA.with(|p|p.borrow().on)}
pub(crate) fn enabled()->bool {DATA.with(|p|p.borrow().enabled)}
fn set(on:bool,enabled:bool){DATA.with(|m|*m.borrow_mut()=Data{on,enabled,..Data::default()});}
fn row(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8)->[u32;7] {
    let t=u.life_trial.as_ref().unwrap();
    let owner=t.positions[i].unwrap();
    assert_eq!(t.records[owner].species,Species::Plant);
    assert!(t.records[owner].finish.is_none());
    assert_eq!(u.cells[j].species,Species::Empty);
    assert!(t.positions[j].is_none());
    assert_eq!(i,j+1);
    assert!((55..65).contains(&e)&&w>=2&&n>0);
    [u.simulation_ticks,owner as u32,i as u32,j as u32,u32::from(e),u32::from(w),u32::from(n)]
}
pub(crate) fn possible(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8) {
    let r=row(u,i,j,e,w,n);
    DATA.with(|p|{
        let mut z=p.borrow_mut();z.latest=Some(r);z.first.get_or_insert(r);
        z.eligible_by_owner.entry(r[1] as usize).or_insert(r);
        z.total[0]+=1;
        if z.can.len()<64 {z.can.push(r);}
    });
}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8) {
    let r=row(u,i,j,e,w,n);
    DATA.with(|p|{
        let mut z=p.borrow_mut();assert!(z.enabled&&z.on);
        assert_eq!(z.latest,Some(r));z.total[1]+=1;
        z.paid_by_owner.entry(r[1] as usize).or_insert(r);
        if z.paid.len()<64{z.paid.push(r);}
    });
}
fn report()->Value{DATA.with(|p|{let r=p.borrow();json!({"possible":r.can,"actuallyCommitted":r.paid})})}
fn wn(u:&Universe)->[u32;2]{let s=u.ecology_stats();[s[25],s[26]]}
fn snap(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let r=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
      "track":u.life_trial,"miteBirth":u.animal_birth_observation(),"grassBirth":u.grass_seed_birth_observation(),
      "germ":u.grass_germination_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&r).unwrap()))
}
fn grass_arm(seed:u32,label:&str)->(Scenario,usize,usize,u8) {
    use Species::*;
    let mut a=Scenario::new(11,17);let x=5;let y=9;
    let i=a.idx(x,y);let top=a.idx(x,y-1);
    a.u.seed_initial_simulation(seed);
    a.soil(0,10,11,15,6,3);
    a.set_with(x,y,Plant,if label=="ordinary-paid-high"{65}else{50},
        botany::pack(if label=="one-water"{1}else{2},if label=="no-mineral"{0}else{1}));
    if label=="non-rooting-bed" {a.set(x,y+1,Stone);}
    if label=="upper-stone" {a.set(x,y-1,Stone);}
    if label=="side-plant" {a.set(x-1,y,Plant);}
    if label=="hazard" {a.set(x-1,y,Fire);}
    a.u.temperatures.fill(18);
    if label=="frozen-bed"{a.u.temperatures[i+1]=0;}
    if label=="winter-tissue"{a.u.temperatures[i]=1;}
    Trial::start(&mut a.u,false);
    lifecycle::born(&mut a.u,i);
    let window_start=if label=="mature"{(crate::climate::DAY_TICKS/8)*5}else{0};
    let at=(window_start/8..window_start/8+20).find(|&p|!botany::transpiration_window(i,p as usize)).unwrap();
    a.u.restore_simulation_ticks(at*8);
    (a,i,top,if label=="dark"{20}else{80})
}
fn once(u:&mut Universe, which:bool, light:u8)->Value {
    set(true,which);
    botany::step_cell(u,5,9,light);
    u.life_trial.as_ref().unwrap().audit(u);
    report()
}
#[test]
fn r116_actual_paid_first_crown_guard(){
    let mut cases=Vec::new();
    for (label,exposure,wins) in [("low-energy-true-leaf",true,true),("low-energy-no-draw-win",true,false),
        ("ordinary-paid-high",false,true),("one-water",false,false),("no-mineral",false,false),("non-rooting-bed",false,false),
        ("upper-stone",false,false),("side-plant",false,false),("mature",false,false),("frozen-bed",false,false),
        ("winter-tissue",false,false),("dark",false,false),("hazard",false,false)]{
        let seed=(3..=1536).find(|&s|{
            let(mut a,_,j,light)=grass_arm(s,label);
            let r=once(&mut a.u,true,light);
            r["possible"].as_array().unwrap().len()==usize::from(exposure) &&
                (a.u.cells[j].species==Species::Plant)==wins
        }).expect("authentic stock growth lottery or actual physical negative");
        let(mut a,i,j,light)=grass_arm(seed,label);let(mut b,_,_,_)=grass_arm(seed,label);
        let before=wn(&a.u);let oldrng=a.u.simulation_random_state();
        assert_eq!(snap(&a.u),snap(&b.u));
        let old=once(&mut a.u,false,light);let new=once(&mut b.u,true,light);
        assert_eq!(old["possible"],new["possible"]);
        assert_eq!(wn(&a.u),before);assert_eq!(wn(&b.u),before);
        let act=exposure&&wins;
        assert_eq!(new["actuallyCommitted"].as_array().unwrap().len(),usize::from(act));
        assert_eq!(old["actuallyCommitted"].as_array().unwrap().len(),0);
        if !exposure{assert_eq!(snap(&a.u),snap(&b.u));}
        if exposure{
            assert_eq!(oldrng,a.u.simulation_random_state());
            assert_ne!(oldrng,b.u.simulation_random_state());
        }
        let mut ledger=Value::Null;
        if act{
            assert_eq!(a.u.cells[j].species,Species::Empty);
            assert_eq!(b.u.cells[i].species,Species::Plant);assert_eq!(b.u.cells[j].species,Species::Plant);
            assert_eq!(b.u.cells[j].ra,30);
            assert_eq!(b.u.cells[i].ra+b.u.cells[j].ra,a.u.cells[i].ra);
            assert_eq!(botany::water(b.u.cells[i].rb)+1,botany::water(a.u.cells[i].rb));
            assert_eq!(botany::water(b.u.cells[j].rb),1);
            assert_eq!(botany::nutrient(b.u.cells[i].rb)+1,botany::nutrient(a.u.cells[i].rb));
            assert_eq!(botany::nutrient(b.u.cells[j].rb),0);
            assert_eq!(b.u.birth[i],b.u.birth[j]);
            let trial=b.u.life_trial.as_ref().unwrap();
            assert_eq!(trial.positions[i],trial.positions[j]);
            assert_eq!(trial.positions[i],a.u.life_trial.as_ref().unwrap().positions[i]);
            assert_eq!(a.u.grass_seed_birth_observation(),b.u.grass_seed_birth_observation());
            ledger=json!({"oldE":a.u.cells[i].ra,"newE":b.u.cells[i].ra,"realLeafE":b.u.cells[j].ra,
                "newMotherW":botany::water(b.u.cells[i].rb),"newLeafW":botany::water(b.u.cells[j].rb),
                "sameRealOwner":trial.positions[i],"sameBirth":b.u.birth[j],"oneStructuralN":true});
        }
        cases.push(json!({"label":label,"seed":seed,"stock":old,"changed":new,"physicalPayment":ledger,
            "wn":before,"oldAboveBecamePlant":a.u.cells[j].species==Species::Plant,
            "newAboveBecamePlant":b.u.cells[j].species==Species::Plant,
            "identical":snap(&a.u)==snap(&b.u),"rngChangedOnlyPotential":exposure}));
    }
    set(false,false);
    println!("R116_GUARD {}",json!(cases));
}

fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn root_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut planted=BTreeSet::new();let mut edible=BTreeSet::new();let mut count=0;
    while let Some(i)=q.pop_front(){
        let owner=t.positions[i].expect("same rooted tissue");planted.insert(owner);
        let n=faces(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            edible.insert(owner);count+=1;
        }
        for j in n.iter().flatten().copied(){
            if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
        }
    }
    (planted,edible,count)
}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{
          "f0-spring"=>(1252802110,2,false),"f0-autumn"=>(1422285709,24,true),
          _=>panic!("unexpected founding case")
        };
        let mut s=Scenario::new(301,17);let y=9;
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.soil(0,y+1,301,16,4,crate::soil::INITIAL_FERTILITY);
        for x in 0..301{s.set(x,16,Wall);}
        for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
        if web {
            for patch in 0..10{
                let x=3+30*patch;s.set(x,y,Wood);
                s.set_with(x+6,y,Organic,botany::pack(2,4),0);
                s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
            }
            for x in [35,185]{s.set(x,y-1,Predator);}
        }
        s.u.restore_simulation_ticks(season*DAY);Trial::start(&mut s.u,false);
        for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let dir=PathBuf::from(env::var("R117_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"].as_str(),Some(label));
        let n=m["size"].as_u64().unwrap() as usize;
        let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
        assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
        use sha2::{Digest,Sha256};
        assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
        assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
        let mut s=Scenario::new(n,n);
        for (i,c) in raw.chunks_exact(4).enumerate(){
            let species=match c[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,19=>Species::Seed,22=>Species::Soil,_=>panic!("unknown pinned opening material")};
            s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
            s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
        }
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
        s.u.restore_simulation_ticks((m["absoluteDay"].as_u64().unwrap() as u32)*DAY);
        let stats=s.u.ecology_stats();
        assert_eq!((stats[25],stats[26],stats[Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
        Trial::start(&mut s.u,false);
        (s,false)
    }
}

fn seed_from_real_producer(t:&Trial,id:usize,controlled:bool)->bool{
   let s=&t.records[id];
   if s.species!=Seed||s.arrival{return false;}
   let Some(k)=s.parent else{return false;};
   let p=&t.records[k];p.species==Plant&&!p.arrival&&(!controlled||p.parent.is_none())
}

pub(crate) fn bite(a:Species,b:Species){
    use Species::*;
    let ix=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
    DATA.with(|p|{let mut z=p.borrow_mut();if z.on{z.meals[ix]+=1;}});
}
#[test]
#[ignore]
fn r117_paid_first_crown_field(){
    use Species::*;
    let label=env::var("R117_CASE").unwrap();let arm=env::var("R117_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"crown"));
    let (mut s,f0)=open(&label);let start=s.u.simulation_ticks;let water=wn(&s.u);
    let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,r)|r.species==Plant&&r.birth==start&&r.parent.is_none()&&!r.arrival).map(|(i,_)|i).collect();
    assert_eq!(roster.len(),if f0{100}else{0});
    let mut days=Vec::new();let mut seen=BTreeSet::new();let mut durable=Vec::new();
    let mut body_age=BTreeMap::new();
    set(true,arm=="crown");
    for d in 0..=END{
        if d>0{s.run(DAY);}
        let (beds,food,foliage)=root_food(&s);let u=&s.u;let t=u.life_trial.as_ref().unwrap();
        assert_eq!(wn(u),water);t.audit(u);
        let tick=u.simulation_ticks;
        for (j,a) in t.records.iter().enumerate(){
            if a.species!=Plant||a.arrival||a.birth<start||a.birth>start+36*DAY||!(7*DAY..8*DAY).contains(&(tick-a.birth)){continue;}
            let Some(p)=a.parent else{continue;};
            if !seed_from_real_producer(t,p,f0){continue;}
            if beds.contains(&j){assert!(seen.insert(j));durable.push(json!([j,p,a.birth,tick,food.contains(&j)]));}
        }
        let (candidates,meals)=DATA.with(|p|{let z=p.borrow();(z.paid_by_owner.clone(),z.meals)});
        for (&owner,r) in &candidates{
            let age=tick-r[0];if (7*DAY..8*DAY).contains(&age){
                let i=r[3] as usize;
                let actual_crown=t.positions[i]==Some(owner)&&u.cells[i].species==Plant;
                assert!(body_age.insert(owner,[beds.contains(&owner),food.contains(&owner),actual_crown]).is_none());
            }
        }
        let q=u.ecology_stats();
        let seed=t.records.iter().enumerate().filter(|(j,a)|a.birth>=start&&a.birth<=start+36*DAY&&seed_from_real_producer(t,*j,f0)).count();
        let brood=t.records.iter().filter(|a|a.species==Mite&&a.birth>=start&&!a.arrival&&a.parent.is_some_and(|id|t.records[id].species==Mite)).count();
        days.push(json!({"d":d,"tick":tick,"state":snap(u),"wn":water,"seed":seed,"foliage":foliage,"plant":q[Plant as usize],
           "fungi":q[Fungus as usize],"mites":q[Mite as usize],"brood":brood,"meals":meals}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let parents:Vec<_>=roster.iter().map(|&id|{
        let r=&t.records[id];let end=r.finish.unwrap();assert!(end.0<=start+36*DAY);
        let direct=t.records.iter().filter(|a|a.species==Seed&&!a.arrival&&a.parent==Some(id)&&r.birth<=a.birth&&a.birth<=end.0).count();
        json!([id,end,direct])
    }).collect();
    let new=DATA.with(|p|{
        let z=p.borrow();
        let focus:Vec<_>=z.paid_by_owner.iter().map(|(&id,r)|{
           let t0=&t.records[id];let root=t0.parent;
           json!({"id":id,"actualEvent":r,"arrival":t0.arrival,"parent":root,"isF0":roster.contains(&id),"end":t0.finish,
                "sameOwnerDay7":body_age.get(&id)})
        }).collect();
        json!({"counts":z.total,"first":z.first,"eligibleDistinct":z.eligible_by_owner.len(),
            "paidDistinct":z.paid_by_owner.len(),"stockSignatureSamples":z.can,"paidSamples":z.paid,"actualOwners":focus})
    });
    let out=json!({"case":label,"arm":arm,"initialTick":start,"initialWN":water,"normalAge":!t.no_expiry,"isF0":f0,
        "parents":parents,"durable":durable,"days":days,"trace":new});
    fs::write(env::var("R117_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&out).unwrap())).unwrap();
    println!("R117_CASE {}",json!({"case":label,"arm":arm,"initial":out["days"][0]["state"]}));
    set(false,false);
}
