use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::BTreeMap,env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
#[derive(Default)]
struct Study {
 start:u32, observed:BTreeMap<(usize,u32),[u64;8]>, examples:Vec<Value>,
}
thread_local!{static NOTE:RefCell<Option<Study>>=const{RefCell::new(None)};}
fn active(on:bool,start:u32){NOTE.with(|v|*v.borrow_mut()=on.then(||Study{start,..Study::default()}));}
fn take()->Option<Study>{NOTE.with(|v|v.borrow_mut().take())}
fn rooted_side(u:&Universe,j:usize,h:usize)->bool {
 j%h+1<h&&u.cells[j].species==Species::Plant&&matches!(u.cells[j+1].species,Species::Soil|Species::Organic)
}
pub(crate) fn visit(u:&Universe,i:usize,x:usize,y:usize,h:usize,head_age:bool,
                    suitable:bool,lit:bool,e:u8,n:u8,phase:usize,generous:bool) {
 if !(head_age&&suitable&&lit&&e>=12&&y>0&&y+1<h&&
   (x+(u.simulation_ticks/DAY) as usize)%4==0&&(phase+x*13)%(if generous{96}else{192})==0){return;}
 NOTE.with(|a|{
    let mut a=a.borrow_mut();let Some(m)=a.as_mut()else{return;};
    let Some(t)=u.life_trial.as_ref()else{return;};
    let owner=t.positions[i].expect("actual focal grass");
    assert_eq!(t.records[owner].species,Species::Plant);
    let tick=u.simulation_ticks;let day=(tick-m.start)/DAY;
    let above=matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas);
    let stock_below=u.cells[i+1].species==Species::Plant;
    let index=usize::from(!above)+2*usize::from(!stock_below);
    let bin=m.observed.entry((owner,day)).or_default();
    bin[index]+=1;
    if index!=2 || n>0 {return;}
    bin[4]+=1; // exact stock absence of lower Plant, warm/lit/mature/on-phase, already N=0
    let w=u.width as usize;
    let nearby=[if x>0{Some(i-h)}else{None},if x+1<w{Some(i+h)}else{None}];
    if u.cells[i+1].species!=Species::Empty ||
       nearby.iter().flatten().copied().any(|j|matches!(u.cells[j].species,Species::Soil|Species::Organic)){return;}
    let anchors=nearby.iter().flatten().copied().filter(|&j|
        rooted_side(u,j,h)&&u.birth[j]==u.birth[i]&&u.birth[i]!=0).collect::<Vec<_>>();
    if anchors.is_empty(){return;}
    bin[5]+=1; // stock raw geometry and matching save stamps; may misidentify a neighbor
    let ids=anchors.iter().map(|&j|t.positions[j].expect("true neighbor")).collect::<Vec<_>>();
    let exact=ids.iter().all(|&id|id==owner);
    if exact{bin[6]+=1;}else{bin[7]+=1;}
    if m.examples.len()<128{
      let sites=anchors.iter().map(|&j|{let b=u.cells[j+1];(j,u.temperatures[j+1],if b.species==Species::Soil{b.rb}else{botany::water(b.ra)})}).collect::<Vec<_>>();
      m.examples.push(json!({"tick":tick,"site":i,"owner":owner,"stamp":u.birth[i],"nearbyTrueOwners":ids,
        "trueDirectSubstrateAnchors":sites,"realEnergy":e,"realReserveMineral":n,"sameOwnerAll":exact,
        "trueSeedDropBelowEmpty":true,"stockOnlyMissingBelow":true}));
    }
 });
}
fn seal(m:Study)->Value{
 json!({"counts":["originalHeadGeometryOK","onlyAboveBlocked","onlyBelowNotGrass","bothGeometryFail",
    "onlyBelowNotGrassAndActualReserveN0","sameStampDirectSideRootAndLiteralDrop","allSidesTrueSameOwner","wouldMistakeOneOrMoreOwners"],
    "dayRows":m.observed.into_iter().map(|((i,d),x)|(i,d,x)).collect::<Vec<_>>(),"sample":m.examples})
}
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
    let p=PathBuf::from(env::var("R159_OPEN").unwrap());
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


#[test]
#[ignore]
fn r159_side_head_guard(){
 let run=|which:u8,on:bool|{
   let mut s=Scenario::new(5,5);
   let (target,support)=((3,1),if which==2{(3,2)}else{(4,1)});
   let ia=s.idx(target.0,target.1);
   let ib=s.idx(support.0,support.1);
   s.set_with(support.0,support.1,Species::Plant,100,botany::pack(2,0));
   s.set_with(support.0,support.1+1,Species::Soil,0,2);
   if which==1||which==2 {s.set_with(target.0,target.1,Species::Plant,80,botany::pack(1,0));}
   if which==4{s.set_with(target.0,target.1-1,Species::Fungus,30,botany::pack(0,0));}
   s.u.temperatures.fill(18);
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,ib);
   if which!=1&&which!=2{
      super::grow(&mut s.u,ib,ia,Species::Plant,false);
      s.set_with(target.0,target.1,Species::Plant,80,botany::pack(1,0));
   }
   lifecycle::born(&mut s.u,ia);
   if which==4{let top=s.idx(target.0,target.1-1);lifecycle::born(&mut s.u,top);}
   s.u.restore_simulation_ticks(if which==3{9680}else{9672});
   let ledger=s.u.ecology_stats()[25..=26].to_vec();active(on,DAY);
   botany::transport(&mut s.u);
   assert_eq!(s.u.cells[ia].species,Species::Plant);
   let l=super::super::climate::light_at(&s.u,target.0,target.1);
   assert!(l>=botany::LIGHT_MIN);
   assert!(matches!(lifecycle::stage_at(&s.u,ia),lifecycle::Stage::Mature));
   botany::step_cell(&mut s.u,target.0,target.1,l);
   let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
   let fs=s.u.cells[ia].species;
   assert_eq!(s.u.cells[ib].species,Species::Plant);
   assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
   (digest(&s.u),fs,take())
 };
 let mut receipts=Vec::new();
 for i in 0..=4{
   let (a,sp,data)=run(i,true);let (b,old,zero)=run(i,false);
   assert!(zero.is_none());assert_eq!((a,sp),(b,old));
   let m=data.unwrap();let totals=m.observed.values().next().copied().unwrap_or([0;8]);
   match i{
      0=>assert_eq!(totals,[0,0,1,0,1,1,1,0]),
      1=>assert_eq!(totals,[0,0,1,0,1,1,0,1]),
      2=>{assert_eq!(totals,[1,0,0,0,0,0,0,0]);assert_eq!(sp,Species::Seed);}
      3=>assert!(m.observed.is_empty()),
      _=>assert_eq!(totals,[0,0,0,1,0,0,0,0]),
   }
   if i!=2{assert_eq!(sp,Species::Plant);}
   receipts.push(json!({"case":i,"physicalSpecies":sp,"trace":seal(m)}));
 }
 let result=json!({"native":true,"exactPairs":5,"noPhysicsChange":true,"cases":receipts});
 fs::write(env::var("R159_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r159_stock_side_geometry(){
 let tag=env::var("R159_CASE").unwrap();let flag=env::var("R159_ARM").unwrap();
 let on=match flag.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
 let (mut s,meta,_)=open(&tag);
 let start=s.u.simulation_ticks;
 let balance=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
 active(on,start);
 let mut check=Vec::new();
 for day in 0..=END{
    if day>0{s.run(DAY);}
    let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);assert!(!tr.no_expiry);
    assert_eq!(u.simulation_ticks,start+day*DAY);assert_eq!(&u.ecology_stats()[25..=26],balance.as_slice());
    check.push((day,u.simulation_ticks,digest(u),u.simulation_random_state(),balance.clone()));
 }
 let t=s.u.life_trial.as_ref().unwrap();
 let first=|p:&Individual|p.species==Species::Plant&&!p.arrival&&p.parent.is_some_and(|j|
    {let seed=&t.records[j];seed.species==Species::Seed&&seed.parent.is_none()&&!seed.arrival});
 let parents=t.records.iter().enumerate().filter(|(_,r)|first(r))
    .map(|(i,r)|json!([i,r.birth,r.finish.map(|(tick,c)|(tick,format!("{c:?}")))]))
    .collect::<Vec<_>>();
 let births=t.records.iter().enumerate().filter(|(_,r)|r.species==Species::Seed&&!r.arrival&&r.parent.is_some())
    .map(|(i,r)|json!([i,r.parent.unwrap(),r.birth,first(&t.records[r.parent.unwrap()])]))
    .collect::<Vec<_>>();
 let result=json!({"normalAge":true,"case":tag,"arm":flag,"open":meta,"checks":check,
    "realOpeningParents":parents,"realNewPlantSeeds":births,"survey":take().map(seal)});
 fs::write(env::var("R159_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
