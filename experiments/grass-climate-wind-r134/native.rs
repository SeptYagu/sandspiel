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
struct Hit {owner:usize,tick:u32,src:usize,dst:usize,dx:i32,vx:i16,birth:u32,natural_parent:bool}
pub(crate) struct Drift {owner:usize,src:usize,dst:usize,vertical:usize,above:usize,
    seed:Cell,vacancy:Cell,vertical_cell:Cell,above_cell:Cell,heat:[i16;4],birth:u16,dir:usize}
#[derive(Default)]
struct Trace {treatment:bool,encounters:[u64;2],swaps:[u64;2],first:BTreeMap<usize,Hit>,meals:[u32;6]}
thread_local!{static TRACE:RefCell<Option<Trace>>=const{RefCell::new(None)};}
fn mode(treatment:bool){TRACE.with(|v|*v.borrow_mut()=Some(Trace{treatment,..Trace::default()}));}
fn take()->Trace{TRACE.with(|v|v.borrow_mut().take().unwrap())}
pub(crate) fn encounter(u:&Universe,x:i32,y:i32,dx:i32,vx:i16)->Option<Drift>{
    TRACE.with(|v|{
      let mut a=v.borrow_mut();let t=a.as_mut()?;
      let (src,dst,vertical,above)=(u.get_index(x,y),u.get_index(x+dx,y+1),u.get_index(x,y+1),u.get_index(x+dx,y));
      let (seed,vacancy,vertical_cell,above_cell)=(u.cells[src],u.cells[dst],u.cells[vertical],u.cells[above]);
      assert_eq!(seed.species,Species::Seed);
      assert!([vacancy,vertical_cell,above_cell].iter().all(|c|c.species==Species::Empty));
      assert!(vx.abs()>=5&&dx==i32::from(vx.signum()));
      let l=u.life_trial.as_ref().expect("tracked real seed");
      let owner=l.positions[src].expect("real source seed");
      let p=&l.records[owner];assert_eq!(p.species,Species::Seed);assert!(p.finish.is_none());
      assert!([dst,vertical,above].iter().all(|j|l.positions[*j].is_none()));
      let dir=usize::from(dx>0);
      t.encounters[dir]+=1;
      t.first.entry(owner).or_insert(Hit{owner,tick:u.simulation_ticks,src,dst,dx,vx,birth:p.birth,
        natural_parent:!p.arrival&&p.parent.is_some_and(|j|l.records[j].species==Species::Plant)});
      t.treatment.then(||Drift{owner,src,dst,vertical,above,seed,vacancy,vertical_cell,above_cell,
          heat:[src,dst,vertical,above].map(|j|u.temperatures[j]),birth:u.birth[src],dir})
    })
}
pub(crate) fn verify(u:&Universe,p:Drift){
    let (a,b)=(u.cells[p.src],u.cells[p.dst]);
    assert_eq!((a.species,a.ra,a.rb),(p.vacancy.species,p.vacancy.ra,p.vacancy.rb));
    assert_eq!((b.species,b.ra,b.rb),(p.seed.species,p.seed.ra,p.seed.rb));
    assert_eq!([p.dst,p.src,p.vertical,p.above].map(|j|u.temperatures[j]),p.heat);
    assert_eq!((u.cells[p.vertical],u.cells[p.above]),(p.vertical_cell,p.above_cell));
    assert_eq!(u.birth[p.dst],p.birth);
    let l=u.life_trial.as_ref().unwrap();
    assert_eq!(l.positions[p.dst],Some(p.owner));assert!(l.positions[p.src].is_none());
    TRACE.with(|v|v.borrow_mut().as_mut().unwrap().swaps[p.dir]+=1);
}
pub(crate) fn meal(a:Species,b:Species){
   use Species::*;
   let i=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
   TRACE.with(|s|if let Some(t)=s.borrow_mut().as_mut(){t.meals[i]+=1;});
}
fn budget(s:&Scenario)->Vec<u32>{s.u.ecology_stats()[25..=26].to_vec()}
fn flight(case:&str)->(Scenario,usize){
    use Species::*;
    let x=match case{"left"=>40,"edge"=>0,_=>24};let y=32;
    let mut s=Scenario::new(64,64);s.u.seed_initial_simulation(772804);
    s.u.test_shared_bed=true;
    s.u.temperatures.fill(20);
    for col in 0..64{
        s.set_with(col,63,Soil,4,4);
        let warm=match case{"edge"=>col<16,"left"=>col<32,_=>col>=32};
        let j=s.idx(col,63);
        s.u.temperatures[j]=if case=="calm"{20}else if warm{40}else{10};
    }
    s.set_with(x,y,if case=="tree"{TreeSeed}else{Seed},27,crate::botany::pack(1,2));
    let i=s.idx(x,y);s.u.temperatures[i]=if case=="calm"{20}else{21};
    let j=s.idx(x,y+1);s.u.temperatures[j]=17;
    if case!="edge"{
        let sx=if case=="left"{x-1}else{x+1};
        let j=s.idx(sx,y+1);s.u.temperatures[j]=16;
        s.set_with(sx,y+2,Soil,4,3);
        let j=s.idx(sx,y+2);s.u.temperatures[j]=20;
        if case=="wall-side"{s.set(sx,y,Wall);}
        if case=="wall-landing"{s.set(sx,y+1,Wall);}
    }
    if case=="supported"{s.set_with(x,y+1,Soil,4,3);}
    if case=="water"{s.set(x,y+1,Water);}
    if case=="porous"{s.set_with(x,y+1,Fungus,34,crate::botany::pack(1,0));}
    s.u.simulation_ticks=8;
    for _ in 0..8 {crate::weather::step(&mut s.u);}
    Trial::start(&mut s.u,false);
    let i=s.idx(x,y);lifecycle::born(&mut s.u,i);
    (s,x)
}
fn fall(s:&mut Scenario,x:usize){
    let a=s.idx(x,32);let c=s.u.cells[a];
    crate::species::update_seed(c,crate::SandApi{x:x as i32,y:32,universe:&mut s.u});
}
#[test]
#[ignore]
fn r134_real_wind_guard(){
    use Species::*;
    let mut rows=Vec::new();
    for case in ["right","left","calm","wall-side","wall-landing","supported","water","tree","porous","edge"]{
        let (mut stock,x)=flight(case);let (mut candidate,_)=flight(case);let (mut baseline,_)=flight(case);
        let vx=stock.u.climate.wind_at(x,32).0;
        if case=="calm"{assert_eq!(vx,0);}else{assert!(vx.abs()>=5,"real modeled weather did not drive {case}: {vx}");}
        if case=="edge"||case=="left"{assert!(vx<0);}else if case!="calm"{assert!(vx>0);}
        assert_eq!(digest(&stock.u),digest(&candidate.u));let opening=budget(&stock);
        let rng=stock.u.simulation_random_state();
        let a=stock.idx(x,32);let old=stock.u.birth[a];let id=stock.u.life_trial.as_ref().unwrap().positions[a].unwrap();
        fall(&mut baseline,x);
        mode(false);fall(&mut stock,x);let off=take();
        mode(true);fall(&mut candidate,x);let on=take();
        assert_eq!(digest(&baseline.u),digest(&stock.u));assert_eq!(off.swaps,[0;2]);
        assert_eq!(budget(&stock),opening);assert_eq!(budget(&candidate),opening);
        assert_eq!(stock.u.simulation_random_state(),rng);assert_eq!(candidate.u.simulation_random_state(),rng);
        if case!="right"&&case!="left"{
            assert_eq!(digest(&stock.u),digest(&candidate.u));assert_eq!(off.encounters,[0;2]);assert_eq!(on.swaps,[0;2]);
            rows.push(json!({"case":case,"vx":vx,"exactState":digest(&stock.u)}));continue;
        }
        let dx=vx.signum() as isize;let sx=x.checked_add_signed(dx).unwrap();
        let b=stock.idx(x,33);let c=candidate.idx(sx,33);let bed=candidate.idx(sx,34);
        assert_eq!(stock.u.cells[b].species,Seed);assert_eq!(candidate.u.cells[c].species,Seed);
        assert_eq!(candidate.u.birth[c],old);assert_eq!(stock.u.birth[b],old);
        assert_eq!(stock.u.life_trial.as_ref().unwrap().positions[b],Some(id));
        assert_eq!(candidate.u.life_trial.as_ref().unwrap().positions[c],Some(id));
        assert_eq!(off.encounters,on.encounters);assert_eq!(on.swaps,on.encounters);assert_eq!(on.swaps.iter().sum::<u64>(),1);
        for _ in 0..100 {
            candidate.u.simulation_ticks+=8;candidate.u.generation=candidate.u.generation.wrapping_add(1);candidate.u.marks.clear();
            crate::botany::step_cell(&mut candidate.u,sx,33,60);
            if candidate.u.cells[c].species==Plant{break;}
        }
        let l=candidate.u.life_trial.as_ref().unwrap();let child=l.positions[c].unwrap();
        assert_eq!(l.records[child].species,Plant);assert_eq!(l.records[child].parent,Some(id));
        assert_eq!((candidate.u.cells[bed].rb,candidate.u.cells[bed].ra),(2,3));
        assert_eq!(budget(&candidate),opening);
        rows.push(json!({"case":case,"vx":vx,"original":id,"actualChild":child,
           "src":[x,32],"stock":[x,33],"moved":[sx,33],"sameBirth":old,"movementNoRng":true,"closedWN":opening,"actualBedPaid":[1,1]}));
    }
    fs::write(env::var("R134_RESULT").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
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
    let p=PathBuf::from(env::var("R134_OPEN").unwrap());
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
fn r134_actual_normal_wind_field(){
    use Species::*;
    let label=env::var("R134_CASE").unwrap();let arm=env::var("R134_ARM").unwrap();
    let on=match arm.as_str(){"drift"=>true,"stock"=>false,_=>panic!("arm")};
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
    events.sort_by_key(|r|(r.tick,r.owner));if !on{assert_eq!(trace.swaps,[0;2]);}else{assert_eq!(trace.encounters,trace.swaps);}
    let out=json!({"label":label,"arm":arm,"opening":m,"normalAges":!t.no_expiry,"start":start,"days":days,
       "roster":roster,"rootedOpening4":p4,"sameRootEdible12":p12,"actualOriginalFamilies":parents,"durable":durable,
       "encounterByDirection":trace.encounters,"actualMovesByDirection":trace.swaps,"firstContacts":events,"sameDriftSeedRooted7":rooted_cross});
    fs::write(env::var("R134_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
