// Only actual ordinary direct conversions whose original draw rejected are counted.
use super::{botany,lifecycle,Outcome,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Fire,Organic,Plant,Seed,Soil,TreeSeed};
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default)]
struct Audit {
    on:bool,start:u32,meals:[u64;6],routes:BTreeMap<usize,Route>,
}
#[derive(Clone,Copy)]
struct Route{old:usize,child:usize,tick:u32,at:usize,after:[u8;2],before:[u8;2]}
pub struct Before{old:usize,cell:Cell,soil:Cell,temp:i16,tick:u32}
thread_local! {static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub fn configure(on:bool,start:u32){A.with(|r|*r.borrow_mut()=Audit{on,start,..Default::default()});}
pub fn enabled()->bool {A.with(|r|r.borrow().on)}
pub fn before(u:&Universe,i:usize,j:usize)->Option<Before>{
    let trial=u.life_trial.as_ref()?;
    let old=trial.positions[i].expect("missing actual original Seed identity");
    assert_eq!((j,u.cells[i].species,u.cells[j].species),(i+1,Seed,Soil));
    assert_eq!(trial.records[old].species,Seed);
    assert!(u.temperatures[j]>0&&u.cells[j].ra>0&&u.cells[j].rb>0);
    Some(Before{old,cell:u.cells[i],soil:u.cells[j],temp:u.temperatures[i],tick:u.simulation_ticks})
}
pub fn after(u:&Universe,i:usize,j:usize,d:Before){
    let trial=u.life_trial.as_ref().unwrap();
    let child=trial.positions[i].unwrap();
    let record=&trial.records[child];
    let old=&trial.records[d.old];
    let active=u.cells[i];
    let delta=u.cells[j];
    assert_eq!((active.species,delta.species,record.species,u.temperatures[i]),(Plant,Soil,Plant,d.temp));
    assert_eq!((record.parent,record.birth,old.finish,u.simulation_ticks),(Some(d.old),d.tick,Some((d.tick,Outcome::Germinated)),d.tick));
    assert_eq!(u.birth[i],lifecycle::stamp(d.tick));
    assert!(child>d.old&&delta.ra<=d.soil.ra&&delta.rb<=d.soil.rb);
    assert_eq!(delta.ra as u16+botany::nutrient(active.rb)as u16,d.soil.ra as u16+botany::nutrient(d.cell.rb)as u16);
    assert_eq!(delta.rb as u16+botany::water(active.rb)as u16,d.soil.rb as u16+botany::water(d.cell.rb)as u16);
    A.with(|r|{
        let mut a=r.borrow_mut();
        assert!(a.on&&d.tick>=a.start);
        let route=Route{old:d.old,child,tick:d.tick,at:i,before:[d.soil.ra,d.soil.rb],after:[delta.ra,delta.rb]};
        assert!(a.routes.insert(d.old,route).is_none(),"duplicate physical seed germination");
    });
}
pub fn bite(s:Species){
    use self::Species::{Fungus,TreeLeaf};
    let k=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    A.with(|r|r.borrow_mut().meals[k]+=1);
}
pub fn meal_types()->[u64;6]{A.with(|r|r.borrow().meals)}
pub fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    A.with(|r|{
        let a=r.borrow();
        println!("GRASS_SOIL_TOTAL {}",json!({"on":a.on,"start":a.start,"end":u.simulation_ticks,"count":a.routes.len()}));
        for d in a.routes.values(){
            let old=&t.records[d.old];let child=&t.records[d.child];
            assert_eq!(old.species,Seed);
            assert_eq!(child.species,Plant);
            assert_eq!((old.finish,child.parent,child.birth),(Some((d.tick,Outcome::Germinated)),Some(d.old),d.tick));
            println!("GRASS_SOIL_CONVERSION {}",json!({"seed":d.old,"child":d.child,
                "birth":old.birth,"mother":old.parent,"arrival":old.arrival,
                "germinated":d.tick,"at":d.at,"bed_before":d.before,"bed_after":d.after}));
        }
    });
}

const X:usize=4;
const Y:usize=6;
fn fixture(random:u32,on:bool,kind:u8)->Scenario{
    let mut s=Scenario::new(9,12);
    s.u.test_generous_ecology=kind!=8;
    s.u.seed_initial_simulation(random);
    let when=DAY_TICKS+224;
    s.u.restore_simulation_ticks(when);
    s.u.temperatures.fill(20);
    let below=if kind==1{Organic}else{Soil};
    let focus=if kind==9{TreeSeed}else{Seed};
    s.set_with(X,Y,focus,30,botany::pack(1,2));
    if below==Organic{s.set_with(X,Y+1,Organic,botany::pack(3,4),12);}
    else{s.set_with(X,Y+1,Soil,if kind==3{0}else{4},if kind==2{0}else{3});}
    let i=s.idx(X,Y);let j=s.idx(X,Y+1);
    if kind==4{s.u.temperatures[j]=0;}
    if kind==5{for w in 1..=4{s.set_with(X,Y-w,Soil,4,3);}}
    if kind==6{s.set(X+1,Y,Fire);}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    configure(on,when);
    s
}
fn act(s:&mut Scenario,kind:u8) {
    if kind==7 {botany::step_parked_seed(&mut s.u,X,Y);}
    else if kind!=9 {botany::step_cell(&mut s.u,X,Y,80);}
    else {s.u.tick();}
}
#[test]
fn grass_ready_soil_0510_guard(){
    let mut key=None;
    for seed in 100..196{
        let mut s=fixture(seed,false,0);
        let rng=s.u.simulation_random_state();
        act(&mut s,0);
        if s.u.cells[s.idx(X,Y)].species==Seed{
            assert_ne!(s.u.simulation_random_state(),rng);key=Some(seed);break;
        }
    }
    let seed=key.expect("actual old draws should sometimes wait");
    let mut stock=fixture(seed,false,0);let i=stock.idx(X,Y);
    let m=stock.u.ecology_stats();
    let initial_rng=stock.u.simulation_random_state();
    let stock_id=stock.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    act(&mut stock,0);
    assert_eq!(stock.u.cells[i].species,Seed);
    assert_eq!((stock.u.cells[i+1].ra,stock.u.cells[i+1].rb),(4,3));
    assert!(A.with(|z|z.borrow().routes.is_empty()));
    let mut first=fixture(seed,true,0);
    act(&mut first,0);
    assert_eq!(first.u.cells[i].species,Plant);
    assert_eq!((first.u.cells[i+1].ra,first.u.cells[i+1].rb),(3,2));
    let rng=first.u.simulation_random_state();
    assert_eq!(rng,stock.u.simulation_random_state());assert_ne!(rng,initial_rng);
    assert_eq!(&first.u.ecology_stats()[25..=26],&m[25..=26]);
    first.u.life_trial.as_ref().unwrap().audit(&first.u);
    A.with(|z|{
        let v=z.borrow();let only=v.routes.get(&stock_id).unwrap();
        assert_eq!(v.routes.len(),1);
        assert_eq!((only.at,only.before,only.after),(i,[4,3],[3,2]));
    });
    for kind in 1..=9 {
        let mut a=fixture(seed,false,kind);act(&mut a,kind);
        let mut b=fixture(seed,true,kind);act(&mut b,kind);
        assert_eq!(a.u.cells,b.u.cells,"negative cell divergence {kind}");
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"negative draw divergence {kind}");
        assert_eq!(a.u.birth,b.u.birth,"negative birth divergence {kind}");
        assert_eq!(a.u.temperatures,b.u.temperatures,"negative heat divergence {kind}");
        assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint(),"negative bank divergence {kind}");
        assert_eq!(a.u.grass_germination_observation(),b.u.grass_germination_observation());
        assert!(A.with(|z|z.borrow().routes.is_empty()),"unexpected true extra event {kind}");
    }
    println!("GRASS_SOIL_GUARD {}",json!({"positive":1,"negatives":9,"native_original_draw_rejected":true,
        "rng_parity":true,"soil_paid_individual":true,"original_rules_elsewhere":true}));
}
