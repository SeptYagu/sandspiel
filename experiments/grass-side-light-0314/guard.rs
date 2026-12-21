//! Test-only read observer and small same-input physical guard.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Species,Universe,climate};
use self::Species::{Plant,Soil,Steam,Wall};
use std::{cell::RefCell,collections::BTreeMap};
use serde_json::json;

#[derive(Default)]
struct SideTrack {
    on:bool, t0:u32, probes:u64, probe_cells_upper:u64, events:u64, gain:u64, vents:u64,
    closed:u64, untracked:u64, meals:[u64;6],
    // Keyed by the same independent physical plant owner, never by position or stamp.
    owners:BTreeMap<usize,[u64;5]>,
}
thread_local! {static TRACK:RefCell<SideTrack>=RefCell::new(SideTrack::default());}
pub fn configure(enable:bool,t0:u32) {
    TRACK.with(|r|*r.borrow_mut()=SideTrack{on:enable,t0,..Default::default()});
}
pub fn enabled()->bool {TRACK.with(|r|r.borrow().on)}
pub fn trace_probe(y:usize) {
    TRACK.with(|r|{let mut t=r.borrow_mut();assert!(t.on);t.probes+=1;t.probe_cells_upper+=y as u64;});
}
pub fn trace_gain(u:&Universe,i:usize,before:(u8,u8),after:(u8,u8),vent:Option<usize>){
    let (e,w)=before;let (ee,ww)=after;
    if let Some(j)=vent {
        assert_eq!((ee-e,w-ww,u.cells[j].species,u.cells[j].rb),(24,1,Steam,climate::HUMID_VAPOR));
    }else{
        assert_eq!(w,ww);
        assert!(ee>=e&&ee-e<=8);
    }
    if ee==e {return;}
    let owner=u.life_trial.as_ref().and_then(|t|t.positions[i]);
    let delta=u64::from(ee-e);let paid=vent.is_some() as u64;
    TRACK.with(|r|{
        let mut t=r.borrow_mut();assert!(t.on&&u.simulation_ticks>=t.t0);t.events+=1;t.gain+=delta;
        t.vents+=paid;t.closed+=1-paid;
        if let Some(k)=owner{let at=u.simulation_ticks as u64;let q=t.owners.entry(k).or_insert([0,0,0,at,at]);q[0]+=1;q[1]+=delta;q[2]+=paid;q[4]=at;}
        else{t.untracked+=1;}
    });
}
pub fn bite(s:Species) {
    use self::Species::{Seed,Fungus,TreeLeaf,TreeSeed};
    let k=match s {Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    TRACK.with(|r|r.borrow_mut().meals[k]+=1);
}
pub fn meal_types()->[u64;6] {TRACK.with(|r|r.borrow().meals)}
pub fn print_receipt(u:&Universe) {
    let tr=u.life_trial.as_ref().unwrap();
    TRACK.with(|slot|{
        let t=slot.borrow();
        println!("GRASS_SIDE_LIGHT_TOTAL {}",json!({"on":t.on,"t0":t.t0,"end":u.simulation_ticks,
          "probes":t.probes,"probe_cells_upper":t.probe_cells_upper,"events":t.events,"gain":t.gain,
          "paid_vents":t.vents,"closed_exchange":t.closed,"untracked":t.untracked,"owners":t.owners.len()}));
        for (&id,values) in &t.owners {
            let p=&tr.records[id];assert_eq!(p.species,Plant);
            let seed=p.parent.and_then(|i|tr.records.get(i).filter(|o|o.species==Species::Seed&&!o.arrival)
                .map(|o|(i,o.parent,o.birth)));
            println!("GRASS_SIDE_LIGHT_OWNER {}",json!({"owner":id,"born":p.birth,"arrival":p.arrival,
                "seed":seed,"end":p.finish,"values":values}));
        }
    });
}
#[derive(Clone,Copy)]
struct Site{water:bool,root:bool,side_open:bool,side_roof:bool,head_roof:bool,old:bool,cold:bool}
const STANDARD:Site=Site{water:true,root:true,side_open:true,side_roof:false,head_roof:true,old:false,cold:false};
const X:usize=2;
const Y:usize=3;
const H:usize=8;

fn daylight_slot(want_vent:bool,from_day:u32)->u32 {
    (from_day*DAY_TICKS..(from_day+4)*DAY_TICKS).step_by(8)
        .find(|&t|climate::daylight(t)>=63&&botany::transpiration_window(X*H+Y,(t/8)as usize)==want_vent)
        .expect("ordinary vent cadence reachable in real daylight")
}

fn step_case(cfg:Site,tick:u32,on:bool)->(u8,u8,u32,u64,u64){
    let mut s=Scenario::new(5,H);
    s.u.restore_simulation_ticks(tick);
    s.u.seed_initial_simulation(19017);
    s.set_with(X,Y,Plant,24,botany::pack(u8::from(cfg.water),0));
    if cfg.root{s.set_with(X,Y+1,Soil,0,u8::from(cfg.water));}
    s.set(X-1,Y,Wall);
    if cfg.head_roof{s.set(X,Y-1,Wall);}
    if !cfg.side_open{s.set(X+1,Y,Wall);}
    if cfg.side_roof{s.set(X+1,Y-1,Wall);}
    let i=s.idx(X,Y);
    if cfg.cold{s.u.temperatures[i]=0;}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    if cfg.old {s.u.birth[i]=lifecycle::stamp(tick-29*DAY_TICKS);}
    configure(on,tick);
    botany::transport(&mut s.u);
    let resources=s.u.ecology_stats();
    let rng=s.u.simulation_random_state();
    let actual_direct=climate::light_at(&s.u,X,Y);
    botany::step_cell(&mut s.u,X,Y,actual_direct);
    let final_cells=s.u.ecology_stats();
    assert_eq!(&resources[25..=26],&final_cells[25..=26]);
    assert_eq!(rng,s.u.simulation_random_state());
    let c=s.u.cells[i];
    TRACK.with(|r|{let q=r.borrow();(c.ra,botany::water(c.rb),final_cells[Steam as usize],q.gain,q.vents)})
}

#[test]
fn grass_side_light_0314_guard() {
    let bright=daylight_slot(false,0);let vent=daylight_slot(true,0);
    let regular=step_case(STANDARD,bright,false);
    let changed=step_case(STANDARD,bright,true);
    assert_eq!((changed.0-regular.0,changed.1,changed.2,changed.3,changed.4),(8,regular.1,regular.2,8,0));
    let r=step_case(STANDARD,vent,false);let c=step_case(STANDARD,vent,true);
    assert_eq!((c.0-r.0,r.1-c.1,c.2-r.2,c.3,c.4),(24,1,1,24,1));
    let night=(0..DAY_TICKS).step_by(8).find(|&t|climate::daylight(t)==0).unwrap();
    for (cfg,t) in [(Site{water:false,..STANDARD},bright),(Site{root:false,..STANDARD},bright),
        (Site{side_open:false,..STANDARD},bright),(Site{side_roof:true,..STANDARD},bright),
        (Site{head_roof:false,..STANDARD},bright),(Site{cold:true,..STANDARD},bright),
        (Site{old:true,..STANDARD},daylight_slot(false,29)),(STANDARD,night)] {
        assert_eq!(step_case(cfg,t,true),step_case(cfg,t,false));
    }
    println!("GRASS_SIDE_LIGHT_GUARD {}",json!({"positive":2,"negatives":8,"closed_gain":8,
        "vent_gain":24,"water_to_real_vapor":1,"unchanged_wn_and_rng":true,"no_false_spectra":true}));
}
