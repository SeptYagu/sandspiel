//! Only authentic physical movement is a receipt; no direct grain births.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe,weather};
use self::Species::{Empty,Plant,Seed,Soil,TreeSeed,Wall};
use std::{cell::RefCell,collections::BTreeMap};
use serde_json::json;

#[derive(Default)]
struct Audit {
    enable:bool, t0:u32, probes:u64, strong:u64, moves:u64, untracked:u64, meals:[u64;6],
    tracks:BTreeMap<usize,Route>,
}
struct Route { count:u64, tick0:u32, tick1:u32, from:usize, to:usize, wx:i16 }
pub struct First {
    id:Option<usize>, cell:Cell, temperature:i16, birth:u16, tick:u32, wind:i16,
}
thread_local! {static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub fn configure(enable:bool,t0:u32){
    A.with(|s|*s.borrow_mut()=Audit{enable,t0,..Default::default()});
}
pub fn enabled()->bool {A.with(|s|s.borrow().enable)}
pub fn weather_probe(wx:i16){
    A.with(|s|{let mut a=s.borrow_mut();assert!(a.enable);a.probes+=1;a.strong+=(wx.abs()>35)as u64;});
}
pub fn before_move(u:&Universe,from:usize,to:usize,wind:i16)->First{
    let h=u.height as usize;
    assert_eq!(to%h,from%h+1);
    assert_eq!(to as i64/h as i64-from as i64/h as i64,wind.signum()as i64);
    assert_eq!((u.cells[from].species,u.cells[to].species),(Seed,Empty));
    let id=u.life_trial.as_ref().and_then(|t|t.positions[from]);
    First{id,cell:u.cells[from],temperature:u.temperatures[from],birth:u.birth[from],tick:u.simulation_ticks,wind}
}
pub fn after_move(u:&Universe,from:usize,to:usize,b:First){
    let after=u.cells[to];
    assert_eq!((after.species,after.ra,after.rb,u.temperatures[to],u.birth[to]),
        (Seed,b.cell.ra,b.cell.rb,b.temperature,b.birth));
    assert_eq!(u.cells[from].species,Empty);
    assert_eq!(u.simulation_ticks,b.tick);
    assert!(u.marks.skip(to,after.clock,u.generation));
    if let Some(t)=u.life_trial.as_ref() {
        assert_eq!(t.positions[to],b.id);
        assert_eq!(t.positions[from],None);
    }
    A.with(|s|{
        let mut a=s.borrow_mut();assert!(a.enable&&b.tick>=a.t0);
        a.moves+=1;
        if let Some(id)=b.id{
            let r=a.tracks.entry(id).or_insert(Route{count:0,tick0:b.tick,tick1:b.tick,from,to,wx:b.wind});
            assert!(r.count==0||r.tick1<b.tick,"real seed is not allowed a second drift in one particle pass");
            r.count+=1;r.tick1=b.tick;
        }else{a.untracked+=1;}
    });
}
pub fn bite(s:Species) {
    use self::Species::{Fungus,TreeLeaf};
    let k=match s {Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    A.with(|r|r.borrow_mut().meals[k]+=1);
}
pub fn meal_types()->[u64;6] {A.with(|r|r.borrow().meals)}
pub fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().expect("actual real lineage recorder required");
    A.with(|s|{
        let a=s.borrow();
        println!("GRASS_WIND_TOTAL {}",json!({"on":a.enable,"t0":a.t0,"end":u.simulation_ticks,
            "probes":a.probes,"strong":a.strong,"moves":a.moves,"untracked":a.untracked,"seed_ids":a.tracks.len()}));
        for (&id,r) in &a.tracks{
            let p=&t.records[id];assert_eq!(p.species,Seed);
            println!("GRASS_WIND_SEED {}",json!({"id":id,"birth":p.birth,"parent":p.parent,
                "arrival":p.arrival,"end":p.finish,"count":r.count,"first":r.tick0,"last":r.tick1,
                "from":r.from,"to":r.to,"wx":r.wx}));
        }
    });
}

#[derive(Clone,Copy)]
struct Micro { bias:i8, obstruction:u8, tree:bool, bank:bool, canopy:bool}
const STANDARD:Micro=Micro{bias:1,obstruction:0,tree:false,bank:false,canopy:false};
const X:usize=24;
const Y:usize=6;
const H:usize=21;
fn terrain(c:Micro,on:bool)->(i16,bool,bool,u64,u32){
    let mut s=Scenario::new(48,H);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(20170192);
    s.u.restore_simulation_ticks(DAY_TICKS+1);
    for x in 0..48{
        s.set_with(x,17,Soil,4,3);s.set(x,18,Wall);
        let i=s.idx(x,17);
        s.u.temperatures[i]=20+16*i16::from(c.bias)*if x<16{-1}else if x>=32{1}else{0};
    }
    let g=if c.tree{TreeSeed}else{Seed};
    s.set_with(X,Y,g,30,botany::pack(1,2));
    let ix=s.idx(X,Y);s.u.temperatures[ix]=23;
    let lateral=if c.bias<0{X-1}else{X+1};
    if c.obstruction==1{s.set(lateral,Y,Wall);}
    if c.obstruction==2{s.set(lateral,Y+1,Wall);}
    if c.obstruction==3{s.set(X,Y-1,Wall);}
    if c.canopy{s.set_with(X,Y+1,Plant,55,botany::pack(2,2));s.set_with(X,Y+2,Soil,4,3);s.set(X,Y+3,Wall);}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,ix);
    if c.bank{
        let slot=s.idx(lateral,Y+1) as u32;
        assert!(s.u.restore_shared_bed_checkpoint(vec![slot,u32::from_le_bytes([Seed as u8,23,0x21,0]),65536+21]));
    }
    // Create the weather field by applying the actual normal surface
    // thermodynamics several times. No direct wind-grid mutation anywhere.
    for _ in 0..4{weather::step(&mut s.u);}
    let wx=s.u.climate.wind_at(X,Y).0;
    let start=s.u.simulation_ticks;
    let e0=s.u.ecology_stats();
    let bank=s.u.shared_bed_checkpoint();
    let actual_id=s.u.life_trial.as_ref().unwrap().positions[ix];
    assert!(actual_id.is_some());
    configure(on,start);
    s.u.tick();
    let receipt=A.with(|r|r.borrow().moves);
    let e=s.u.ecology_stats();
    assert_eq!(&e[25..=26],&e0[25..=26]);
    let right=s.idx(lateral,Y+1);let down=s.idx(X,Y+1);
    if receipt>0{assert_eq!(s.u.life_trial.as_ref().unwrap().positions[right],actual_id);}
    if c.bank{assert_eq!(s.u.shared_bed_checkpoint(),bank);}
    if c.canopy{
        let hosted=s.u.shared_bed_checkpoint();
        assert_eq!((s.u.cells[ix].species,s.u.cells[down].species,hosted.len()),(Empty,Plant,3));
        assert_eq!(hosted[0] as usize,down);
    }
    (wx,s.u.cells[right].species==g,s.u.cells[down].species==g,receipt,s.u.simulation_ticks)
}
#[test]
fn grass_airborne_wind_0415_guard(){
    for bias in [1,-1]{
        let c=Micro{bias,..STANDARD};
        let s=terrain(c,false);let t=terrain(c,true);
        assert!(t.0.abs()>35 && t.0.signum()==i16::from(bias));
        assert_eq!(s.0,t.0);
        assert_eq!((s.1,s.2,s.3,t.1,t.2,t.3),(false,true,0,true,false,1));
    }
    for c in [Micro{bias:0,..STANDARD},Micro{obstruction:1,..STANDARD},Micro{obstruction:2,..STANDARD},
        Micro{obstruction:3,..STANDARD},Micro{tree:true,..STANDARD},Micro{bank:true,..STANDARD},
        Micro{canopy:true,..STANDARD}]{
        assert_eq!(terrain(c,true),terrain(c,false));
    }
    println!("GRASS_WIND_GUARD {}",json!({"positive":2,"negatives":7,"actual_native_weather":true,
      "same_true_seed":true,"same_birth_heat_wn":true,"exact_one_down_step":true,"no_duplicate_or_bank_collision":true}));
}
