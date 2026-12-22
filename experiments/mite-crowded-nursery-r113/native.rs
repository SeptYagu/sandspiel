use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};
const DAY:u32=super::super::climate::DAY_TICKS;
const END:u32=35;
#[derive(Default)]
struct Data{
  on:bool,change:bool,tallies:[u64;4],samples:Vec<[usize;8]>,meals:[u32;6],fed:BTreeSet<usize>,
}
thread_local!{static DATA:RefCell<Data>=RefCell::new(Data::default());}
pub(crate) fn watching()->bool{DATA.with(|p|p.borrow().on)}
pub(crate) fn enabled()->bool{DATA.with(|p|p.borrow().change)}
fn mode(on:bool,change:bool){DATA.with(|p|*p.borrow_mut()=Data{on,change,..Data::default()});}
fn report()->Value{DATA.with(|p|{let a=p.borrow();json!({"on":a.on,"change":a.change,"actual":a.tallies,"samples":a.samples})})}
pub(crate) fn birth(u:&Universe,i:usize,j:usize,dest:usize,crowd:bool,alt:Option<usize>){
    let t=u.life_trial.as_ref().unwrap();let par=t.positions[i].unwrap();let born=t.positions[dest].unwrap();
    assert_eq!(t.records[born].parent,Some(par));
    assert_eq!(t.records[born].birth,u.simulation_ticks);
    assert_eq!(u.cells[dest].species,Mite);
    assert_eq!(u.cells[dest].ra,35);
    DATA.with(|p|{let mut z=p.borrow_mut();
       assert!(z.on);
       z.tallies[0]+=1;z.tallies[1]+=u64::from(crowd);z.tallies[2]+=u64::from(alt.is_some());
       z.tallies[3]+=u64::from(j!=dest);
       assert_eq!(dest,if z.change{alt.unwrap_or(j)}else{j});
       if z.samples.len()<64 {z.samples.push([u.simulation_ticks as usize,par,born,i,j,dest,alt.map_or(0,|k|k+1),usize::from(crowd)]);}
    });
}
pub(crate) fn meal(u:&Universe,i:usize,a:Species,b:Species){
    let index=match (a,b) {
       (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,Species::TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,
       _=>return
    };
    DATA.with(|p|{let mut x=p.borrow_mut();if !x.on{return;}x.meals[index]+=1;
      if index<5 {x.fed.insert(u.life_trial.as_ref().unwrap().positions[i].unwrap());}
    });
}
fn wn(u:&Universe)->[u32;2]{let s=u.ecology_stats();[s[25],s[26]]}
fn snap(u:&Universe)->String{
   use sha2::{Digest,Sha256};
   let r=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
       "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
       "track":u.life_trial,"miteBirth":u.animal_birth_observation(),"grassBirth":u.grass_seed_birth_observation()});
   format!("{:x}",Sha256::digest(serde_json::to_vec(&r).unwrap()))
}
fn fixture(s:u32,k:&str)->(Scenario,usize,usize,usize,usize){
   use Species::*;
   let mut a=Scenario::new(17,13);let y=7;
   a.u.seed_initial_simulation(s);a.soil(0,8,17,10,4,4);
   for x in 0..17{a.set(x,10,Wall);}
   for x in 6..=8{a.set(x,6,Wall);}
   let role=if k=="predator"{Predator}else{Mite};
   a.set_with(7,y,role,96,botany::pack(3,2));
   if k!="uncrowded"{a.set_with(5,y,Mite,65,0);}
   if k=="both_crowded"{a.set_with(9,y,Mite,65,0);}
   if k=="no_other_room"{a.set(8,y,Wall);}
   if k=="no_other_supported"{a.set(8,8,Empty);a.set(8,9,Empty);}
   let born=3*DAY;
   a.u.restore_simulation_ticks(born);Trial::start(&mut a.u,false);
   for x in [5,7,9]{let i=a.idx(x,y);if fauna::is_animal(a.u.cells[i].species){lifecycle::born(&mut a.u,i);}}
   let i=a.idx(7,y);let left=a.idx(6,y);let right=a.idx(8,y);
   let id=a.u.life_trial.as_ref().unwrap().positions[i].unwrap();
   let phase=if role==Predator{(u32::from(a.u.birth[i])-1)*37*8%2400}else{(u32::from(a.u.birth[i])-1)*37*8%1200};
   let at=born+if role==Predator{4800}else{2400};
   a.u.restore_simulation_ticks(at+phase+if k=="offphase"{8}else{0});
   (a,i,id,left,right)
}
fn once(u:&mut Universe,on:bool){
   mode(true,on);fauna::test_nursery_r113_parent_call(u,7,7);
   u.life_trial.as_ref().unwrap().audit(u);
}
#[test]
fn r113_real_paid_nursery_slot_guard(){
    let s=(1..=256).find(|&k|{
       let(mut a,_,_,old,new)=fixture(k,"positive");once(&mut a.u,false);
       let q=report();
       q["actual"]==json!([1,1,1,0])&&q["samples"][0][4]==json!(old)&&q["samples"][0][6]==json!(new+1)
    }).expect("ordinary stock roll with actual occupied neighbor");
    let (mut a,i,id,j,k)=fixture(s,"positive");let(mut b,_,_,_,_)=fixture(s,"positive");let stock=wn(&a.u);
    assert_eq!(snap(&a.u),snap(&b.u));
    once(&mut a.u,false);let raw=report();once(&mut b.u,true);let test=report();
    assert_eq!(raw["actual"],json!([1,1,1,0]));assert_eq!(test["actual"],json!([1,1,1,1]));
    assert_eq!(a.u.cells[i],b.u.cells[i]);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    assert_eq!(a.u.cells[j],b.u.cells[k]);assert_eq!(a.u.birth[j],b.u.birth[k]);
    assert_eq!(a.u.temperatures[j],b.u.temperatures[k]);
    assert_eq!(a.u.cells[k].species,Species::Empty);assert_eq!(b.u.cells[j].species,Species::Empty);
    let owner_a=a.u.life_trial.as_ref().unwrap().positions[j].unwrap();
    let owner_b=b.u.life_trial.as_ref().unwrap().positions[k].unwrap();
    assert_eq!(owner_a,owner_b);assert_ne!(owner_a,id);
    assert_eq!(a.u.animal_birth_observation(),b.u.animal_birth_observation());
    assert_eq!(a.u.animal_birth_observation()[2],1);
    assert_eq!(wn(&a.u),stock);assert_eq!(wn(&b.u),stock);
    for l in 0..a.u.cells.len(){
     if l==j||l==k{continue;}
     assert_eq!(a.u.cells[l],b.u.cells[l]);assert_eq!(a.u.birth[l],b.u.birth[l]);
    }
    let mut negatives=Vec::new();
    for label in ["uncrowded","both_crowded","no_other_room","no_other_supported","offphase","predator"] {
        let seed=if label=="predator" {(1..=256).find(|&s|{let(mut v,_,_,_,_)=fixture(s,label);once(&mut v.u,false);v.u.animal_birth_observation()[3]==1}).unwrap()}else{s};
        let(mut x,_,_,_,_)=fixture(seed,label);let(mut y,_,_,_,_)=fixture(seed,label);let before=wn(&x.u);
        assert_eq!(snap(&x.u),snap(&y.u));
        once(&mut x.u,false);once(&mut y.u,true);
        assert_eq!(snap(&x.u),snap(&y.u));assert_eq!(wn(&x.u),before);assert_eq!(wn(&y.u),before);
        let n=if label=="offphase"{0}else{1};
        assert_eq!(n,x.u.animal_birth_observation()[2]+x.u.animal_birth_observation()[3]);
        negatives.push(json!({"label":label,"same":true,"births":n,"retro":report()}));
    }
    mode(false,false);
    println!("R113_GUARD {}",json!({"stock":raw,"candidate":test,"sameOwner":owner_a,
      "exactSameChargeRngAndTick":true,"wn":stock,"negatives":negatives,"notRealFieldYet":true}));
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
fn open(label:&str)->Scenario {
        let dir=PathBuf::from(env::var("R113_LAYOUT").unwrap());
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
        s
}
fn tag_originals(s:&mut Scenario)->BTreeSet<usize>{
    use Species::*;
    let mut sites=Vec::new();
    for x in 0..s.w{
       for y in 1..s.h-1{
          let j=s.idx(x,y);
          if s.u.cells[j].species==Empty && matches!(s.u.cells[j+1].species,Soil|Organic|Plant|Wood|Fungus|TreeLeaf|TreeStem){
            sites.push(j);break;
          }
       }
    }
    assert!(sites.len()>=100,"not enough actual ordinary supported places");
    let born=s.u.simulation_ticks;let mut ids=BTreeSet::new();let before=wn(&s.u);
    for q in 0..100{
        let i=sites[(q*2+1)*sites.len()/200];
        assert_eq!(s.u.cells[i].species,Empty);
        let id=s.u.life_trial.as_ref().unwrap().records.len();
        s.u.paint((i/s.h)as i32,(i%s.h)as i32,1,Mite);
        let t=s.u.life_trial.as_ref().unwrap();
        assert_eq!(t.positions[i],Some(id));assert_eq!(t.records[id].birth,born);
        assert_eq!((s.u.cells[i].ra,s.u.cells[i].rb),(65,0));
        assert!(ids.insert(id));
    }
    assert_eq!(wn(&s.u),[before[0],before[1]+100]);s.u.life_trial.as_ref().unwrap().audit(&s.u);
    ids
}
fn seed_grown(t:&Trial,id:usize)->bool{
    let a=&t.records[id];
    a.species==Plant&&!a.arrival&&a.parent.is_some_and(|b|{
        let p=&t.records[b];p.species==Seed&&!p.arrival&&p.parent.is_some_and(|c|t.records[c].species==Plant)
    })
}
#[test]
#[ignore]
fn r113_real_nursery_field_case(){
    use Species::*;
    let label=env::var("R113_CASE").unwrap();let arm=env::var("R113_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"nursery"));
    let mut s=open(&label);let f0=label.starts_with("f0");
    mode(false,false);
    let opening_wn=wn(&s.u);let opening=snap(&s.u);
    let owners=if f0{s.run(4*DAY);assert_eq!(wn(&s.u),opening_wn);tag_originals(&mut s)}else{BTreeSet::new()};
    let start=s.u.simulation_ticks;let start_wn=wn(&s.u);
    assert_eq!(start_wn,[opening_wn[0],opening_wn[1]+if f0{100}else{0}]);
    let original_state=snap(&s.u);
    let prior=s.u.life_trial.as_ref().unwrap().records.len();
    mode(true,arm=="nursery");
    let mut day_rows=Vec::new();
    let mut durable=Vec::new();
    for day in 0..=END{
       if day>0{s.run(DAY);}
       let (rooted,edible,foliage)=root_food(&s);let u=&s.u;let life=u.life_trial.as_ref().unwrap();
       assert_eq!(wn(u),start_wn);life.audit(u);
       for (id,r) in life.records.iter().enumerate(){
          if r.birth>=start&&r.birth<=start+28*DAY&&(7*DAY..8*DAY).contains(&(u.simulation_ticks-r.birth))
             && rooted.contains(&id)&&r.parent.is_some_and(|idx|idx>=prior)&&seed_grown(life,id){
             durable.push(json!([id,r.parent.unwrap(),r.birth,u.simulation_ticks,edible.contains(&id)]));
          }
       }
       let grass=life.records.iter().skip(prior).filter(|r|r.species==Seed&&!r.arrival&&r.birth>=start&&r.parent.is_some_and(|k|life.records[k].species==Plant)).count();
       let a=DATA.with(|p|p.borrow().meals);
       let layer=|q|s.count(q);
       day_rows.push(json!({"d":day,"state":snap(u),"t":u.simulation_ticks,"wn":start_wn,
          "meals":a,"grassSeeds":grass,"foliage":foliage,"rooted7":durable.len(),
          "edible7":durable.iter().filter(|r|r[4].as_bool()==Some(true)).count(),
          "plants":layer(Plant),"fungi":layer(Fungus),"mites":layer(Mite),"predators":layer(Predator)}));
    }
    let life=s.u.life_trial.as_ref().unwrap();
    let fed=DATA.with(|p|p.borrow().fed.clone());
    let mut children=Vec::new();
    let mut parents=Vec::new();
    for &parent in &owners {
        let p=&life.records[parent];let end=p.finish.expect("all unchanged normal first cohort ended");
        assert!(end.0<=start+8*DAY&&p.birth==start);
        let prev=children.len();
        for (i,z) in life.records.iter().enumerate(){
            if z.species!=Mite||z.parent!=Some(parent)||z.arrival{continue;}
            assert!(z.birth<=end.0&&z.birth>=start);
            let lifetime=z.finish.map_or(s.u.simulation_ticks,|x|x.0)-z.birth;
            let own=life.records.iter().filter(|t|t.species==Mite&&t.parent==Some(i)&&!t.arrival).count();
            children.push(json!([i,parent,z.birth,lifetime,fed.contains(&i),own]));
        }
        parents.push(json!([parent,end,children.len()-prev]));
    }
    let natural_broods=life.records.iter().skip(prior).filter(|r|r.species==Mite&&r.birth>=start&&!r.arrival&&r.parent.is_some()).count();
    let r=report();assert_eq!(r["actual"][0],json!(natural_broods));
    let out=json!({"case":label,"arm":arm,"initialTick":start,"initialState":original_state,"opening":opening,
       "initialWN":start_wn,"parents":parents,"physicalPaidOffspring":children,"durable":durable,"days":day_rows,"events":r,
       "normalAge":!life.no_expiry,"allActualNativeMiteOffspring":natural_broods});
    fs::write(env::var("R113_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&out).unwrap())).unwrap();
    println!("R113_CASE {}",json!({"case":label,"arm":arm,"initialState":original_state,"actualBirths":natural_broods}));
    mode(false,false);
}
