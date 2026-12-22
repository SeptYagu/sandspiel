use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const EARLY:u32=2400;
const END:u32=14;
struct Flux { n:usize, dir:i32, gates:[usize;2], until:u32, moves:[[u32;2];2], meals:[u32;6] }
thread_local!{static TRACE:RefCell<Option<Flux>>=const{RefCell::new(None)};}
pub(crate) fn water_move(u:&Universe,src:usize,dst:usize) {
    TRACE.with(|p|if let Some(f)=p.borrow_mut().as_mut(){
        if u.simulation_ticks>f.until{return;}
        assert_eq!(u.cells[dst].species,Species::Water);
        let x1=src/f.n;let x2=dst/f.n;
        if x1==x2{return;}
        let (a,b)=if f.dir>0{(x1,x2)}else{(f.n-1-x1,f.n-1-x2)};
        for i in 0..2 {
            let k=f.gates[i];
            if a<k&&b>=k{f.moves[i][0]+=1;}
            if a>=k&&b<k{f.moves[i][1]+=1;}
        }
    });
}
pub(crate) fn meal(a:Species,b:Species){
   use Species::*;
   let i=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
   TRACE.with(|s|if let Some(f)=s.borrow_mut().as_mut(){f.meals[i]+=1;});
}
fn lower_water(s:&Scenario,low:usize,high:usize,dir:i32)->(usize,usize) {
    let (u,n)=(&s.u,s.h);
    let inside=|i:usize|{let mut x=i/n;if dir<0{x=n-1-x;}(low..high).contains(&x)};
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    let mut all=0;let mut largest=0;
    for i in 0..u.cells.len(){
       if seen[i]||!inside(i)||u.cells[i].species!=Species::Water{continue;}
       seen[i]=true;q.push_back(i);let mut size=0;
       while let Some(j)=q.pop_front(){
          size+=1;
          for k in faces(j,n,u.cells.len()).iter().flatten().copied(){
             if !seen[k]&&inside(k)&&u.cells[k].species==Species::Water{
                 seen[k]=true;q.push_back(k);
             }
          }
       }
       all+=size;largest=largest.max(size);
    }
    (all,largest)
}

fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u; let r=u.life_trial.as_ref().unwrap();
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut rooted=BTreeSet::new();let mut food=BTreeSet::new();let mut cells=0;
    while let Some(i)=q.pop_front(){
      let owner=r.positions[i].expect("real rooted owner");rooted.insert(owner);
      let n=faces(i,s.h,u.cells.len());
      if u.cells[i].ra>=46 && n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
          food.insert(owner);cells+=1;
      }
      for j in n.iter().flatten().copied(){
        if !seen[j]&&u.cells[j].species==Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
      }
    }
    (rooted,food,cells)
}
fn active_surface(s:&Scenario)->u32{
    s.u.cells.iter().enumerate().filter(|(i,c)|{
     i%s.h>0&&c.species==Species::Soil&&c.ra>0&&c.rb>0&&s.u.temperatures[*i]>0
       &&matches!(s.u.cells[*i-1].species,Species::Empty|Species::Seed|Species::Plant|Species::Organic)
    }).count() as u32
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
    let p=PathBuf::from(env::var("R132_OPEN").unwrap());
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
fn r132_native_finite_runoff() {
    use Species::*;
    let label=env::var("R132_CASE").unwrap();let arm=env::var("R132_ARM").unwrap();
    let(mut s,m)=read_stock(&label);assert_eq!(m["arm"],json!(arm));
    let start=s.u.simulation_ticks();let n=s.h;
    let geom=&m["candidateOpening"]["geom"];let dir=geom["sign"].as_i64().unwrap() as i32;
    let a=geom["tail0"].as_u64().unwrap() as usize;let b=geom["tail1"].as_u64().unwrap() as usize;
    let gates=[geom["gates"][0].as_u64().unwrap() as usize,geom["gates"][1].as_u64().unwrap() as usize];
    TRACE.with(|v|*v.borrow_mut()=Some(Flux{n,dir,gates,until:start+EARLY,moves:[[0;2];2],meals:[0;6]}));
    let t=s.u.life_trial.as_ref().unwrap();
    let original:BTreeSet<_>=t.records.iter().enumerate().filter_map(|(j,r)|
      (r.species==Seed&&!r.arrival&&r.parent.is_none()&&r.birth==start).then_some(j)).collect();
    assert_eq!(original.len(),m["Seed"].as_u64().unwrap() as usize);
    let mut rooted4=BTreeSet::new();let mut same12=BTreeSet::new();let mut days=Vec::new();
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let mut early=None;
    for day in 0..=END{
       if day==1 {
         s.run(EARLY);let p=&s.u;assert_eq!(p.simulation_ticks(),start+EARLY);
         assert_eq!(&p.ecology_stats()[25..=26],budget.as_slice());
         early=Some(json!({"tick":p.simulation_ticks(),"state":digest(p),
          "passes":TRACE.with(|v|v.borrow().as_ref().unwrap().moves),
          "liquid":p.ecology_stats()[Water as usize],"realReceiver":lower_water(&s,a,b,dir)}));
         s.run(DAY-EARLY);
       }else if day>1{s.run(DAY);}
       let u=&s.u;let q=u.ecology_stats();let t=u.life_trial.as_ref().unwrap();t.audit(u);
       let w=u.ecology_water_ledger();let soil=u.ecology_mineral_ledger();
       assert_eq!(u.simulation_ticks(),start+day*DAY);
       assert!(!t.no_expiry);assert_eq!(&q[25..=26],budget.as_slice());assert_eq!([w.iter().sum::<u32>(),soil.iter().sum::<u32>()],[q[25],q[26]]);
       let (roots,food,foliage)=rooted_food(&s);
       let family=|r:&Individual|r.species==Plant&&!r.arrival&&r.parent.is_some_and(|p|original.contains(&p));
       if day==4 {for &j in &roots{if family(&t.records[j]){rooted4.insert(j);}}}
       if day==12 {for &j in &rooted4{if roots.contains(&j)&&food.contains(&j){same12.insert(j);}}}
       let seeds=t.records.iter().filter(|r|r.species==Seed&&!r.arrival&&r.parent.is_some_and(|p|family(&t.records[p]))).count();
       let mites=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some_and(|p|t.records[p].species==Mite)).count();
       let fungi=t.records.iter().filter(|r|r.species==Fungus&&!r.arrival&&r.parent.is_some_and(|p|t.records[p].species==Fungus)).count();
       let meals=TRACE.with(|v|v.borrow().as_ref().unwrap().meals);
       let receiver=lower_water(&s,a,b,dir);
       days.push(json!({"day":day,"tick":u.simulation_ticks(),"state":digest(u),"budget":budget,"normalAges":!t.no_expiry,
          "receiver":receiver,"liquid":q[Water as usize],"meals":meals,"directSeeds":seeds,"edibleLeaves":foliage,
          "fungi":q[Fungus as usize],"mites":q[Mite as usize],"actualMiteOffspring":mites,"actualFungiOffspring":fungi,
          "water":w,"mineral":soil}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let family=|r:&Individual|r.species==Plant&&!r.arrival&&r.parent.is_some_and(|p|original.contains(&p));
    let plants:Vec<_>=t.records.iter().enumerate().filter_map(|(i,r)|family(r).then(||json!([i,r.parent.unwrap(),r.birth,r.finish]))).collect();
    TRACE.with(|t|*t.borrow_mut()=None);
    let report=json!({"case":label,"arm":arm,"opening":m,"early":early.unwrap(),"days":days,"openingSeeds":original,
        "actualG1":plants,"actualRooted4":rooted4,"sameRootEdible12":same12});
    fs::write(env::var("R132_RESULT").unwrap(),serde_json::to_vec(&report).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r132_real_signed_water_flux_guard(){
    use Species::*;
    let mut s=Scenario::new(32,32);s.u.seed_initial_simulation(91657716);
    s.set_with(9,9,Water,110,0);s.set(9,10,Wall);s.set(8,10,Wall);
    s.set_with(20,19,Water,111,0);s.set(20,20,Wall);s.set(21,20,Wall);
    s.set_with(9,21,Water,110,0);
    for (x,y) in [(9,22),(8,22),(10,22),(8,21),(10,21)]{s.set(x,y,Wall);}
    s.u.temperatures.fill(18);
    let initial=s.u.ecology_stats()[25..=26].to_vec();assert_eq!(initial.as_slice(),&[3,0]);
    TRACE.with(|t|*t.borrow_mut()=Some(Flux{n:32,dir:1,gates:[10,20],until:EARLY,moves:[[0;2];2],meals:[0;6]}));
    for (x,y) in [(9,9),(20,19),(9,21)]{
        let index=s.idx(x,y);let c=s.u.cells[index];
        crate::species::update_water(c,crate::SandApi{x:x as i32,y:y as i32,universe:&mut s.u});
        assert_eq!(&s.u.ecology_stats()[25..=26],initial.as_slice());
    }
    // Stock rand_dir includes zero; then the same native Water updater
    // can take its momentum-directed lateral path instead of a diagonal.
    let forward=[(10,10),(11,9)].iter().copied().find(|&(x,y)|s.u.cells[s.idx(x,y)].species==Water).unwrap();
    let reverse=[(19,20),(18,19)].iter().copied().find(|&(x,y)|s.u.cells[s.idx(x,y)].species==Water).unwrap();
    assert_eq!(s.u.cells[s.idx(9,21)].species,Water);
    let f=TRACE.with(|v|v.borrow_mut().take().unwrap());
    assert_eq!(f.moves,[[1,0],[0,1]]);
    let report=json!({"actualForwardAtFirst":f.moves[0][0],"actualReverseAtSecond":f.moves[1][1],
      "closed":initial,"trappedInPlace":true,"bothChannels":f.moves,"forwardPosition":forward,"reversePosition":reverse});
    fs::write(env::var("R132_RESULT").unwrap(),serde_json::to_vec(&report).unwrap()).unwrap();
}
