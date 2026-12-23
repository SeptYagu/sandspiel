use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::{BTreeSet,VecDeque};
const DAY:u32=crate::climate::DAY_TICKS;
const START:u32=30*DAY;
const YOUNG:u32=DAY/2;
#[derive(Default)]
struct Trace{active:bool,changes:Vec<(u32,usize,usize,i16,u8,u8,u8,u8,bool)>}
thread_local!{static MONITOR:RefCell<Option<Trace>>=const { RefCell::new(None) };}

// Take precisely the first already scheduled Young debit in each equal
// adult-length bin. Never charge a new phase or bypass the original gate.
pub(crate) fn cold_young_cost(u:&Universe,i:usize,c:Cell,t:i16,stage:&lifecycle::Stage,phase:usize,stock:u8)->u8 {
    if stock!=1||!matches!(stage,lifecycle::Stage::Young)||!( -12..botany::TEMP_MIN).contains(&t)||c.ra==0
        ||botany::water(c.rb)==0||i%(u.height as usize)+1>=u.height as usize{return stock;}
    if u.cells[i+1].species!=Species::Soil||u.cells[i+1].rb==0{return stock;}
    // 1200 ecology phases per day, four equal adult basal intervals.
    let bin=crate::climate::DAY_TICKS as usize/8/4;
    if phase%bin<32{return stock;}
    MONITOR.with(|m|{
        let mut m=m.borrow_mut();let Some(m)=m.as_mut()else{return stock;};
        let id=u.life_trial.as_ref().unwrap().positions[i].expect("existing living owner");
        m.changes.push((u.simulation_ticks,id,i,t,c.ra,botany::water(c.rb),u.cells[i+1].rb,stock,m.active));
        if m.active{0}else{stock}
    })
}
fn direct_food(s:&Scenario)->BTreeSet<usize>{
    let u=&s.u;let tags=u.life_trial.as_ref().unwrap();let mut todo=VecDeque::new();
    let mut marked=vec![false;u.cells.len()];
    let h=s.h;let len=u.cells.len();
    let face=|i:usize|[if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
        if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}];
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&i%h+1<h&&u.cells[i+1].species==Species::Soil{
            marked[i]=true;todo.push_back(i);
        }
    }
    let mut seen=BTreeSet::new();
    while let Some(i)=todo.pop_front(){
        let id=tags.positions[i].expect("actual living grass");
        if u.cells[i].ra>=46&&face(i).iter().flatten().any(|&p|u.cells[p].species==Species::Empty){seen.insert(id);}
        for j in face(i).iter().flatten().copied(){
            if !marked[j]&&u.cells[j].species==Plant&&tags.positions[j]==Some(id){marked[j]=true;todo.push_back(j);}
        }
    }seen
}
fn board(n:usize,h:usize,y:usize,seed:u32,temp:i16,water:u8,start:u32,older:bool)->(Scenario,Vec<usize>){
    let mut s=Scenario::new(n,h);
    s.u.seed_initial_simulation(seed);
    s.u.test_shared_bed=true;
    s.soil(0,y+1,n,h-1,water,crate::soil::INITIAL_FERTILITY);
    for x in 0..n {s.set(x,h-1,Species::Wall);}
    let mut focal=Vec::new();
    for x in (1..n-1).step_by(4){
        s.set_with(x,y,Plant,55,botany::pack(u8::from(water>0),1));
        focal.push(s.idx(x,y));
    }
    s.u.temperatures.fill(temp);s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u,false);
    for &i in &focal {
        lifecycle::born(&mut s.u,i);
        if older {s.u.birth[i]=lifecycle::stamp(start-DAY);}
    }
    assert_eq!(s.count(Plant),focal.len());
    (s,focal)
}
fn state(s:&Scenario)->String{
    let u=&s.u;
    let cells=u.cells.iter().map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>();
    let v=json!({"cells":cells,"temps":u.temperatures,"birth":u.birth,"ticks":u.simulation_ticks,
        "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "truth":u.life_trial,"actual_seed":u.grass_seed_birth_observation(),"germs":u.grass_germination_observation(),
        "colony":u.natural_colony_arrivals(),"count":u.ecology_stats()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn scenario(label:&str,active:bool)->Value{
    let (s,focal,start,duration)=match label {
        "winter-one"=>{let (s,v)=board(37,17,9,194610217,2,4,START,false);(s,v,START,16*DAY)},
        "winter-two"=>{let (s,v)=board(43,20,12,140620147,2,4,START,false);(s,v,START,16*DAY)},
        "warm-young"=>{let (s,v)=board(21,17,9,301017,19,4,0,false);(s,v,0,YOUNG)},
        "cold-dry"=>{let (s,v)=board(21,17,9,301117,2,0,START,false);(s,v,START,YOUNG)},
        "cold-established"=>{let (s,v)=board(21,17,9,301217,2,4,START,true);(s,v,START,YOUNG)},
        "extreme-cold"=>{let (s,v)=board(21,17,9,301317,-60,4,START,false);(s,v,START,8)},
        _=>panic!("unknown case"),
    };
    let mut s=s;
    let orig_stamps=focal.iter().map(|&i|s.u.birth[i]).collect::<Vec<_>>();
    let owners=focal.iter().map(|&i|s.u.life_trial.as_ref().unwrap().positions[i].unwrap()).collect::<BTreeSet<_>>();
    let wn=s.u.ecology_stats()[25..27].to_vec();let opening=state(&s);
    MONITOR.with(|m|{assert!(m.borrow().is_none());*m.borrow_mut()=Some(Trace{active,..Default::default()});});
    let mut receipts=Vec::new();let mut spring_edible=BTreeSet::new();
    let mut first_food=Vec::new();
    for k in 1..=duration.min(1200)/8{
        s.run(8);
        if k%150==0||k==duration/8 {
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            assert_eq!(&s.u.ecology_stats()[25..27],wn.as_slice());
            receipts.push([s.u.simulation_ticks,wn[0],wn[1]]);
        }
    }
    if duration>=1200{assert_eq!(s.u.simulation_ticks,start+1200);}
    let mut dt=s.u.simulation_ticks-start;
    while dt<duration{
        let q=(duration-dt).min(1200);
        s.run(q);dt+=q;
        let u=&s.u;assert_eq!(u.simulation_ticks,start+dt);
        u.life_trial.as_ref().unwrap().audit(u);
        assert_eq!(&u.ecology_stats()[25..27],wn.as_slice());
        receipts.push([u.simulation_ticks,wn[0],wn[1]]);
        if start==START&&dt>=10*DAY+1200{
            for id in direct_food(&s).intersection(&owners).copied(){
                if spring_edible.insert(id){first_food.push([id as u32,u.simulation_ticks]);}
            }
        }
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let ending=owners.iter().map(|&i|(i,t.records[i].birth,t.records[i].finish)).collect::<Vec<_>>();
    let seeds=t.records.iter().enumerate().filter_map(|(id,r)|{
        let p=r.parent?;
        (r.species==Seed&&!r.arrival&&owners.contains(&p)).then_some((id,p,r.birth,r.finish))
    }).collect::<Vec<_>>();
    let trace=MONITOR.with(|m|m.borrow_mut().take().unwrap().changes);
    json!({"label":label,"enabled":active,"opening":opening,"end":state(&s),"start":start,"duration":duration,
      "origStamps":orig_stamps,"normalOriginals":owners,"wholeWN":wn,"checkpoints":receipts,
      "focalColdDebits":trace,"firstOriginalRootedEdibleSpring":first_food,"originalEndpoints":ending,"trueDirectSeeds":seeds})
}

#[test]
#[ignore]
fn r146_true_young_cold_dormancy_and_recovery(){
    let mut rows=Vec::new();
    for label in ["winter-one","winter-two","warm-young","cold-dry","cold-established","extreme-cold"]{
        let a=scenario(label,false);let b=scenario(label,true);
        let p=json!({"stock":a,"candidate":b});
        // Emit each native row independently, even if a later case fails.
        eprintln!("R146_CASE {} {} {}",label,p["stock"]["focalColdDebits"].as_array().unwrap().len(),
            p["candidate"]["focalColdDebits"].as_array().unwrap().len());
        rows.push(p);
    }
    std::fs::write(std::env::var("R146_RESULT").unwrap(),
        serde_json::to_vec(&json!({"experimentalOnly":true,"pairs":rows})).unwrap()).unwrap();
}
