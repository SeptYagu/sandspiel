// Each real grass seed has one structural mineral before and after a first shoot.
use super::{botany,lifecycle,Outcome,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,Species,Universe};
use self::Species::{Fire,Organic,Plant,Seed,Soil,TreeSeed};
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Audit {
    on:bool,start:u32,meals:[u64;6],routes:BTreeMap<usize,Route>,opportunities:BTreeSet<usize>,attempts:u64,first_opportunity:Option<u32>,
}
#[derive(Clone,Copy)]
struct Route{old:usize,child:usize,tick:u32,at:usize,after:[u8;2],before:[u8;2]}
pub struct Before{old:usize,cell:Cell,soil:Cell,temp:i16,tick:u32}
thread_local! {static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub fn configure(on:bool,start:u32){A.with(|r|*r.borrow_mut()=Audit{on,start,..Default::default()});}
pub fn enabled()->bool {A.with(|r|r.borrow().on)}
pub fn opportunity(u:&Universe,i:usize){
    let Some(trial)=&u.life_trial else{return;};
    let id=trial.positions[i].expect("missing physical sensitive Seed identity");
    assert_eq!(trial.records[id].species,Seed);
    A.with(|r|{let mut w=r.borrow_mut();w.attempts+=1;w.opportunities.insert(id);w.first_opportunity.get_or_insert(u.simulation_ticks);});
}
pub fn before(u:&Universe,i:usize,j:usize)->Option<Before>{
    let trial=u.life_trial.as_ref()?;
    let old=trial.positions[i].expect("missing actual original Seed identity");
    assert_eq!((j,u.cells[i].species,u.cells[j].species),(i+1,Seed,Soil));
    assert_eq!(trial.records[old].species,Seed);
    assert!(u.temperatures[j]>0&&u.cells[j].ra==0&&u.cells[j].rb>0);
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
    assert!(child>d.old&&delta.ra==0&&delta.rb+1==d.soil.rb);
    assert_eq!(botany::nutrient(active.rb),botany::nutrient(d.cell.rb));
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
        println!("WET_SOIL_TOTAL {}",json!({"on":a.on,"start":a.start,"end":u.simulation_ticks,"count":a.routes.len(),"opportunities":a.opportunities.len(),"screened_ticks":a.attempts,"first_opportunity":a.first_opportunity}));
        assert!(a.routes.keys().all(|k|a.opportunities.contains(k)));
        for d in a.routes.values(){
            let old=&t.records[d.old];let child=&t.records[d.child];
            assert_eq!(old.species,Seed);
            assert_eq!(child.species,Plant);
            assert_eq!((old.finish,child.parent,child.birth),(Some((d.tick,Outcome::Germinated)),Some(d.old),d.tick));
            println!("WET_SOIL_CONVERSION {}",json!({"seed":d.old,"child":d.child,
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
    let focus=if kind==9{TreeSeed}else{Seed};
    let saved_water=if kind==10{botany::MAX_WATER}else{1};
    s.set_with(X,Y,focus,30,botany::pack(saved_water,0));
    if kind==1{s.set_with(X,Y+1,Organic,botany::pack(3,0),12);}
    else if kind!=12 {
        s.set_with(X,Y+1,Soil,if matches!(kind,3|15){4}else{0},
                   if kind==2{0}else if kind==14{1}else{3});
    }
    // The actual engine, not the fixture, can move floating Soil. Positive
    // fixtures start on existing solid ground; cases 13 and 15 leave no floor.
    if !matches!(kind,13|15) {
        if kind==16 {
            s.set_with(X,Y+2,Soil,0,1);
            for x in X-1..=X+1{s.set(x,Y+3,self::Species::Wall);}
        } else { s.set(X,Y+2,self::Species::Wall); }
        if !matches!(kind,14|17){
            s.set(X-1,Y+2,self::Species::Wall);s.set(X+1,Y+2,self::Species::Wall);
        }
    }
    let i=s.idx(X,Y);let j=s.idx(X,Y+1);
    if kind==4{s.u.temperatures[j]=0;}
    if kind==5{for w in 1..=4{s.set_with(X,Y-w,Soil,4,3);}}
    if kind==6{s.set(X+1,Y,Fire);}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    if kind==11{s.u.simulation_ticks=when+lifecycle::assigned_limit_ticks(Seed,when);}
    configure(on,s.u.simulation_ticks);
    s
}
fn act(s:&mut Scenario,kind:u8) {
    if kind==7 {botany::step_parked_seed(&mut s.u,X,Y);}
    else if kind!=9 {botany::step_cell(&mut s.u,X,Y,80);}
    else {s.u.tick();}
}
#[test]
fn grass_wet_soil_r55_guard(){
    let mut key=[None;2];
    for seed in 100..196{
        let mut s=fixture(seed,false,3);
        let rng=s.u.simulation_random_state();
        act(&mut s,3);
        let kind=s.u.cells[s.idx(X,Y)].species;
        assert_ne!(s.u.simulation_random_state(),rng);
        key[usize::from(kind==Plant)].get_or_insert(seed);
        if key.iter().all(Option::is_some){break;}
    }
    let yes=key[1].expect("ordinary fertile draws include a real sprout");
    let no=key[0].expect("ordinary fertile draws include a real wait");
    let mut sterile=fixture(yes,false,0);
    let i=sterile.idx(X,Y);let t=sterile.u.simulation_ticks;
    let rng=sterile.u.simulation_random_state();
    let before=sterile.u.ecology_stats();
    let original_id=sterile.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    assert_eq!(botany::visible_seed_conditions(&sterile.u),[0,0,0,1,0,0,0,0]);
    act(&mut sterile,0);
    assert_eq!(sterile.u.cells[i].species,Seed);
    assert_eq!(sterile.u.simulation_random_state(),rng);
    assert!(A.with(|q|q.borrow().opportunities.contains(&original_id)));
    let mut fertile=fixture(yes,false,3);
    act(&mut fertile,3);
    assert_eq!(fertile.u.cells[i].species,Plant);
    let ordinary_draw=fertile.u.simulation_random_state();
    let mut added=fixture(yes,true,0);
    assert_eq!(botany::visible_seed_conditions(&added.u),[1,0,0,0,0,0,0,0]);
    act(&mut added,0);
    assert_eq!((added.u.cells[i].species,botany::nutrient(added.u.cells[i].rb),botany::water(added.u.cells[i].rb)),(Plant,0,2));
    assert_eq!((added.u.cells[i+1].ra,added.u.cells[i+1].rb),(0,2));
    assert_eq!(added.u.simulation_random_state(),ordinary_draw);
    assert_ne!(added.u.simulation_random_state(),rng);
    assert_eq!(&added.u.ecology_stats()[25..=26],&before[25..=26]);
    let owner=added.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    A.with(|q|{
        let a=q.borrow();let row=a.routes.get(&original_id).unwrap();
        assert_eq!((row.child,row.tick,row.at,row.before,row.after),(owner,t,i,[0,3],[0,2]));
        assert_eq!((a.attempts,a.routes.len(),a.opportunities.len()),(1,1,1));
    });
    let j=added.u.grass_germination_observation();
    assert_eq!(&j[j.len()-2..],&[1,0]);
    for _ in 0..1200{added.u.tick();}
    let audit=added.u.life_trial.as_ref().unwrap();
    audit.audit(&added.u);
    assert!(audit.records[owner].living(),"must make a genuine first shoot, not just replace a cell");
    assert!(audit.positions.iter().enumerate().any(|(i,p)|*p==Some(owner)&&added.u.rooted_plants.get(i).copied().unwrap_or(false)));
    assert_eq!(&added.u.ecology_stats()[25..=26],&before[25..=26]);
    let mut declined=fixture(no,true,0);
    act(&mut declined,0);
    assert_eq!(declined.u.cells[i].species,Seed);
    assert_eq!((declined.u.cells[i+1].ra,declined.u.cells[i+1].rb),(0,3));
    assert!(A.with(|q|{let q=q.borrow();q.attempts==1&&q.routes.is_empty()}));
    let mut ordinary_declined=fixture(no,false,3);
    act(&mut ordinary_declined,3);
    assert_eq!(declined.u.simulation_random_state(),ordinary_declined.u.simulation_random_state());
    let mut ordinary_floating=fixture(yes,false,15);
    act(&mut ordinary_floating,15);
    assert_eq!(ordinary_floating.u.cells[i].species,Plant);
    let floating_id=ordinary_floating.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    for _ in 0..16 {ordinary_floating.u.tick();}
    let floating=ordinary_floating.u.life_trial.as_ref().unwrap();
    assert!(!floating.records[floating_id].living());
    assert_eq!(floating.records[floating_id].finish.unwrap().1,Outcome::Detached);
    assert_ne!(ordinary_floating.u.cells[i+1].species,Soil);
    let mut grounded_two_layers=fixture(yes,true,16);
    act(&mut grounded_two_layers,16);
    assert_eq!(grounded_two_layers.u.cells[i].species,Plant);
    assert_eq!((grounded_two_layers.u.cells[i+1].ra,grounded_two_layers.u.cells[i+1].rb),(0,2));
    for kind in (1..=14).chain(std::iter::once(17)) {
        let mut a=fixture(yes,false,kind);act(&mut a,kind);
        let mut b=fixture(yes,true,kind);act(&mut b,kind);
        assert_eq!(a.u.cells,b.u.cells,"negative cell divergence {kind}");
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state(),"negative draw divergence {kind}");
        assert_eq!(a.u.birth,b.u.birth,"negative birth divergence {kind}");
        assert_eq!(a.u.temperatures,b.u.temperatures,"negative heat divergence {kind}");
        assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint(),"negative bank divergence {kind}");
        assert_eq!(a.u.grass_germination_observation(),b.u.grass_germination_observation());
        assert!(A.with(|z|z.borrow().routes.is_empty()),"unexpected true extra event {kind}");
    }
    println!("WET_SOIL_GUARD {}",json!({"positives":2,"negatives":15,"normal_draw_identical_when_attempted":true,
        "decline_still_waits":true,"candidate_water_paid_1":true,"structural_mineral_conserved":true,
        "ordinary_floating_soil_detaches":true,"real_same_seed_to_live_root_1200_ticks":true,"read_only_site_agrees":true}));
}
