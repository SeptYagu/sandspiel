//! Fresh R100 evidence adapter: actual existing food events and original lineages.
use super::*;
use super::super::{soil,climate};
use serde_json::{json,Value};
use std::cell::RefCell;
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::{env,fs,path::PathBuf};

const DAY:u32=climate::DAY_TICKS;
thread_local!{static MEALS:RefCell<[u64;4]>=RefCell::new([0;4]);}
pub(crate) fn standard_meal(mite:Species,edible:Species) {
    if mite!=Species::Mite{return;}
    let k=match edible {Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,_=>3};
    MEALS.with(|m|m.borrow_mut()[k]+=1);
}
fn food_totals()->[u64;4] {MEALS.with(|m|*m.borrow())}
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
        let (rng,season,web)=match label{"f0-spring"=>(2106208259,5,true),"f0-autumn"=>(3009983121,25,false),_=>panic!("unexpected founding case")};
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
        let dir=PathBuf::from(env::var("R100_LAYOUT").unwrap());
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
            let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unknown pinned opening material")};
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
       "bed":u.shared_bed_checkpoint(),"quarterTrace":crate::lifetime::seed_grains_r70::quarter_night_field_events(u),"life":u.life_trial.as_ref().unwrap()})).unwrap();
    format!("{:x}",Sha256::digest(b))
}

#[test]
#[ignore]
fn r100_whole_case() {
    let label=env::var("R100_CASE").unwrap();let arm=env::var("R100_ARM").unwrap();
    assert!(matches!(arm.as_str(),"off"|"on"));
    let (mut s,controlled)=open(&label);let start=s.u.simulation_ticks;
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
    let original=s.u.ecology_stats();let hash=keyed(&s);
    assert_eq!(s.u.simulation_ticks,start);
    s.u.test_grains.enabled=true;
    s.u.test_grains.compact_terminal=true;
    s.u.test_grains.honor_existing_grain_above=true;
    crate::lifetime::seed_grains_r70::enable_quarter_night_field(&mut s.u,true);
    crate::lifetime::seed_grains_r70::enable_exit_observer(&mut s.u,arm=="on");
    let mut real_quarter7=BTreeMap::new();
    let mut rooted1=BTreeSet::new();let mut edible7=BTreeSet::new();let mut small7=BTreeSet::new();let mut days=Vec::new();
    MEALS.with(|m|*m.borrow_mut()=[0;4]);
    for day in 0..=44u32 {
        if day>0 {s.run(DAY);}
        let u=&s.u;let a=u.ecology_stats();let (w,q)=crate::lifetime::seed_grains_r70::stock_plus_small(u);
        assert_eq!((w,q),(u64::from(original[25]),4*u64::from(original[26])));
        let (root,edible,food)=root_food(&s);
        let t=u.life_trial.as_ref().unwrap();
        for i in root.iter().copied(){
            let child=&t.records[i];
            let Some(seed)=child.parent else {continue;};
            if !seeded_family(t,seed,controlled)||t.records[seed].birth>start+36*DAY {continue;}
            let age=u.simulation_ticks-child.birth;
            if (DAY..2*DAY).contains(&age){
                rooted1.insert(i);
            }
            if (7*DAY..8*DAY).contains(&age)&&edible.contains(&i){
                edible7.insert(i);
                if crate::lifetime::seed_grains_r70::is_small_id(u,seed){small7.insert(i);}
                if crate::lifetime::seed_grains_r70::is_small_id(u,seed){real_quarter7.insert(i,seed);}

            }
        }
        let births=t.records.iter().enumerate().filter(|&(i,b)|b.birth<=start+36*DAY&&seeded_family(t,i,controlled)).count();
        let directly_germinated=t.records.iter().enumerate().filter(|&(i,b)|
           b.birth<=start+36*DAY&&seeded_family(t,i,controlled)&&b.finish.is_some_and(|(_,cause)|cause==Outcome::Germinated)).count();
        let mite_new=t.records.iter().filter(|r|r.species==Species::Mite&&!r.arrival&&r.parent.is_some()).count();
        let smalls=t.records.iter().enumerate().filter(|&(i,r)|r.birth<=start+36*DAY&&seeded_family(t,i,controlled)&&
            crate::lifetime::seed_grains_r70::is_small_id(u,i)).count();

        let pulse=crate::lifetime::seed_grains_r70::world_receipt(u);
        t.audit(u);
        days.push(json!({"d":day,"seeds":births,"germinated":directly_germinated,
          "rooted1":rooted1.len(),"edible7":edible7.len(),"smallEdible7":small7.len(),"smallDirect":smalls,
          "fungi":a[Species::Fungus as usize],"mites":a[Species::Mite as usize],"miteNew":mite_new,
          "food":food,"standardMeals":food_totals(),"small":pulse,"closed":[w,q]}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let times:Vec<_>=if controlled {t.records.iter().filter(|v|
        v.species==Species::Plant&&!v.arrival&&v.parent.is_none()).map(|v|v.finish.map(|(t,_)|t-v.birth)).collect()}else{Vec::new()};
    if controlled {assert_eq!(times.len(),100);assert!(times.iter().all(|v|v.is_some_and(|q|q<=36*DAY)));}
    let retained:Vec<_>=if controlled {
        let mut counts=BTreeMap::new();
        for (id,r) in t.records.iter().enumerate() {
            if r.species==Species::Plant&&!r.arrival&&r.parent.is_none(){assert!(counts.insert(id,0usize).is_none());}
        }
        assert_eq!(counts.len(),100);
        for (id,r) in t.records.iter().enumerate() {
            if seeded_family(t,id,true) {
                assert!(r.birth<=start+36*DAY,"actual lifetime birth cutoff would hide a founder offspring");
                *counts.get_mut(&r.parent.unwrap()).unwrap()+=1;
            }
        }
        let v:Vec<_>=counts.into_iter().collect();
        assert_eq!(v.iter().map(|x|x.1).sum::<usize>(),days[44]["seeds"].as_u64().unwrap() as usize);v
    }else{Vec::new()};
    let last=keyed(&s);
    let mut report=crate::lifetime::seed_grains_r70::quarter_night_field_events(&s.u);
    let eligible:Vec<_>=report["roots"].as_array().unwrap().iter().filter_map(|a|{
        let seed=a[0].as_u64().unwrap() as usize;
        (t.records[seed].birth<=start+36*DAY&&seeded_family(t,seed,controlled)).then_some(seed)
    }).collect();
    let phenotypes:Vec<_>=report["roots"].as_array().unwrap().iter().map(|a|{
        let child=a[1].as_u64().unwrap() as usize;
        let z=&t.records[child];
        let death=z.finish.map(|(tick,why)|(tick,why==Outcome::Exhausted));
        assert_eq!(z.parent,Some(a[0].as_u64().unwrap() as usize));
        (child,death)
    }).collect();
    report["rootEndTickOrCensored"]=json!(phenotypes);
    report["eligibleMicroSeedIDs"]=json!(eligible);
    report["eligibleQuarterAdultSevenDayEdible"]=json!(real_quarter7.into_iter().collect::<Vec<_>>());
    report["exitObservation"]=crate::lifetime::seed_grains_r70::exact_exit_observation(&s.u);
    report["startTick"]=json!(start);
    report["height"]=json!(s.h);
    fs::write(env::var("R100_EVENTS").unwrap(),format!("{}\n",serde_json::to_string(&report).unwrap())).unwrap();
    println!("R100_DAYS {}",json!({"case":label,"arm":arm,"initial":hash,"initialWN":[original[25],original[26]],"last":last,
      "normalAge":!t.no_expiry,"founders":times.len(),"cohortTicks":times,"founderBirths":retained,"days":days}));
}
