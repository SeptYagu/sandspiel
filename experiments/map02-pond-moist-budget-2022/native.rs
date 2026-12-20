//! Paired lineage receipts. Sampling reads, does not mutate, Universe.
use super::{Scenario,Trial,DAY_TICKS,Outcome};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Wall,Water,Stone,Plant,Seed,Soil,Organic,Mite,Predator,Fungus,TreeLeaf,TreeSeed};
use std::{collections::{HashSet,VecDeque},env,fs,path::PathBuf};
use serde::Serialize;
use std::cell::{Cell as Counter, RefCell};
use serde_json::{json,Value};
const Q:u32=DAY_TICKS/8;
#[derive(Clone,Copy)]
enum Start { Meadow(u32) }
fn family(t:&Trial,mode:Start)->Vec<Option<u8>> {
    let mut g=vec![None::<u8>;t.records.len()];
    for (id,p) in t.records.iter().enumerate() {
        if p.species!=Plant||p.arrival {continue;}
        let Some(seed_id)=p.parent else{continue;};
        let seed=&t.records[seed_id];
        if seed.species!=Seed||seed.arrival||seed.finish!=Some((p.birth,Outcome::Germinated)){continue;}
        if matches!(mode,Start::Meadow(t0) if seed.birth==t0)&&seed.parent.is_none() {g[id]=Some(1);continue;}
        let Some(parent)=seed.parent else{continue;};
        if let Some(depth)=g[parent]{g[id]=Some((depth+1).min(4));}
    }
    g
}
fn published(g:Option<u8>)->bool{matches!(g,Some(1)|Some(2))}
fn near(u:&Universe,i:usize)->[Option<usize>;4]{
    let h=u.height as usize;let(x,y)=(i/h,i%h);
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
     (x+1<u.width as usize).then(||i+h),y.checked_sub(1).map(|_|i-1)]
}
fn is_bed(u:&Universe,j:usize)->bool{matches!(u.cells[j].species,Soil|Organic)}
#[derive(Default,Serialize)]
struct Track {
    first_alive_sample:Option<u32>,last_alive_sample:Option<u32>,
    first_root:Option<u32>,root_1d:Option<u32>,first_edible:Option<u32>,edible_1d:Option<u32>,
    root_samples:u32,edible_samples:u32, root_since:Option<u32>,edible_since:Option<u32>,
    last_root:Option<u32>,last_edible:Option<u32>,
    age7_sample:Option<u32>,age7_alive:Option<bool>,age7_rooted:Option<bool>,age7_edible:Option<bool>,
    age7_root_run_ticks:Option<u32>,age7_edible_run_ticks:Option<u32>,
}
fn apply_sample(first:&mut Option<u32>,stable:&mut Option<u32>,since:&mut Option<u32>,
                last:&mut Option<u32>,count:&mut u32,yes:bool,now:u32) {
    if !yes {return;}
    first.get_or_insert(now);*count+=1;
    if last.is_none_or(|v|v+Q!=now){*since=Some(now);}
    *last=Some(now);
    if now-(*since).unwrap()>=DAY_TICKS{stable.get_or_insert(now);}
}
fn sample(u:&Universe,t:&Trial,g:&[Option<u8>],tracks:&mut Vec<Track>) {
    tracks.resize_with(t.records.len(),Track::default);
    let now=u.simulation_ticks;
    let mut rooted=vec![false;t.records.len()];
    let mut edible=vec![false;t.records.len()];
    let mut connected=vec![false;u.cells.len()];
    let mut queue=VecDeque::new();
    for (i,k) in t.positions.iter().enumerate() {
        let Some(k)=*k else{continue;};
        if !published(g[k])||u.cells[i].species!=Plant {continue;}
        if near(u,i)[..3].iter().flatten().any(|&j|is_bed(u,j)){
            rooted[k]=true;connected[i]=true;queue.push_back((i,k));
        }
    }
    while let Some((i,k))=queue.pop_front(){
        let ns=near(u,i);
        if u.cells[i].ra>=46&&ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){edible[k]=true;}
        for &j in ns.iter().flatten(){
            if !connected[j]&&t.positions[j]==Some(k)&&u.cells[j].species==Plant{
                connected[j]=true;queue.push_back((j,k));
            }
        }
    }
    for (k,p) in t.records.iter().enumerate() {
        if !published(g[k]) {continue;}
        let w=&mut tracks[k];
        if p.living(){w.first_alive_sample.get_or_insert(now);w.last_alive_sample=Some(now);}
        apply_sample(&mut w.first_root,&mut w.root_1d,&mut w.root_since,&mut w.last_root,&mut w.root_samples,rooted[k],now);
        apply_sample(&mut w.first_edible,&mut w.edible_1d,&mut w.edible_since,&mut w.last_edible,&mut w.edible_samples,edible[k],now);
        if now>=p.birth+7*DAY_TICKS&&w.age7_sample.is_none(){
            w.age7_sample=Some(now);w.age7_alive=Some(p.living());w.age7_rooted=Some(rooted[k]);w.age7_edible=Some(edible[k]);
            w.age7_root_run_ticks=Some(if rooted[k] {now-w.root_since.unwrap()}else{0});
            w.age7_edible_run_ticks=Some(if edible[k] {now-w.edible_since.unwrap()}else{0});
        }
    }
}
fn receipt(t:&Trial,g:&[Option<u8>],obs:&[Track],last:u32)->Vec<Value> {
    let mut sprouts=vec![None;t.records.len()];
    let mut next_seed:Vec<Option<(u32,usize)>>=vec![None;t.records.len()];
    for (id,p) in t.records.iter().enumerate(){
        if published(g[id]) {
            let seed=p.parent.unwrap();
            assert!(sprouts[seed].replace(id).is_none(),"a real seed cannot produce two independent plants");
        }
        if p.species!=Seed||p.arrival{continue;}
        if let Some(m)=p.parent {
            if published(g[m])&&next_seed[m].is_none(){next_seed[m]=Some((p.birth,id));}
        }
    }
    let mut rows=Vec::new();
    for (id,s) in t.records.iter().enumerate(){
        let Some(m)=s.parent else{continue;};
        let Some(gen)=g[m] else{continue;};
        if s.species!=Seed||s.arrival||gen!=1{continue;}
        let child=sprouts[id];
        assert_eq!(s.finish.is_some_and(|e|e.1==Outcome::Germinated),child.is_some());
        let traced=child.map(|c|{
            let a=&t.records[c];
            assert_eq!(g[c],Some(gen+1));
            assert_eq!(s.finish,Some((a.birth,Outcome::Germinated)));
            assert_eq!(a.parent,Some(id));
            json!({"owner":c,"birth":a.birth,"end":a.finish,"alive_at_end":a.living(),
                   "samples":&obs[c],"next_seed":next_seed[c]})
        });
        rows.push(json!({"seed":id,"mother":m,"generation":gen+1,"emitted":s.birth,"seed_end":s.finish,
            "seed_alive_at_end":s.living(),"child":traced,"last":last}));
    }
    rows
}
fn real_exposed(u:&Universe,t:&Trial)->(usize,usize){
    let mut connected=vec![false;u.cells.len()];
    let mut queue=VecDeque::new();
    for (i,owner) in t.positions.iter().enumerate(){
        if owner.is_some()&&u.cells[i].species==Plant&&near(u,i)[..3].iter().flatten().any(|&k|is_bed(u,k)){
            connected[i]=true;queue.push_back(i);
        }
    }
    let mut tiles=0;let mut owners=HashSet::new();
    while let Some(i)=queue.pop_front(){
        let owner=t.positions[i].unwrap();let ns=near(u,i);
        if u.cells[i].ra>=46&&ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            tiles+=1;owners.insert(owner);
        }
        for &j in ns.iter().flatten(){
            if !connected[j]&&u.cells[j].species==Plant&&t.positions[j]==Some(owner){
                connected[j]=true;queue.push_back(j);
            }
        }
    }
    (tiles,owners.len())
}

#[derive(Default)]
struct ShoreTrace {
    height:usize,
    soil:[(usize,usize);4],
    cross:[(usize,usize);4],
    bank:[(usize,usize,usize);4],
    intake:[u64;4],
    towards:[u64;4],
    returning:[u64;4],
    feeding:[[u64;6];5],
}
thread_local! {
    static BITES:Counter<[u64;6]>=Counter::new([0;6]);
    static SHORE:RefCell<ShoreTrace>=RefCell::new(ShoreTrace::default());
}
fn shore_start(height:usize,bands:&[(usize,usize);2],lines:[usize;2]){
    let mut a=ShoreTrace::default();
    a.height=height;
    for k in 0..2{
        let (l,r)=bands[k];let y=lines[k];
        a.soil[2*k]=((l+1)*height+y+1,(l+1)*height+y);
        a.soil[2*k+1]=((r-1)*height+y+1,(r-1)*height+y);
        a.cross[2*k]=(l*height+y+2,(l-1)*height+y+2);
        a.cross[2*k+1]=(r*height+y+2,(r+1)*height+y+2);
        a.bank[2*k]=(l-4,l-1,y);
        a.bank[2*k+1]=(r+1,r+4,y);
    }
    SHORE.with(|cell|*cell.borrow_mut()=a);
}
pub(crate) fn shore_intake(u:&Universe,soil:usize,water:usize,prior:(Cell,Cell)){
    prewet_ingress(u,soil,water,prior);
    SHORE.with(|cell|{
        let mut a=cell.borrow_mut();
        if a.height==0{return;}
        if let Some(i)=a.soil.iter().position(|&p|p==(soil,water)){
            assert_eq!((prior.0.species,prior.1.species),(Soil,Water));
            assert_eq!(u.cells[soil].species,Soil);
            assert_eq!(u.cells[soil].rb,prior.0.rb+1);
            assert_eq!(u.cells[water].species,Empty);
            a.intake[i]+=1;
        }
    });
}
pub(crate) fn shore_transfer(u:&Universe,from:usize,to:usize,prior:(u8,u8)){
    SHORE.with(|cell|{
        let mut a=cell.borrow_mut();
        if a.height==0{return;}
        let f=a.cross.iter().position(|&p|p==(from,to));
        let r=a.cross.iter().position(|&p|p==(to,from));
        if f.is_some()||r.is_some(){
            assert_eq!((u.cells[from].species,u.cells[to].species),(Soil,Soil));
            assert_eq!((u.cells[from].rb,u.cells[to].rb),(prior.0-1,prior.1+1));
        }
        if let Some(i)=f{a.towards[i]+=1;}
        if let Some(i)=r{a.returning[i]+=1;}
    });
}
type FlowEvent=[u32;7]; // tick, source, target, receiver W before/after, fertility, temperature biased to u16
#[derive(Default)]
struct Prewet {
    height:usize,
    bands:[(usize,usize);2],
    soils:Vec<usize>,
    donors:Vec<usize>,
    counts:[[u64;3];3],
    examples:[[Option<FlowEvent>;3];3],
    upward:[u64;7],
}
thread_local! {static PREWET:RefCell<Prewet>=RefCell::new(Prewet::default());}
fn prewet_start(u:&Universe, bands:[(usize,usize);2], ledger:&Value){
    let h=u.height as usize;
    let cols=(0..u.width as usize).map(|x|
        (0..h).find(|&y|u.cells[x*h+y].species==Soil).expect("setup soil column")).collect::<Vec<_>>();
    let wells=ledger["donors"].as_array().unwrap().iter().map(|r|r[0].as_u64().unwrap() as usize).collect::<Vec<_>>();
    assert!(wells.iter().all(|&i|i<u.cells.len()));
    PREWET.with(|p|*p.borrow_mut()=Prewet{height:h,bands,soils:cols,donors:wells,..Prewet::default()});
}
fn prewet_ingress(u:&Universe,to:usize,from:usize,prior:(Cell,Cell)){
    PREWET.with(|p|{
        let mut z=p.borrow_mut();
        if z.height==0{return;}
        let (sx,sy,tx,ty)=(from/z.height,from%z.height,to/z.height,to%z.height);
        assert_eq!((prior.0.species,prior.1.species,u.cells[to].species,u.cells[from].species),(Soil,Water,Soil,Empty));
        assert_eq!((u.cells[to].rb,u.cells[to].ra),(prior.0.rb+1,prior.0.ra));
        let group=z.bands.iter().position(|&(l,r)|l<=sx&&sx<=r).unwrap_or(2);
        let kind=if sx==tx&&sy+1==ty{0}else if sx.abs_diff(tx)==1&&sy==ty{1}
            else{assert_eq!(sx,tx);assert!(sy+1<ty);2};
        z.counts[group][kind]+=1;
        z.examples[group][kind].get_or_insert([u.simulation_ticks,from as u32,to as u32,prior.0.rb as u32,
            u.cells[to].rb as u32,prior.0.ra as u32,u.temperatures[to] as u16 as u32]);
    });
}
pub(crate) fn prewet_up(u:&Universe,bottom:usize,top:usize,prior:(u8,u8)){
    PREWET.with(|p|{
        let mut z=p.borrow_mut();
        if z.height==0{return;}
        assert_eq!(bottom,top+1);
        let (x,y)=(top/z.height,top%z.height);
        if y!=z.soils[x]+3{return;}
        assert_eq!((u.cells[bottom].species,u.cells[top].species),(Soil,Soil));
        assert_eq!((u.cells[bottom].rb,u.cells[top].rb),(prior.0-1,prior.1+1));
        let mut group=6;
        for k in 0..2 {
            let (l,r)=z.bands[k];
            if l<=x&&x<=r{group=k;break;}
            if l-4<=x&&x<l{group=2+2*k;break;}
            if r<x&&x<=r+4{group=3+2*k;break;}
        }
        z.upward[group]+=1;
    });
}
fn prewet_snapshot(u:&Universe)->Value{
    PREWET.with(|p|{
        let z=p.borrow();
        let mut dry=[0u64;8];
        for &i in &z.donors{
            let c=u.cells[i];if c.species==Soil {assert!(c.rb<=6);dry[c.rb as usize]+=1;}
            else{dry[7]+=1;}
        }
        json!({"ingress_by_source":z.counts,"ingress_first":z.examples,
               "upward_into_original_top4":z.upward,"original_donor_site_W0_to6_or_other":dry})
    })
}
fn shore_counts()->[[u64;4];3]{
    SHORE.with(|c|{let a=c.borrow();[a.intake,a.towards,a.returning]})
}
fn shore_mark_bite(cat:usize,at:usize){
    SHORE.with(|cell|{
        let mut a=cell.borrow_mut();
        if a.height==0{return;}
        let (x,y)=(at/a.height,at%a.height);
        let zone=a.bank.iter().position(|&(l,r,h)|l<=x&&x<=r&&h.saturating_sub(12)<=y&&y<=h).unwrap_or(4);
        a.feeding[zone][cat]+=1;
    });
}
fn shore_day(u:&Universe)->Value{
    SHORE.with(|cell|{
        let a=cell.borrow();
        let mut fungus=[0usize;4];
        let mut top=[[0usize;6];4];
        let mut depth=[[0usize;2];4];
        for (k,&(l,r,y)) in a.bank.iter().enumerate(){
            for x in l..=r{
                let base=x*a.height+y;
                let q=u.cells[base];
                if q.species==Soil{
                    top[k][0]+=1;
                    top[k][2]+=usize::from(q.rb==0);
                    top[k][3]+=usize::from(q.ra==0);
                    top[k][4]+=usize::from(u.temperatures[base]<=0);
                    top[k][5]+=usize::from(q.rb>0&&q.ra>0&&u.temperatures[base]>0);
                }else{top[k][1]+=1;}
                for h in y..y+4{
                    let b=u.cells[x*a.height+h];
                    if b.species==Soil{depth[k][0]+=b.rb as usize;depth[k][1]+=b.ra as usize;}
                }
                for h in y.saturating_sub(12)..=y{
                    fungus[k]+=usize::from(u.cells[x*a.height+h].species==Fungus);
                }
            }
        }
        json!({"bites":a.feeding,"fungi":fungus,"tops":top,"depth_wn":depth,"flows":[a.intake,a.towards,a.returning]})
    })
}
pub(crate) fn bite(prey:Species,at:usize){
    let k=match prey{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    BITES.with(|c|{let mut x=c.get();x[k]+=1;c.set(x);});
    shore_mark_bite(k,at);
}
fn bites()->[u64;6]{BITES.with(Counter::get)}
fn num(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn image(u:&Universe)->Vec<u8> {
    u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect()
}
fn heat(u:&Universe)->Vec<u8> {
    u.temperatures.iter().flat_map(|x|x.to_le_bytes()).collect()
}
fn load_map(dir:PathBuf,arm:&str)->(Scenario,Value) {
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let n=num(&m,"n");
    assert!(matches!(n,300|450));
    assert_eq!(m["arm"].as_str(),Some(arm));
    let b=fs::read(dir.join("cells.bin")).unwrap();
    let h=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((b.len(),h.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    let mut seeds=Vec::new();
    for (i,c) in b.chunks_exact(4).enumerate() {
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected initial map species")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([h[i*2],h[i*2+1]]);
        if species==Seed {
            assert!(i%n>0&&i%n+1<n);
            assert_eq!(b[(i+1)*4],Soil as u8);
            assert_eq!(b[(i-1)*4],Empty as u8);
            seeds.push(json!({"x":i/n,"y":i%n,"raw":c}));
        }
    }
    assert_eq!(m["positions"],json!(seeds));
    assert_eq!(image(&s.u),b);
    assert_eq!(heat(&s.u),h);
    let e=s.u.ecology_stats();
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),
               (num(&m,"water"),num(&m,"mineral"),num(&m,"seeds")));
    assert_eq!((e[Plant as usize],e[Mite as usize],e[Fungus as usize],e[Predator as usize]),(0,0,0,0));
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_generous_ecology&&s.u.test_root_contiguous_reach);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(num(&m,"rngSeed") as u32);
    assert!(s.u.birth.iter().all(|&v|v==0)&&s.u.shared_bed_checkpoint().is_empty());
    let start=num(&m,"startDay") as u32*DAY_TICKS;
    assert!(matches!(num(&m,"startDay"),0|10));
    s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u,false);
    (s,m)
}
fn actual_fate(u:&Universe,t:&Trial,g:&[Option<u8>],track:&[Track],ids:&HashSet<usize>)->([usize;3],Vec<Value>) {
    let mut first=[0usize;3];
    let mut rows=Vec::new();
    for (id,p) in t.records.iter().enumerate(){
        if p.species==Seed&&!p.arrival {
            if let Some(m)=p.parent {if let Some(level)=g[m]{if (1..=2).contains(&level){first[level as usize]+=1;}}}
        }
        if published(g[id]) {
            let seed_id=p.parent.unwrap();
            let sg=g[id].unwrap();
            assert_eq!(ids.contains(&seed_id),sg==1);
            let s=&t.records[seed_id];
            assert_eq!(s.finish,Some((p.birth,Outcome::Germinated)));
            rows.push(json!({"owner":id,"g":sg,"seed":seed_id,"birth":p.birth,"end":p.finish,
              "alive_at_end":p.living(),"age_limit":super::super::lifecycle::assigned_limit_ticks(Plant,p.birth),
              "samples":&track[id]}));
        }
    }
    first[0]=ids.len();
    let mut opening:Vec<_>=ids.iter().copied().collect();opening.sort_unstable();
    for id in opening{
        let p=&t.records[id];
        assert!(p.species==Seed&&!p.arrival&&p.parent.is_none());
        println!("TWIN_ORIGIN {}",json!({"id":id,"birth":p.birth,"end":p.finish,"alive_at_end":p.living(),"last":u.simulation_ticks}));
    }
    (first,rows)
}
fn actual_ponds(u:&Universe,ranges:&[(usize,usize);2])->([usize;2],bool) {
    let mut seen=vec![false;u.cells.len()];let mut queue=VecDeque::new();
    let mut strongest=[(0usize,usize::MAX);2];let mut component=0usize;
    for i in 0..u.cells.len(){
        if seen[i] || u.cells[i].species!=Water {continue;}
        queue.push_back(i);seen[i]=true;
        let mut overlap=[0usize;2];
        while let Some(j)=queue.pop_front(){
            let x=j/(u.height as usize);
            for z in 0..2{if (ranges[z].0..=ranges[z].1).contains(&x) {overlap[z]+=1;}}
            for &k in near(u,j).iter().flatten(){
                if !seen[k]&&u.cells[k].species==Water{
                    seen[k]=true;queue.push_back(k);
                }
            }
        }
        for z in 0..2{if overlap[z]>strongest[z].0{strongest[z]=(overlap[z],component);}}
        component+=1;
    }
    ([strongest[0].0,strongest[1].0],strongest[0].0>0&&strongest[1].0>0&&strongest[0].1!=strongest[1].1)
}
fn bank_census(u:&Universe,t:&Trial,bands:&[(usize,usize);2],lines:[usize;2])->[[usize;6];2]{
    let h=u.height as usize;
    let mut rows=[[0usize;6];2];
    for k in 0..2 {
        let (a,b)=bands[k];
        let mut edible_owners=HashSet::new();
        for x in (a-4..a).chain(b+1..b+5) {
            for dy in 0..4 {
                let i=x*h+lines[k]+dy;
                if u.cells[i].species==Soil{
                    rows[k][0]+=usize::from(u.cells[i].rb);rows[k][1]+=usize::from(u.cells[i].ra);
                    rows[k][2]+=usize::from(dy==0&&u.cells[i].rb>0&&u.cells[i].ra>0&&u.temperatures[i]>0);
                }
            }
            for y in lines[k].saturating_sub(12)..=lines[k] {
                let i=x*h+y;
                let Some(owner)=t.positions[i] else {continue;};
                if u.cells[i].species!=Plant || !t.records[owner].living(){continue;}
                rows[k][3]+=1;
                let contact=near(u,i)[..3].iter().flatten().any(|&j|u.cells[j].species==Soil&&
                    u.cells[j].rb>0&&u.cells[j].ra>0&&u.temperatures[j]>0);
                if contact&&u.cells[i].ra>=46 {
                    rows[k][4]+=1;edible_owners.insert(owner);
                }
            }
        }
        rows[k][5]=edible_owners.len();
    }
    rows
}
const DAYS:u32=14;
#[test]
#[ignore]
fn map02_prewet_budget_native(){
    let arm=env::var("TWIN_ARM").unwrap();
    assert!(matches!(arm.as_str(),"v2"|"prewet"|"enriched"));
    BITES.with(|c|c.set([0;6]));
    let (mut s,meta)=load_map(PathBuf::from(env::var("TWIN_FIXTURE").unwrap()),&arm);
    let root=PathBuf::from(env::var("TWIN_WITNESS").unwrap());
    let t0=s.u.simulation_ticks;let start=Start::Meadow(t0);
    let t=s.u.life_trial.as_ref().unwrap();
    assert!(!t.no_expiry);
    let initial=s.u.ecology_stats();
    let original:HashSet<_>=t.records.iter().enumerate().map(|(i,r)|{
        assert_eq!(r.species,Seed);assert_eq!(r.birth,t0);assert!(!r.arrival&&r.parent.is_none());i
    }).collect();
    assert_eq!(original.len(),num(&meta,"seeds"));
    assert_eq!(t.positions.iter().filter(|&&u|u.is_some()).count(),original.len());
    fs::write(root.join("opened.cells"),image(&s.u)).unwrap();
    fs::write(root.join("opened.heat"),heat(&s.u)).unwrap();
    println!("TWIN_INPUT {}",json!({"meta":meta,"start":t0,"day_ticks":DAY_TICKS,"days":DAYS,
         "random":s.u.simulation_random_state(),"weather":s.u.weather_checkpoint(),
         "water_parts":s.u.ecology_water_ledger(),"stats":initial,"age_normal":!t.no_expiry}));
    let as_col=|at:usize,k:usize|meta["pools"][at][k].as_u64().unwrap() as usize;
    let bands=[(as_col(0,0),as_col(0,1)),(as_col(1,0),as_col(1,1))];
    let lines=[as_col(0,2),as_col(1,2)];
    shore_start(s.u.height as usize,&bands,lines);
    let prewet_ledger:Value=serde_json::from_slice(&fs::read(env::var("POND_PREWET_LEDGER").unwrap()).unwrap()).unwrap();
    prewet_start(&s.u,bands,&prewet_ledger);
    let mut obs=Vec::<Track>::new();
    for slot in 0..=DAYS*8 {
        if slot>0 {for _ in 0..Q{
            s.u.tick();
            let d=s.u.simulation_ticks-t0;
            if [8,64,256,640,2400,9600].contains(&d){
                let (p,ind)=actual_ponds(&s.u,&bands);
                let w=s.u.ecology_water_ledger();
                let e=s.u.ecology_stats();
                assert_eq!(&e[25..=26],&initial[25..=26]);
                assert_eq!(w.iter().sum::<u32>(),e[25]);
                println!("POND_PREWET_PREFIX {}",json!({"elapsed":d,"liquid":w[0],"wparts":w,"mineral":e[26],
                    "ponds":p,"independent":ind,"bank":bank_census(&s.u,s.u.life_trial.as_ref().unwrap(),&bands,lines),
                    "shore_flows":shore_counts(),"hydrology":prewet_snapshot(&s.u)}));
            }
        }}
        let t=s.u.life_trial.as_ref().unwrap();
        let at=s.u.simulation_ticks;
        assert_eq!(at,t0+slot*Q);
        sample(&s.u,t,&family(t,start),&mut obs);
        if slot%8!=0{continue;}
        t.audit(&s.u);
        let e=s.u.ecology_stats();let water_parts=s.u.ecology_water_ledger();
        assert_eq!(water_parts.iter().sum::<u32>(),e[25]);
        assert_eq!(&e[25..=26],&initial[25..=26]);
        let (tiles,owners)=real_exposed(&s.u,t);
        let (ponds,independent)=actual_ponds(&s.u,&bands);
        let m=bites();
        assert_eq!(m.iter().sum::<u64>(),u64::from(s.u.test_fauna_tally[0]));
        let g=family(t,start);
        let alive=|d|t.records.iter().enumerate().filter(|(i,p)|g[*i]==Some(d)&&p.living()).count();
        let root_now=|d|t.records.iter().enumerate().filter(|(i,p)|g[*i]==Some(d)&&p.living()&&obs[*i].last_root==Some(at)).count();
        let edible_now=|d|t.records.iter().enumerate().filter(|(i,p)|g[*i]==Some(d)&&p.living()&&obs[*i].last_edible==Some(at)).count();
        let true_new=t.records.iter().filter(|p|p.species==Seed&&!p.arrival&&p.parent.is_some_and(|i|g[i]==Some(1))).count();
        println!("TWIN_DAY {}",json!({"day":slot/8,"tick":at,"water":e[25],"mineral":e[26],"water_parts":water_parts,
            "leaf_tiles":tiles,"leaf_owners":owners,"seeds":e[Seed as usize],"mites":e[Mite as usize],
            "fungi":e[Fungus as usize],"predators":e[Predator as usize],"locally_stockborn_seeds":true_new,"bites":m,
            "g1_alive":alive(1),"g2_alive":alive(2),"g1_rooted":root_now(1),"g2_rooted":root_now(2),
            "g1_edible":edible_now(1),"g2_edible":edible_now(2),"ponds":ponds,"independent_ponds":independent,
            "bank":bank_census(&s.u,t,&bands,lines),"shore":shore_day(&s.u),"hydrology":prewet_snapshot(&s.u)}));
    }
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();let g=family(t,start);
    let rows=receipt(t,&g,&obs,u.simulation_ticks);
    // Independently identify physical non-immigrant seeds from real opening-seed descendants.
    let (counts,owner_rows)=actual_fate(u,t,&g,&obs,&original);
    assert_eq!(rows.len(),counts[1]);
    println!("TWIN_COUNT {}",json!(counts));
    for row in rows{println!("TWIN_NEWSEED {}",row);}
    for row in owner_rows{println!("TWIN_OWNER {}",row);}
    for (id,p) in t.records.iter().enumerate(){
        if !matches!(p.species,Mite|Fungus|Predator){continue;}
        let parent=p.parent.map(|k|(k,t.records[k].species as u8));
        if let Some((_,s))=parent{assert_eq!(s,p.species as u8);}
        assert!(!p.arrival||parent.is_none());
        println!("TWIN_FAUNA {}",json!({"id":id,"species":p.species as u8,"birth":p.birth,
            "end":p.finish,"arrival":p.arrival,"parent":parent,"alive_at_end":p.living(),"last":u.simulation_ticks}));
    }
    let mut state=image(u);
    state.extend(heat(u));
    for &v in &u.birth{state.extend_from_slice(&v.to_le_bytes());}
    state.extend(serde_json::to_vec(&json!({"clock":u.simulation_ticks(),"rng":u.simulation_random_state(),
        "weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),"stats":u.ecology_stats(),
        "resources":u.ecology_water_ledger(),"lineages":t,"grass":u.grass_germination_observation(),
        "births":u.animal_birth_observation(),"deaths":u.animal_death_observation()})).unwrap());
    fs::write(root.join("final.state"),state).unwrap();
}
#[test]
fn map02_prewet_budget_guard(){
    let mut s=Scenario::new(11,11);
    let (i,j)=(s.idx(2,3),s.idx(3,3));
    s.set_with(2,3,Mite,50,0);s.set_with(3,3,Plant,52,0);
    Trial::start(&mut s.u,false);
    BITES.with(|c|c.set([0;6]));
    let c=s.u.ecology_stats();let rng=s.u.simulation_random_state();
    super::super::fauna::eat(&mut s.u,i,j);
    assert_eq!(bites(),[1,0,0,0,0,0]);
    assert_eq!(s.u.cells[j].species,Plant);
    assert_eq!(s.u.cells[j].ra,28);
    assert_eq!(s.u.simulation_random_state(),rng);
    assert_eq!(&s.u.ecology_stats()[25..=26],&c[25..=26]);
    let (x,y)=(2,5);
    let k=s.idx(x,y);
    super::arrive(&mut s.u,k,Seed);
    s.set_with(x,y,Seed,6,0);
    super::super::lifecycle::born(&mut s.u,k);
    let c=s.u.ecology_stats();
    super::super::fauna::eat(&mut s.u,i,k);
    assert_eq!(bites(),[1,1,0,0,0,0]);
    assert_eq!(s.u.life_trial.as_ref().unwrap().records.last().unwrap().finish,Some((0,Outcome::Eaten)));
    assert_eq!(&s.u.ecology_stats()[25..=26],&c[25..=26]);
    assert_eq!(u64::from(s.u.test_fauna_tally[0]),bites().iter().sum::<u64>());

    let build=|ground:u8,refuge:u8|{
        let mut q=Scenario::new(7,9);
        q.set_with(3,4,Soil,4,ground);q.set_with(3,5,Soil,4,6);
        q.set(3,6,Wall);q.set(2,4,Wall);q.set(4,4,Wall);
        q.set(3,3,Water);
        q.set_with(5,6,Soil,4,refuge);
        q
    };
    let (mut dry,mut saturated)=(build(3,5),build(6,2));
    let (i,k)=(dry.idx(3,4),dry.idx(3,3));
    let exact=dry.u.ecology_stats();
    assert_eq!(saturated.u.ecology_stats(),exact);
    let r=dry.u.simulation_random_state();assert_eq!(r,saturated.u.simulation_random_state());
    assert_eq!(dry.u.cells[i].species,Soil);assert_eq!(saturated.u.cells[i].species,Soil);
    PREWET.with(|p|*p.borrow_mut()=Prewet{height:9,bands:[(3,3),(4,4)],soils:vec![2;7],..Prewet::default()});
    super::super::soil::step_rows(&mut dry.u,4..5);
    assert_eq!((dry.u.cells[k].species,dry.u.cells[i].rb),(Empty,4));
    super::super::soil::step_rows(&mut saturated.u,4..5);
    assert_eq!((saturated.u.cells[k].species,saturated.u.cells[i].rb),(Water,6));
    let f=prewet_snapshot(&saturated.u);assert_eq!(f["ingress_by_source"],json!([[1,0,0],[0,0,0],[0,0,0]]));
    assert_eq!(&dry.u.ecology_stats()[25..=26],&exact[25..=26]);
    assert_eq!(&saturated.u.ecology_stats()[25..=26],&exact[25..=26]);
    assert_eq!(dry.u.simulation_random_state(),r);assert_eq!(saturated.u.simulation_random_state(),r);
    // Richer opening recipe restores only this real distant Soil pocket.
    // The actual local pond/Soil bytes, ordinary RNG, and mineral budget match.
    let mut rich=build(6,5);
    let rich_initial=rich.u.ecology_stats();
    let far=rich.idx(5,6);
    assert_eq!((rich.u.cells[i],rich.u.cells[k]),(saturated.u.cells[i],saturated.u.cells[k]));
    assert_eq!((rich_initial[25],rich_initial[26]),(exact[25]+3,exact[26]));
    assert_eq!(rich.u.simulation_random_state(),r);
    super::super::soil::step_rows(&mut rich.u,4..5);
    assert_eq!((rich.u.cells[i].rb,rich.u.cells[k].species,rich.u.cells[far].rb),(6,Water,5));
    assert_eq!(&rich.u.ecology_stats()[25..=26],&rich_initial[25..=26]);
    assert_eq!(rich.u.simulation_random_state(),r);
    let mut cap=Scenario::new(7,9);
    cap.set_with(3,5,Soil,4,2);cap.set_with(3,6,Soil,4,5);
    cap.set(2,5,Wall);cap.set(4,5,Wall);cap.set(2,6,Wall);cap.set(4,6,Wall);cap.set(3,7,Wall);
    let exact=cap.u.ecology_stats();let a=cap.idx(3,5);let b=cap.idx(3,6);
    super::super::soil::step_rows(&mut cap.u,5..7);
    assert_eq!((cap.u.cells[a].rb,cap.u.cells[b].rb),(3,4));
    assert_eq!(prewet_snapshot(&cap.u)["upward_into_original_top4"],json!([1,0,0,0,0,0,0]));
    assert_eq!(&cap.u.ecology_stats()[25..=26],&exact[25..=26]);
    println!("POND_PREWET_GUARD {}",json!({"stock_unsaturated_intake":1,"saturated_intake":0,
             "saturated_soil_retains_real_water":true,"actual_capillary_rise":1,"whole_WN_RNG_conserved":true,"finite_extra_opening_W":3}));
    PREWET.with(|p|*p.borrow_mut()=Prewet::default());
    println!("TWIN_GUARD {}",json!({"leaf_bite":1,"seed_bite":1,"rng_and_material_conserved":true,"launched_gameplay":false}));
}

