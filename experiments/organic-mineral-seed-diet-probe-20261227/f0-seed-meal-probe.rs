// Test-only passive census on the exact candidate. ONLY actual committed
// F0 seed meals, never alternate choices, mutations or RNG draws.
use super::*;
use serde_json::{json,Value};
use std::cell::RefCell;
thread_local!{static ACTIVE:RefCell<Option<Vec<Value>>>=RefCell::new(None);}
pub(crate) fn begin(){ACTIVE.with(|s|{assert!(s.borrow().is_none());*s.borrow_mut()=Some(Vec::new());});}
pub(crate) fn drain()->Vec<Value>{ACTIVE.with(|s|std::mem::take(s.borrow_mut().as_mut().expect("active test-only census")))}
pub(crate) fn finish(){ACTIVE.with(|s|{let a=s.borrow_mut().take().unwrap();assert!(a.is_empty());});}
fn active()->bool{ACTIVE.with(|s|s.borrow().is_some())}
fn edible_actual(u:&Universe,j:usize)->(Cell,bool,Option<usize>){
    let c=u.cells[j];
    if c.species==Species::Plant{
        if let Some((seed,id))=u.shared_bed.f0_seed_meal_probe_peek(j){return (seed,true,id);}
    }
    let id=u.life_trial.as_ref().unwrap().positions[j];
    (c,false,id)
}
fn resources(c:Cell)->[u8;3]{[c.ra,water(c.rb),nutrient(c.rb)]}
fn physical(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
// Exact ordinary eat() consumer arithmetic, no change to the actual meal.
// Other optional grazing features are disabled in this isolated combination.
fn modeled_after(a:Cell,b:Cell,partial:bool)->[u8;3]{
    let (w,n)=(water(a.rb),nutrient(a.rb));
    if partial{
        [(a.ra+24).min(100),w+water(b.rb).min(1).min(MAX_WATER-w),
            n+nutrient(b.rb).min(1).min(MAX_RESERVE-n)]
    }else{
        [a.ra.saturating_add(30).min(100),w+water(b.rb).min(MAX_WATER-w),
            n+(nutrient(b.rb)+1).min(MAX_RESERVE-n)]
    }
}
fn label(c:Cell,hidden:bool,part:bool)->&'static str{
    match c.species{
        Species::Seed=>if hidden{"hidden-seed"}else{"visible-seed"},
        Species::TreeSeed=>"tree-seed",
        Species::Fungus=>"whole-fungus",
        Species::Plant=>if part{"partial-plant"}else{"whole-plant"},
        Species::TreeLeaf=>if part{"partial-tree-leaf"}else{"whole-tree-leaf"},
        _=>panic!("not actual edible alternative")
    }
}
pub(super) struct Meal{seed:usize,tick:u32,expected:[u8;3],row:Value}
pub(super) fn before(u:&Universe,i:usize,j:usize,x:i32,y:i32,offset:usize)->Option<Meal>{
    if !active(){return None;}
    let a=u.cells[i];if a.species!=Species::Mite{return None;}
    assert!(a.ra<=79);assert!(u.test_partial_leaf_grazing);
    assert!(!cfg!(feature="grazing-capacity-conservation")&&!cfg!(feature="mite-paid-low-plant-graze"));
    let first=ADJ.iter().cycle().skip(offset).take(8).filter_map(|&(dx,dy)|index(u,x+dx,y+dy))
        .find(|&k|food(a.species,u.cells[k].species)).unwrap();
    assert_eq!(first,j);
    let (victim,hidden,seed_id)=edible_actual(u,j);
    if victim.species!=Species::Seed{return None;}
    let tr=u.life_trial.as_ref().unwrap();let seed=seed_id.expect("real seed identity");
    let r=&tr.records[seed];assert_eq!(r.species,Species::Seed);assert!(r.finish.is_none());
    let Some(parent)=r.parent else{return None;};
    if parent>=100{return None;}
    assert_eq!(tr.records[parent].species,Species::Plant);
    let seed_birth=serde_json::to_value(r).unwrap()["birth"].as_u64().expect("actual true native seed birth");
    let expected=modeled_after(a,victim,false);
    let mut alternatives=Vec::new();
    for (order,&(dx,dy)) in ADJ.iter().cycle().skip(offset).take(8).enumerate(){
        let Some(k)=index(u,x+dx,y+dy)else{continue;};
        if k==j||!food(a.species,u.cells[k].species){continue;}
        let (b,hidden,id)=edible_actual(u,k);
        let partial=matches!(b.species,Species::Plant|Species::TreeLeaf)&&b.ra>=46;
        let after=modeled_after(a,b,partial);
        let eligible=matches!(b.species,Species::Fungus)||partial;
        let wn_no_worse=after[1]>=expected[1]&&after[2]>=expected[2];
        alternatives.push(json!({"site":k,"order":order,"class":label(b,hidden,partial),"actualCell":physical(b),"actualOwner":id,
            "partialWouldPreserveTissue":partial,"nonSeedNoWholePlantKill":eligible,
            "modeledOrdinaryMealPostResources":after,"noWorseAllResources":eligible&&wn_no_worse&&after[0]>=expected[0],
            "sameAllResources":eligible&&after==expected,"broodEnergyAndNoWorseWaterMineral":eligible&&wn_no_worse&&after[0]>=72&&after[1]>0&&after[2]>0}));
    }
    Some(Meal{seed,tick:u.simulation_ticks,expected,row:json!({"tick":u.simulation_ticks,"eaterSite":i,"selectedSite":j,
        "selectedHiddenSeed":hidden,"selectedTrueF0SeedId":seed,"actualF0Parent":parent,"actualSeedBirth":seed_birth,
        "eaterId":tr.positions[i].expect("real actual Mite identity"),"eaterBefore":resources(a),
        "selectedSeedCell":physical(victim),"originalOffset":offset,"modeledSelectedMealPostResources":expected,
        "actualEligibleAdjacentAlternatives":alternatives})})
}
pub(super) fn after(u:&Universe,i:usize,receipt:Option<Meal>){
    let Some(mut m)=receipt else{return;};assert!(active());assert_eq!(m.tick,u.simulation_ticks);
    let a=u.cells[i];assert_eq!(a.species,Species::Mite);let post=resources(a);assert_eq!(post,m.expected);
    let tr=u.life_trial.as_ref().unwrap();let r=&tr.records[m.seed];
    assert_eq!(r.finish,Some((m.tick,Outcome::Eaten)));assert_eq!(tr.positions[i],m.row["eaterId"].as_u64().map(|n|n as usize));
    m.row["actualEaterPostResources"]=json!(post);m.row["actualF0SeedFinish"]=serde_json::to_value(r.finish).unwrap();
    ACTIVE.with(|s|s.borrow_mut().as_mut().unwrap().push(m.row));
}
