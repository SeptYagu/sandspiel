//! Thin test-only receipt; no gameplay substitute.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS,Outcome};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Wall,Water,Stone,Plant,Seed,Soil,Organic,Mite,Predator,Fungus,Wood};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,hash_map::DefaultHasher},env,fs,hash::{Hash,Hasher},path::PathBuf};
use serde_json::{json,Value};
#[derive(Clone,Copy)]
enum Start { Founder(u32), Meadow(u32) }
fn family(t:&Trial,mode:Start)->Vec<Option<u8>> {
    let mut g=vec![None::<u8>;t.records.len()];
    for (id,p) in t.records.iter().enumerate() {
        if p.species!=Plant||p.arrival {continue;}
        if matches!(mode,Start::Founder(s) if p.birth==s) && p.parent.is_none(){g[id]=Some(0);continue;}
        let Some(seed_id)=p.parent else{continue;};
        let seed=&t.records[seed_id];
        if seed.species!=Seed||seed.arrival||seed.finish!=Some((p.birth,Outcome::Germinated)){continue;}
        if matches!(mode,Start::Meadow(t0) if seed.birth==t0)&&seed.parent.is_none() {g[id]=Some(1);continue;}
        let Some(parent)=seed.parent else{continue;};
        if let Some(depth)=g[parent]{g[id]=Some((depth+1).min(4));}
    }
    g
}
fn controlled(case:u32)->(Scenario,Start) {
    let (rng,season,web)=match case{0=>(16,0,false),1=>(73,0,false),4=>(73,0,true),5=>(191,10,true),20=>(81727,10,true),21=>(94651,20,false),_=>panic!("unexpected controlled world")};
    let start=season*DAY_TICKS;let mut s=Scenario::new(301,17);let y=9;
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
    s.soil(0,y+1,301,16,4,super::super::soil::INITIAL_FERTILITY);
    for x in 0..301{s.set(x,16,Wall);}
    for k in 0..100{s.set_with(1+3*k,y,Plant,55,botany::pack(1,1));}
    if web {
        for patch in 0..10 {
            let x=3+30*patch;s.set(x,y,Wood);
            s.set_with(x+6,y,Organic,botany::pack(2,4),0);
            s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
        }
        for x in [35,185]{s.set(x,y-1,Predator);}
    }
    s.u.restore_simulation_ticks(start);Trial::start(&mut s.u,false);
    for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
    assert_eq!(s.count(Plant),100);
    (s,Start::Founder(start))
}
fn number(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
fn meadow(dir:PathBuf,n:usize)->(Scenario,Start){
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    assert_eq!(number(&m,"size"),n);
    let bytes=fs::read(dir.join("cells.bin")).unwrap();let heat=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((bytes.len(),heat.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected stock map material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(number(&m,"rngSeed") as u32);
    let e=s.u.ecology_stats();
    assert_eq!((e[Plant as usize],e[Mite as usize],e[Fungus as usize]),(0,0,0));
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),(number(&m,"water"),number(&m,"mineral"),number(&m,"seeds")));
    let start=(number(&m,"startDay") as u32)*DAY_TICKS;
    s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u,false);
    (s,Start::Meadow(start))
}


#[derive(Default)]
struct Obs { on: bool, ledger: BTreeMap<usize, Flow>, seen: [u64; 2] }
#[derive(Default)]
struct Flow {
    in_e: u32, out_e: u32, in_events: u32, out_events: u32, first: Option<u32>,
    other: BTreeSet<usize>, parent_edges: BTreeSet<usize>,
}
thread_local! { static OBS: RefCell<Obs> = RefCell::new(Obs::default()); }
fn enable(on: bool) { OBS.with(|q| *q.borrow_mut()=Obs{on,..Obs::default()}); }
fn open_bed(u:&Universe, at:usize) -> bool {
    let h=u.height as usize; let (x,y)=(at/h,at%h);
    [(y+1<h).then(||at+1),x.checked_sub(1).map(|_|at-h),
        (x+1<u.width as usize).then(||at+h)].iter().flatten().copied()
        .any(|j|matches!(u.cells[j].species,Soil|Organic))
}
pub(crate) fn energy(u:&Universe, a:usize, b:usize, ea:u8, eb:u8, moved:i16) {
    if moved==0 || !OBS.with(|q|q.borrow().on) {return;}
    assert_eq!((u.cells[a].ra as i16,u.cells[b].ra as i16),(i16::from(ea)-moved,i16::from(eb)+moved));
    assert_eq!(moved,(i16::from(ea)-i16::from(eb))/4);
    assert_eq!(b-a,u.height as usize);
    OBS.with(|q|q.borrow_mut().seen[usize::from(moved>0)]+=1);
    let Some(tr)=u.life_trial.as_ref() else {return;};
    let (Some(ia),Some(ib))=(tr.positions[a],tr.positions[b]) else {return;};
    if ia==ib || u.birth[a]==u.birth[b] {return;}
    let (at,older,id,parent,flow)=if tr.records[ia].birth>tr.records[ib].birth {
        (a,b,ia,ib,moved)
    }else if tr.records[ib].birth>tr.records[ia].birth {
        (b,a,ib,ia,-moved)
    }else{return;};
    let p=&tr.records[id];let other=&tr.records[parent];
    let at_age=u.simulation_ticks.checked_sub(p.birth).unwrap();
    if p.species!=Plant || other.species!=Plant || !p.living() || !other.living()
        || at_age>=DAY_TICKS || !open_bed(u,at)
        || !matches!(lifecycle::stage_at(u,at),lifecycle::Stage::Young)
        || matches!(lifecycle::stage_at(u,older),lifecycle::Stage::Young|lifecycle::Stage::Expired) {return;}
    let parent_relation=p.parent.and_then(|seed|tr.records.get(seed)).and_then(|z|z.parent)==Some(parent);
    OBS.with(|q|{
        let mut q=q.borrow_mut();
        let f=q.ledger.entry(id).or_default();
        f.first.get_or_insert(u.simulation_ticks);
        f.other.insert(parent);
        if parent_relation {f.parent_edges.insert(parent);}
        if flow>0 {f.out_e+=flow as u32;f.out_events+=1;}
        else {f.in_e+=(-flow) as u32;f.in_events+=1;}
    });
}
fn emit(u:&Universe,start:Start,on:bool){
    let t=u.life_trial.as_ref().unwrap();let gs=family(t,start);
    let t0=match start{Start::Founder(x)|Start::Meadow(x)=>x};
    let wanted=match start{Start::Founder(_)=>1,Start::Meadow(_)=>2};
    let out=OBS.with(|q|{
        let q=q.borrow();
        assert!(on||(q.ledger.is_empty()&&q.seen==[0,0]));
        let mut rows=Vec::new();
        for (id,r) in t.records.iter().enumerate(){
            if gs[id]!=Some(wanted) || r.birth>t0+7*DAY_TICKS {continue;}
            let seed=r.parent.expect("cohort needs original seed ID");
            let mother=t.records[seed].parent.expect("cohort needs a genuine mother ID");
            let fate=r.finish.map(|(t,f)|json!([t,f]));
            let f=q.ledger.get(&id);
            let first=f.and_then(|f|f.first);
            assert!(first.map_or(true,|d|d>=r.birth&&d<r.birth+DAY_TICKS));
            rows.push(json!({"id":id,"birth":r.birth,"seed":seed,"mother":mother,"fate":fate,
              "alive_at_age7":r.finish.map_or(true,|(z,_)|z>r.birth+7*DAY_TICKS),
              "first":first,"incoming":f.map_or(0,|z|z.in_e),"outgoing":f.map_or(0,|z|z.out_e),
              "in_events":f.map_or(0,|z|z.in_events),"out_events":f.map_or(0,|z|z.out_events),
              "other_ids":f.map(|z|&z.other),"parent_contact":f.map(|z|&z.parent_edges)}));
        }
        json!({"horizontal_signed_events":q.seen,"rows":rows})
    });
    println!("R39_CENSUS {}",out);
}
#[test]
#[ignore]
fn stock_reserve_2054_world(){
    let label=env::var("FATE_CASE").unwrap();let on=match env::var("RESERVE_OBSERVER").unwrap().as_str(){"0"=>false,"1"=>true,_=>panic!("mode")};
    let f=label.starts_with("f0-");
    let (mut s,start)=if f{controlled(label[3..].parse::<u32>().unwrap())}else{
       meadow(PathBuf::from(env::var("FATE_FIXTURE").unwrap()),label[1..4].parse().unwrap())
    };
    let t0=s.u.simulation_ticks; let initial=s.u.ecology_stats();
    enable(on);
    for day in 0..=14 {
        if day>0 {for _ in 0..DAY_TICKS {s.u.tick();}}
        let u=&s.u;
        let t=u.life_trial.as_ref().unwrap();t.audit(u);
        let res=u.ecology_stats();
        let ledger=u.ecology_water_ledger();
        assert_eq!(u.simulation_ticks,t0+day*DAY_TICKS);
        assert_eq!(ledger.iter().sum::<u32>(),res[25]);
        assert_eq!(&res[25..=26],&initial[25..=26]);
        let mut h=DefaultHasher::new();
        for c in &u.cells {[c.species as u8,c.ra,c.rb,c.clock].hash(&mut h);}
        u.temperatures.hash(&mut h);
        u.birth.hash(&mut h);
        serde_json::to_vec(t).unwrap().hash(&mut h);
        let extra=json!({"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
            "bank":u.shared_bed_checkpoint(),"births":u.animal_birth_observation(),"deaths":u.animal_death_observation(),
            "grass":u.grass_germination_observation(),"resources":res,"compartments":ledger});
        serde_json::to_vec(&extra).unwrap().hash(&mut h);
        println!("R39_STATE {}",json!({"day":day,"tick":u.simulation_ticks,"same_stock_digest":h.finish().to_string(),"extra":extra}));
    }
    emit(&s.u,start,on);
    let u=&s.u;
    let mut out=Vec::with_capacity(8*s.w*s.h);
    for c in &u.cells {out.extend([c.species as u8,c.ra,c.rb,c.clock]);}
    for t in &u.temperatures {out.extend(t.to_le_bytes());}
    for n in &u.birth {out.extend(n.to_le_bytes());}
    out.extend(serde_json::to_vec(&json!({"tick":u.simulation_ticks,"rng":u.simulation_random_state(),
       "weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),"grass":u.grass_germination_observation(),
       "animal_births":u.animal_birth_observation(),"animal_deaths":u.animal_death_observation(),
       "resources":u.ecology_stats(),"ledger":u.ecology_water_ledger(),"lineages":u.life_trial.as_ref().unwrap()})).unwrap());
    fs::write(env::var("RESERVE_STATE").unwrap(),out).unwrap();
}
#[test]
fn stock_reserve_2054_micro(){
    let mut s=Scenario::new(12,10);
    let z=s.idx(4,2);
    let right=s.idx(5,2);
    let down=s.idx(4,3);
    s.set_with(4,2,Plant,55,botany::pack(2,1));
    s.set_with(5,2,Plant,23,botany::pack(2,1));
    s.set_with(4,3,Plant,23,botany::pack(2,1));
    let rng=s.u.simulation_random_state();let rs=s.u.ecology_stats();
    enable(true);
    botany::stock_reserve_2054_move(&mut s.u,z,right,false);
    assert_eq!((s.u.cells[z].ra,s.u.cells[right].ra),(47,31));
    s.u.cells[z].ra=23;s.u.cells[right].ra=55;
    botany::stock_reserve_2054_move(&mut s.u,z,right,false);
    assert_eq!((s.u.cells[z].ra,s.u.cells[right].ra),(31,47));
    s.u.cells[z].ra=55;
    botany::stock_reserve_2054_move(&mut s.u,z,down,true);
    assert_eq!((s.u.cells[z].ra,s.u.cells[down].ra),(47,31));
    assert_eq!(OBS.with(|q|q.borrow().seen),[1,1]);
    assert_eq!(&s.u.ecology_stats()[25..27],&rs[25..27]);
    assert_eq!(s.u.simulation_random_state(),rng);
    // Real ordinary germination tracked from a legitimate Seed, beside an
    // actual independently founded mature Plant. No fabricated parent marker.
    let mut f=Scenario::new(12,10);
    f.u.seed_initial_simulation(36);
    f.soil(4,3,6,4,4,5);
    f.set_with(4,2,Seed,30,0);
    f.set_with(5,2,Plant,23,botany::pack(2,1));
    let (a,b)=(f.idx(4,2),f.idx(5,2));
    f.u.temperatures[a]=20;f.u.temperatures[b]=20;
    let (bed_a,bed_b)=(a+1,b+1);
    f.u.temperatures[bed_a]=20;f.u.temperatures[bed_b]=20;
    Trial::start(&mut f.u,false);
    lifecycle::born(&mut f.u,a);lifecycle::born(&mut f.u,b);
    f.u.restore_simulation_ticks(DAY_TICKS);
    for _ in 0..96 {
        if f.u.cells[a].species==Plant {break;}
        botany::step_cell(&mut f.u,4,2,60);
    }
    assert_eq!((f.u.cells[a].species,f.u.cells[a].ra,f.u.cells[b].ra),(Plant,55,23));
    assert!(matches!(lifecycle::stage_at(&f.u,a),lifecycle::Stage::Young));
    assert!(matches!(lifecycle::stage_at(&f.u,b),lifecycle::Stage::Mature));
    let ids=f.u.life_trial.as_ref().unwrap();
    let who=ids.positions[a].unwrap();let neighbor=ids.positions[b].unwrap();
    assert_ne!(who,neighbor);
    let germ_seed=ids.records[who].parent.unwrap();
    assert_eq!((ids.records[germ_seed].species,ids.records[germ_seed].finish),
        (Seed,Some((DAY_TICKS,Outcome::Germinated))));
    enable(true);
    let root_material=f.u.cells[bed_a];
    let rs0=f.u.ecology_stats();let rng0=f.u.simulation_random_state();
    botany::stock_reserve_2054_move(&mut f.u,a,b,false);
    assert_eq!((f.u.cells[a].ra,f.u.cells[b].ra),(47,31));
    f.u.cells[a].ra=23;f.u.cells[b].ra=55;
    botany::stock_reserve_2054_move(&mut f.u,a,b,false);
    assert_eq!((f.u.cells[a].ra,f.u.cells[b].ra),(31,47));
    assert_eq!(&f.u.ecology_stats()[25..27],&rs0[25..27]);
    assert_eq!(f.u.simulation_random_state(),rng0);
    f.u.cells[bed_a]=Cell{species:Empty,ra:0,rb:0,clock:0};
    assert!(!open_bed(&f.u,a));
    f.u.cells[a].ra=55;f.u.cells[b].ra=23;
    botany::stock_reserve_2054_move(&mut f.u,a,b,false);
    assert_eq!((f.u.cells[a].ra,f.u.cells[b].ra),(47,31));
    f.u.cells[bed_a]=root_material;
    OBS.with(|q|{
        let q=q.borrow();
        let z=q.ledger.get(&who).unwrap();
        assert_eq!((z.out_e,z.in_e,z.out_events,z.in_events),(8,8,1,1));
        assert_eq!(z.other.iter().next().copied(),Some(neighbor));
        assert_eq!(z.other.len(),1);
        assert_eq!(z.first,Some(DAY_TICKS));
        assert!(z.parent_edges.is_empty());
    });
    f.u.life_trial.as_ref().unwrap().audit(&f.u);
    assert_eq!(&f.u.ecology_stats()[25..27],&rs0[25..27]);
    println!("R39_MICRO {}",json!({"horizontal_signed":[8,-8],"vertical":8,"detected":[1,1],
        "stock_WN_RNG":true,"native_germinated_donor_out_in":[8,8],"no_direct_bed_not_counted":true}));
}
