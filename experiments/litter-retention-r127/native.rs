use super::*;
use serde_json::json;
use std::cell::Cell as Flag;
use std::{env,fs};
thread_local!{static CANDIDATE:Flag<bool>=const{Flag::new(false)};}
pub(crate) fn candidate()->bool{CANDIDATE.with(Flag::get)}
fn mode(on:bool){CANDIDATE.with(|f|f.set(on));}

fn particle(w:u8,n:u8,t:i16,p:u8,fungal:bool)->Scenario{
    let mut s=Scenario::new(11,8);
    s.u.temperatures.fill(t);
    s.set_with(3,4,Species::Organic,crate::botany::pack(w,n),p);
    if fungal{s.set_with(3,5,Species::Fungus,30,crate::botany::pack(1,0));}
    s.u.temperatures.fill(t);
    s
}
fn run_soil(s:&mut Scenario,tick:u32) {
    s.u.simulation_ticks=tick;
    s.u.thermal_tick=tick as u8;
    crate::soil::step_rows(&mut s.u,0..s.h);
}
fn physical(w:u8,n:u8,temp:i16,prior:u8,near_fungus:bool,on:bool)->(Option<u32>,u8){
    mode(on);
    let mut s=particle(w,n,temp,prior,near_fungus);
    let q=s.idx(3,4);let inlet=s.u.ecology_stats()[25..=26].to_vec();
    for tick in (8..=12400).step_by(8){
      run_soil(&mut s,tick);
      if s.u.cells[q].species==Species::Soil {
         assert_eq!([s.u.cells[q].ra,s.u.cells[q].rb],[n,w]);
         assert_eq!(&s.u.ecology_stats()[25..=26],inlet.as_slice());
         return (Some(tick),s.u.cells[q].rb);
      }
    }
    assert_eq!(&s.u.ecology_stats()[25..=26],inlet.as_slice());
    (None,s.u.cells[q].rb)
}
fn recruitment(seed:u32,on:bool)->(Vec<u32>,usize,usize,Vec<u32>,Vec<u32>){
    use Species::*;
    mode(on);
    let mut s=Scenario::new(20,9);
    for x in 1..19 {
        s.set_with(x,5,Soil,4,2);
        s.set_with(x,6,Soil,4,2);
    }
    for x in [4,5,6,12,13,14] {
        s.set_with(x,4,Organic,crate::botany::pack(2,3),0);
    }
    s.u.temperatures.fill(18);
    s.u.seed_initial_simulation(seed);
    s.u.restore_simulation_ticks(0);
    Trial::start(&mut s.u,false);
    let budget=s.u.ecology_stats()[25..=26].to_vec();let mut half=vec![];
    for tick in (8..=12400).step_by(8) {
        run_soil(&mut s,tick);
        crate::colonization::step(&mut s.u);
        if tick==6144{half=s.u.natural_colony_arrivals();}
    }
    let u=&s.u;let q=u.ecology_stats();assert_eq!(&q[25..=26],budget.as_slice());
    let report=u.natural_colony_arrivals();
    let p=u.life_trial.as_ref().unwrap();p.audit(u);
    let fs=p.records.iter().filter(|r|r.species==Fungus && r.arrival && r.parent.is_none()).count();
    let ss=p.records.iter().filter(|r|r.species==Seed && r.arrival && r.parent.is_none()).count();
    assert_eq!((fs as u32,ss as u32),(report[3],report[2]));
    assert_eq!(p.records.len(),fs+ss);
    (report,fs,ss,budget,half)
}

#[test]
#[ignore]
fn r127_stock_native_ambient_recruitment_guard(){
   let comparison=|w,n,t,p,f|[physical(w,n,t,p,f,false),physical(w,n,t,p,f,true)];
   let retain=comparison(2,3,18,0,false);
   assert_eq!(retain,[(Some(6120),2),(Some(12264),2)]);
   let controls=[("no mineral",comparison(2,0,18,0,false)),("already ready",comparison(2,3,18,96,false)),
      ("dry",comparison(0,3,18,0,false)),("cold",comparison(2,3,0,0,false)),
      ("existing real adjacent fungus",comparison(2,3,18,0,true))];
   assert_eq!(controls[0].1,[(Some(6120),2);2]);
   assert_eq!(controls[1].1,[(Some(8),2);2]);
   assert_eq!(controls[2].1,[(None,0);2]);
   assert_eq!(controls[3].1,[(None,0);2]);
   assert_eq!(controls[4].1,[(Some(2024),2);2]);
   let mut high=0;let mut origin=[0usize;2];let mut rows=Vec::new();
   for seed in (0..16).map(|i|79183u32.wrapping_add(i*379)){
       let(a,fa,sa,wa,mid_a)=recruitment(seed,false);
       let(b,fb,sb,wb,mid_b)=recruitment(seed,true);
       assert_eq!(wa,wb);
       if fb>fa{high+=1;}
       origin[0]+=fa;origin[1]+=fb;
       rows.push(json!({"seed":seed,"arrivals":[a,b],"fungusActual":[fa,fb],
         "grassSeedActual":[sa,sb],"firstHalfStockObservation":[mid_a,mid_b],"WN":wa}));
   }
   mode(false);
   let pass=high>=3&&origin[1]>=origin[0]+5;
   let out=json!({"physical":retain,"controls":controls,"normalAges":true,
        "isolatedNativePipeline":true,"rows":rows,"actualFungusArrivals":origin,"better":high,
        "passFrozenRecruitment":pass});
   fs::write(env::var("R127_REPORT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
   assert!(pass,"paired real native arrival threshold not met");
}
