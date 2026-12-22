use super::*;
use serde_json::json;
use std::cell::Cell as RuntimeCell;
thread_local!{static CANDIDATE:RuntimeCell<bool>=RuntimeCell::new(false);}
pub(crate) fn is_candidate()->bool {CANDIDATE.with(RuntimeCell::get)}
fn use_candidate(value:bool) {CANDIDATE.with(|x|x.set(value));}

const AT:u32=14416;
fn fixture(seed:u32, plant_e:u8, mite_e:u8, mode:&str)->(Scenario,usize,usize,usize){
    use Species::*;
    let mut a=Scenario::new(34,24);
    a.u.seed_initial_simulation(seed);
    a.u.restore_simulation_ticks(AT);
    a.soil(0,14,34,23,4,4);
    for x in 0..34 {a.set(x,23,Wall);}
    a.set_with(15,13,Plant,plant_e,if mode=="dry" {botany::pack(0,2)}else{botany::pack(3,2)});
    a.set_with(14,13,Mite,mite_e,botany::pack(2,1));
    let p=a.idx(15,13);let m=a.idx(14,13);
    let underlying=p+1;
    match mode {
      "root"=>{},
      "dry"=>a.u.cells[underlying].rb=0,
      "rock"=>a.set(15,14,Stone),
      "frozen"=>a.u.temperatures[underlying]=0,
      "soil_heat"=>a.u.temperatures[p]=43,
      _=>panic!("unexpected guard variant")
    }
    // Actual original cohort records must be initialized before birth stamps
    // at a nonzero simulation tick; then roots and animal are both tracked.
    Trial::start(&mut a.u,false);
    lifecycle::born(&mut a.u,p);lifecycle::born(&mut a.u,m);
    let owner=a.u.life_trial.as_ref().unwrap().positions[p].unwrap();
    (a,p,m,owner)
}
fn water_n(u:&Universe)->(u32,u32){
    let s=u.ecology_stats();(s[25],s[26])
}
fn actor_eaten_first(u:&Universe,m:usize)->u32{
    assert_eq!(u.cells[m].species,Mite);
    u.test_fauna_tally[0]
}
fn do_phase(u:&mut Universe,candidate:bool){
    use_candidate(candidate);
    fauna::step(u); // The production animal movement/selection/eating phase.
    u.life_trial.as_ref().unwrap().audit(u);
}
fn active_receipt(seed:u32)->serde_json::Value{
    let (mut stock,p,m,owner)=fixture(seed,40,64,"root");
    let (mut test,_,_,owner_new)=fixture(seed,40,64,"root");
    assert_eq!(owner,owner_new);
    assert!(stock.u.cells==test.u.cells && stock.u.birth==test.u.birth && stock.u.temperatures==test.u.temperatures);
    assert_eq!(stock.u.weather_checkpoint(),test.u.weather_checkpoint());
    assert_eq!(stock.u.simulation_random_state(),test.u.simulation_random_state());
    assert!(botany::rooted_crown_can_keep_growing(&test.u,p));
    let birth=test.u.birth[p];let initial=water_n(&test.u);
    do_phase(&mut stock.u,false);do_phase(&mut test.u,true);
    let old=&stock.u.life_trial.as_ref().unwrap().records[owner];
    assert_eq!(old.finish,Some((AT,Outcome::Eaten)));
    assert_eq!(actor_eaten_first(&stock.u,m),1);
    assert_eq!(actor_eaten_first(&test.u,m),1);
    assert_eq!(test.u.life_trial.as_ref().unwrap().positions[p],Some(owner));
    assert_eq!(test.u.life_trial.as_ref().unwrap().records[owner].finish,None);
    assert_eq!(test.u.birth[p],birth);
    assert_eq!(test.u.cells[p].ra,16);
    assert_eq!(test.u.cells[m].ra,88);
    assert_eq!(stock.u.cells[m].ra,94);
    assert_eq!(water_n(&stock.u),initial);
    assert_eq!(water_n(&test.u),initial);
    assert_eq!(test.u.simulation_random_state(),stock.u.simulation_random_state());
    let mut first_food=None;
    let mut first_physical_leaf=None;
    for _ in 0..9600{
      test.u.tick();
      let t=test.u.simulation_ticks();
      let l=test.u.life_trial.as_ref().unwrap();
      if t==AT+320 {
        assert_eq!(l.positions[p],Some(owner));
        assert_eq!(test.u.birth[p],birth);
        assert_eq!(test.u.cells[p+1].species,Species::Soil);
      }
      if !(t%8==0) {continue;}
      if l.positions[p]==Some(owner) && test.u.cells[p].species==Species::Plant && test.u.cells[p].ra>=46
        && first_food.is_none(){first_food=Some(t);}
      if first_physical_leaf.is_none(){
       for (i,&id) in l.positions.iter().enumerate(){
          if i!=p && id==Some(owner) && test.u.cells[i].species==Species::Plant
              && test.u.birth[i]==birth && test.u.cells[i].ra>=30 {
              first_physical_leaf=Some((t,i));break;
          }
       }
      }
      if t>=AT+320 && first_food.is_some() && first_physical_leaf.is_some(){break;}
    }
    test.u.life_trial.as_ref().unwrap().audit(&test.u);
    assert_eq!(water_n(&test.u),initial);
    assert!(first_food.is_some());
    assert!(first_physical_leaf.is_some());
    json!({"seed":seed,"opening":AT,"firstBite":[94,88],"restoredOriginalEdible":first_food,
      "actualSameOwnerNewLeaf":first_physical_leaf,"sameRootAt320":true,"sameRngAtBite":true,"wn":initial,
      "stockEaten":true,"notDay7OrOrdinaryAcceptance":true})
}
fn negative(seed:u32,e:u8,mite:u8,mode:&str)->serde_json::Value{
    let (mut a,p,m,owner)=fixture(seed,e,mite,mode);
    let (mut b,_,_,_)=fixture(seed,e,mite,mode);
    let wn=water_n(&a.u);
    do_phase(&mut a.u,false);do_phase(&mut b.u,true);
    assert!(a.u.cells==b.u.cells && a.u.birth==b.u.birth && a.u.temperatures==b.u.temperatures);
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    assert_eq!(a.u.life_trial,b.u.life_trial);
    assert_eq!(water_n(&a.u),wn);assert_eq!(water_n(&b.u),wn);
    assert_eq!(actor_eaten_first(&a.u,m),1);
    let old=a.u.life_trial.as_ref().unwrap().positions[p]==Some(owner);
    assert_eq!(old,e>=46);
    json!({"mode":mode,"plantE":e,"miteE":mite,"actualBothMeals":1,"same":true,"originalStillAlive":old})
}
#[test]
fn r106_true_root_grazing_recovery_guard(){
    let positive:Vec<_>=[53021,73973].iter().map(|&s|active_receipt(s)).collect();
    let negative:Vec<_>=[(35,64,"root"),(46,64,"root"),(40,55,"root"),(40,64,"rock"),(40,64,"frozen"),(40,64,"dry"),(40,64,"soil_heat")].iter()
        .map(|&(e,m,k)|negative(53021,e,m,k)).collect();
    use_candidate(false);
    println!("R106_NATIVE {}",json!({"positive":positive,"negative":negative,"simulationOnly":true,"fieldOrRelease":false}));
}

pub(crate) fn set_field_arm(value:bool){use_candidate(value);}
