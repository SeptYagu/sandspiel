//! R191 frozen fresh worlds. Inputs explicitly authored in a sandbox, never production uploads.
use super::{Trial, Species, lifecycle, Cell, Universe, Scenario};
use super::super::{botany, climate};
use serde_json::{json, Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell, collections::{BTreeMap,BTreeSet,VecDeque}, env, fs, path::PathBuf};

const DAY:u32=climate::DAY_TICKS;
const PRE:u32=7;
const EXPOSURE:u32=35;
const FOLLOW:u32=7;
const SITES:usize=10;
const MIN_DISTANCE:usize=15;
const RX:usize=9;
const RY:usize=7;

thread_local! {
    static GERMS: RefCell<Vec<[u32;6]>> = RefCell::new(Vec::new());
    static MEALS: RefCell<[[u32;6];2]> = RefCell::new([[0;6];2]);
    static SITES_FOR_TRACE: RefCell<(usize,Vec<usize>)> = RefCell::new((0,Vec::new()));
}

fn burns(active:bool)->Vec<Value>{
    super::wood_falling_ash_r190::actual_field_events().into_iter().map(|mut x|{
        x["actualRetainedN"]=json!(if active&&x["matchedOldTrigger"].as_bool()==Some(true){4}else{0});
        x
    }).collect()
}

fn local(i:usize, h:usize, sites:&[usize])->bool {
    h>0 && sites.iter().any(|&k| (i/h).abs_diff(k/h)<=RX && (i%h).abs_diff(k%h)<=RY)
}

pub(crate) fn fed(consumer:Species, food:Species, j:usize) {
    use Species::*;
    let kind=match (consumer,food) {
        (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,
        (Mite,TreeLeaf|TreeSeed)=>3,(Mite,_)=>4,(Predator,Mite)=>5,_=>return,
    };
    SITES_FOR_TRACE.with(|s|{
        let s=s.borrow();
        let nearby=local(j,s.0,&s.1);
        MEALS.with(|m|{let mut m=m.borrow_mut();m[0][kind]+=1;if nearby {m[1][kind]+=1;}});
    });
}

// Record a real standard Seed -> Plant payment; an origin tag is the original
// tracked Seed ID, not a claim that any subsequent mixed soil mineral was ash.
pub(crate) fn grew(u:&Universe, i:usize, j:usize, dw:u8, dn:u8) {
    SITES_FOR_TRACE.with(|s|{
        let s=s.borrow();
        if !local(i,s.0,&s.1) { return; }
        let Some(trial)=u.life_trial.as_ref() else{return;};
        let Some(seed)=trial.positions[i] else{return;};
        let material=u.cells[j].species as u32;
        GERMS.with(|g|g.borrow_mut().push([u.simulation_ticks(),seed as u32,i as u32,material,dw as u32,dn as u32]));
    });
}

fn open(label:&str)->(Scenario, Value) {
    use Species::*;
    let dir=PathBuf::from(env::var("R191_LAYOUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    assert_eq!(m["label"].as_str(),Some(label));
    let size=m["size"].as_u64().unwrap() as usize;
    let raw=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((raw.len(),heat.len()),(size*size*4,size*size*2));
    assert_eq!(m["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
    assert_eq!(m["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(size,size);
    for (i,c) in raw.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected opening material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["rng"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["absoluteDay"].as_u64().unwrap() as u32*DAY);
    let a=s.u.ecology_stats();
    assert_eq!((a[25],a[26],a[Seed as usize]),(m["W"].as_u64().unwrap() as u32,m["N"].as_u64().unwrap() as u32,m["S"].as_u64().unwrap() as u32));
    Trial::start(&mut s.u,false);
    (s,m)
}

fn state(s:&Scenario)->String {
    let u=&s.u;
    let data=serde_json::to_vec(&json!({
        "cells":u.cells,"heat":u.temperatures,"birth":u.birth,"rng":u.simulation_random_state(),
        "weather":u.weather_checkpoint(),"winds":u.winds,"sources":u.burns,
        "beds":u.shared_bed_checkpoint(),"life":u.life_trial.as_ref().unwrap(),
        "time":u.simulation_ticks(),"ambientArrivals":u.natural_colony_arrivals()
    })).unwrap();
    format!("{:x}",Sha256::digest(data))
}

fn faces(i:usize,h:usize,l:usize)->[Option<usize>;4] {
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<l{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}

fn choose(s:&Scenario)->Vec<[usize;4]> {
    use Species::*;
    let u=&s.u;let h=s.h;let w=s.w;
    let mut sites:Vec<[usize;4]>=Vec::new();
    // First actual surface Soil and empty fire/wood slots. Prefer the
    // depleted feasible site close to living local seeds/plants; no W/N
    // normalization or forced initial roots. Three arms use same old state.
    for segment in 0..SITES {
        let lo=(segment*w/SITES).max(2);let hi=((segment+1)*w/SITES).min(w-2);
        let selected=(lo..hi).filter(|&x|sites.iter().all(|a|x.abs_diff(a[0])>=MIN_DISTANCE)).filter_map(|x| {
            let y=(5..h-1).find(|&y|u.cells[x*h+y].species==Soil)?;
            let i=x*h+y;
            let c=u.cells[i];let t=u.temperatures[i];
            if !matches!((u.cells[i-1].species,u.cells[i-2].species,u.cells[i-3].species,u.cells[i-4].species),(Empty,Empty,Empty,Empty)) ||
                !(-2..=42).contains(&t) {return None;}
            let count=(x.saturating_sub(RX)..=(x+RX).min(w-1)).map(|xx|{
                (y.saturating_sub(RY)..=(y+RY).min(h-1)).filter(|&yy|
                    matches!(u.cells[xx*h+yy].species,Plant|Seed)).count()
            }).sum::<usize>();
            let a=[x,y,c.ra as usize,c.rb as usize];
            Some(((count==0,c.ra,std::cmp::Reverse(count),c.rb==0,x),a))
        }).min_by_key(|(score,_)|*score);
        if let Some((_,site))=selected { sites.push(site); }
    }
    sites
}


fn root_food(s:&Scenario, is_local:&[bool])->(BTreeSet<usize>,BTreeSet<usize>,[u32;4]) {
    use Species::*;
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let mut root=VecDeque::new();let mut seen=vec![false;u.cells.len()];
    let mut rooted=BTreeSet::new();let mut edible=BTreeSet::new();let mut counts=[0;4];
    for (i,c) in u.cells.iter().enumerate() {
        if c.species==Plant {
            counts[0]+=u32::from(is_local[i]);
            if faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic) && u.temperatures[j]>0) {
                seen[i]=true;root.push_back(i);
            }
        }
    }
    while let Some(i)=root.pop_front() {
        let id=t.positions[i].expect("actual rooted grass");
        rooted.insert(id);
        let n=faces(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)) {
            edible.insert(id);counts[1]+=1;
            counts[2]+=u32::from(is_local[i]);
        }
        for j in n.iter().flatten().copied() {
            if !seen[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(id){seen[j]=true;root.push_back(j);}
        }
    }
    counts[3]=u.cells.iter().enumerate().filter(|(i,c)|is_local[*i]&&c.species==Fungus).count() as u32;
    (rooted,edible,counts)
}

fn origin(t:&Trial,seed:usize)->usize {
    use Species::{Plant,Seed};
    let s=&t.records[seed];assert_eq!(s.species,Seed);
    if s.arrival { return 2;}
    let Some(p)=s.parent else{return 0;};
    if t.records[p].arrival || t.records[p].species!=Plant {return 2;}
    1
}

#[test]
#[ignore]
fn r191_actual_recovery_field() {
    use Species::*;
    let label=env::var("R191_CASE").unwrap();
    let arm=env::var("R191_ARM").unwrap();
    assert!(matches!(arm.as_str(),"unlit"|"stock"|"ash"));
    let (mut s,layout)=open(&label);let opening=state(&s);
    let initial=s.u.ecology_stats();
    s.run(PRE*DAY);
    let pre=state(&s);let census=s.u.ecology_stats();assert_eq!(initial[25..=26],census[25..=26]);
    let before=s.u.simulation_ticks();
    let sites=choose(&s);
    assert!(sites.len()<=SITES);
    let fuels=sites.iter().map(|a|s.idx(a[0],a[1]-3)).collect::<Vec<_>>();
    let root_sites:Vec<_>=sites.iter().map(|a|s.idx(a[0],a[1])).collect();
    let mask:Vec<_>=(0..s.u.cells.len()).map(|i|local(i,s.h,&root_sites)).collect();
    let fingerprints_before=s.u.simulation_random_state();
    let old_grass:Vec<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,r)|r.species==Plant&&r.finish.is_none()).map(|(id,_)|id).collect();
    let old_roster:BTreeSet<_>=old_grass.iter().copied().collect();
    // Old live seeds/other fauna are not overwritten by the authored input.
    for &a in &sites {
        for gap in 1..=4{assert_eq!(s.u.cells[s.idx(a[0],a[1]-gap)].species,Empty);}
        s.set_with(a[0],a[1]-3,Wood,91,0);
        if arm!="unlit" {s.set_with(a[0],a[1]-4,Fire,200,0);}
    }
    let authored=state(&s);let resources=s.u.ecology_stats();
    assert_eq!(resources[25],census[25]);assert_eq!(resources[26],census[26]+(sites.len()*4) as u32);
    assert_eq!(s.u.simulation_random_state(),fingerprints_before);
    SITES_FOR_TRACE.with(|r|*r.borrow_mut()=(s.h,root_sites.clone()));
    MEALS.with(|r|*r.borrow_mut()=[[0;6];2]);
    GERMS.with(|r|r.borrow_mut().clear());
    let active=arm=="ash";
    super::wood_falling_ash_r190::before_actual_field(active);
    let mut daily=Vec::new();let mut local7:[BTreeSet<usize>;3]=Default::default();
    let mut all7:[BTreeSet<usize>;3]=Default::default();
    let mut true_births7=BTreeSet::new();
    for day in 0..=EXPOSURE+FOLLOW {
        if day>0 {s.run(DAY);}
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let a=s.u.ecology_stats();
        let receipts=burns(active);
        let completed=receipts.len() as u32;
        let recovered=receipts.iter().map(|v|v["actualRetainedN"].as_u64().unwrap() as u32).sum::<u32>();
        assert_eq!(resources[26]+recovered,a[26]+4*completed,"physical N ledger");
        assert_eq!(resources[25],a[25],"physical W ledger");
        let (roots,edible,food)=root_food(&s,&mask);
        let t0=s.u.simulation_ticks();
        let local_seeds:BTreeMap<_,_>=GERMS.with(|r|r.borrow().iter().map(|e|(e[1] as usize,e[2] as usize)).collect());
        for &id in &edible {
            let child=&t.records[id];
            let Some(seed)=child.parent else{continue;};
            if child.birth<before || child.birth>before+EXPOSURE*DAY || !(7*DAY..8*DAY).contains(&(t0-child.birth)) {continue;}
            let k=origin(t,seed);
            all7[k].insert(id);
            if let Some(&spot)=local_seeds.get(&seed) {
                assert!(mask[spot]);
                local7[k].insert(id);
                if k==1&&t.records[seed].birth>=before&&
                   t.records[seed].parent.is_some_and(|p|old_roster.contains(&p)){true_births7.insert(id);}
            }
        }
        let births=t.records.iter().enumerate().filter(|&(id,r)|r.birth>=before&&r.birth<=before+EXPOSURE*DAY&&r.species==Seed&&origin(t,id)==1).count();
        let original_births=t.records.iter().enumerate().filter(|&(id,r)|
            r.birth>=before&&r.birth<=before+EXPOSURE*DAY&&r.species==Seed&&origin(t,id)==1&&
            r.parent.is_some_and(|p|old_roster.contains(&p))).count();
        let mite_births=t.records.iter().filter(|r|r.birth>=before&&r.birth<=before+EXPOSURE*DAY&&r.species==Mite&&!r.arrival&&r.parent.is_some()).count();
        let survivors=old_grass.iter().filter(|&&i|t.records[i].finish.is_none()).count();
        let valid_sites=root_sites.iter().filter(|&&i|s.u.cells[i].species==Soil&&s.u.cells[i].rb>0&&s.u.cells[i].ra>0&&s.u.temperatures[i]>0).count();
        let bare=root_sites.iter().filter(|&&i|s.u.cells[i].species==Soil&&s.u.cells[i-1].species==Empty).count();
        let meals=MEALS.with(|r|*r.borrow());
        daily.push(json!({"day":day,"n":a[26],"w":a[25],"burns":completed,"returned":recovered,
          "plant":a[Plant as usize],"fungus":a[Fungus as usize],"mite":a[Mite as usize],"predator":a[Predator as usize],
          "closedRoots":roots.len(),"food":food,"foundersAlive":survivors,"trueBirths":births,"actualOriginalParentTrueBirths":original_births,
          "miteBirths":mite_births,"viableSites":valid_sites,"bareSites":bare,"meals":meals,
          "whole7":all7.each_ref().map(BTreeSet::len),"near7":local7.each_ref().map(BTreeSet::len),
          "nearPostFireBirths7":true_births7.len()}));
    }
    let fires=burns(active);
    super::wood_falling_ash_r190::finish_actual_field();
    let paid_total=fires.iter().map(|r|r["actualRetainedN"].as_u64().unwrap()).sum::<u64>();
    for f in &fires {
       let i=s.idx(f["x"].as_u64().unwrap() as usize,f["y"].as_u64().unwrap() as usize);
       assert!(fuels.contains(&i),"unexpected non-authored Wood expiry");
       assert!(f["tick"].as_u64().unwrap()>=u64::from(before));
    }
    if arm=="unlit" {assert!(fires.is_empty(),"unlit control ignited naturally");}
    if arm!="ash" {assert_eq!(paid_total,0);}
    let t=s.u.life_trial.as_ref().unwrap();
    let old_observed_lifetimes:Vec<_>=old_grass.into_iter().map(|id|{
        let v=&t.records[id];
        (v.finish.map_or(s.u.simulation_ticks(),|v|v.0)-before,v.finish.is_none())
    }).collect();
    let descendants:BTreeMap<usize,usize>=t.records.iter().enumerate().filter_map(|(id,r)|
        if r.species==Plant {r.parent.map(|seed|(seed,id))} else{None}).collect();
    let actual_local_germ=GERMS.with(|r|r.borrow().clone());
    let germ_lineage:Vec<_>=actual_local_germ.iter().map(|e| {
        let sid=e[1] as usize;
        let seed=&t.records[sid];
        let child=descendants[&sid];
        assert_eq!(seed.finish,Some((e[0],lifecycle::Outcome::Germinated)));
        assert_eq!(t.records[child].birth,e[0]);
        assert_eq!(t.records[child].parent,Some(sid));
        json!([sid,child,seed.birth,e[0],origin(t,sid),seed.parent])
    }).collect();
    let receipt=json!({"case":label,"arm":arm,"layout":layout,"opening":opening,"pre":pre,"authored":authored,
      "postInputWN":[resources[25],resources[26]],"preWN":[census[25],census[26]],"sites":sites,
      "before":before,"oldGrassRoster":old_roster,"oldGrassLifetimes":old_observed_lifetimes,"actualBurns":fires,
      "nearActualGerm":actual_local_germ,"nearGermLineage":germ_lineage,
      "whole7IDs":all7,"near7IDs":local7,"nearPostFireBirths7IDs":true_births7,
      "daily":daily,"finalState":state(&s)});
    fs::write(env::var("R191_EVIDENCE").unwrap(),serde_json::to_string(&receipt).unwrap()+"\n").unwrap();
    println!("R191_FIELD {}",json!({"case":label,"arm":arm,"counts":receipt["daily"][42],"rawDailyAndEvents":true}));
}
