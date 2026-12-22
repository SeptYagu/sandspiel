use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
#[derive(Default)]
struct Data {
    on:bool,enabled:bool,
    can:Vec<[u32;7]>,
    paid:Vec<[u32;7]>,
}
thread_local!{static DATA:RefCell<Data>=RefCell::new(Data::default());}
pub(crate) fn on()->bool {DATA.with(|p|p.borrow().on)}
pub(crate) fn enabled()->bool {DATA.with(|p|p.borrow().enabled)}
fn set(on:bool,enabled:bool){DATA.with(|m|*m.borrow_mut()=Data{on,enabled,..Data::default()});}
fn row(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8)->[u32;7] {
    let t=u.life_trial.as_ref().unwrap();
    let owner=t.positions[i].unwrap();
    assert_eq!(t.records[owner].species,Species::Plant);
    assert!(t.records[owner].finish.is_none());
    assert_eq!(u.cells[j].species,Species::Empty);
    assert!(t.positions[j].is_none());
    assert_eq!(i,j+1);
    assert!((55..65).contains(&e)&&w>=2&&n>0);
    [u.simulation_ticks,owner as u32,i as u32,j as u32,u32::from(e),u32::from(w),u32::from(n)]
}
pub(crate) fn possible(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8) {
    let r=row(u,i,j,e,w,n);
    DATA.with(|p|p.borrow_mut().can.push(r));
}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,e:u8,w:u8,n:u8) {
    let r=row(u,i,j,e,w,n);
    DATA.with(|p|{
        let mut z=p.borrow_mut();assert!(z.enabled&&z.on);
        assert_eq!(z.can.last(),Some(&r));z.paid.push(r);
    });
}
fn report()->Value{DATA.with(|p|{let r=p.borrow();json!({"possible":r.can,"actuallyCommitted":r.paid})})}
fn wn(u:&Universe)->[u32;2]{let s=u.ecology_stats();[s[25],s[26]]}
fn snap(u:&Universe)->String{
    use sha2::{Digest,Sha256};
    let r=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "tick":u.simulation_ticks,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
      "track":u.life_trial,"miteBirth":u.animal_birth_observation(),"grassBirth":u.grass_seed_birth_observation(),
      "germ":u.grass_germination_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&r).unwrap()))
}
fn grass_arm(seed:u32,label:&str)->(Scenario,usize,usize,u8) {
    use Species::*;
    let mut a=Scenario::new(11,17);let x=5;let y=9;
    let i=a.idx(x,y);let top=a.idx(x,y-1);
    a.u.seed_initial_simulation(seed);
    a.soil(0,10,11,15,6,3);
    a.set_with(x,y,Plant,if label=="ordinary-paid-high"{65}else{50},
        botany::pack(if label=="one-water"{1}else{2},if label=="no-mineral"{0}else{1}));
    if label=="non-rooting-bed" {a.set(x,y+1,Stone);}
    if label=="upper-stone" {a.set(x,y-1,Stone);}
    if label=="side-plant" {a.set(x-1,y,Plant);}
    if label=="hazard" {a.set(x-1,y,Fire);}
    a.u.temperatures.fill(18);
    if label=="frozen-bed"{a.u.temperatures[i+1]=0;}
    if label=="winter-tissue"{a.u.temperatures[i]=1;}
    Trial::start(&mut a.u,false);
    lifecycle::born(&mut a.u,i);
    let window_start=if label=="mature"{(crate::climate::DAY_TICKS/8)*5}else{0};
    let at=(window_start/8..window_start/8+20).find(|&p|!botany::transpiration_window(i,p as usize)).unwrap();
    a.u.restore_simulation_ticks(at*8);
    (a,i,top,if label=="dark"{20}else{80})
}
fn once(u:&mut Universe, which:bool, light:u8)->Value {
    set(true,which);
    botany::step_cell(u,5,9,light);
    u.life_trial.as_ref().unwrap().audit(u);
    report()
}
#[test]
fn r116_actual_paid_first_crown_guard(){
    let mut cases=Vec::new();
    for (label,exposure,wins) in [("low-energy-true-leaf",true,true),("low-energy-no-draw-win",true,false),
        ("ordinary-paid-high",false,true),("one-water",false,false),("no-mineral",false,false),("non-rooting-bed",false,false),
        ("upper-stone",false,false),("side-plant",false,false),("mature",false,false),("frozen-bed",false,false),
        ("winter-tissue",false,false),("dark",false,false),("hazard",false,false)]{
        let seed=(3..=1536).find(|&s|{
            let(mut a,_,j,light)=grass_arm(s,label);
            let r=once(&mut a.u,true,light);
            r["possible"].as_array().unwrap().len()==usize::from(exposure) &&
                (a.u.cells[j].species==Species::Plant)==wins
        }).expect("authentic stock growth lottery or actual physical negative");
        let(mut a,i,j,light)=grass_arm(seed,label);let(mut b,_,_,_)=grass_arm(seed,label);
        let before=wn(&a.u);let oldrng=a.u.simulation_random_state();
        assert_eq!(snap(&a.u),snap(&b.u));
        let old=once(&mut a.u,false,light);let new=once(&mut b.u,true,light);
        assert_eq!(old["possible"],new["possible"]);
        assert_eq!(wn(&a.u),before);assert_eq!(wn(&b.u),before);
        let act=exposure&&wins;
        assert_eq!(new["actuallyCommitted"].as_array().unwrap().len(),usize::from(act));
        assert_eq!(old["actuallyCommitted"].as_array().unwrap().len(),0);
        if !exposure{assert_eq!(snap(&a.u),snap(&b.u));}
        if exposure{
            assert_eq!(oldrng,a.u.simulation_random_state());
            assert_ne!(oldrng,b.u.simulation_random_state());
        }
        let mut ledger=Value::Null;
        if act{
            assert_eq!(a.u.cells[j].species,Species::Empty);
            assert_eq!(b.u.cells[i].species,Species::Plant);assert_eq!(b.u.cells[j].species,Species::Plant);
            assert_eq!(b.u.cells[j].ra,30);
            assert_eq!(b.u.cells[i].ra+b.u.cells[j].ra,a.u.cells[i].ra);
            assert_eq!(botany::water(b.u.cells[i].rb)+1,botany::water(a.u.cells[i].rb));
            assert_eq!(botany::water(b.u.cells[j].rb),1);
            assert_eq!(botany::nutrient(b.u.cells[i].rb)+1,botany::nutrient(a.u.cells[i].rb));
            assert_eq!(botany::nutrient(b.u.cells[j].rb),0);
            assert_eq!(b.u.birth[i],b.u.birth[j]);
            let trial=b.u.life_trial.as_ref().unwrap();
            assert_eq!(trial.positions[i],trial.positions[j]);
            assert_eq!(trial.positions[i],a.u.life_trial.as_ref().unwrap().positions[i]);
            assert_eq!(a.u.grass_seed_birth_observation(),b.u.grass_seed_birth_observation());
            ledger=json!({"oldE":a.u.cells[i].ra,"newE":b.u.cells[i].ra,"realLeafE":b.u.cells[j].ra,
                "newMotherW":botany::water(b.u.cells[i].rb),"newLeafW":botany::water(b.u.cells[j].rb),
                "sameRealOwner":trial.positions[i],"sameBirth":b.u.birth[j],"oneStructuralN":true});
        }
        cases.push(json!({"label":label,"seed":seed,"stock":old,"changed":new,"physicalPayment":ledger,
            "wn":before,"oldAboveBecamePlant":a.u.cells[j].species==Species::Plant,
            "newAboveBecamePlant":b.u.cells[j].species==Species::Plant,
            "identical":snap(&a.u)==snap(&b.u),"rngChangedOnlyPotential":exposure}));
    }
    set(false,false);
    println!("R116_GUARD {}",json!(cases));
}
