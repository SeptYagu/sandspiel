// Native proof of an early but fully paid ordinary grass transpiration.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe,climate};
use self::Species::{Empty,Organic,Plant,Seed,Soil,Steam,Stone,Wall};
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Audit {
    active:bool,on:bool,start:u32,meals:[u64;6],precip:[u64;2],
    count:u64,opportunities:u64,untracked:u64,eligible:BTreeSet<usize>,
    first:Option<u32>,routes:BTreeMap<usize,Endpoint>,
}
#[derive(Clone,Copy)]
struct Endpoint { tick:u32, last:u32, i:usize, j:usize, count:u64 }
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){A.with(|a|*a.borrow_mut()=Audit{active:true,on,start,..Audit::default()});}
pub(crate) fn enabled()->bool{A.with(|a|a.borrow().on)}
fn identity(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
pub(crate) fn observe(u:&Universe,i:usize,j:usize,e:u8){
    A.with(|q|{
        let mut a=q.borrow_mut();if !a.active{return;}
        assert!(u.simulation_ticks>=a.start);
        assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature));
        assert!(u.cells[i].species==Plant&&botany::water(u.cells[i].rb)==1);
        assert!(u.cells[i+1].species==Soil&&u.cells[i+1].rb>=2&&u.temperatures[i+1]>0);
        assert_eq!(u.cells[j].species,Empty);
        assert!((55..=56).contains(&e));
        a.first.get_or_insert(u.simulation_ticks);a.opportunities+=1;
        if let Some(id)=identity(u,i){a.eligible.insert(id);}
    })
}
pub(crate) fn committed(u:&Universe,i:usize,j:usize,left:u8,before:u8,after:u8){
    assert_eq!(after-before,24);
    assert_eq!(left,0);
    assert_eq!((u.cells[j].species,u.cells[j].rb,u.temperatures[j]),(Steam,climate::HUMID_VAPOR,u.temperatures[i]));
    assert_eq!(botany::water(u.cells[i].rb),1);
    A.with(|q|{
        let mut a=q.borrow_mut();assert!(a.active&&a.on);
        a.count+=1;
        if let Some(id)=identity(u,i){
            assert!(a.eligible.contains(&id));
            let tick=u.simulation_ticks;
            let x=a.routes.entry(id).or_insert(Endpoint{tick,last:tick,i,j,count:0});
            x.count+=1;x.last=tick;
        }else{a.untracked+=1;}
    })
}
pub(crate) fn rain(frozen:bool){A.with(|r|{let mut a=r.borrow_mut();if a.active{a.precip[usize::from(frozen)]+=1;}});}
pub(crate) fn bite(s:Species){
    use self::Species::{Fungus,Mite,TreeLeaf,TreeSeed};
    let j=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,Mite=>5,_=>5};
    A.with(|r|{let mut a=r.borrow_mut();if a.active{a.meals[j]+=1;}});
}
pub(super) fn meal_types()->[u64;6]{A.with(|a|a.borrow().meals)}
pub(super) fn climate_bodies()->[u64;2]{A.with(|a|a.borrow().precip)}
pub(super) fn print_receipt(u:&Universe){
    let trial=u.life_trial.as_ref().unwrap();
    A.with(|r|{
        let a=r.borrow();
        assert_eq!(a.count,a.untracked+a.routes.values().map(|v|v.count).sum::<u64>());
        println!("PAID_VENT_TOTAL {}",json!({"on":a.on,"start":a.start,"end":u.simulation_ticks,
            "count":a.count,"unique":a.routes.len(),"untracked":a.untracked,
            "opportunities":a.opportunities,"eligible":a.eligible.len(),"first":a.first}));
        for (&owner,v) in &a.routes{
            let q=&trial.records[owner];
            assert_eq!(q.species,Plant);assert!(q.birth<=v.tick&&v.tick<=v.last&&q.finish.is_none_or(|e|e.0>=v.last));
            println!("PAID_VENT_OWNER {}",json!({"owner":owner,"birth":q.birth,"arrival":q.arrival,
                "first":v.tick,"last":v.last,"plant":v.i,"vent":v.j,"count":v.count,"owner_end":q.finish}));
        }
    })
}

const X:usize=4;
const Y:usize=5;
fn fixture(on:bool,k:usize,regular:bool)->Scenario{
    let mut s=Scenario::new(9,12);s.u.seed_initial_simulation(17084);
    s.u.test_generous_ecology=k!=13;
    s.set_with(X,Y,Plant,if k==8{53}else if k==9{62}else{56},botany::pack(if k==7{2}else if k==14{0}else{1},0));
    if k==5{s.set(X,Y+1,Stone);}
    else{s.set_with(X,Y+1,Soil,4,if k==1{1}else if k==12{0}else{4});}
    for x in X-1..=X+1{s.set(x,Y+2,Wall);}
    if k==3 {
        for dx in -1isize..=1{for dy in -1isize..=1{
            if (dx,dy)==(0,0)||(dx,dy)==(0,1){continue;}
            s.set_with((X as isize+dx)as usize,(Y as isize+dy)as usize,Organic,0,0);
        }}
    }
    if k==4{s.set(X,Y-2,Wall);}
    s.u.temperatures.fill(20);
    let i=s.idx(X,Y);
    if k==2{s.u.temperatures[i+1]=0;}
    if k==6{s.u.temperatures[i]=2;}
    let now=(DAY_TICKS..DAY_TICKS*5).step_by(8).find(|&t|
        climate::daylight(t)>=80&&botany::transpiration_window(i,(t/8)as usize)==regular).unwrap();
    if k==10{s.u.restore_simulation_ticks(now);}
    if k==11{s.u.restore_simulation_ticks(now-DAY_TICKS);}
    Trial::start(&mut s.u,false);
    if k==11{
        // An ordinary old clock, with no change to the age limit.
        s.u.birth[i]=1;
        s.u.restore_simulation_ticks(DAY_TICKS*31);
    } else {
        lifecycle::born(&mut s.u,i);
        s.u.restore_simulation_ticks(now);
    }
    configure(on,s.u.simulation_ticks);
    s
}
fn step(s:&mut Scenario){
    let light=climate::light_at(&s.u,X,Y);
    botany::step_cell(&mut s.u,X,Y,light);
}
fn ledger(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn image(u:&Universe)->(Vec<Cell>,Vec<i16>,Vec<u16>,Vec<u32>,Vec<u32>){
    (u.cells.clone(),u.temperatures.clone(),u.birth.clone(),u.simulation_random_state(),ledger(u))
}
#[test]
fn grass_paid_vent_r57_guard(){
    let mut old=fixture(false,0,false);
    let mut next=fixture(true,0,false);
    let p=old.idx(X,Y);
    assert!(matches!(lifecycle::stage_at(&old.u,p),lifecycle::Stage::Mature));
    assert_eq!(image(&old.u),image(&next.u));
    let m=ledger(&old.u);let rng=old.u.simulation_random_state();
    let source=old.u.cells[p+1];
    let mother=identity(&next.u,p).unwrap();
    configure(false,old.u.simulation_ticks);step(&mut old);
    configure(true,next.u.simulation_ticks);step(&mut next);
    assert_eq!((old.u.cells[p].ra,botany::water(old.u.cells[p].rb),old.count(Steam)),(56,1,0));
    assert_eq!((next.u.cells[p].ra,botany::water(next.u.cells[p].rb),next.count(Steam)),(79,0,1));
    assert_eq!(next.u.cells[p+1],source);
    assert_eq!(next.u.simulation_random_state(),rng);
    assert_eq!(ledger(&old.u),m);assert_eq!(ledger(&next.u),m);
    assert_eq!(identity(&next.u,p),Some(mother));
    assert_eq!(A.with(|a|a.borrow().count),1);
    botany::transport(&mut next.u);
    assert_eq!(botany::water(next.u.cells[p].rb),1);
    assert_eq!(next.u.cells[p+1].rb+1,source.rb);
    assert_eq!(ledger(&next.u),m);
    for k in 1..=14{
        let mut a=fixture(false,k,false);step(&mut a);
        let mut b=fixture(true,k,false);step(&mut b);
        assert_eq!(image(&a.u),image(&b.u),"unintended candidate in negative {}",k);
        assert_eq!(A.with(|a|a.borrow().count),0);
    }
    let mut closed=fixture(false,0,true);step(&mut closed);
    let mut plain=fixture(true,0,true);step(&mut plain);
    assert_eq!(image(&closed.u),image(&plain.u));
    assert_eq!(plain.count(Steam),1);
    assert_eq!(A.with(|a|a.borrow().count),0);
    println!("PAID_VENT_GUARD {}",json!({"positive":1,"negative":14,"stock_slot_identical":true,
         "true_steam_water_paid":true,"energy_increment_24":true,"same_root_owner":true,
         "actual_soil_debit_on_ordinary_refill":true,"rng_mineral_and_water_closed":true}));
}
