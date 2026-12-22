//! Real native mechanical guard; no treatment default or release.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species};
use self::Species::{Empty,Wall,Water,Ice,Steam,Soil,Plant,Seed};
use std::cell::Cell as Gate;
use serde_json::json;

thread_local! {
    static GATE:Gate<bool>=Gate::new(false);
}
pub(crate) fn enabled()->bool { GATE.with(|g|g.get()) }
fn chosen(value:bool){ GATE.with(|g|g.set(value)); }

#[derive(Clone,Copy)]
enum Scene{Open,Side,Sealed,Liquid,Ice,Ambient,NoN,LowE,Heat,Mature,BankSource,BankOutlet}

fn fixture(seed:u32,mode:Scene)->Scenario {
    let mut s=Scenario::new(5,8);
    let i=s.idx(2,4);
    let late=matches!(mode,Scene::Mature);
    let start=if late{DAY_TICKS/8}else{0};
    let span=if late{701}else{DAY_TICKS/16};
    let phase=(start..start+span).find(|&p|botany::transpiration_window(i,p as usize)).unwrap();
    s.u.seed_initial_simulation(seed);
    s.set_with(2,4,Plant,if matches!(mode,Scene::LowE){25}else{68},
       botany::pack(3,if matches!(mode,Scene::NoN){0}else{2}));
    s.set_with(2,5,Soil,if matches!(mode,Scene::NoN){0}else{4},4);
    s.set(1,4,Wall);s.set(3,4,Wall);
    s.set(2,6,Wall);
    match mode {
        Scene::Side=>s.set(1,4,Empty),
        Scene::Sealed=>s.set(2,2,Wall),
        Scene::Liquid=>s.set(2,3,Water),
        Scene::Ice=>s.set(2,3,Ice),
        Scene::Ambient=>s.set_with(2,3,Steam,110,1),
        _=>(),
    }
    s.u.temperatures.fill(20);
    if matches!(mode,Scene::Heat){s.u.temperatures[i]=56;}
    s.u.test_shared_bed=true;
    s.u.restore_simulation_ticks(phase*8);
    Trial::start(&mut s.u,false);
    if late {s.u.birth[i]=lifecycle::stamp(s.u.simulation_ticks-DAY_TICKS);}
    else {lifecycle::born(&mut s.u,i);}
    if matches!(mode,Scene::BankSource|Scene::BankOutlet){
        let k=if matches!(mode,Scene::BankSource){i-1}else{i-2};
        assert!(s.u.restore_shared_bed_checkpoint(vec![k as u32,
            u32::from_le_bytes([Seed as u8,30,0,1]),20|((lifecycle::stamp(s.u.simulation_ticks) as u32)<<16)]));
    }
    botany::transport(&mut s.u);
    assert!(s.u.rooted_plants[i]);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    s
}

fn body(s:&mut Scenario,on:bool){
    let pre=s.u.ecology_stats();
    chosen(on);
    botany::step_cell(&mut s.u,2,4,100);
    chosen(false);
    let post=s.u.ecology_stats();
    assert_eq!(&pre[25..=26],&post[25..=26]);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}

fn cells(s:&Scenario)->Vec<[u8;4]> {s.u.cells.iter().map(|c:&Cell|[c.species as u8,c.ra,c.rb,c.clock]).collect()}
fn state(a:&Scenario,b:&Scenario){
    assert_eq!(cells(a),cells(b));
    assert_eq!(a.u.temperatures,b.u.temperatures);
    assert_eq!(a.u.birth,b.u.birth);
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint());
    assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());
}

#[test]
fn r65_own_steam_native_guard(){
    println!("R65_GUARD_HEADER core only");
    // Fresh identical worlds bound the ordinary seeded lottery, not a forced
    // draw or a fabricated child. Use the first actual positive paid event.
    let mut chosen_seed=None;
    for seed in 1..=128 {
        let(mut a,mut b)=(fixture(seed,Scene::Open),fixture(seed,Scene::Open));
        let parent=a.idx(2,4);let top=parent-1;let out=parent-2;
        let opening=a.u.ecology_stats();
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert!(botany::transpiration_window(parent,(a.u.simulation_ticks/8) as usize));
        body(&mut a,false);body(&mut b,true);
        if b.u.cells[top].species!=Plant {state(&a,&b);continue;}
        assert_eq!(a.u.cells[top].species,Steam);
        assert_eq!(a.u.cells[out].species,Empty);
        assert_eq!(b.u.cells[out].species,Steam);
        assert!(matches!(lifecycle::stage_at(&b.u,parent),lifecycle::Stage::Young));
        assert_eq!((a.u.cells[top].ra,a.u.cells[top].rb,a.u.temperatures[top]),(b.u.cells[out].ra,b.u.cells[out].rb,b.u.temperatures[out]));
        assert_eq!(b.u.cells[out].clock,b.u.generation.wrapping_add(1));
        assert_eq!(b.u.cells[top].clock,b.u.generation.wrapping_add(1));
        let before=a.u.cells[parent];let after=b.u.cells[parent];let blade=b.u.cells[top];
        assert_eq!(before.ra-after.ra,30);
        assert_eq!(botany::nutrient(before.rb)-botany::nutrient(after.rb),1);
        assert_eq!((before.species,after.species,blade.ra,botany::nutrient(blade.rb)),(Plant,Plant,30,0));
        assert_eq!(botany::water(before.rb),botany::water(after.rb)+botany::water(blade.rb));
        assert_eq!(botany::water(blade.rb),1);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(a.u.birth[parent],b.u.birth[parent]);
        assert_eq!(b.u.birth[top],b.u.birth[parent]);
        let life=b.u.life_trial.as_ref().unwrap();
        assert_eq!(life.records.len(),1);
        assert_eq!(life.positions[top],life.positions[parent]);
        assert!(life.positions[parent].is_some());
        assert_eq!(b.count(Seed),0);
        for k in 0..a.u.cells.len(){if ![parent,top,out].contains(&k){
            assert_eq!(cells(&a)[k],cells(&b)[k]);assert_eq!(a.u.temperatures[k],b.u.temperatures[k]);assert_eq!(a.u.birth[k],b.u.birth[k]);
        }}
        botany::transport(&mut b.u);
        assert!(b.u.rooted_plants[parent]&&b.u.rooted_plants[top]);
        assert_eq!(&b.u.ecology_stats()[25..=26],&opening[25..=26]);
        println!("R65_OWN_VAPOR_GUARD {}",json!({"seed":seed,"actual_own_steam":true,"same_packet_and_heat":true,
           "paid_e":30,"paid_n":1,"paid_branch_water":1,"parent_and_child_rooted":true,"same_parent":true,"new_seeds":0,
           "rng_equal":true,"age_equal":true,"wn_closed":true,"own_event_native":true}));
        chosen_seed=Some(seed);break;
    }
    let salt=chosen_seed.expect("natural positive likelihood not realized");
    for (label,mode) in [("regular_side",Scene::Side),("sealed",Scene::Sealed),("water",Scene::Liquid),("ice",Scene::Ice),
        ("ambient_not_own",Scene::Ambient),("no_n",Scene::NoN),("low_energy",Scene::LowE),("heat",Scene::Heat),
        ("mature",Scene::Mature),("bank_source",Scene::BankSource),("bank_outlet",Scene::BankOutlet)] {
        for seed in salt..salt+8 {
            let (mut a,mut b)=(fixture(seed,mode),fixture(seed,mode));
            body(&mut a,false);body(&mut b,true);state(&a,&b);
        }
        println!("R65_OWN_VAPOR_NEGATIVE {}",json!({"case":label,"states_equal":8}));
    }
}

// Ecological trace only; the mechanical guard above still runs unchanged.
use std::{cell::RefCell,collections::BTreeSet};
use serde::Serialize;
#[derive(Serialize)]
struct MoveReceipt {
    tick:u32, parent:usize, site:usize, outlet:usize, owner:usize,
    rooted_parent:bool, gas_ra:u8, gas_rb:u8, gas_heat:i16, paid_w:u8, paid_n:u8, paid_e:u8
}
type Pending=(u32,usize,usize,usize,usize,Cell,i16,bool);
#[derive(Default)]
struct Field { first:Option<[usize;3]>, offers:usize, pending:Option<Pending>, commits:Vec<MoveReceipt> }
thread_local! {
    static FIELD:RefCell<Option<Field>>=RefCell::new(None);
    static MEALS:Gate<[u64;6]>=Gate::new([0;6]);
    static RAIN:Gate<[u64;2]>=Gate::new([0;2]);
}
pub(super) fn start_observed(on:bool){
    chosen(on);FIELD.with(|f|assert!(f.borrow_mut().replace(Field::default()).is_none()));
    MEALS.with(|f|f.set([0;6]));RAIN.with(|f|f.set([0;2]));
}
pub(crate) fn opportunity(u:&crate::Universe,i:usize,head:usize,outlet:usize,gas:Cell,temp:i16){
    FIELD.with(|f|{
        let mut f=f.borrow_mut();
        let Some(f)=f.as_mut()else{return;};
        let owner=u.life_trial.as_ref().unwrap().positions[i].unwrap();
        f.first.get_or_insert([u.simulation_ticks as usize,i,owner]);f.offers+=1;
        if enabled(){
            assert!(f.pending.is_none());
            f.pending=Some((u.simulation_ticks,i,head,outlet,owner,gas,temp,u.rooted_plants[i]));
        }
    });
}
pub(crate) fn paid_shoot(u:&crate::Universe,i:usize,head:usize,actual_w:u8){
    FIELD.with(|f|{
        let mut f=f.borrow_mut();
        let Some(f)=f.as_mut()else{return;};
        let(tick,parent,site,outlet,owner,gas,heat,rooted)=f.pending.take().unwrap();
        let tr=u.life_trial.as_ref().unwrap();
        assert_eq!((tick,parent,site),(u.simulation_ticks,i,head));
        assert_eq!(tr.positions[head],Some(owner));
        assert_eq!(tr.positions[i],Some(owner));
        assert_eq!(u.birth[i],u.birth[head]);
        assert_eq!(u.cells[head].species,Plant);
        assert_eq!((u.cells[outlet].species,u.cells[outlet].ra,u.cells[outlet].rb,u.temperatures[outlet]),(Steam,gas.ra,gas.rb,heat));
        assert_eq!((u.cells[head].ra,botany::water(u.cells[head].rb),botany::nutrient(u.cells[head].rb)),(30,actual_w,0));
        f.commits.push(MoveReceipt{tick,parent,site,outlet,owner,rooted_parent:rooted,
         gas_ra:gas.ra,gas_rb:gas.rb,gas_heat:heat,paid_w:actual_w,paid_n:1,paid_e:30});
    });
}
pub(super) fn print_field(u:&crate::Universe,t0:u32){
    FIELD.with(|r|{
        let s=r.borrow();let f=s.as_ref().unwrap();
        assert!(f.pending.is_none());
        let owners:BTreeSet<_>=f.commits.iter().filter(|i|i.rooted_parent).map(|v|v.owner).collect();
        println!("R65_FIELD_TOTAL {}",json!({"on":enabled(),"start":t0,"end":u.simulation_ticks,
            "first":f.first,"offers":f.offers,"commits":f.commits.len(),"rooted_owners":owners}));
        for c in &f.commits{println!("R65_BRANCH_COMMIT {}",json!(c));}
    });
}
pub(super) fn meal_types()->[u64;6]{MEALS.with(Gate::get)}
pub(super) fn climate_bodies()->[u64;2]{RAIN.with(Gate::get)}
pub(crate) fn rain(freezing:bool){RAIN.with(|v|{let mut a=v.get();a[usize::from(freezing)]+=1;v.set(a);});}
pub(crate) fn bite(t:Species){
    let k=match t {Plant=>0,Seed=>1,crate::Species::Fungus=>2,crate::Species::TreeLeaf=>3,crate::Species::TreeSeed=>4,_=>5};
    MEALS.with(|v|{let mut a=v.get();a[k]+=1;v.set(a);});
}
