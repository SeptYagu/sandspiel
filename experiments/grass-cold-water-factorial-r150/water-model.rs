use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;

#[derive(Default)]
struct Gate{enabled:bool,actual:Vec<(usize,usize,usize,u8,u8,i16,bool)>}
thread_local!{static VALVE:RefCell<Option<Gate>>=const{RefCell::new(None)};}

pub(crate) fn hold_last(u:&Universe,plant:usize,soil:usize,stored:u8)->bool{
    let c=u.cells[soil];
    if stored<2||c.species!=Species::Soil||c.rb!=1
        ||!(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[plant]){return false;}
    let mut top=soil;let h=u.height as usize;let mut depth=1;
    while depth<=4&&top%h>0&&u.cells[top-1].species==Species::Soil{top-=1;depth+=1;}
    if depth>4{return false;}
    VALVE.with(|s|{
        let mut s=s.borrow_mut();let Some(g)=s.as_mut()else{return false;};
        let id=u.life_trial.as_ref().unwrap().positions[plant].expect("real living grass");
        g.actual.push((id,plant,soil,stored,c.rb,u.temperatures[plant],g.enabled));g.enabled
    })
}
fn digest(s:&Scenario)->Value{
    let u=&s.u;
    json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
        "random":u.simulation_random_state(),"bank":u.shared_bed_checkpoint(),"weather":u.weather_checkpoint(),
        "living":u.life_trial,"actualGerms":u.grass_germination_observation()})
}
fn board(kind:&str,rng:u32)->(Scenario,usize,usize,Option<usize>){
    use Species::*;
    let mut s=Scenario::new(9,10);s.u.seed_initial_simulation(rng);
    let (py,above_w,soil_w,temp)=match kind{
        "wet-seed-bed"=>(4,2,1,18),
        "first-drink"=>(4,0,1,18),
        "second-drink"=>(4,1,1,18),
        "donor-has-spare"=>(4,2,2,18),
        "cold-shoot"=>(4,2,1,2),
        "deep-donor"=>(5,2,1,18),
        _=>panic!("scope"),
    };
    s.set_with(3,py,Plant,55,botany::pack(above_w,4));
    s.set_with(3,py+1,Soil,0,0);
    s.set_with(4,py,Soil,2,soil_w);
    for x in 0..9 {s.set(x,9,Wall);}
    if kind=="deep-donor"{for y in 1..=4{s.set_with(4,y,Soil,0,0);}}
    let j=(kind=="wet-seed-bed").then(||{
        s.set_with(4,3,Seed,30,botany::pack(1,0));
        s.idx(4,3)
    });
    s.u.temperatures.fill(18);let p=s.idx(3,py);let soil=s.idx(4,py);
    s.u.temperatures[p]=temp;
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,p);
    if let Some(j)=j{lifecycle::born(&mut s.u,j);}
    (s,p,soil,j)
}
fn run(kind:&str,rng:u32,enabled:bool)->(Value,Value,Value){
    let(s,p,soil,seed)=board(kind,rng);
    let mut s=s;
    let original=s.u.life_trial.as_ref().unwrap().positions[p].unwrap();
    let opening=digest(&s);let q=s.u.ecology_stats();let wn=[q[25],q[26]];
    let start=[botany::water(s.u.cells[p].rb),s.u.cells[soil].rb,s.u.cells[soil].ra];
    VALVE.with(|r|{assert!(r.borrow().is_none());*r.borrow_mut()=Some(Gate{enabled,..Default::default()});});
    botany::transport(&mut s.u);
    let after=[botany::water(s.u.cells[p].rb),s.u.cells[soil].rb,s.u.cells[soil].ra];
    let post_transport=digest(&s);
    let q=s.u.ecology_stats();assert_eq!([q[25],q[26]],wn);
    let mut actual=None;
    if let Some(j)=seed{
        let seed_id=s.u.life_trial.as_ref().unwrap().positions[j].unwrap();
        for attempt in 1..=64u32 {
            botany::step_cell(&mut s.u,4,3,100);
            if s.u.cells[j].species==Plant{
                let found=s.u.life_trial.as_ref().unwrap();
                let kid=found.positions[j].unwrap();
                assert!(kid>seed_id&&kid!=original&&found.records[kid].parent==Some(seed_id));
                let end=found.records[seed_id].finish.unwrap();
                assert_eq!(end.1,Outcome::Germinated);
                assert_eq!(s.u.cells[j].ra,55);
                assert_eq!((s.u.cells[soil].rb,s.u.cells[soil].ra),(0,1));
                actual=Some((seed_id,kid,original,j,attempt,s.u.birth[j],end));
                break;
            }
        }
    }
    let q=s.u.ecology_stats();assert_eq!([q[25],q[26]],wn);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    let events=VALVE.with(|r|r.borrow_mut().take().unwrap().actual);
    (json!({"case":kind,"rng":rng,"enabled":enabled,"initialWN":wn,"soil":soil,"grass":p,
       "loadWaterSoilWSoilNBefore":start,"loadWaterSoilWSoilNAfterTransport":after,"exactNativeEvent":events,
       "actualNewPlant":actual,"seedRetained":seed.is_some_and(|j|s.u.cells[j].species==Seed)}),opening,
       if seed.is_some(){post_transport}else{digest(&s)})
}

#[test]
#[ignore]
fn r149_real_last_bed_water_and_paid_seed(){
    let mut cases=Vec::new();
    for (kind,seed) in [("wet-seed-bed",164781223u32),("wet-seed-bed",1347071190),
        ("first-drink",614),("second-drink",16419),("donor-has-spare",2281),
        ("cold-shoot",369651),("deep-donor",938120)]{
        let (a,x,m)=run(kind,seed,false);
        let (b,y,n)=run(kind,seed,true);
        assert_eq!(x,y);
        if kind!="wet-seed-bed"{assert_eq!(m,n);}else{assert_ne!(m,n);}
        cases.push(json!({"stock":a,"test":b,"sameNativeStart":true,"sameAfterTransport":m==n}));
    }
    std::fs::write(std::env::var("R149_GUARD").unwrap(),
      serde_json::to_vec(&json!({"physicalCases":cases,"experimentalOnly":true})).unwrap()).unwrap();
}
