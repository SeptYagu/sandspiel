//! Optional young community, unchanged native ecology. Only the
//! exact existing producer/consumer model and test-only observations.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{VecDeque,BTreeSet};
use std::cell::RefCell;
use std::{fs,path::PathBuf};

fn digest_bytes(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [(i%h+1<h).then(||i+1),i.checked_sub(h),(i+h<len).then(||i+h),
        if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->([u32;2],BTreeSet<usize>,BTreeSet<usize>){
    let u=&s.u;let trial=u.life_trial.as_ref().unwrap();
    let mut conn=vec![false;u.cells.len()];
    let mut path=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            assert!(trial.positions[i].is_some());conn[i]=true;path.push_back(i);
        }
    }
    let mut counts=[0,0];let mut owners=BTreeSet::new();let mut edible=BTreeSet::new();
    while let Some(i)=path.pop_front(){
        let neighbors=faces(i,s.h,u.cells.len());
        owners.insert(trial.positions[i].unwrap());
        if neighbors.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Mite|Fungus)){
            counts[0]+=1;counts[1]+=u32::from(u.cells[i].ra>=46);
            if u.cells[i].ra>=46 {edible.insert(trial.positions[i].unwrap());}
        }
        for j in neighbors.iter().flatten().copied(){
            if !conn[j]&&u.cells[j].species==Plant&&trial.positions[i]==trial.positions[j]{
                conn[j]=true;path.push_back(j);
            }
        }
    }
    (counts,owners,edible)
}
fn initial_fingerprint(s:&Scenario)->String {
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let raw=json!({"ticks":u.simulation_ticks,"cells":u.cells,"temperatures":u.temperatures,
        "birth":u.birth,"winds":u.winds,"burns":u.burns,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
        "positions":t.positions,"living":t.records,"physical_water":u.ecology_water_ledger(),"sharedBed":u.shared_bed_checkpoint()});
    digest_bytes(&serde_json::to_vec(&raw).unwrap())
}

fn v(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn open()->(Scenario,Value){
    let dir=PathBuf::from(std::env::var("YOUNG_MEADOW_NATIVE_INPUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=v(&m,"size");
    assert_eq!(n,if v(&m,"caseNumber")%2==0{300}else{450});
    let bytes=fs::read(dir.join("cells.bin")).unwrap();
    let ht=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),ht.len()),(4*n*n,2*n*n));
    assert_eq!(m["cells"],json!(digest_bytes(&bytes)));
    assert_eq!(m["temperature"],json!(digest_bytes(&ht)));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate() {
        let species=match c[0]{
            0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,11=>Plant,13=>Species::Stone,19=>Seed,
            22=>Species::Soil,23=>Species::Organic,25=>TreeSeed,_=>panic!("non-recipe starting particle")
        };
        assert_eq!(c[3],0);
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([ht[2*i],ht[2*i+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(v(&m,"rngSeed") as u32);
    s.u.restore_simulation_ticks(v(&m,"start") as u32);
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
    let st=&m["stock"];
    let es=s.u.ecology_stats();
    assert_eq!((es[25] as usize,es[26] as usize),(v(st,"water"),v(st,"mineral")));
    assert_eq!((s.count(Seed),s.count(Plant),s.count(TreeSeed)),(v(st,"seed"),v(st,"young"),v(st,"tree")));
    assert_eq!(s.count(Seed)+s.count(Plant),v(st,"grass"));
    assert_eq!((es[Fungus as usize],es[Mite as usize],es[Predator as usize]),(0,0,0));
    Trial::start(&mut s.u,false);
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.records.len(),v(st,"grass")+v(st,"tree"));
    for item in m["list"].as_array().unwrap() {
        let ix=s.idx(v(item,"x"),v(item,"y"));
        let id=t.positions[ix].expect("opening seed not tracked");
        assert!(t.records[id].parent.is_none()&&!t.records[id].arrival);
        assert_eq!(t.records[id].species,if item["kind"]=="young"{Plant}else{Seed});
        let under=ix+1;
        assert_eq!(s.u.cells[under].species,Species::Soil);
        assert!(s.u.cells[under].rb>0&&s.u.cells[under].ra>0);
    }
    (s,m)
}

thread_local!{static MEALS:RefCell<Option<[u64;6]>>=RefCell::new(None);}
pub(crate) fn record_actual_meal(u:&Universe,i:usize,v:Species) {
    MEALS.with(|m|{
        let mut x=m.borrow_mut();
        let Some(x)=x.as_mut() else{return;};
        let k=match(u.cells[i].species,v) {
            (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Species::TreeLeaf)=>2,(Mite,TreeSeed)=>3,
            (Mite,Fungus)=>4,(Predator,Mite)=>5,p=>panic!("unrecognized real bite {p:?}")
        };
        x[k]+=1;
    });
}

fn live_trees(s:&Scenario)->BTreeSet<usize> {
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let mut explored=vec![false;u.cells.len()];
    let mut queue=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate() {
        if c.species==Species::TreeRoot&&faces(i,s.h,u.cells.len()).iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)&&u.temperatures[j]>0) {
            assert!(t.positions[i].is_some());explored[i]=true;queue.push_back(i);
        }
    }
    // Check physical same-owner root/leaf connectivity, not just living cell stocks.
    let mut stem=BTreeSet::new();let mut leaf=BTreeSet::new();
    while let Some(i)=queue.pop_front(){
        let who=t.positions[i].unwrap();
        let kind=u.cells[i].species;
        if kind==TreeStem{stem.insert(who);}
        if kind==Species::TreeLeaf&&u.cells[i].ra>=20{leaf.insert(who);}
        for j in faces(i,s.h,u.cells.len()).iter().flatten().copied() {
            if !explored[j]&&t.positions[j]==Some(who)&&woodland::tissue(u.cells[j].species){
                explored[j]=true;queue.push_back(j);
            }
        }
    }
    stem.intersection(&leaf).copied().filter(|&p|t.records[p].living()).collect()
}

#[test]
#[ignore]
fn young_meadow_native_actual_lineages() {
    let (mut s,m)=open();
    let e=s.u.ecology_stats();let (w,n)=(e[25],e[26]);
    let initial=s.u.simulation_ticks;
    let t=s.u.life_trial.as_ref().unwrap();
    let ids=(0..t.records.len()).collect::<BTreeSet<_>>();
    let initial_young=ids.iter().copied().filter(|&id|t.records[id].species==Plant).collect::<BTreeSet<_>>();
    assert_eq!(initial_young.len(),v(&m["stock"],"young"));
    let mut seen_grass=BTreeSet::new();let mut seen_trees=BTreeSet::new();let mut seen_second=BTreeSet::new();
    let mut next_generation_tree=BTreeSet::new();
    let lake=m["lakeColumns"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as usize).collect::<BTreeSet<_>>();
    assert!(lake.iter().all(|&x|x<s.w));
    let liquid_in_original_columns=|u:&Universe,h:usize|->usize{
        lake.iter().map(|&x|u.cells[x*h..(x+1)*h].iter().filter(|c|c.species==Species::Water).count()).sum()
    };
    assert_eq!(liquid_in_original_columns(&s.u,s.h),v(&m["stock"],"liquid"));
    assert!(MEALS.with(|v|v.borrow_mut().replace([0;6]).is_none()));
    println!("YOUNG_MEADOW_NATIVE_START");
    println!("YOUNG_MEADOW_NATIVE_OPEN {}",json!({"meta":m,"initialState":initial_fingerprint(&s),"assignedOrigins":ids,
        "nativeBudget":[w,n],"caseNumber":m["caseNumber"],"arm":m["arm"],"start":initial}));
    for day in 0..=42 {
        if day>0{s.run(DAY_TICKS);}
        let u=&s.u;
        let t=u.life_trial.as_ref().unwrap();
        t.audit(u);
        let e=u.ecology_stats();let wm=u.ecology_water_ledger();
        assert_eq!((e[25],e[26],wm.iter().sum::<u32>()),(w,n,w));
        assert_eq!(u.simulation_ticks,initial+day*DAY_TICKS);
        let typed=MEALS.with(|v|v.borrow().as_ref().copied().unwrap());
        assert_eq!((typed[..5].iter().sum::<u64>(),typed[5]),(u64::from(u.test_fauna_tally[0]),u64::from(u.test_fauna_tally[1])));
        let (food,rooted,edible)=rooted_food(&s);let trees=live_trees(&s);
        let (mut living_roots,mut living_trees,mut initial_grass_total,mut initial_tree_total,mut source_seeds)=(0,0,0,0,0);
        let mut declared_living=initial_young.len();
        let source_plant=|i:usize|->bool {
            let rec=&t.records[i];
            rec.species==Plant&&!rec.arrival&&(initial_young.contains(&i)||
                rec.parent.is_some_and(|q|ids.contains(&q)&&t.records[q].species==Seed))
        };
        for (i,p) in t.records.iter().enumerate() {
            if source_plant(i) {
                if !initial_young.contains(&i) {declared_living+=1;}
                if rooted.contains(&i) {living_roots+=1;}
                if u.simulation_ticks-p.birth>=7*DAY_TICKS&&edible.contains(&i){seen_grass.insert(i);}
            }
            if let Some(parent)=p.parent {
                let q=&t.records[parent];
                if p.species==Seed&&q.species==Plant&&!p.arrival {
                    if source_plant(parent) {source_seeds+=1;}
                }
                if ids.contains(&parent)&&!p.arrival {
                    let lived=u.simulation_ticks-p.birth;
                    if p.species==Plant&&q.species==Seed {
                        assert_eq!(q.finish,Some((p.birth,Outcome::Germinated)));
                        initial_grass_total+=1;
                        
                    }
                    if p.species==TreeStem&&q.species==TreeSeed {
                        assert_eq!(q.finish,Some((p.birth,Outcome::Germinated)));
                        initial_tree_total+=1;
                        if trees.contains(&i){living_trees+=1;}
                        if lived>=7*DAY_TICKS&&trees.contains(&i){seen_trees.insert(i);}
                    }
                }
                if p.species==Plant&&q.species==Seed && !q.arrival && q.birth<=initial+35*DAY_TICKS &&
                    q.parent.is_some_and(&source_plant)&&u.simulation_ticks-p.birth>=7*DAY_TICKS&&edible.contains(&i) {
                    seen_second.insert(i);
                }
                if p.species==TreeStem&&q.species==TreeSeed && !q.arrival && q.parent.is_some_and(|m|{
                    let adult=&t.records[m];
                    adult.species==TreeStem&&adult.parent.is_some_and(|y|ids.contains(&y)&&t.records[y].species==TreeSeed)
                })&&u.simulation_ticks-p.birth>=7*DAY_TICKS&&trees.contains(&i) {
                    next_generation_tree.insert(i);
                }
            }
        }
        let life=u.grass_seed_birth_observation();
        let real=life[1..].chunks_exact(3).map(|row|u64::from(row[1])+u64::from(row[2])).sum::<u64>();
        let materialized=t.records.iter().filter(|a|a.species==Seed&&!a.arrival&&a.parent.is_some_and(|id|t.records[id].species==Plant)).count() as u64;
        assert_eq!(real,materialized);
        println!("YOUNG_MEADOW_NATIVE_DAY {}",json!({"caseNumber":m["caseNumber"],"arm":m["arm"],"day":day,"time":u.simulation_ticks,
            "budget":[w,n],"waterPhases":wm,"liquidInOriginalPondColumns":liquid_in_original_columns(u,s.h),"meals":typed,"rootedFood":food,"openingGrassGerminated":initial_grass_total,"openingGrassEstablished":declared_living,"openingAssignedYoung":initial_young.len(),"openingTreeGerminated":initial_tree_total,
            "openingLivingRootedGrass":living_roots,"openingLivingRootedTreesWithLeaves":living_trees,"age7OpeningEdibleGrass":seen_grass.len(),
            "age7OpeningSupportedTrees":seen_trees.len(),"trueGrassG2Age7":seen_second.len(),"trueTreeG2Age7":next_generation_tree.len(),
            "actualOpeningGrassDaughterSeeds":source_seeds,"totalTrueGrassSeeds":real,"natural":u.natural_colony_arrivals(),
            "liveGuild":[e[Plant as usize],s.count(Species::TreeLeaf) as u32,e[Fungus as usize],e[Mite as usize],e[Predator as usize]]}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let original_fates:Vec<_>=t.records.iter().enumerate().filter_map(|(id,p)|{
        if p.species!=Plant || p.arrival { return None; }
        let planted_young=initial_young.contains(&id);
        if !planted_young && !p.parent.is_some_and(|q|ids.contains(&q)&&t.records[q].species==Seed) { return None; }
        let origin=if planted_young{id}else{p.parent.unwrap()};
        Some(json!({"id":id,"openingOrigin":origin,"assignedYoung":planted_young,
                    "born":p.birth,"finish":p.finish,"alive":p.living()}))
    }).collect();
    println!("YOUNG_MEADOW_NATIVE_FATES {}",json!({"openingPlants":original_fates}));
    let _=MEALS.with(|q|q.borrow_mut().take().unwrap());
    println!("YOUNG_MEADOW_NATIVE_CLOSED {}",json!({"caseNumber":m["caseNumber"],"arm":m["arm"],"end":s.u.simulation_ticks,
        "finalState":initial_fingerprint(&s)}));
}
