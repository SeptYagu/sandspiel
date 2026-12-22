use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const CUT:u32=35;
const END:u32=CUT+7;

#[derive(Serialize)]
struct Hit {owner:usize, tick:u32, src:usize, dst:usize, gas:Species, birth:u32, natural_parent:bool}
pub(crate) struct Passage { owner:usize,src:usize,dst:usize,seed:Cell,air:Cell,heat:[i16;2],birth:u16 }
#[derive(Default)]
struct Trace { treatment:bool, encounters:[u64;3], swaps:[u64;3], first:BTreeMap<usize,Hit>, meals:[u32;6] }
thread_local!{static TRACE:RefCell<Option<Trace>>=const{RefCell::new(None)};}
fn kind(a:Species)->usize{
    match a {Species::Steam=>0,Species::Cloud=>1,Species::Gas=>2,_=>panic!("not a real gas phase")}
}
fn mode(treatment:bool){TRACE.with(|v|*v.borrow_mut()=Some(Trace{treatment,..Trace::default()}));}
fn take()->Trace{TRACE.with(|v|v.borrow_mut().take().unwrap())}
pub(crate) fn encounter(u:&Universe,x:i32,y:i32)->Option<Passage>{
   TRACE.with(|v|{
      let mut a=v.borrow_mut();let t=a.as_mut()?;
      let src=u.get_index(x,y);let dst=u.get_index(x,y+1);
      let seed=u.cells[src];let air=u.cells[dst];let k=kind(air.species);
      assert_eq!(seed.species,Species::Seed);
      let l=u.life_trial.as_ref().expect("tracked real seed");
      let owner=l.positions[src].expect("real source seed");
      let p=&l.records[owner];
      assert_eq!(p.species,Species::Seed);assert!(p.finish.is_none());assert!(l.positions[dst].is_none());
      t.encounters[k]+=1;
      t.first.entry(owner).or_insert(Hit{owner,tick:u.simulation_ticks,src,dst,gas:air.species,
       birth:p.birth,natural_parent:!p.arrival&&p.parent.is_some_and(|j|l.records[j].species==Species::Plant)});
      t.treatment.then(||Passage{owner,src,dst,seed,air,heat:[u.temperatures[src],u.temperatures[dst]],birth:u.birth[src]})
   })
}
pub(crate) fn verify(u:&Universe,p:Passage){
    let (a,b)=(u.cells[p.src],u.cells[p.dst]);
    assert_eq!((a.species,a.ra,a.rb),(p.air.species,p.air.ra,p.air.rb));
    assert_eq!((b.species,b.ra,b.rb),(p.seed.species,p.seed.ra,p.seed.rb));
    assert_eq!([u.temperatures[p.dst],u.temperatures[p.src]],p.heat);
    assert_eq!(u.birth[p.dst],p.birth);
    let l=u.life_trial.as_ref().unwrap();
    assert_eq!(l.positions[p.dst],Some(p.owner));assert!(l.positions[p.src].is_none());
    TRACE.with(|v|v.borrow_mut().as_mut().unwrap().swaps[kind(a.species)]+=1);
}
pub(crate) fn meal(a:Species,b:Species){
   use Species::*;
   let i=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
   TRACE.with(|s|if let Some(t)=s.borrow_mut().as_mut(){t.meals[i]+=1;});
}
fn fixture(upper:Species,lower:Species)->Scenario{
    let mut s=Scenario::new(9,9);
    s.u.seed_initial_simulation(4478136);
    s.u.test_shared_bed=true;
    s.set_with(4,3,upper,27,crate::botany::pack(1,2));
    let v=match lower {
      Species::Steam=>[110,crate::climate::HUMID_VAPOR],
      Species::Cloud=>[110,1],
      Species::Soil=>[4,3],
      Species::Organic=>[crate::botany::pack(2,4),7],
      Species::Plant=>[54,crate::botany::pack(1,1)],
      _=>[0,0]};
    s.set_with(4,4,lower,v[0],v[1]);s.set_with(4,5,Species::Soil,4,3);
    s.u.temperatures.fill(18);let (a,b)=(s.idx(4,3),s.idx(4,4));
    s.u.temperatures[a]=21;s.u.temperatures[b]=17;
    s.u.simulation_ticks=8;
    Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,a);
    if lifecycle::tracks_life(lower){lifecycle::born(&mut s.u,b);}
    s
}
fn budget(s:&Scenario)->Vec<u32>{s.u.ecology_stats()[25..=26].to_vec()}
fn fall(s:&mut Scenario){
    let a=s.idx(4,3);let c=s.u.cells[a];
    crate::species::update_seed(c,crate::SandApi{x:4,y:3,universe:&mut s.u});
}
#[test]
#[ignore]
fn r131_real_air_guard(){
    use Species::*;
    let mut rows=Vec::new();
    for gas in [Steam,Cloud,Gas]{
        let mut stock=fixture(Seed,gas);let mut compact=fixture(Seed,gas);
        let (a,b,c)=(stock.idx(4,3),stock.idx(4,4),stock.idx(4,5));
        let w=budget(&stock);let start_rng=stock.u.simulation_random_state();
        let mut reference=fixture(Seed,gas);fall(&mut reference);
        mode(false);fall(&mut stock);let off=take();
        assert_eq!(digest(&stock.u),digest(&reference.u));assert_eq!(off.encounters[kind(gas)],1);
        assert_eq!(stock.u.cells[a].species,Seed);assert_eq!(stock.u.cells[b].species,gas);assert_eq!(off.swaps,[0;3]);
        mode(true);fall(&mut compact);let on=take();
        assert_eq!(on.swaps[kind(gas)],1);assert_eq!(compact.u.cells[a].species,gas);
        assert_eq!(compact.u.cells[b].species,Seed);assert_eq!(compact.u.birth[b],stock.u.birth[a]);
        assert_eq!(budget(&compact),w);assert_eq!(budget(&stock),w);
        assert_eq!(compact.u.simulation_random_state(),start_rng);
        assert_eq!(stock.u.simulation_random_state(),start_rng);
        for _ in 0..100 {
           compact.u.simulation_ticks+=8;compact.u.generation=compact.u.generation.wrapping_add(1);compact.u.marks.clear();
           crate::botany::step_cell(&mut compact.u,4,4,60);
           if compact.u.cells[b].species==Plant{break;}
        }
        let l=compact.u.life_trial.as_ref().unwrap();
        let child=l.positions[b].unwrap();assert_eq!(l.records[child].species,Plant);assert_eq!(l.records[child].parent,Some(0));
        assert_eq!((compact.u.cells[c].rb,compact.u.cells[c].ra),(2,3));
        assert_eq!(budget(&compact),w);
        rows.push(json!({"gas":gas,"original":0,"rootedWitnessChild":child,"stockNoMotion":true,"movementNoRng":true,"closedWN":w,"actualBedPaid":[1,1]}));
    }
    for (up,down) in [(TreeSeed,Steam),(Seed,Soil),(Seed,Organic),(Seed,Water),(Seed,Stone),(Seed,Plant),(Seed,Empty),(Seed,Fungus)]{
        let mut a=fixture(up,down);let mut b=fixture(up,down);
        mode(false);fall(&mut a);let x=take();
        mode(true);fall(&mut b);let y=take();
        assert_eq!(digest(&a.u),digest(&b.u));assert_eq!(x.encounters,[0;3]);assert_eq!(y.swaps,[0;3]);
        assert_eq!(budget(&a),budget(&b));
        rows.push(json!({"negative":[up,down],"exactState":digest(&a.u)}));
    }
    fs::write(env::var("R131_RESULT").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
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
    let p=PathBuf::from(env::var("R131_OPEN").unwrap());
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
fn r131_actual_normal_air_field(){
    use Species::*;
    let label=env::var("R131_CASE").unwrap();let arm=env::var("R131_ARM").unwrap();
    let on=match arm.as_str(){"gas"=>true,"stock"=>false,_=>panic!("arm")};
    let (mut s,m)=read_stock(&label);
    mode(on);
    let start=s.u.simulation_ticks();
    let roster:BTreeSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|{
        if !r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==Seed{Some(i)}else{None}
    }).collect();
    assert_eq!(roster.len(),m["Seed"].as_u64().unwrap() as usize);
    let w0=budget(&s);
    let mut days=Vec::new();let mut p4=BTreeSet::new();let mut p12=BTreeSet::new();
    let mut durable=Vec::new();let mut rooted_cross=Vec::new();let mut seen=BTreeSet::new();
    for d in 0..=END{
      if d>0{s.run(DAY);}
      let (roots,edible,foliage)=rooted_food(&s);
      let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
      let q=u.ecology_stats();let tick=u.simulation_ticks();
      let water=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
      assert!(!t.no_expiry);assert_eq!(tick,start+d*DAY);assert_eq!(&q[25..=26],w0.as_slice());
      assert_eq!([water.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
      let family=|seed:usize|{
        let a=&t.records[seed];if a.species!=Seed||a.arrival{return false;}
        let Some(parent)=a.parent else{return false;};
        let b=&t.records[parent];b.species==Plant&&!b.arrival&&b.parent.is_some_and(|p|roster.contains(&p))
      };
      for (j,r) in t.records.iter().enumerate(){
        if r.species!=Plant||r.arrival{continue;}
        let Some(seed)=r.parent else{continue;};
        if t.records[seed].species!=Seed{continue;}
        if d==4&&roster.contains(&seed)&&roots.contains(&j){p4.insert(j);}
        if d==12&&p4.contains(&j)&&roots.contains(&j)&&edible.contains(&j){p12.insert(j);}
        if r.birth<=start||r.birth>start+CUT*DAY||!(7*DAY..8*DAY).contains(&(tick-r.birth)){continue;}
        if roots.contains(&j){
           assert!(seen.insert(j));
           if family(seed){durable.push(json!([j,seed,r.birth,tick,edible.contains(&j)]));}
           let hit=TRACE.with(|z|{
             let v=z.borrow();v.as_ref().unwrap().first.get(&seed)
                .map(|h|(h.tick,h.natural_parent))});
           if let Some((first,pure))=hit {
              assert!(first<=r.birth);
              rooted_cross.push(json!([j,seed,first,r.birth,tick,edible.contains(&j),pure,family(seed)]));
           }
        }
      }
      let seeds=t.records.iter().enumerate().filter(|(j,a)|a.birth<=start+CUT*DAY&&family(*j)).count();
      let mite=t.records.iter().filter(|a|a.species==Mite&&!a.arrival&&a.parent.is_some_and(|p|t.records[p].species==Mite)).count();
      let fungus=t.records.iter().filter(|a|a.species==Fungus&&!a.arrival&&a.parent.is_some_and(|p|t.records[p].species==Fungus)).count();
      let meals=TRACE.with(|z|z.borrow().as_ref().unwrap().meals);
      days.push(json!({"day":d,"tick":tick,"state":digest(u),"rng":u.simulation_random_state(),"budget":w0,"seed":seeds,
         "foliage":foliage,"fungi":q[Fungus as usize],"mites":q[Mite as usize],"miteOffspring":mite,"fungalOffspring":fungus,
         "actualMeals":meals,"water":water,"mineral":n,"warmWetFertileSurface":active_surface(&s),
         "actualArrivals":u.natural_colony_arrivals()}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let parents=t.records.iter().enumerate().filter_map(|(j,r)|{
        if r.species!=Plant||r.arrival||!r.parent.is_some_and(|p|roster.contains(&p))||r.birth>start+CUT*DAY{return None;}
        Some(json!([j,r.parent.unwrap(),r.birth,r.finish]))
    }).collect::<Vec<_>>();
    let trace=take();let mut events=trace.first.into_values().collect::<Vec<_>>();
    events.sort_by_key(|r|(r.tick,r.owner));if !on{assert_eq!(trace.swaps,[0;3]);}else{assert_eq!(trace.encounters,trace.swaps);}
    let out=json!({"label":label,"arm":arm,"opening":m,"normalAges":!t.no_expiry,"start":start,"days":days,
       "roster":roster,"rootedOpening4":p4,"sameRootEdible12":p12,"actualOriginalFamilies":parents,"durable":durable,
       "encounterByPhase":trace.encounters,"actualSwapsByPhase":trace.swaps,"firstContacts":events,"sameContactSeedRooted7":rooted_cross});
    fs::write(env::var("R131_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
