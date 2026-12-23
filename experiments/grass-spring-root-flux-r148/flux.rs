use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;

const HORIZON:u32=42*DAY;
const BOUND:[u32;5]=[91200,115200,201600,336000,HORIZON+8];
const TERMS:[&str;13]=["Wdirect","Wcontiguous","NfromSoil","WtoSteam","WfromDynamicTop4","WfromFixedTop4",
    "NfromDynamicTop4","NfromFixedTop4","WbeforeAtLeast2","WbeforeZero","WNarrowDonor1","NNarrowDonor1","solarVentsAtFixedTop"];

struct Flux{
    begin:u32,floor:usize,
    bins:[[u64;13];5],
    first:[Option<[u32;11]>;4],
    distinct_loaded:BTreeSet<(usize,usize)>,
}
impl Flux{
    fn new(begin:u32,floor:usize)->Self{
        Self{begin,floor,bins:[[0;13];5],first:[None;4],distinct_loaded:BTreeSet::new()}
    }
}
thread_local!{static FLUX:RefCell<Option<Flux>>=const{RefCell::new(None)};}

fn top_four(u:&Universe,mut i:usize)->bool{
    let h=u.height as usize;
    assert_eq!(u.cells[i].species,Species::Soil);
    for _ in 0..4 {
        if i%h==0||u.cells[i-1].species!=Species::Soil{return true;}
        i-=1;
    }
    false
}

pub(crate) fn record_flux(u:&Universe,plant:usize,source:usize,kind:usize,water:u8,n:u8){
    FLUX.with(|v| {
        let mut v=v.borrow_mut();let Some(f)=v.as_mut()else{return;};
        let dt=u.simulation_ticks-f.begin;
        let bin=BOUND.iter().position(|&cut|dt<cut).expect("predeclared native horizon");
        let trace=&mut f.bins[bin];let d=u.cells[source];
        let height=u.height as usize;
        let fixed=(f.floor..f.floor+4).contains(&(source%height));
        assert_eq!(u.cells[plant].species,Plant);
        let id=u.life_trial.as_ref().unwrap().positions[plant].expect("real sampled plant");
        trace[kind]+=1;
        if kind<=2{
            assert_eq!(d.species,Species::Soil);
            let dyn_top=top_four(u,source);
            if kind<2{
                assert!(d.rb>0&&water<botany::MAX_WATER);
                trace[4]+=u64::from(dyn_top);trace[5]+=u64::from(fixed);
                if water>=2 {trace[8]+=1;f.distinct_loaded.insert((bin,id));}
                trace[9]+=u64::from(water==0);trace[10]+=u64::from(d.rb==1);
            }else{
                assert!(d.ra>0&&n<4&&water>0);
                trace[6]+=u64::from(dyn_top);trace[7]+=u64::from(fixed);trace[11]+=u64::from(d.ra==1);
            }
        }else{
            assert_eq!(kind,3);assert_eq!(d.species,Species::Empty);assert!(water>0);
            trace[12]+=u64::from((f.floor..f.floor+4).contains(&(plant%height)));
        }
        f.first[kind].get_or_insert([u.simulation_ticks,plant as u32,id as u32,source as u32,kind as u32,
           water.into(),n.into(),d.ra.into(),d.rb.into(),d.species as u32,u.cells[plant].ra.into()]);
    });
}

fn soil_snapshot(s:&Scenario,ground:usize)->([u32;4],[u32;4],[u32;5]){
    let u=&s.u;let h=s.h;
    let mut fixed=[0;4];let mut dyn_top=[0;4];
    let mut vegetation=[0;5];
    for (i,c) in u.cells.iter().enumerate() {
        if c.species==Species::Soil{
            let y=i%h;let q=[1,u32::from(c.rb),u32::from(c.ra),u32::from(c.ra>0&&c.rb>0&&u.temperatures[i]>0)];
            if (ground..ground+4).contains(&y){for j in 0..4{fixed[j]+=q[j];}}
            if top_four(u,i){for j in 0..4{dyn_top[j]+=q[j];}}
        }else if c.species==Plant{
            let w=botany::water(c.rb);
            vegetation[0]+=1;vegetation[1]+=u32::from(w);vegetation[2]+=u32::from(w>=3);
            vegetation[3]+=u32::from(c.ra>=46);
            vegetation[4]+=1+u32::from(botany::nutrient(c.rb));
        }
    }
    (fixed,dyn_top,vegetation)
}

fn full(s:&Scenario)->String{
    let u=&s.u;
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"winds":u.winds,"burns":u.burns,
      "tick":u.simulation_ticks,"weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),
      "life":u.life_trial,"bank":u.shared_bed_checkpoint(),"grass_germ":u.grass_germination_observation(),
      "grass_birth":u.grass_seed_birth_observation(),"animal_birth":u.animal_birth_observation(),
      "animal_death":u.animal_death_observation(),"colony":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn winter(label:&str)->(Scenario,usize,BTreeSet<usize>){
    let (seed,h,y)=match label{
        "winter-a"=>(1839140121,17,9),
        "winter-b"=>(2800188191,19,11),
        _=>panic!("case"),
    };
    let mut s=Scenario::new(301,h);s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(seed);
    s.soil(0,y+1,301,h-1,4,crate::soil::INITIAL_FERTILITY);
    for x in 0..301 {s.set(x,h-1,Species::Wall);}
    for k in 0..100 {s.set_with(1+k*3,y,Plant,55,botany::pack(1,1));}
    for k in 0..10{
        let x=3+30*k;
        s.set(x,y,Species::Wood);
        s.set_with(x+6,y,Species::Organic,botany::pack(2,4),0);
        s.set(x+12,y,Species::Water);s.set(x+18,y-1,Species::Mite);
    }
    for x in [35,185]{s.set(x,y-1,Species::Predator);}
    s.u.temperatures.fill(2);
    s.u.restore_simulation_ticks(30*DAY);
    Trial::start(&mut s.u,false);
    let mut cohort=BTreeSet::new();
    for k in 0..100 {
        let i=s.idx(1+k*3,y);lifecycle::born(&mut s.u,i);
        cohort.insert(s.u.life_trial.as_ref().unwrap().positions[i].unwrap());
    }
    assert_eq!(cohort.len(),100);
    (s,y+1,cohort)
}
fn one(label:&str,rest:bool,watch:bool)->Value{
    let (mut s,ground,cohort)=winter(label);
    let start=s.u.simulation_ticks;
    MONITOR.with(|m|{assert!(m.borrow().is_none());*m.borrow_mut()=Some(Trace{active:rest,..Default::default()});});
    if watch {FLUX.with(|f|{assert!(f.borrow().is_none());*f.borrow_mut()=Some(Flux::new(start,ground));});}
    let q=s.u.ecology_stats();let wn=[q[25],q[26]];
    let mut calendar=Vec::new();
    for day in 0..=42u32{
        if day>0{s.run(DAY);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
        assert_eq!(u.simulation_ticks,start+day*DAY);
        let q=u.ecology_stats();assert_eq!(wn,[q[25],q[26]]);
        let n=u.ecology_mineral_ledger();let w=u.ecology_water_ledger();
        assert_eq!(wn,[w.iter().sum::<u32>(),n.iter().sum::<u32>()]);
        let (a,b,g)=soil_snapshot(&s,ground);
        assert_eq!([b[1],b[2],g[4]],[w[4],n[0],n[2]]);
        let living=cohort.iter().filter(|&&i|t.records[i].finish.is_none()).count();
        calendar.push(json!({"day":day,"actualWN":wn,"fullState":full(&s),"water":w,"mineral":n,
            "fixedTop4":a,"dynamicTop4":b,"plants":g,"sameLivingOriginals":living}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let end=cohort.iter().map(|&i|(i,t.records[i].finish.expect("normal end of original by 42d"))).collect::<Vec<_>>();
    let seeds=t.records.iter().filter(|r|r.species==Seed&&!r.arrival&&r.parent.is_some_and(|id|cohort.contains(&id))).count();
    let changes=MONITOR.with(|m|m.borrow_mut().take().unwrap().changes);
    let o=FLUX.with(|f|f.borrow_mut().take());
    let trace=o.map(|f|{
        let mut loaded=[0;5];
        for (bin,_) in f.distinct_loaded {loaded[bin]+=1;}
        json!({"begin":f.begin,"fixedGround":f.floor,"bins":f.bins,"nativeRealFirst":f.first,"differentLoadedPlantOwners":loaded})
    });
    json!({"case":label,"coldRest":rest,"observer":watch,"normalOriginals":cohort,"start":start,"physical":calendar,
        "normalOriginalEnds":end,"actualNewDirectSeeds":seeds,"trueColdDueDebits":changes.len(),"trace":trace})
}
#[test]
#[ignore]
fn r148_actual_spring_root_flux_and_horizons(){
    let label=std::env::var("R148_CASE").unwrap();
    let mut out=Vec::new();
    for rest in [false,true]{
        let a=one(&label,rest,false);
        let b=one(&label,rest,true);
        assert_eq!(a["physical"],b["physical"]);
        assert_eq!(a["normalOriginalEnds"],b["normalOriginalEnds"]);
        assert_eq!(a["actualNewDirectSeeds"],b["actualNewDirectSeeds"]);
        assert_eq!(a["trueColdDueDebits"],b["trueColdDueDebits"]);
        out.push(json!({"off":a,"on":b}));
    }
    std::fs::write(std::env::var("R148_REPORT").unwrap(),
        serde_json::to_vec(&json!({"case":label,"terms":TERMS,"relativeBound":BOUND,"allActualModes":out})).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r148_real_flux_observer_micro(){
    use Species::*;
    let mut a=Scenario::new(5,7);
    a.set_with(2,1,Plant,55,botany::pack(3,0));
    a.set_with(2,2,Soil,3,4);
    a.u.temperatures.fill(18);
    let id=a.idx(2,1); let src=a.idx(2,2);
    let phase=(1..701).find(|&p|botany::transpiration_window(id,p)).unwrap();
    a.u.restore_simulation_ticks((phase*8) as u32);
    Trial::start(&mut a.u,false);lifecycle::born(&mut a.u,id);
    let wn=a.u.ecology_stats()[25..27].to_vec();
    FLUX.with(|z|*z.borrow_mut()=Some(Flux::new(a.u.simulation_ticks,2)));
    botany::transport(&mut a.u);
    assert_eq!((a.u.cells[src].rb,a.u.cells[src].ra,a.u.cells[id].rb),(3,2,botany::pack(4,1)));
    botany::step_cell(&mut a.u,2,1,100);
    assert_eq!(a.count(Steam),1);
    assert_eq!(&a.u.ecology_stats()[25..27],wn.as_slice());
    a.u.life_trial.as_ref().unwrap().audit(&a.u);
    let direct=FLUX.with(|z|z.borrow_mut().take().unwrap());

    let mut b=Scenario::new(5,7);
    b.set_with(2,1,Plant,42,botany::pack(0,0));
    b.set_with(2,2,Soil,0,0);
    b.set_with(2,3,Soil,0,1);
    b.u.temperatures.fill(15);
    let (id,src)=(b.idx(2,1),b.idx(2,3));
    b.u.temperatures[src]=-4;
    Trial::start(&mut b.u,false);lifecycle::born(&mut b.u,id);
    let w=b.u.ecology_stats()[25..27].to_vec();
    FLUX.with(|z|*z.borrow_mut()=Some(Flux::new(0,2)));
    botany::transport(&mut b.u);
    assert_eq!(b.u.cells[src].rb,1);assert_eq!(b.u.cells[id].rb,0);
    b.u.temperatures[src]=15;
    botany::transport(&mut b.u);
    assert_eq!(b.u.cells[src].rb,0);assert_eq!(b.u.cells[id].rb,1);
    assert_eq!(&b.u.ecology_stats()[25..27],w.as_slice());
    let porous=FLUX.with(|z|z.borrow_mut().take().unwrap());
    let result=json!({"directAndSolar":direct.bins[0],"contiguousOnly":porous.bins[0],
        "firstDirect":direct.first,"firstContiguous":porous.first,"closed":true,"terms":TERMS});
    std::fs::write(std::env::var("R148_MICRO").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
