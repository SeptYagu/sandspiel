//! Archived wet bank substrate and finite opening resources. Only the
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
    let dir=PathBuf::from(std::env::var("MEADOW_NATIVE_INPUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=v(&m,"size");
    assert!([300,450].contains(&n));
    let bytes=fs::read(dir.join("cells.bin")).unwrap();
    let ht=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),ht.len()),(4*n*n,2*n*n));
    assert_eq!(m["cells"],json!(digest_bytes(&bytes)));
    assert_eq!(m["temperature"],json!(digest_bytes(&ht)));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate() {
        let species=match c[0]{
            0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,18=>Fungus,19=>Seed,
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
    assert_eq!((s.count(Seed),s.count(TreeSeed)),(v(st,"grass"),v(st,"tree")));
    assert_eq!((es[Plant as usize],es[Fungus as usize],es[Mite as usize],es[Predator as usize]),(0,v(st,"fungi") as u32,0,0));
    Trial::start(&mut s.u,false);
    let t=s.u.life_trial.as_ref().unwrap();
    assert_eq!(t.records.len(),v(st,"grass")+v(st,"tree")+v(st,"fungi"));
    for item in m["list"].as_array().unwrap() {
        let ix=s.idx(v(item,"x"),v(item,"y"));
        let id=t.positions[ix].expect("opening seed not tracked");
        assert!(t.records[id].parent.is_none()&&!t.records[id].arrival);
        assert_eq!(t.records[id].species,match item["kind"].as_str().unwrap(){"grass"=>Seed,"tree"=>TreeSeed,"fungi"=>Fungus,_=>panic!("unknown opening role")});
        let c=s.u.cells[ix+1];
        let (w,n)=match c.species {
            Species::Soil=>(c.rb,c.ra),
            Species::Organic=>(botany::water(c.ra),botany::nutrient(c.ra)),
            _=>panic!("invalid physical opening bed"),
        };
        assert!(w>0&&n>0&&s.u.temperatures[ix+1]>0);
        assert_eq!((w as usize,n as usize),(v(item,"water"),v(item,"mineral")));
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

/// Four-connected literal Water inside a frozen basin rectangle. Atmosphere,
/// pore water, Ice and disconnected water are never counted in the largest.
fn measure_basin_rect(s:&Scenario,raw:&[Value])->[usize;4] {
    assert_eq!(raw.len(),4);
    let v=|i:usize|raw[i].as_u64().unwrap() as usize;
    let (x0,x1,y0,y1)=(v(0),v(1),v(2),v(3));
    assert!(x0<x1&&x1<s.w&&y0<y1&&y1<s.h);
    let mut visited=vec![false;s.u.cells.len()];
    let mut largest=0; let mut total=0; let mut components=0;let mut deepest=0;
    let mut q=VecDeque::new();
    for x in x0..=x1 { for y in y0..=y1 {
        let root=x*s.h+y;
        if visited[root]||s.u.cells[root].species!=Species::Water { continue; }
        visited[root]=true; q.push_back(root); components+=1;let mut group=Vec::new();
        let mut count=0;
        while let Some(i)=q.pop_front(){
            count+=1;group.push(i);
            for j in faces(i,s.h,s.u.cells.len()).iter().flatten().copied(){
                let (xx,yy)=(j/s.h,j%s.h);
                if xx<x0||xx>x1||yy<y0||yy>y1||visited[j]||s.u.cells[j].species!=Species::Water { continue; }
                visited[j]=true; q.push_back(j);
            }
        }
        if count>largest{
            largest=count;group.sort_unstable();
            let mut run=0;let mut previous:Option<usize>=None;
            deepest=0;
            for i in group{
                run=if previous.is_some_and(|j|j+1==i&&j/s.h==i/s.h){run+1}else{1};
                deepest=deepest.max(run);previous=Some(i);
            }
        }
        total+=count;
    }}
    [largest,total,components,deepest]
}
fn measure_basin(s:&Scenario,m:&Value)->[usize;4] {measure_basin_rect(s,m["frozenBasin"].as_array().unwrap())}
fn measure_each_basin(s:&Scenario,m:&Value)->Vec<[usize;4]> {
    m["frozenBasins"].as_array().unwrap().iter().map(|r|measure_basin_rect(s,r.as_array().unwrap())).collect()
}
/// True global Water components spanning both original local rectangles.
/// Local split measurements cannot masquerade as independent ponds after a bridge forms.
fn joined_basin_components(s:&Scenario,m:&Value)->usize {
    let regions=m["frozenBasins"].as_array().unwrap();if regions.len()<2{return 0;}assert_eq!(regions.len(),2);
    let rects=regions.iter().map(|q|q.as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut seen=vec![false;s.u.cells.len()];let mut queue=VecDeque::new();let mut joined=0;
    for i in 0..s.u.cells.len(){
        if seen[i]||s.u.cells[i].species!=Species::Water{continue;}
        seen[i]=true;queue.push_back(i);let mut touch=[false;2];
        while let Some(k)=queue.pop_front(){let(x,y)=(k/s.h,k%s.h);
            for (j,r) in rects.iter().enumerate(){if r[0]<=x&&x<=r[1]&&r[2]<=y&&y<=r[3]{touch[j]=true;}}
            for q in faces(k,s.h,s.u.cells.len()).iter().flatten().copied(){if !seen[q]&&s.u.cells[q].species==Species::Water{seen[q]=true;queue.push_back(q);}}
        }
        if touch[0]&&touch[1]{joined+=1;}
    }
    joined
}


#[test]
#[ignore]
fn wet_bank_meadow_0123_lineages() {
    let (mut s,m)=open();
    let e=s.u.ecology_stats();let (w,n)=(e[25],e[26]);
    let initial=s.u.simulation_ticks;
    let t=s.u.life_trial.as_ref().unwrap();
    let ids=(0..t.records.len()).collect::<BTreeSet<_>>();
    let mut seen_grass=BTreeSet::new();let mut seen_trees=BTreeSet::new();let mut seen_second=BTreeSet::new();
    let mut next_generation_tree=BTreeSet::new();
    let mut rooted_second=BTreeSet::new();
    let lake=m["lakeColumns"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as usize).collect::<BTreeSet<_>>();
    assert!(lake.iter().all(|&x|x<s.w));
    let liquid_in_original_columns=|u:&Universe,h:usize|->usize{
        lake.iter().map(|&x|u.cells[x*h..(x+1)*h].iter().filter(|c|c.species==Species::Water).count()).sum()
    };
    assert_eq!(liquid_in_original_columns(&s.u,s.h),v(&m["stock"],"liquid"));
    assert_eq!(measure_basin(&s,&m)[0],v(&m["initialConnected"],"largest"));
    assert_eq!(measure_basin(&s,&m)[3],v(&m,"initialDepth"));
    let individual=measure_each_basin(&s,&m);
    let components=m["basins"].as_array().unwrap();assert_eq!(individual.len(),components.len());
    for (one,meta) in individual.iter().zip(components){assert_eq!(*one,[v(meta,"area"),v(meta,"area"),1,v(meta,"depth")]);}
    assert_eq!(individual.iter().map(|q|q[1]).sum::<usize>(),v(&m["stock"],"liquid"));assert_eq!(joined_basin_components(&s,&m),0);
    assert!(MEALS.with(|v|v.borrow_mut().replace([0;6]).is_none()));
    println!("WET_BANK_NATIVE_START");
    println!("WET_BANK_NATIVE_OPEN {}",json!({"meta":m,"initialState":initial_fingerprint(&s),"fundedSeeds":ids,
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
        let (mut early_grass,mut early_rooted,mut early_edible)=(0,0,0);
        let natural_live_fungi=t.records.iter().enumerate().filter(|(i,p)|p.species==Fungus&&p.living()&&!ids.contains(i)).count();
        let opening_live_fungi=t.records.iter().enumerate().filter(|(i,p)|p.species==Fungus&&p.living()&&ids.contains(i)).count();
        for (i,p) in t.records.iter().enumerate() {
            if let Some(parent)=p.parent {
                let q=&t.records[parent];
                if p.species==Seed&&q.species==Plant&&!p.arrival {
                    if q.parent.is_some_and(|a|ids.contains(&a)&&t.records[a].species==Seed) {source_seeds+=1;}
                }
                if ids.contains(&parent)&&!p.arrival {
                    let lived=u.simulation_ticks-p.birth;
                    if p.species==Plant&&q.species==Seed {
                        assert_eq!(q.finish,Some((p.birth,Outcome::Germinated)));
                        initial_grass_total+=1;
                        if rooted.contains(&i){living_roots+=1;}
                        if p.birth<=initial+4*DAY_TICKS {
                            early_grass+=1;
                            if rooted.contains(&i){early_rooted+=1;}
                            if edible.contains(&i){early_edible+=1;}
                        }
                        if lived>=7*DAY_TICKS&&edible.contains(&i){seen_grass.insert(i);}
                    }
                    if p.species==TreeStem&&q.species==TreeSeed {
                        assert_eq!(q.finish,Some((p.birth,Outcome::Germinated)));
                        initial_tree_total+=1;
                        if trees.contains(&i){living_trees+=1;}
                        if lived>=7*DAY_TICKS&&trees.contains(&i){seen_trees.insert(i);}
                    }
                }
                if p.species==Plant&&q.species==Seed && !q.arrival && q.birth<=initial+35*DAY_TICKS && q.parent.is_some_and(|m|{
                    let adult=&t.records[m];
                    adult.species==Plant&&adult.parent.is_some_and(|y|ids.contains(&y)&&t.records[y].species==Seed)
                })&&u.simulation_ticks-p.birth>=7*DAY_TICKS {
                    if rooted.contains(&i){rooted_second.insert(i);}
                    if edible.contains(&i){seen_second.insert(i);}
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
        println!("WET_BANK_NATIVE_DAY {}",json!({"caseNumber":m["caseNumber"],"arm":m["arm"],"day":day,"time":u.simulation_ticks,
            "budget":[w,n],"waterPhases":wm,"physicalBasin":measure_basin(&s,&m),"physicalEachBasin":measure_each_basin(&s,&m),"globalJoinedBasinWaterComponents":joined_basin_components(&s,&m),"liquidInOriginalPondColumns":liquid_in_original_columns(u,s.h),"meals":typed,"rootedFood":food,"openingGrassGerminated":initial_grass_total,"openingTreeGerminated":initial_tree_total,
            "openingLivingRootedGrass":living_roots,"openingLivingRootedTreesWithLeaves":living_trees,"age7OpeningEdibleGrass":seen_grass.len(),
            "age7OpeningSupportedTrees":seen_trees.len(),"trueGrassG2Age7":seen_second.len(),"trueGrassG2RootedAge7":rooted_second.len(),
            "trueTreeG2Age7":next_generation_tree.len(),"openingDay4CohortTotal":early_grass,
            "day4CohortActuallyRooted":early_rooted,"day4CohortRootedEdible":early_edible,
            "liveIndependentNaturalFungi":natural_live_fungi,"liveIndependentOpeningFungi":opening_live_fungi,
            "actualOpeningGrassDaughterSeeds":source_seeds,"totalTrueGrassSeeds":real,"natural":u.natural_colony_arrivals(),
            "liveGuild":[e[Plant as usize],s.count(Species::TreeLeaf) as u32,e[Fungus as usize],e[Mite as usize],e[Predator as usize]]}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let original_fates:Vec<_>=t.records.iter().enumerate().filter_map(|(id,p)|{
        if p.species!=Plant || !p.parent.is_some_and(|q|ids.contains(&q)) || p.arrival { return None; }
        Some(json!({"id":id,"openingSeed":p.parent,"born":p.birth,"finish":p.finish,"alive":p.living()}))
    }).collect();
    println!("WET_BANK_NATIVE_FATES {}",json!({"openingPlants":original_fates}));
    let residual:Vec<_>=t.records.iter().enumerate().filter_map(|(id,p)|p.residual_tree_origin.as_ref().map(|origin|{
        let children:Vec<_>=t.records.iter().enumerate().filter(|(_,q)|q.parent==Some(id)).map(|(j,q)|json!({"id":j,"species":q.species,"birth":q.birth,"finish":q.finish})).collect();
        json!({"id":id,"seed":p,"origin":origin,"whole":t.records[origin.owner],"children":children})
    })).collect();
    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));
    let _=MEALS.with(|q|q.borrow_mut().take().unwrap());
    println!("WET_BANK_NATIVE_CLOSED {}",json!({"caseNumber":m["caseNumber"],"arm":m["arm"],"end":s.u.simulation_ticks,
        "finalState":initial_fingerprint(&s)}));
}
