//! Micro only: two distinct real offspring in the normal native animal loop.
use super::*;
use serde_json::{json,Value};
use std::cell::{Cell as Flag,RefCell};
use std::collections::BTreeMap;
type Meals=BTreeMap<usize,Vec<[u32;7]>>;
thread_local!{static MEALS:RefCell<Option<Meals>>=RefCell::new(None);}
pub(crate) fn meal(u:&Universe,i:usize,j:usize,old:Cell,food:Cell){
    MEALS.with(|p|if let Some(data)=p.borrow_mut().as_mut(){
        assert_eq!(old.species,Mite);
        let tracker=u.life_trial.as_ref().unwrap();
        let id=tracker.positions[i].unwrap();
        let after=u.cells[i].ra;
        // Committed at the actual physical meal, after the food was debited.
        let gain=after-old.ra;
        assert!(matches!(food.species,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf));
        assert!((1..=30).contains(&gain));
        data.entry(id).or_default().push([u.simulation_ticks,u32::from(old.ra),u32::from(after),i as u32,j as u32,food.species as u32,u32::from(food.ra)]);
    });
}

thread_local!{static CANDIDATE:Flag<bool>=Flag::new(false);}
pub(crate) fn enabled()->bool{CANDIDATE.with(Flag::get)}
fn choose(on:bool){CANDIDATE.with(|z|z.set(on));}

fn balances(u:&Universe)->[u32;2]{let s=u.ecology_stats();[s[25],s[26]]}
fn snapshot(u:&Universe)->Value {
    json!({"cells":u.cells,"heat":u.temperatures,"age":u.birth,"gas":u.winds,
      "burn":u.burns,"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
      "bed":u.shared_bed_checkpoint(),"animalBirth":u.animal_birth_observation(),
      "animalDeath":u.animal_death_observation(),"grassBirth":u.grass_seed_birth_observation(),
      "time":u.simulation_ticks,"generation":u.generation,"life":u.life_trial.as_ref().unwrap()})
}
const X:usize=7;
const Y:usize=7;
fn make(name:&str,seed:u32,day:u32)->(Scenario,usize,usize,u32){
    use Species::*;
    let mut q=Scenario::new(17,13);
    let role=if name=="predator"{Predator}else{Mite};
    let born=day*DAY_TICKS;
    q.soil(0,Y+1,17,Y+2,4,4);
    // The old fixture had air underneath this one-row soil layer. Native
    // particle physics moved it before the first feeding update.
    for x in 0..17 {
        if name!="floating_bed" && !(name=="room_without_support" && x==X+1) {q.set(x,Y+2,Wall);}
    }
    for x in X-1..=X+1{q.set(x,Y-1,Wall);}
    for x in 0..17{q.set(x,12,Wall);}
    for x in [X-2,X+2]{q.set_with(x,Y,Plant,70,botany::pack(3,2));}
    match name {
        "one_room"=>q.set(X+1,Y,Stone),
        "room_without_support"=>q.set(X+1,Y+1,Empty),
        "room_too_cold"=>{let j=q.idx(X+1,Y);q.u.temperatures[j]=-1;},
        "both"|"floating_bed"|"short_n"|"short_w"|"young"|"offphase"|"predator"=>{},
        _=>panic!("unknown fixture")
    }
    let (w,n)=match name{"short_w"=>(2,2),"short_n"=>(3,1),_=>(3,2)};
    q.set_with(X,Y,role,96,botany::pack(w,n));
    q.u.test_shared_bed=true;
    q.u.seed_initial_simulation(seed);
    q.u.restore_simulation_ticks(born);
    Trial::start(&mut q.u,false);
    let i=q.idx(X,Y);lifecycle::born(&mut q.u,i);
    for x in [X-2,X+2]{let j=q.idx(x,Y);lifecycle::born(&mut q.u,j);}
    let owner=q.u.life_trial.as_ref().unwrap().positions[i].unwrap();
    let period=if role==Predator{DAY_TICKS/4}else{DAY_TICKS/8};
    let at=if role==Predator{born+4800}else if name=="young"{born}else{born+2400};
    let phase=(u32::from(q.u.birth[i])-1)*37*8%period;
    let tick=at+phase+if name=="offphase"{8}else{0};
    q.u.restore_simulation_ticks(tick);
    (q,i,owner,tick)
}
fn brood(u:&Universe,owner:usize)->Vec<(usize,usize,u8,u8,u8)> {
    let t=u.life_trial.as_ref().unwrap();
    let mut v=Vec::new();
    for (pos,o) in t.positions.iter().enumerate(){
        if let Some(id)=*o{
            if t.records[id].parent==Some(owner) && t.records[id].birth==u.simulation_ticks{
                let a=u.cells[pos];v.push((id,pos,a.ra,botany::water(a.rb),botany::nutrient(a.rb)));
            }
        }
    }
    v.sort_by_key(|v|v.0);v
}
fn step(u:&mut Universe,on:bool){choose(on);fauna::step(u);u.life_trial.as_ref().unwrap().audit(u);}
fn pick_seeds(day:u32)->Vec<u32>{
    (1..=256).filter(|&seed|{
        let (mut q,i,id,_)=make("both",seed,day);
        step(&mut q.u,false);
        let out=brood(&q.u,id);
        // Pick normal stock successful rolls ONLY, before seeing any candidate result.
        out.len()==1 && q.u.cells[i].rb==botany::pack(2,1)
            && out[0].2==35 && q.u.cells[i].ra==60 && q.u.test_fauna_tally[0]==0
    }).take(2).collect()
}
fn physical(u:&Universe,owner:usize)->usize{
    let t=u.life_trial.as_ref().unwrap();
    assert!(t.records[owner].finish.is_none());assert_eq!(t.records[owner].parts[0],1);
    t.positions.iter().position(|&z|z==Some(owner)).expect("distinct physical animal still present")
}
fn survive(q:&mut Scenario,children:&[(usize,usize,u8,u8,u8)],start:u32,choice:bool,wn:[u32;2])->Value {
    choose(choice);
    MEALS.with(|p|assert!(p.borrow_mut().replace(BTreeMap::new()).is_none()));
    let last=q.u.test_fauna_tally[0];
    // Full Universe::tick with the same original 2416 window and unchanged food.
    let until=start+2*lifecycle::TICKS_PER_PHASE+16;
    let mut early=Vec::new();
    while q.u.simulation_ticks<until {
        q.u.tick();
        let t=q.u.simulation_ticks;
        if matches!(t-start,0..=40|320|1200|2416) && (t-start)%8==0 {
            let book=q.u.life_trial.as_ref().unwrap();
            let a:Vec<_>=children.iter().map(|r|book.positions.iter().position(|&z|z==Some(r.0)).map(|j|[r.0,j,usize::from(q.u.cells[j].ra),usize::from(q.u.cells[j].species as u8)])).collect();
            let food=q.u.cells.iter().filter(|c|matches!(c.species,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf)).count();
            early.push(json!([t,a,food]));
        }
    }
    let notes=MEALS.with(|p|p.borrow_mut().take().unwrap());
    assert_eq!(q.u.test_fauna_tally[0]-last,notes.values().map(|x|x.len() as u32).sum::<u32>());
    let meals:Vec<_>=children.iter().map(|r|notes.get(&r.0).and_then(|xs|xs.first().copied())).collect();
    println!("R109_MEAL_WITNESS {}",json!({"start":start,"candidate":choice,"children":children,
        "perChildFirstRealMeal":meals,"actualRolesAndEnergy":early,"bodyOwnedEveryObservedMeal":true,
        "allActualMiteMeals":notes.values().map(Vec::len).sum::<usize>()}));
    let t=q.u.life_trial.as_ref().unwrap();t.audit(&q.u);
    assert_eq!(balances(&q.u),wn);
    let adults:Vec<_>=children.iter().map(|r|{
         let j=physical(&q.u,r.0);
         assert!(matches!(lifecycle::stage_at(&q.u,j),lifecycle::Stage::Mature));
         assert_eq!(q.u.cells[j].species,Species::Mite);
         assert_eq!(q.u.birth[j],lifecycle::stamp(start));
         assert_eq!(t.records[r.0].birth,start);
         [r.0,j,usize::from(q.u.cells[j].ra)]
    }).collect();
    assert!(meals.iter().all(Option::is_some));
    json!({"meals":meals,"mature":adults,"until":until,"wn":wn})
}
fn active(day:u32,seed:u32)->Value {
    let (mut a,i,owner,t)=make("both",seed,day);let(mut b,_,_,_)=make("both",seed,day);
    let wn=balances(&a.u);assert_eq!(snapshot(&a.u),snapshot(&b.u));
    let stamp=a.u.birth[i];let heat=a.u.temperatures[i];
    step(&mut a.u,false);step(&mut b.u,true);
    assert_eq!(balances(&a.u),wn);assert_eq!(balances(&b.u),wn);
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    let x=brood(&a.u,owner);let y=brood(&b.u,owner);
    assert_eq!(x.len(),1);assert_eq!(y.len(),2);assert_eq!(x[0].1,y[0].1);
    assert_ne!(y[0].0,y[1].0);assert_ne!(y[0].1,y[1].1);assert_eq!([y[0].2,y[1].2],[18,17]);
    assert_eq!([x[0].3,x[0].4,y[0].3,y[1].3,y[0].4,y[1].4],[1,0,1,1,0,0]);
    assert_eq!(qbody(&a.u,i),[60,2,1]);assert_eq!(qbody(&b.u,i),[60,1,0]);
    assert_eq!(x[0].2,y[0].2+y[1].2);assert_eq!(96-a.u.cells[i].ra-x[0].2,1);
    assert_eq!(a.u.birth[i],stamp);assert_eq!(b.u.birth[i],stamp);
    assert_eq!(a.u.temperatures[i],heat);assert_eq!(b.u.temperatures[i],heat);
    let mut excluded=vec![i,x[0].1];
    for r in &y {
        assert_eq!(b.u.birth[r.1],lifecycle::stamp(t));
        assert_eq!(b.u.temperatures[r.1],heat);excluded.push(r.1);
    }
    for j in 0..a.u.cells.len(){if !excluded.contains(&j) {
        assert_eq!(a.u.cells[j],b.u.cells[j]);assert_eq!(a.u.birth[j],b.u.birth[j]);
        assert_eq!(a.u.temperatures[j],b.u.temperatures[j]);
    }}
    assert_eq!(a.u.animal_birth_observation()[2],1);assert_eq!(b.u.animal_birth_observation()[2],2);
    assert_eq!(b.u.test_fauna_tally[0],0);assert_eq!(a.u.test_fauna_tally[0],0);
    let full=[survive(&mut a,&x,t,false,wn),survive(&mut b,&y,t,true,wn)];
    json!({"day":day,"seed":seed,"tick":t,"owner":owner,"energyPaid":36,"energyLoss":1,
       "sameRngAtBrood":true,"otherCellsEqual":true,"stock":x,"test":y,"wn":wn,
       "stockParentAfter":[60,2,1],"testParentAfter":[60,1,0],"closelyTrackedOrdinaryGrowth":full})
}
fn qbody(u:&Universe,i:usize)->[u8;3] {
    let a=u.cells[i];[a.ra,botany::water(a.rb),botany::nutrient(a.rb)]
}
#[test]
fn r109_paid_real_mite_clutch_guard(){
    let seeds=pick_seeds(3);let summer=pick_seeds(13);
    assert_eq!((seeds.len(),summer.len()),(2,2));
    let mut positive=Vec::new();
    for (day,sequence) in [(3,&seeds),(13,&summer)] {for &s in sequence {positive.push(active(day,s));}}
    let mut negatives=Vec::new();
    for name in ["short_n","short_w","one_room","room_without_support","room_too_cold","young","offphase","predator"]{
        let s=if name=="predator"{(1..=256).find(|&s|{let(mut q,_,id,_)=make(name,s,3);step(&mut q.u,false);brood(&q.u,id).len()==1}).unwrap()}else{seeds[0]};
        let (mut a,_,id,_)=make(name,s,3);let (mut b,_,_,_)=make(name,s,3);
        let wn=balances(&a.u);assert_eq!(snapshot(&a.u),snapshot(&b.u));
        step(&mut a.u,false);step(&mut b.u,true);
        assert_eq!(snapshot(&a.u),snapshot(&b.u));
        assert_eq!(balances(&a.u),wn);assert_eq!(balances(&b.u),wn);
        let litters=if matches!(name,"young"|"offphase"){0}else{1};
        assert_eq!(brood(&a.u,id).len(),litters);
        negatives.push(json!({"scenario":name,"stockBirths":litters,"sameBytesAndLineage":true,"wn":wn}));
    }
    // Recreate the original audited floating soil geometry with its same
    // first real stock draw, then demonstrate the actual world-phase loss.
    let (mut falling,_,pid,start)=make("floating_bed",seeds[0],3);
    let orig:Vec<_>=[X-2,X+2].iter().map(|&x|falling.idx(x,Y)).collect();
    let wp=balances(&falling.u);
    let id:Vec<_>=orig.iter().map(|&j|falling.u.life_trial.as_ref().unwrap().positions[j].unwrap()).collect();
    assert!(orig.iter().all(|&j|falling.u.cells[j+1].species==Species::Soil));
    step(&mut falling.u,false);
    assert_eq!(brood(&falling.u,pid).len(),1);
    falling.run(8);
    assert_eq!(balances(&falling.u),wp);
    assert_eq!(falling.u.test_fauna_tally[0],0);
    assert!(orig.iter().all(|&j|falling.u.cells[j+1].species!=Species::Soil));
    let trial=falling.u.life_trial.as_ref().unwrap();
    trial.audit(&falling.u);
    assert!(id.iter().all(|&j|trial.records[j].finish==Some((start+8,Outcome::Detached))));
    choose(false);
    println!("R109_GUARD {}",json!({"positive":positive,"negative":negatives,
       "replayedOldFloatingBed":{"sameStockBirth":1,"supportMoved":true,"originalGrassDetached":id.len(),"actualMeals":0,"wn":wp},
       "onlyIsolatedFixtures":true,"notOrdinaryEcologyOrRelease":true}));
}
