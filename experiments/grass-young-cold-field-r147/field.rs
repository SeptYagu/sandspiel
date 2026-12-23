use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::path::PathBuf;
use std::{env,fs};

const CUT:u32=42;
const END:u32=CUT+7;

thread_local!{static MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn field_meal(a:Species,b:Species) {
    use Species::*;
    let i=match(a,b){
        (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return
    };
    MEALS.with(|m|if let Some(t)=m.borrow_mut().as_mut(){t[i]+=1;});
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
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(1795018261u32,0,0,false),"f0-w-u"=>(2084671913,10,8,true),
          "f0-g-a"=>(179771007,20,0,false),"f0-w-w"=>(2827501159,30,-16,true),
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
    let p=PathBuf::from(env::var("R147_OPEN").unwrap());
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
fn r147_normal_native_young_cold_field(){
    use Species::*;
    let label=env::var("R147_CASE").unwrap();
    let arm=env::var("R147_ARM").unwrap();
    let on=match arm.as_str(){"cold-rest"=>true,"stock"=>false,_=>panic!("arm")};
    let(s,m,f0)=open(&label);let mut s=s;
    MONITOR.with(|m|{assert!(m.borrow().is_none());*m.borrow_mut()=Some(Trace{active:on,..Default::default()});});
    MEALS.with(|z|{assert!(z.borrow().is_none());*z.borrow_mut()=Some([0;6]);});
    let start=s.u.simulation_ticks();
    let founding_role=if f0{Plant}else{Seed};
    let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|{
        if !r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==founding_role{Some(i)}else{None}
    }).collect();
    assert_eq!(roster.len(),if f0{100}else{m["Seed"].as_u64().unwrap() as usize});
    let w0=s.u.ecology_stats()[25..=26].to_vec();
    let mut days=Vec::new();let mut p4=BTreeSet::new();let mut p12=BTreeSet::new();
    let mut durable=Vec::new();let mut lineage=BTreeSet::new();
    for d in 0..=END{
      if d>0{s.run(DAY);}
      let (roots,edible,foliage)=rooted_food(&s);
      let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
      let q=u.ecology_stats();let tick=u.simulation_ticks();
      let water=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
      assert_eq!(tick,start+d*DAY);assert_eq!(&q[25..=26],w0.as_slice());
      assert_eq!([water.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
      for (j,r) in t.records.iter().enumerate(){
         if r.species!=Plant||r.arrival{continue;}
         let open_parent=if f0{roster.contains(&j)}else{r.parent.is_some_and(|p|roster.contains(&p))};
         if d==4&&open_parent&&roots.contains(&j){p4.insert(j);}
         if d==12&&p4.contains(&j)&&roots.contains(&j)&&edible.contains(&j){p12.insert(j);}
         if r.birth<=start||r.birth>start+CUT*DAY||!(7*DAY..8*DAY).contains(&(tick-r.birth)){continue;}
         if let Some(seed)=r.parent{
            if roots.contains(&j)&&true_grass_seed(t,seed,f0,&roster){
               assert!(lineage.insert(j));
               durable.push(json!([j,seed,r.birth,tick,edible.contains(&j),t.records[seed].parent.unwrap(),t.records[seed].birth]));
            }
         }
      }
      let seeds=t.records.iter().enumerate().filter(|(j,a)|a.birth<=start+CUT*DAY&&true_grass_seed(t,*j,f0,&roster)).count();
      let mite=t.records.iter().filter(|a|a.species==Mite&&!a.arrival&&a.parent.is_some_and(|p|t.records[p].species==Mite)).count();
      let fungus=t.records.iter().filter(|a|a.species==Fungus&&!a.arrival&&a.parent.is_some_and(|p|t.records[p].species==Fungus)).count();
      let meals=MEALS.with(|z|*z.borrow().as_ref().unwrap());
      let active=active_surface(&s);
      days.push(json!({"day":d,"tick":tick,"state":digest(u),"budget":w0,"seed":seeds,"foliage":foliage,
         "fungi":q[Fungus as usize],"mites":q[Mite as usize],"miteOffspring":mite,"fungalOffspring":fungus,
         "actualMeals":meals,"water":water,"mineral":n,"physicallyWarmWetFertileSurface":active,
         "realArrivalsNotOffspring":u.natural_colony_arrivals(),"org":q[Organic as usize]}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let ends:Vec<_>=if f0{roster.iter().map(|&i|{
        let p=&t.records[i];let (end,why)=p.finish.expect("100 complete actual initial endpoints");
        assert!(end<=start+CUT*DAY);
        let births=t.records.iter().enumerate().filter_map(|(j,k)|{
          if k.species==Seed && !k.arrival && k.parent==Some(i){assert!((start..=end).contains(&k.birth));Some((j,k.birth))}else{None}
        }).collect::<Vec<_>>();
        json!([i,end,why,births])
    }).collect()}else{vec![]};
    let natural_direct=if f0{vec![]}else{t.records.iter().enumerate().filter_map(|(sid,r)|{
        if r.birth>start+CUT*DAY||!true_grass_seed(t,sid,false,&roster){return None;}
        let grass=r.parent.unwrap();let b=&t.records[grass];let opening_seed=b.parent.unwrap();
        assert!(roster.contains(&opening_seed)&&t.records[opening_seed].species==Seed);
        Some((sid,grass,opening_seed,r.birth,b.birth))
    }).collect::<Vec<_>>()};
    let trace=MONITOR.with(|z|z.borrow_mut().take().unwrap().changes);
    let _=MEALS.with(|z|z.borrow_mut().take().unwrap());
    let mut debit_owners:BTreeMap<usize,(u32,Option<usize>,u32,[u32;4])>=BTreeMap::new();
    let mut first=None;
    for (tick,id,site,temp,e,body,soil,cost,active) in trace{
        assert!(tick>start&&tick<=start+END*DAY&&tick%8==0&&(tick/8)%32==0&&(tick/8)%300>=32);
        assert!((-12..3).contains(&temp)&&e>0&&body>0&&soil>0&&cost==1&&active==on);
        let parent=t.records[id].parent;
        let origin=if f0&&roster.contains(&id){0}else if !f0&&parent.is_some_and(|p|roster.contains(&p)){1}
            else if parent.is_some_and(|p|true_grass_seed(t,p,f0,&roster)){2}else{3};
        let v=debit_owners.entry(id).or_insert((t.records[id].birth,parent,origin,[0;4]));
        let stage=(crate::climate::day_of_year(tick)/10) as usize;
        v.3[stage]+=1;
        first.get_or_insert((tick,id,site,temp,e,body,soil,active));
    }
    let out=json!({"label":label,"arm":arm,"m":m,"normalAges":!t.no_expiry,"f0":f0,"start":start,"days":days,
       "roster":roster,"originalRooted4":p4,"originalSameRootEdible12":p12,"trueParents":ends,"trueNaturalDirect":natural_direct,"durable":durable,
       "firstRealCostSlot":first,"coldDebitsByLivingOwner":debit_owners,"caseRngStart":m["evolution"]});
    fs::write(env::var("R147_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
