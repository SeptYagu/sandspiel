use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const CUT:u32=42;
const END:u32=CUT+7;

thread_local!{static MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn meal(a:Species,b:Species){
    use Species::*;
    let i=match (a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
    MEALS.with(|z|if let Some(s)=z.borrow_mut().as_mut(){s[i]+=1;});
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
fn positions(m:&Value,key:&str)->BTreeSet<usize>{
    let a=m[key].as_array().unwrap();
    let q=a.iter().map(|x|x.as_u64().unwrap() as usize).collect::<BTreeSet<_>>();
    assert_eq!(a.len(),q.len());q
}
fn open(label:&str,arm:&str)->(Scenario,Value,BTreeMap<usize,u8>){
    use Species::*;
    let p=PathBuf::from(env::var("R156_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));assert_eq!(m["arm"],json!(arm));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    assert_eq!(m["ShaCells"],m[if arm=="stock"{"stockCells"}else{"modifiedCells"}]);
    let native=positions(&m,"nativeInitialSeeds");let stock=positions(&m,"v1Seeds");
    let mut supplied=BTreeSet::new();
    let copy=m["added"].as_array().unwrap();
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
        assert_eq!(species==Seed,native.contains(&i));
    }
    for row in copy {
        let site=row["position"].as_u64().unwrap() as usize;
        let bed=row["bed"].as_u64().unwrap() as usize;assert_eq!(bed,site+1);
        assert!(!stock.contains(&site) && supplied.insert(site));assert_eq!(s.u.cells[bed].species,Soil);
        let a=u8::from(arm=="paid-start");
        assert_eq!(u64::from(s.u.cells[bed].ra)+u64::from(a),row["originalN"].as_u64().unwrap());
        assert_eq!(u64::from(s.u.cells[bed].rb),row["W"].as_u64().unwrap());
        assert_eq!(s.u.cells[site].species,if a==1{Seed}else{Empty});
        if a==1 {assert_eq!((s.u.cells[site].ra,s.u.cells[site].rb),(30,0));}
    }
    let actual_expected=if arm=="stock"{stock.clone()}else{stock.union(&supplied).copied().collect()};
    assert_eq!(actual_expected,native);
    assert!(copy.len()>=n/50);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["start"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    let t=s.u.life_trial.as_ref().unwrap();let bank=native.iter().map(|&i|{
        let id=t.positions[i].expect("genuine native initial grass seed");
        assert_eq!(t.records[id].species,Seed);
        (id,u8::from(supplied.contains(&i)))
    }).collect::<BTreeMap<_,_>>();
    (s,m,bank)
}
fn grown_from_opening(t:&Trial,grass:usize,bank:&BTreeMap<usize,u8>)->Option<(usize,u8)>{
    let g=&t.records[grass];
    if g.species!=Plant||g.arrival{return None;}
    let initial=g.parent?;
    let tag=*bank.get(&initial)?;
    assert_eq!(t.records[initial].species,Seed);
    Some((initial,tag))
}
fn seed_of_opening_plant(t:&Trial,seed:usize,bank:&BTreeMap<usize,u8>)->Option<(usize,usize,u8)> {
    let z=&t.records[seed];
    if z.species!=Seed||z.arrival{return None;}
    let owner=z.parent?;
    let (founder,tag)=grown_from_opening(t,owner,bank)?;
    Some((owner,founder,tag))
}

#[test]
#[ignore]
fn r156_paid_start_actual_normal_ecology(){
    use Species::*;
    let name=env::var("R156_CASE").unwrap();let arm=env::var("R156_ARM").unwrap();
    assert!(arm=="stock"||arm=="paid-start");
    let(mut s,m,bank)=open(&name,&arm);
    let start=s.u.simulation_ticks();
    let w0=s.u.ecology_stats()[25..=26].to_vec();
    s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
    MEALS.with(|z|*z.borrow_mut()=Some([0;6]));
    let mut days=Vec::new();let mut settled_d12=[BTreeSet::new(),BTreeSet::new()];let mut rooted_d4=[BTreeSet::new(),BTreeSet::new()];
    let mut actual7=Vec::new();let mut once=BTreeSet::new();let mut first=Vec::new();
    for d in 0..=END{
       if d>0{s.run(DAY);}
       let(roots,edible,foliage)=rooted_food(&s);
       let u=&s.u;let q=u.ecology_stats();let t=u.life_trial.as_ref().unwrap();t.audit(u);
       let now=u.simulation_ticks();
       let wet=u.ecology_water_ledger();let mineral=u.ecology_mineral_ledger();
       assert!(!t.no_expiry);
       assert_eq!(now,start+d*DAY);assert_eq!(&q[25..=26],w0.as_slice());
       assert_eq!([wet.iter().sum::<u32>(),mineral.iter().sum::<u32>()],[q[25],q[26]]);
       for (j,b) in t.records.iter().enumerate(){
           if b.species!=Plant||b.arrival{continue;}
           if let Some((i,tag))=grown_from_opening(t,j,&bank){
              let a=tag as usize;
              if d==4 && roots.contains(&j){rooted_d4[a].insert(i);}
              if d==12 && roots.contains(&j)&&edible.contains(&j){settled_d12[a].insert(i);}
           }
           if b.birth<=start||b.birth>start+CUT*DAY{continue;}
           let Some(seed)=b.parent else{continue;};
           let Some((parent,initial,tag))=seed_of_opening_plant(t,seed,&bank)else{continue;};
           if !roots.contains(&j){continue;}
           if (DAY..2*DAY).contains(&(now-b.birth)){first.push((j,seed,parent,initial,tag));}
           if (7*DAY..8*DAY).contains(&(now-b.birth)){
              assert!(once.insert(j));
              actual7.push(json!([j,seed,parent,initial,tag,b.birth,now,edible.contains(&j)]));
           }
       }
       let mut seed_total=[0u32;2];
       for (j,r) in t.records.iter().enumerate(){
          if r.birth<=start+CUT*DAY{
             if let Some((_,_,tag))=seed_of_opening_plant(t,j,&bank){seed_total[tag as usize]+=1;}
          }
       }
       let mites=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some_and(|k|t.records[k].species==Mite)).count();
       let fungus=t.records.iter().filter(|r|r.species==Fungus&&!r.arrival&&r.parent.is_some_and(|k|t.records[k].species==Fungus)).count();
       let meals=MEALS.with(|z|*z.borrow().as_ref().unwrap());
       days.push(json!({"day":d,"tick":now,"state":digest(u),"budget":w0,
          "rootEdibleFoliage":foliage,"fungi":q[Fungus as usize],"mites":q[Mite as usize],"fungalChildren":fungus,"miteChildren":mites,
          "meals":meals,"water":wet,"minerals":mineral,"liquid":q[Water as usize],
          "arrivalsNotBirths":u.natural_colony_arrivals(),"physicalFertileSurface":active_surface(&s),"seedCountByOpeningClass":seed_total}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let own_roots=t.records.iter().enumerate().filter_map(|(id,a)|{
       let (opening,tag)=grown_from_opening(t,id,&bank)?;
       assert!(a.birth>=start&&t.records[opening].birth==start);
       Some((id,opening,tag,a.birth,a.finish.map(|b|(b.0,format!("{:?}",b.1)))))
    }).collect::<Vec<_>>();
    let real=t.records.iter().enumerate().filter_map(|(id,r)| {
       if r.birth>start+CUT*DAY{return None;}
       let (p,initial,tag)=seed_of_opening_plant(t,id,&bank)?;
       assert!(p!=id && initial!=p && r.birth>start);
       assert!(t.records[p].finish.map_or(true,|end|r.birth<=end.0));
       Some((id,p,initial,tag,r.birth))
    }).collect::<Vec<_>>();
    let bank_records=bank.iter().map(|(&id,&tag)|(id,tag,t.records[id].finish.map(|e|(e.0,format!("{:?}",e.1))))).collect::<Vec<_>>();
    let out=json!({"label":name,"arm":arm,"opening":m,"normalAge":true,"start":start,"days":days,
       "openingSeedFates":bank_records,"actualOpeningSeedPlants":own_roots,"actualFurtherTrueSeeds":real,
       "openingDay4Rooted":rooted_d4,"openingDay12Edible":settled_d12,"trueDescendantAge1Roots":first,"trueDescendantAge7Roots":actual7});
    fs::write(env::var("R156_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
