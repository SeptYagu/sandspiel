//! Read-only receipts at real ordinary mature terminal conversion; no transit rule.
use super::{botany,lifecycle,Outcome,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Empty,Wall,Water,Stone,Plant,Seed,Soil,Organic,Mite,Predator,Fungus,Wood};
use std::{cell::RefCell,env,fs,path::PathBuf};
use serde::Serialize;
use serde_json::{json,Value};

#[derive(Clone,Copy)]
enum Start { Founder(u32), Meadow(u32) }
include!("grass_canopy_r66_fixtures.rs");

#[derive(Serialize)]
struct Exit { depth:usize, at:usize, host:usize, same_plant:bool, rooted_flag:bool, bed:u8, water:u8, mineral:u8, heat:i16 }
#[derive(Serialize)]
pub(crate) struct Receipt {
    tick:u32, top:usize, parent:usize, seed:Option<usize>, original_family:bool,
    start_seed:Option<usize>, head_ready_side:bool, clear_plant_prefix:usize,
    recorded_crop:[u8;3], sides:Vec<Exit>
}
struct Scout { origin:u32, founders:bool, events:Vec<Receipt> }
thread_local! { static WATCH:RefCell<Option<Scout>>=RefCell::new(None); }
fn start(origin:u32,founders:bool,on:bool){
    WATCH.with(|s|*s.borrow_mut()=on.then_some(Scout{origin,founders,events:Vec::new()}));
}
fn take()->Option<Scout>{WATCH.with(|s|s.borrow_mut().take())}

fn sides(i:usize,h:usize,w:usize)->[Option<usize>;2] {
    let x=i/h;
    [x.checked_sub(1).map(|_|i-h), (x+1<w).then(||i+h)]
}

pub(crate) fn before_head(u:&Universe,i:usize,e:u8,a:u8,n:u8)->Option<Receipt>{
    let (origin,founders)=WATCH.with(|s|s.borrow().as_ref().map(|v|(v.origin,v.founders)))?;
    let t=u.life_trial.as_ref().expect("stock native identity required");
    let parent=t.positions[i].expect("ordinary live terminal parent");
    let p=&t.records[parent];
    assert_eq!(p.species,Plant);assert!(p.finish.is_none());
    let start_seed=p.parent.filter(|&g|{
        let r=&t.records[g];
        r.species==Seed && r.parent.is_none() && !r.arrival && r.birth==origin
          && r.finish==Some((p.birth,Outcome::Germinated))
    });
    let original_family=if founders {p.parent.is_none()&&!p.arrival&&p.birth==origin} else {start_seed.is_some()&&!p.arrival};
    let (h,w)=(u.height as usize,u.width as usize);
    let stem_y=i%h;
    let head_ready_side=sides(i,h,w).iter().copied().flatten().any(|j|botany::r66_empty_ready(u,j));
    let mut out=Receipt{tick:u.simulation_ticks(),top:i,parent,seed:None,original_family,start_seed,head_ready_side,
        clear_plant_prefix:0,recorded_crop:[e.min(30),a,n],sides:Vec::new()};
    let mut own=true;
    for depth in 1..=4 {
        if stem_y+depth+1>=h {break;}
        let j=i+depth;
        if !botany::r66_live_passage(u,j) {break;}
        out.clear_plant_prefix=depth;
        own &= t.positions[j]==Some(parent);
        if depth<2 {continue;}
        for at in sides(j,h,w).iter().copied().flatten(){
            if !botany::r66_empty_ready(u,at){continue;}
            let bed=u.cells[at+1];
            let (water,mineral)=match bed.species{
                Soil=>(bed.rb,bed.ra),
                Organic=>(botany::water(bed.ra),botany::nutrient(bed.ra)),
                _=>unreachable!("strict existing ready ground"),
            };
            out.sides.push(Exit{depth,at,host:j,same_plant:own,rooted_flag:u.rooted_plants.get(j).copied().unwrap_or(false),
              bed:bed.species as u8,water,mineral,heat:u.temperatures[at+1]});
        }
    }
    Some(out)
}

pub(crate) fn after_head(u:&Universe,row:Option<Receipt>){
    let Some(mut row)=row else{return;};
    let t=u.life_trial.as_ref().unwrap();
    let id=t.positions[row.top].expect("ordinary visible native birth");
    let s=&t.records[id];let c=u.cells[row.top];
    assert_eq!((s.species,s.parent,s.birth,c.species),(Seed,Some(row.parent),row.tick,Seed));
    assert_eq!(u.birth[row.top],lifecycle::stamp(row.tick));
    assert_eq!([c.ra,botany::water(c.rb),botany::nutrient(c.rb)],row.recorded_crop);
    row.seed=Some(id);
    WATCH.with(|w|w.borrow_mut().as_mut().unwrap().events.push(row));
}

#[test]
fn grass_r66_canopy_micro(){
    for mode in ["real_lower_exit","dry_lower_exit","hard_lower_exit","immediate_old_exit"] {
        let mut s=Scenario::new(8,9);let head=s.idx(3,2);let mid=s.idx(3,3);let low=s.idx(3,4);
        s.set_with(3,2,Plant,86,botany::pack(2,2));
        s.set_with(3,5,Soil,6,5);s.set(3,6,Wall);
        s.set_with(2,5,if mode=="hard_lower_exit"{Stone}else{Soil},5,if mode=="dry_lower_exit"{0}else{4});
        s.set(4,5,Stone);
        if mode=="immediate_old_exit"{s.set_with(4,3,Soil,5,4);}
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,head);
        super::grow(&mut s.u,head,mid,Plant,false);s.set_with(3,3,Plant,60,botany::pack(1,1));s.u.birth[mid]=s.u.birth[head];
        super::grow(&mut s.u,head,low,Plant,false);s.set_with(3,4,Plant,55,botany::pack(1,1));s.u.birth[low]=s.u.birth[head];
        s.u.restore_simulation_ticks(10440);
        botany::transport(&mut s.u);
        assert!(s.u.rooted_plants[low]);
        let ledger=s.u.ecology_stats();
        let rng=s.u.simulation_random_state();
        start(0,true,true);
        botany::step_cell(&mut s.u,3,2,100);
        let watch=take().unwrap();
        assert_eq!(watch.events.len(),1);
        let v=&watch.events[0];
        assert!(v.original_family&&v.seed.is_some());
        assert_eq!((s.u.cells[head].species,s.u.cells[mid].species,s.u.cells[low].species),(Seed,Plant,Plant));
        assert_eq!(s.count(Seed),1);
        assert_eq!(&ledger[25..27],&s.u.ecology_stats()[25..27]);
        assert_eq!(rng,s.u.simulation_random_state());
        assert_eq!(v.head_ready_side,mode=="immediate_old_exit");
        assert_eq!(v.clear_plant_prefix,2);
        assert_eq!(v.sides.len(),usize::from(matches!(mode,"real_lower_exit"|"immediate_old_exit")));
        if let Some(k)=v.sides.first(){assert!(k.depth==2&&k.same_plant&&k.rooted_flag&&k.water>0&&k.mineral>0);}
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        println!("R66_MICRO {}",json!({"case":mode,"true_stock_seed":1,"hypothetical_lower_exits":v.sides.len(),
           "head_side_ready":v.head_ready_side,"wn_exact":true,"rng_exact":true,"no_treatment":true}));
    }
}

fn state(s:&Scenario,filename:PathBuf){
    let mut out=Vec::<u8>::with_capacity(8*s.w*s.h);
    for c in &s.u.cells{out.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);}
    for &v in &s.u.temperatures{out.extend_from_slice(&v.to_le_bytes());}
    for &v in &s.u.birth{out.extend_from_slice(&v.to_le_bytes());}
    out.extend(serde_json::to_vec(&json!({"clock":s.u.simulation_ticks(),"rng":s.u.simulation_random_state(),
         "weather":s.u.weather_checkpoint(),"bank":s.u.shared_bed_checkpoint(),"stats":s.u.ecology_stats(),
         "model_water":s.u.ecology_water_ledger(),"life":s.u.life_trial.as_ref().unwrap(),
         "grass":s.u.grass_germination_observation(),"grass_births": s.u.grass_seed_birth_observation(),
         "animal_births":s.u.animal_birth_observation(),"animal_deaths":s.u.animal_death_observation()})).unwrap());
    fs::write(filename,out).unwrap();
}

#[test]
#[ignore]
fn grass_r66_canopy_scout(){
    let label=env::var("FATE_CASE").unwrap();
    let arm=env::var("SCOUT_ARM").unwrap();
    assert!(matches!(arm.as_str(),"off"|"on"));
    println!("R66_HEADER {} {}",label,arm);
    let (mut s,beg)=if label.starts_with("f0-") {
        controlled(label[3..].parse::<u32>().unwrap())
    }else{
        let size=label[1..4].parse::<usize>().unwrap();
        meadow(PathBuf::from(env::var("FATE_FIXTURE").unwrap()),size)
    };
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_generous_ecology&&s.u.test_root_contiguous_reach);
    let day0=s.u.simulation_ticks;
    assert_eq!(match beg {Start::Founder(k)|Start::Meadow(k)=>k},day0);
    start(day0,matches!(beg,Start::Founder(_)),arm=="on");
    let dir=PathBuf::from(env::var("SCOUT_STATE_DIR").unwrap());
    fs::create_dir_all(&dir).unwrap();
    let opening=s.u.ecology_stats();
    let days=14;
    for day in 0..=days{
        if day>0{for _ in 0..DAY_TICKS{s.u.tick();}}
        assert_eq!(s.u.simulation_ticks,day0+day*DAY_TICKS);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let current=s.u.ecology_stats();
        assert_eq!(&current[25..=26],&opening[25..=26]);
        assert_eq!(s.u.ecology_water_ledger().iter().sum::<u32>(),current[25]);
        state(&s,dir.join(format!("day-{day:02}.raw")));
        println!("R66_DAY {}",json!([day,s.u.simulation_ticks,current[25],current[26],current[Plant as usize],current[Seed as usize]]));
    }
    let initial = match beg {Start::Founder(_)=>100,Start::Meadow(_)=>0};
    let receipts=take();
    assert_eq!(receipts.is_some(),arm=="on");
    println!("R66_SCOUT {}",json!({"label":label,"arm":arm,"day0":day0,"days":days,"initial_founders":initial,
      "events":receipts.map(|r|r.events)}));
}
