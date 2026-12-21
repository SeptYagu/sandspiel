//! Observation only. True direct identities, an actual native fall, a later
//! stock Detached outcome, and scan/trajectory equality, never a treatment.
use super::{Outcome,Trial};
use crate::{scenarios::Scenario,climate::DAY_TICKS,species,SandApi,Species,Universe,Cell as GridCell};
use Species::{Empty,Fungus,Mite,Organic,Plant,Predator,Seed,TreeSeed};
use serde::{Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::BTreeMap,fs,path::PathBuf};

#[derive(Debug,Serialize)]
struct Start{at:usize,bed:usize,born:u32,initial_bed:Species,parked:bool,donor_seed:usize,mother:usize,opening_seed:usize}
#[derive(Debug,Serialize)]
pub(crate) struct Fall{id:usize,tick:u32,src:usize,dst:usize,eligible:bool,
    bed_before:GridCell,dest_before:GridCell,bed_heat:i16,child_energy:u8,child_wn:u8}
#[derive(Default)]
struct Seen{known:BTreeMap<usize,Start>,moved:BTreeMap<usize,Fall>}
thread_local! {static DATA:RefCell<Option<Seen>>=RefCell::new(None);}

#[inline]
fn traced<T>(f:impl FnOnce(&mut Seen)->Option<T>)->Option<T>{
    DATA.with(|d|d.borrow_mut().as_mut().and_then(f))
}

fn genealogy(t:&Trial,id:usize)->Option<(usize,usize,usize)>{
    let child=&t.records[id];
    let sid=child.parent?;
    let seed=&t.records[sid];
    let mid=seed.parent?;
    let mother=&t.records[mid];
    let oid=mother.parent?;
    let open=&t.records[oid];
    if child.species!=Plant||seed.species!=Seed||mother.species!=Plant||open.species!=Seed||
       child.arrival||seed.arrival||mother.arrival||open.arrival||open.parent.is_some() ||
       seed.finish!=Some((child.birth,Outcome::Germinated)) {return None;}
    Some((sid,mid,oid))
}

pub(crate) fn registered(u:&Universe,i:usize,parked:bool){
    let _=traced(|seen|{
        let t=u.life_trial.as_ref()?;
        let who=t.positions[i]?;
        let (seed,mother,opening)=genealogy(t,who)?;
        let h=u.height as usize;
        if i%h+1>=h{return None;}
        assert_eq!(t.records[who].birth,u.simulation_ticks);
        assert_eq!(u.cells[i].species,Plant);
        let s=Start{at:i,bed:i+1,born:u.simulation_ticks,initial_bed:u.cells[i+1].species,parked,
            donor_seed:seed,mother,opening_seed:opening};
        assert!(seen.known.insert(who,s).is_none());
        Some(())
    });
}
pub(crate) fn before(api:&SandApi,bed:GridCell)->Option<Fall>{
    let u=&*api.universe;
    let h=u.height as usize;
    let (x,y)=(api.x as usize,api.y as usize);
    if y==0||y+1>=h{return None;}
    let src=x*h+y;
    let dst=src+1;
    if u.cells[src-1].species!=Plant||u.cells[dst].species!=Empty{return None;}
    traced(|seen|{
        let t=u.life_trial.as_ref()?;
        let id=t.positions[src-1]?;
        let start=seen.known.get(&id)?;
        let tick=u.simulation_ticks.saturating_add(1);
        let age=tick.saturating_sub(start.born);
        if start.parked||age==0||age>16||src!=start.bed||start.initial_bed!=Organic||seen.moved.contains_key(&id){return None;}
        let blade=u.cells[src-1];
        Some(Fall{id,tick,src,dst,eligible:species::grass_footing_holds(api,bed),
            bed_before:bed,dest_before:u.cells[dst],bed_heat:u.temperatures[src],child_energy:blade.ra,child_wn:blade.rb})
    })
}
pub(crate) fn after(api:&SandApi,row:Option<Fall>){
    let Some(row)=row else{return;};
    let u=&*api.universe;
    let q=u.cells[row.dst];
    assert_eq!(u.cells[row.src].species,Empty);
    assert_eq!((q.species,q.ra,q.rb,u.temperatures[row.dst]),(Organic,row.bed_before.ra,row.bed_before.rb,row.bed_heat));
    assert_eq!(u.life_trial.as_ref().unwrap().positions[row.src-1],Some(row.id));
    assert_eq!(u.cells[row.src-1].species,Plant);
    let _=traced(|seen|{
        assert!(seen.moved.insert(row.id,row).is_none());
        Some(())
    });
}

fn h(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn number(meta:&Value,k:&str)->usize {meta[k].as_u64().unwrap() as usize}
fn digest(u:&Universe)->String {
    let t=u.life_trial.as_ref().unwrap();
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"winds":u.winds,"burns":u.burns,
        "ticks":u.simulation_ticks,"thermal":u.thermal_tick,"generation":u.generation,"weather":u.weather_checkpoint(),
        "rng":u.simulation_random_state(),"bank":u.shared_bed_checkpoint(),"water":u.ecology_water_ledger(),
        "originalSeedLog":u.grass_seed_birth_observation(),"arrivals":u.natural_colony_arrivals(),"cohorts":t});
    h(&serde_json::to_vec(&v).unwrap())
}
#[test]
#[ignore]
fn grass_footing_shadow_2128_witness(){
    let path=PathBuf::from(std::env::var("FOOTING_SHADOW_INPUT").unwrap());
    let enabled=std::env::var("FOOTING_SHADOW_MODE").unwrap()=="on";
    DATA.with(|a|{*a.borrow_mut()=if enabled{Some(Seen::default())}else{None};});
    let m:Value=serde_json::from_slice(&fs::read(path.join("meta.json")).unwrap()).unwrap();
    let n=number(&m,"size");
    let b=fs::read(path.join("cells.bin")).unwrap();let temp=fs::read(path.join("heat.bin")).unwrap();
    assert!([300,450].contains(&n));assert_eq!((b.len(),temp.len()),(4*n*n,2*n*n));
    assert_eq!(m["cells"],json!(h(&b)));assert_eq!(m["heat"],json!(h(&temp)));
    let mut s=Scenario::new(n,n);
    for (i,cell) in b.chunks_exact(4).enumerate(){
        let kind=match cell[0]{
            0=>Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,
            19=>Seed,22=>Species::Soil,_=>panic!("unexpected ordinary initial particle")
        };
        assert_eq!(cell[3],0);
        s.u.cells[i]=GridCell{species:kind,ra:cell[1],rb:cell[2],clock:cell[3]};
        s.u.temperatures[i]=i16::from_le_bytes([temp[2*i],temp[2*i+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(number(&m,"rng") as u32);
    s.u.restore_simulation_ticks(number(&m,"start") as u32);
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing);
    let e=s.u.ecology_stats();let w=e[25];let mineral=e[26];
    assert_eq!((w as usize,mineral as usize),(number(&m,"water"),number(&m,"mineral")));
    assert_eq!(s.count(Seed),number(&m,"seeds"));
    assert_eq!(s.count(Plant)+s.count(TreeSeed)+s.count(Mite)+s.count(Predator)+s.count(Fungus),0);
    Trial::start(&mut s.u,false);
    let start=s.u.simulation_ticks;
    println!("FOOTING_SHADOW_META {}",m);
    for day in 0..=35{
        if day>0{s.run(DAY_TICKS);}
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let e=s.u.ecology_stats();let wm=s.u.ecology_water_ledger();
        assert_eq!(s.u.simulation_ticks,start+day*DAY_TICKS);
        assert_eq!((e[25],e[26],wm.iter().sum::<u32>()),(w,mineral,w));
        println!("FOOTING_SHADOW_DAY {}",json!({"day":day,"time":s.u.simulation_ticks,"digest":digest(&s.u),"water":w,"mineral":mineral,
            "birth":s.u.grass_seed_birth_observation(),"fauna":s.u.test_fauna_tally}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let stock=t.records.iter().enumerate().filter(|(i,_)|genealogy(t,*i).is_some()).count();
    if enabled {
        let out=DATA.with(|q|q.borrow_mut().take().unwrap());
        // G2 are either true direct or genuinely parked, never natural
        // immigration, initial reserve or clonal spread. A shadow candidate
        // never suppresses the real stock move or Detached outcome.
        assert_eq!(stock,out.known.len());
        for (i,s) in out.known{
            let f=out.moved.get(&i);
            let real=&t.records[i];
            println!("FOOTING_SHADOW_ROOT {}",json!({"id":i,"origin":s,"move":f,"finish":real.finish}));
        }
    }
    println!("FOOTING_SHADOW_CLOSED {}",json!({"stock":stock,"enabled":enabled,"hash":digest(&s.u)}));
}

#[test]
fn grass_footing_shadow_2128_guard(){
    use crate::{botany,lifecycle};
    for (mode,expect) in [("on",true),("dry",false),("off",false)]{
        DATA.with(|x|*x.borrow_mut()=(mode!="off").then(Seen::default));
        let mut s=Scenario::new(9,10);s.u.seed_initial_simulation(7719887);
        let mom=s.idx(1,1);let daughter=s.idx(4,2);
        s.set(1,1,Seed);
        s.set(4,1,Species::Gas);s.set(5,2,Species::Wall);
        s.set_with(4,3,Organic,botany::pack(3,6),0);
        s.set_with(4,4,Organic,botany::pack(2,3),0);s.set(4,5,Species::Wall);
        s.soil(3,3,4,6,4,6);s.set(3,6,Species::Wall);
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);
        // Construct only the prior pedigree; the last germination and
        // both litter transfers below are actual native component calls.
        super::germinate(&mut s.u,mom,None);s.set(1,1,Plant);
        lifecycle::born(&mut s.u,mom);
        super::grow(&mut s.u,mom,daughter,Seed,true);
        s.set_with(4,2,Seed,30,botany::pack(1,1));
        for _ in 0..64{
            s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(1);
            s.u.marks.clear();botany::step_cell(&mut s.u,4,2,64);
            if s.u.cells[daughter].species==Plant{break;}
        }
        assert_eq!(s.u.cells[daughter].species,Plant);
        let id=s.u.life_trial.as_ref().unwrap().positions[daughter].unwrap();
        botany::transport(&mut s.u);
        assert!(s.u.rooted_plants[daughter]);
        if mode=="dry"{s.set_with(3,3,Species::Soil,6,0);}
        s.set(4,5,Empty);
        for y in [4,3]{
            let i=s.idx(4,y);
            let c=s.u.cells[i];
            species::update_organic(c,SandApi{universe:&mut s.u,x:4,y:y as i32});
        }
        assert_eq!(s.u.cells[daughter+1].species,Empty);
        botany::transport(&mut s.u);
        assert!(matches!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((_,Outcome::Detached))));
        DATA.with(|x|{
            let seen=x.borrow_mut().take();
            if mode=="off"{assert!(seen.is_none());}
            else{
                let m=seen.unwrap();
                assert_eq!((m.known.len(),m.moved.len()),(1,1));
                assert_eq!(m.known[&id].at,daughter);
                assert_eq!(m.moved[&id].eligible,expect);
            }
        });
        println!("FOOTING_SHADOW_GUARD {} actual_stock_fall_detach",mode);
    }
}
