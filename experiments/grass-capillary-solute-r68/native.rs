//! R68: one real upward solvent event may carry one real existing mineral.
//! Test-only action after the stock capillary debit, not a general fertilizer pass.
use super::*;
use super::super::{soil,climate};
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=climate::DAY_TICKS;
#[derive(Default)]
struct Audit {
    treatment:bool,start:u32,phase:Option<u32>,tag:BTreeMap<usize,usize>,
    flows:[u64;3],eligible:[u64;3],treated:[u64;3],spoiled:[u64;3],
    crops:[u64;3],parents:[BTreeSet<usize>;3],late_owners:BTreeSet<usize>,germs:[u64;3],meal:[u64;6],terminal_f0:u64,
}
thread_local!{static V:RefCell<Audit>=RefCell::new(Audit::default());}
fn reset(treatment:bool,start:u32){V.with(|x|*x.borrow_mut()=Audit{treatment,start,..Audit::default()});}
fn phase(a:&mut Audit,u:&Universe)->usize {
    if a.phase!=Some(u.simulation_ticks){a.tag.clear();a.phase=Some(u.simulation_ticks);}
    match u.simulation_ticks.saturating_sub(a.start)/DAY {0..=7=>0,8..=20=>1,_=>2}
}
pub(crate) fn lift(u:&mut Universe,to:usize,from:usize){
    V.with(|v|{
        let mut a=v.borrow_mut();let time=phase(&mut a,u);a.flows[time]+=1;
        assert_eq!(to+1,from);
        let t=u.cells[to];let f=u.cells[from];
        assert_eq!((t.species,f.species),(Species::Soil,Species::Soil));assert!(t.rb>=1&&f.rb>=1);
        if t.ra!=0||f.ra<2{return;}
        a.eligible[time]+=1;if !a.treatment{return;}
        // Earlier same-phase donor quanta cannot be followed as the same
        // individual unit across a subsequent departure.
        if a.tag.remove(&from).is_some(){a.spoiled[time]+=1;}
        u.cells[to].ra=1;u.cells[from].ra-=1;
        assert!(a.tag.insert(to,from).is_none());
        a.treated[time]+=1;
    });
}
pub(crate) fn horizontal(u:&Universe,a0:usize,b0:usize) {
    V.with(|v|{
        let mut a=v.borrow_mut();let time=phase(&mut a,u);
        for i in [a0,b0] {if a.tag.remove(&i).is_some(){a.spoiled[time]+=1;}}
    });
}
pub(crate) fn uptake(u:&Universe,p:usize,source:usize,seed:bool) {
    V.with(|v|{
        let mut a=v.borrow_mut();let time=phase(&mut a,u);
        if a.tag.remove(&source).is_none(){return;}
        assert_eq!(u.cells[source].ra,0);
        assert_eq!(u.cells[p].species,if seed{Species::Seed}else{Species::Plant});
        if seed {a.germs[time]+=1;}
        else {
            a.crops[time]+=1;
            let t=u.life_trial.as_ref().expect("tracked live native root harvest");
            let id=t.positions[p].expect("same original root identity");
            a.parents[time].insert(id);
            if time>=1 {a.late_owners.insert(id);}
        }
    });
}
fn read_audit()->Value{V.with(|v|{
    let a=v.borrow();
    json!({"flows":a.flows,"eligible":a.eligible,"treated":a.treated,"spoiled":a.spoiled,"actualRootDebits":a.crops,
        "distinctRootOwners":a.parents.iter().map(|x|x.len()).collect::<Vec<_>>(),
        "lateUniqueRootOwners":a.late_owners.len(),"actualGermDebits":a.germs,"meals":a.meal,"archivedKindF0Terminal":a.terminal_f0})
})}
pub(crate) fn terminal(u:&Universe,i:usize) {
    if let Some(t)=u.life_trial.as_ref(){
        let k=t.positions[i].expect("terminal owner");let q=&t.records[k];
        if q.species==Species::Plant&&!q.arrival&&q.parent.is_none() {
            V.with(|v|{let mut a=v.borrow_mut();if q.birth==a.start{a.terminal_f0+=1;}});
        }
    }
}
pub(crate) fn actual_meal(_u:&Universe,target:Species){
    let k=match target{Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,Species::TreeLeaf=>3,Species::Mite=>4,_=>5};
    V.with(|v|v.borrow_mut().meal[k]+=1);
}

fn guard_fixture(top_w:u8,donor_w:u8,top_n:u8,donor_n:u8,frozen:bool,blocked:bool,crop:Species)->Scenario {
    use Species::*;
    let mut s=Scenario::new(8,10);let top=s.idx(3,4);
    for (x,y) in [(2,4),(4,4),(2,5),(4,5),(3,6)]{s.set(x,y,Wall);}
    s.set_with(3,3,crop,if crop==Plant{59}else{30},if crop==Plant{botany::pack(1,0)}else{0});
    s.set_with(3,4,Soil,top_n,top_w);
    s.set_with(3,5,if blocked{Stone}else{Soil},if blocked{0}else{donor_n},if blocked{0}else{donor_w});
    s.u.temperatures.fill(18);if frozen{s.u.temperatures[top+1]=0;}
    s.u.seed_initial_simulation(48127);
    Trial::start(&mut s.u,false);
    s
}
#[test]
fn r68_capillary_native_guard(){
    use Species::*;
    for crop in [Seed,Plant]{
        let mut a=guard_fixture(1,5,0,5,false,false,crop);let mut b=guard_fixture(1,5,0,5,false,false,crop);
        let s=a.idx(3,4);let original=a.u.ecology_stats();let rng=a.u.simulation_random_state();
        reset(false,0);soil::step(&mut a.u);
        assert_eq!((a.u.cells[s].rb,a.u.cells[s+1].rb),(2,4));
        assert_eq!((a.u.cells[s].ra,a.u.cells[s+1].ra),(0,5));
        reset(true,0);soil::step(&mut b.u);
        assert_eq!((b.u.cells[s].rb,b.u.cells[s+1].rb),(2,4));
        assert_eq!((b.u.cells[s].ra,b.u.cells[s+1].ra),(1,4));
        assert_eq!(b.u.simulation_random_state(),rng);
        assert_eq!(&b.u.ecology_stats()[25..27],&original[25..27]);
        if crop==Plant{
            botany::transport_at(&mut b.u,&[s-1]);assert_eq!(botany::nutrient(b.u.cells[s-1].rb),1);
            assert_eq!(read_audit()["actualRootDebits"][0],json!(1));
        }else{
            // Same phase: retry independent seed RNG until the predeclared native roll qualifies.
            for _ in 0..32 {botany::step_cell(&mut b.u,3,3,100);if b.u.cells[s-1].species==Plant{break;}}
            assert_eq!(b.u.cells[s-1].species,Plant);assert_eq!(read_audit()["actualGermDebits"][0],json!(1));
        }
        assert_eq!(&b.u.ecology_stats()[25..27],&original[25..27]);
        println!("R68_MICRO {}",json!({"crop":format!("{:?}",crop),"actualLift":true,"actualUse":true,"closed":true}));
    }
    for (name,w0,w1,n0,n1,frozen,blocked) in [
        ("no-rise",3,4,0,5,false,false),
        ("receiver-not-empty",1,5,1,5,false,false),
        ("donor-at-limit",1,5,0,1,false,false),
        ("frozen",1,5,0,5,true,false),
        ("sealed",1,5,0,5,false,true),
    ]{
        let mut a=guard_fixture(w0,w1,n0,n1,frozen,blocked,Plant);
        let mut b=guard_fixture(w0,w1,n0,n1,frozen,blocked,Plant);
        reset(false,0);soil::step(&mut a.u);
        reset(true,0);soil::step(&mut b.u);
        assert_eq!(read_audit()["treated"][0],json!(0));
        assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.temperatures,b.u.temperatures);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        println!("R68_NEG {}",name);
    }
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
fn seeded_family(t:&Trial,id:usize,controlled:bool)->bool{
    use Species::*;
    let a=&t.records[id];if a.species!=Seed||a.arrival{return false;}
    let Some(parent)=a.parent else{return false;};let p=&t.records[parent];
    if p.species!=Plant||p.arrival{return false;}
    if controlled{return p.parent.is_none();}
    p.parent.is_some_and(|s|{let q=&t.records[s];q.species==Seed&&!q.arrival&&q.parent.is_none()})
}
fn open(label:&str)->(Scenario,bool) {
    use Species::*;
    let controlled=label.starts_with("f0");
    if controlled {
        let (rng,season,web)=match label{"f0-0"=>(16,0,false),"f0-120"=>(2615305587,20,true),_=>panic!("unexpected founding case")};
        let mut s=Scenario::new(301,17);let y=9;
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.soil(0,y+1,301,16,4,soil::INITIAL_FERTILITY);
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
        let dir=PathBuf::from(env::var("R68_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"].as_str(),Some(label));
        let n=m["size"].as_u64().unwrap() as usize;
        let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
        assert_eq!((raw.len(),heat.len()),(n*n*4,n*n*2));
        let mut s=Scenario::new(n,n);
        for (i,c) in raw.chunks_exact(4).enumerate(){
            let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown pinned opening material")};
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
fn keyed(s:&Scenario)->String {
    use sha2::{Digest,Sha256};
    let u=&s.u;
    let b=serde_json::to_vec(&json!({"cells":u.cells,"temps":u.temperatures,"birth":u.birth,
       "time":u.simulation_ticks(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
       "bed":u.shared_bed_checkpoint(),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}
#[test]
#[ignore]
fn r68_capillary_world(){
    let label=env::var("R68_CASE").unwrap();let arm=env::var("R68_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"capillary"));
    let (mut s,controlled)=open(&label);let start=s.u.simulation_ticks;
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_root_contiguous_reach&&s.u.test_generous_ecology);
    let initial=s.u.ecology_stats();let init_hash=keyed(&s);
    let mut first_roots=BTreeMap::new();let mut durable=BTreeSet::new();let mut days=Vec::new();
    reset(arm=="capillary",start);
    for day in 0..=42u32{
        if day>0{s.run(DAY);}
        let p=s.u.ecology_stats();assert_eq!(&p[25..27],&initial[25..27]);
        let (roots,edible,food)=root_food(&s);let t=s.u.life_trial.as_ref().unwrap();
        for i in roots.iter().copied(){
            let plant=&t.records[i];let Some(seed)=plant.parent else{continue;};
            if !seeded_family(t,seed,controlled)||t.records[seed].birth>start+35*DAY{continue;}
            if s.u.simulation_ticks.saturating_sub(plant.birth)>=DAY{first_roots.entry(i).or_insert(day);}
            if s.u.simulation_ticks.saturating_sub(plant.birth)>=7*DAY&&edible.contains(&i){durable.insert(i);}
        }
        let births=t.records.iter().enumerate().filter(|&(id,a)|a.birth<=start+35*DAY&&seeded_family(t,id,controlled)).count();
        let mite_births=t.records.iter().filter(|a|a.species==Species::Mite&&a.parent.is_some()&&!a.arrival).count();
        t.audit(&s.u);
        days.push(json!({"d":day,"actualSeedsForOriginal":births,"aliveFungi":p[Species::Fungus as usize],
            "aliveMites":p[Species::Mite as usize],"actualMiteBirths":mite_births,"food":food,
            "day1Rooted":first_roots.len(),"durableEdible7":durable.len(),"audit":read_audit()}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let founders:Vec<_>=t.records.iter().filter(|a|a.species==Species::Plant&&a.parent.is_none()&&!a.arrival).collect();
    if controlled {
        assert_eq!(founders.len(),100);
        assert!(founders.iter().all(|r|r.birth==start&&r.finish.is_some()),"true normal founders all reach an endpoint within the window");
        assert_eq!((initial[25],initial[26]),if label=="f0-0"{(7324,7424)}else{(7354,7516)});
        if arm=="stock" {
            assert_eq!(days[14]["audit"]["archivedKindF0Terminal"],if label=="f0-0"{json!(274)}else{json!(251)});
        }
    }
    let life_ticks:u64=founders.iter().map(|a|(a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth) as u64).sum();
    println!("R68_RESULT {}",json!({"label":label,"arm":arm,"seededFounders":if controlled{100}else{0},
      "initial":init_hash,"material":[initial[25],initial[26]],"founderLifeTicks":life_ticks,
      "normalAge":true,"days":days}));
}
