use super::*;
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const CUT:u32=42;
const END:u32=CUT+7;
#[derive(Default)]
struct Field {
    possible:u64, paid:u64, partners:BTreeMap<(usize,usize),(u32,u32,u32)>, meals:[u32;6],
}
thread_local!{static FIELD:RefCell<Option<Field>>=const{RefCell::new(None)};}
pub(super) fn active()->bool{FIELD.with(|m|m.borrow().is_some())}
pub(super) fn potential(u:&Universe,grass:usize,fungus:usize,paid:bool){
    FIELD.with(|m|if let Some(x)=m.borrow_mut().as_mut(){
        let t=u.life_trial.as_ref().unwrap();
        let g=t.positions[grass].expect("actual Grass participant");
        let f=t.positions[fungus].expect("actual Fungus participant");
        assert_ne!(g,f);assert_eq!(t.records[g].species,Plant);assert_eq!(t.records[f].species,Fungus);
        assert!(t.records[g].finish.is_none()&&t.records[f].finish.is_none());
        let now=u.simulation_ticks;
        x.possible+=1;
        x.paid+=u64::from(paid);
        let v=x.partners.entry((g,f)).or_insert((now,now,0));
        v.1=now;v.2+=1;
    });
}
pub(super) fn meal(a:Species,b:Species){
    use Species::*;
    let i=match(a,b){
        (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return
    };
    FIELD.with(|z|if let Some(t)=z.borrow_mut().as_mut(){t.meals[i]+=1;});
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
      "tick":u.simulation_ticks,"generation":u.generation,"thermal":u.thermal_tick,
      "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "realWaterFlow":u.water_flow_observation(),"realMineralFlow":u.grass_mineral_flow_observation(),
      "track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
      "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
      "grassBirth":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
      "arrivals":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(2317429403u32,0,0,false),"f0-w-u"=>(3739410121,10,8,true),
          _=>panic!("invalid controlled fixture")};
       let (n,h,y)=(301,17,9);
       let mut s=Scenario::new(n,h);s.u.test_shared_bed=true;
       s.u.seed_initial_simulation(rng);
       s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
       for x in 0..n {s.set(x,16,Wall);}
       for k in 0..100 {s.set_with(1+3*k,y,Plant,55,crate::botany::pack(1,1));}
       for patch in 0..10{
          let x=3+30*patch;s.set(x,y,Wood);
          s.set_with(x+6,y,Organic,crate::botany::pack(2,4),0);
          if web { s.set(x+12,y,Water);s.set(x+18,y-1,Mite); }
       }
       if web{for x in [35,185]{s.set(x,y-1,Predator);}}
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
    let p=PathBuf::from(env::var("R155_OPEN").unwrap());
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
fn true_grass_seed(t:&Trial,j:usize,f0:bool,roster:&BTreeSet<usize>)->bool {
    use Species::*;
    let a=&t.records[j];
    if a.species!=Seed||a.arrival{return false;}
    let Some(parent)=a.parent else{return false;};
    let b=&t.records[parent];
    if b.species!=Plant||b.arrival{return false;}
    if f0 {roster.contains(&parent)} else {b.parent.is_some_and(|p|roster.contains(&p))}
}
#[test]
#[ignore]
fn r155_actual_reciprocity_and_ordinary_life(){
    use Species::*;
    let label=env::var("R155_CASE").unwrap();
    let arm=env::var("R155_ARM").unwrap();
    let treatment=match arm.as_str(){"stock"=>false,"exchange"=>true,_=>panic!("arm")};
    let(mut s,m,f0)=open(&label);
    DEMO.with(|z|{assert!(z.borrow().is_none());*z.borrow_mut()=Some(Trace{on:treatment,paid:Vec::new()});});
    FIELD.with(|z|{assert!(z.borrow().is_none());*z.borrow_mut()=Some(Field::default());});
    let start=s.u.simulation_ticks();
    let role=if f0{Plant}else{Seed};
    let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(j,r)|
       (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(j)).collect();
    assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
    assert_eq!(s.count(Fungus),0);
    let contract=|t:&Trial,i:usize| {
       let r=&t.records[i];
       r.species==Plant&&!r.arrival&&if f0{roster.contains(&i)}else{r.parent.is_some_and(|p|roster.contains(&p))}
    };
    let w0=s.u.ecology_stats()[25..=26].to_vec();
    s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
    let mut days=Vec::new();let mut original_4=BTreeSet::new();let mut original_12=BTreeSet::new();
    let mut durable=Vec::new();let mut young=BTreeSet::new();let mut once=BTreeSet::new();
    for d in 0..=END{
       if d>0{s.run(DAY);}
       let (roots,edible,foliage)=rooted_food(&s);
       let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);assert!(!t.no_expiry);
       let q=u.ecology_stats();let now=u.simulation_ticks();
       let wet=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
       assert_eq!(now,start+d*DAY);assert_eq!(&q[25..=26],w0.as_slice());
       assert_eq!([wet.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
       for (j,r) in t.records.iter().enumerate(){
         if r.species!=Plant||r.arrival{continue;}
         if d==4&&contract(t,j)&&roots.contains(&j){original_4.insert(j);}
         if d==12&&original_4.contains(&j)&&roots.contains(&j)&&edible.contains(&j){original_12.insert(j);}
         if r.birth<=start||r.birth>start+CUT*DAY{continue;}
         let Some(seed)=r.parent else{continue;};
         if !true_grass_seed(t,seed,f0,&roster){continue;}
         if (DAY..2*DAY).contains(&(now-r.birth))&&roots.contains(&j){young.insert(j);}
         if (7*DAY..8*DAY).contains(&(now-r.birth))&&roots.contains(&j){
             assert!(once.insert(j));
             durable.push(json!([j,seed,r.birth,now,edible.contains(&j),t.records[seed].parent.unwrap(),t.records[seed].birth]));
         }
       }
       let mite=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some_and(|j|t.records[j].species==Mite)).count();
       let fungus=t.records.iter().filter(|r|r.species==Fungus&&!r.arrival&&r.parent.is_some_and(|j|t.records[j].species==Fungus)).count();
       let seed=t.records.iter().enumerate().filter(|(j,r)|r.birth<=start+CUT*DAY&&true_grass_seed(t,*j,f0,&roster)).count();
       let (opportunity,paid,meals)=FIELD.with(|v|{let a=v.borrow();let it=a.as_ref().unwrap();(it.possible,it.paid,it.meals)});
       days.push(json!({"day":d,"tick":now,"state":digest(u),"budget":w0,"seed":seed,"foliage":foliage,
           "fungi":q[Fungus as usize],"mites":q[Mite as usize],"fungalChildren":fungus,"miteChildren":mite,
           "meals":meals,"water":wet,"minerals":n,"fertileSurface":active_surface(&s),"organic":q[Organic as usize],
           "nativeOpportunities":opportunity,"nativePaidExchange":paid,"arrivalsNotBirths":u.natural_colony_arrivals()}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let ends=if f0{roster.iter().map(|&j|{
       let e=t.records[j].finish.expect("true initial cohort completed its natural lifespan");
       assert!(e.0<=start+CUT*DAY);(j,e.0,format!("{:?}",e.1))
    }).collect::<Vec<_>>()}else{Vec::new()};
    let actual=DEMO.with(|z|z.borrow_mut().take().unwrap().paid);
    let seen=FIELD.with(|z|z.borrow_mut().take().unwrap());
    assert_eq!(actual.len() as u64,seen.paid);
    if !treatment{assert_eq!(seen.paid,0);}else{assert_eq!(seen.paid,seen.possible);}
    let heritable_seeds=t.records.iter().enumerate().filter_map(|(id,a)|{
        if a.birth>start+CUT*DAY||!true_grass_seed(t,id,f0,&roster){return None;}
        let g=a.parent.unwrap();let body=&t.records[g];
        assert!(body.finish.map_or(true,|e|a.birth<=e.0));
        Some((id,g,a.birth,body.birth))
    }).collect::<Vec<_>>();
    assert_eq!(heritable_seeds.len() as u64,days[CUT as usize]["seed"].as_u64().unwrap());
    let pairs=seen.partners.iter().map(|(&(g,f),&(first,last,real))| {
        let pf=&t.records[f];let gr=&t.records[g];
        assert_eq!(pf.species,Fungus);assert_eq!(gr.species,Plant);
        assert!(pf.finish.map_or(true,|e|last<=e.0) && gr.finish.map_or(true,|e|last<=e.0));
        json!({"grass":g,"fungus":f,"first":first,"last":last,"count":real,"originalSelectedGrass":contract(t,g),
            "grassBorn":gr.birth,"fungusBorn":pf.birth,"grassEnd":gr.finish.map(|e|e.0),"fungusEnd":pf.finish.map(|e|e.0),
            "grassAncestor":gr.parent})
    }).collect::<Vec<_>>();
    let out=json!({"label":label,"arm":arm,"initial":m,"freshF0":f0,"start":start,"normalAge":true,
       "openingRoster":roster,"trueFounderEnds":ends,"first4RootedOriginal":original_4,"same12EdibleOriginal":original_12,
       "trueSeeds":heritable_seeds,"durableActualRootsEdible7":durable,"rootsAtAge1":young,"opportunitiesPerTruePair":pairs,
       "actualTransfers":actual,"days":days});
    fs::write(env::var("R155_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
