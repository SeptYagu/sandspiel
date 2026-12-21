//! Test-only R59: original mature emit slot, thinner startup energy only.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{climate,fauna,shared_bed,Cell,Species,Universe};
use self::Species::{Empty,Gas,Mite,Plant,Seed,Soil,Wall};
use std::cell::Cell as Flag;
thread_local!{static ON:Flag<bool>=Flag::new(false);}
pub(crate) fn enabled()->bool{ON.with(Flag::get)}
fn arm(v:bool){ON.with(|f|f.set(v));}
fn owner(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().unwrap().positions[i]}
fn ledger(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn world_image(u:&Universe)->(Vec<Cell>,Vec<i16>,Vec<u16>,Vec<u32>,Vec<u32>,Vec<u32>,Trial){
 (u.cells.clone(),u.temperatures.clone(),u.birth.clone(),u.simulation_random_state(),ledger(u),
   u.grass_seed_birth_observation(),u.life_trial.as_ref().unwrap().clone())
}
const X:usize=4;const Y:usize=6;
fn garden(rng:u32,k:usize)->Scenario{
 let mut s=Scenario::new(11,12);
 s.u.seed_initial_simulation(rng);s.u.test_generous_ecology=k!=4;
 s.set_with(X,Y,Plant,if k==2{51}else{82},botany::pack(2,if k==1{0}else{1}));
 s.set(X,Y-1,Gas);s.set(X-1,Y,Wall);
 if k==3{s.set(X+1,Y,Wall);}
 for a in X-1..=X+2 {
  s.set_with(a,Y+1,Soil,5,4);s.set(a,Y+2,Wall);
 }
 s.u.temperatures.fill(20);
 let i=s.idx(X,Y);
 // Real stock daylight and standard stage. No birth-age limit bypass.
 let now=(DAY_TICKS..2*DAY_TICKS).step_by(8).find(|&at|climate::daylight(at)>=95).unwrap();
 if k==5{s.u.restore_simulation_ticks(now);}
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
 if k!=5{s.u.restore_simulation_ticks(now);}
 if k==6{s.u.temperatures[i]=0;}
 if k==7{s.u.temperatures[i]=56;}
 s
}
fn select(s:&mut Scenario,on:bool){
 let light=climate::light_at(&s.u,X,Y);
 // A real Gas cell transmits the ordinary current daylight but is
 // not Empty, leaving the legitimate wet side placement as first choice.
 assert!(light>=botany::LIGHT_MIN);
 arm(on);
 botany::step_cell(&mut s.u,X,Y,light);
}
fn feeding(e:u8)->(Cell,Cell,Vec<u32>,Vec<u32>){
 let mut s=Scenario::new(7,8);s.u.seed_initial_simulation(17091);
 s.set_with(2,2,Mite,30,botany::pack(0,0));s.set_with(2,3,Seed,e,botany::pack(1,0));
 let i=s.idx(2,2);let j=s.idx(2,3);
 let l=ledger(&s.u);let rng=s.u.simulation_random_state();
 fauna::eat(&mut s.u,i,j);
 assert_eq!(ledger(&s.u),l);assert_eq!(s.u.simulation_random_state(),rng);
 (s.u.cells[i],s.u.cells[j],l,rng)
}
fn paid_seed_codec(e:u8){
 let mut s=Scenario::new(9,10);
 s.set_with(3,3,Seed,e,botany::pack(1,0));
 s.set_with(3,4,Plant,55,botany::pack(2,1));
 s.set_with(3,5,Soil,5,4);
 let i=s.idx(3,3);let host=s.idx(3,4);let orig=s.u.cells[host];let w=ledger(&s.u);
 lifecycle::born(&mut s.u,i);
 assert!(shared_bed::try_park(&mut s.u,i));
 let words=s.u.shared_bed_checkpoint();
 assert_eq!(words.len(),3);assert_eq!(words[0] as usize,host);
 assert_eq!(words[1].to_le_bytes()[..3],[Seed as u8,e,1]);
 assert_eq!(s.u.cells[host],orig);assert_eq!(s.u.cells[i].species,Empty);assert_eq!(ledger(&s.u),w);
 assert!(s.u.restore_shared_bed_checkpoint(words.clone()));assert_eq!(s.u.shared_bed_checkpoint(),words);
 assert_eq!(ledger(&s.u),w);
}
#[test]
fn grass_seed_branch_energy_r59_guard(){
 let xs=(1..=128u32).filter(|&r|{
   let mut s=garden(r,0);select(&mut s,false);
   s.u.cells[s.idx(X+1,Y)].species==Seed
 }).take(2).collect::<Vec<_>>();
 assert_eq!(xs.len(),2,"ordinary paid branch has no deterministic seed draw");
 for &r in &xs {
   let mut a=garden(r,0);let mut b=garden(r,0);
   assert_eq!(world_image(&a.u),world_image(&b.u));
   let i=a.idx(X,Y);let j=a.idx(X+1,Y);
   let initial=ledger(&a.u);let mother=owner(&a.u,i).unwrap();let before_stamp=a.u.birth[i];
   assert!(matches!(lifecycle::stage_at(&a.u,i),lifecycle::Stage::Mature));
   select(&mut a,false);select(&mut b,true);
   assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
   assert_eq!(a.u.grass_seed_birth_observation(),b.u.grass_seed_birth_observation());
   assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(a.u.birth,b.u.birth);
   assert_eq!(a.u.birth[i],before_stamp);assert_eq!(b.u.birth[i],before_stamp);
   let id=owner(&a.u,j).unwrap();assert_eq!(owner(&b.u,j),Some(id));assert_ne!(id,mother);
   assert_eq!((owner(&a.u,i),owner(&b.u,i)),(Some(mother),Some(mother)));
   for s in [&a,&b].iter().copied(){
     let t=s.u.life_trial.as_ref().unwrap();
     assert_eq!(t.records[id].parent,Some(mother));assert!(!t.records[id].arrival);
     assert_eq!(t.records[id].birth,s.u.simulation_ticks);t.audit(&s.u);
   }
   assert_eq!(a.u.cells[j].species,Seed);assert_eq!(b.u.cells[j].species,Seed);
   assert_eq!((a.u.cells[j].ra,b.u.cells[j].ra),(30,12));
   assert_eq!(a.u.cells[j].ra+a.u.cells[i].ra,b.u.cells[j].ra+b.u.cells[i].ra);
   assert_eq!(b.u.cells[i].ra-a.u.cells[i].ra,18);
   assert_eq!(a.u.cells[i].rb,b.u.cells[i].rb);assert_eq!(a.u.cells[j].rb,b.u.cells[j].rb);
   assert_eq!(a.u.cells[i+1],b.u.cells[i+1]);assert_eq!(a.u.cells[j+1],b.u.cells[j+1]);
   assert_eq!(ledger(&a.u),initial);assert_eq!(ledger(&b.u),initial);
   for k in 1..=7 {
     let mut x=garden(r,k);let mut y=garden(r,k);
     select(&mut x,false);select(&mut y,true);
     assert_eq!(world_image(&x.u),world_image(&y.u),"negative {}",k);
   }
   // Start no more treatment events during this local follow-through.
   // Both standards are already physically paid; run actual global ecology.
   arm(false);a.run(320);b.run(320);
   for s in [&a,&b].iter().copied(){
     let t=s.u.life_trial.as_ref().unwrap();
     assert_eq!(t.records[id].finish.map(|u|u.1),Some(lifecycle::Outcome::Germinated));
     let daughter=t.records.iter().position(|r|r.parent==Some(id)&&r.species==Plant&&r.living()).unwrap();
     let h=s.h;
     assert!(t.positions.iter().enumerate().any(|(p,&k)|{
       if k!=Some(daughter)||s.u.cells[p].species!=Plant{return false;}
       let neighbors=[(p%h+1<h).then(||p+1),p.checked_sub(h),(p+h<s.w*h).then(||p+h)];
       neighbors.iter().flatten().any(|&q|matches!(s.u.cells[q].species,Soil|Species::Organic))
     }));
     assert_eq!(ledger(&s.u),initial);t.audit(&s.u);
   }
 }
 paid_seed_codec(30);paid_seed_codec(12);
 assert_eq!(feeding(30),feeding(12));
 println!("GRASS_SEED_ENERGY_R59_GUARD actual_pairs=2 negatives=7 cost30and12 same_water_mineral_rng_ancestry both_germinated_320t unchanged_mite_food standard_bank");
}

// State is strictly test-only. Micro guard leaves ACTIVE false. Field
// cohort receipts use genuine tracked parent/child/target per actual emit.
use std::{cell::RefCell,collections::BTreeSet};
use serde::Serialize;
#[derive(Clone,Serialize)]
struct Grant {
    tick:u32,seed:usize,mother:usize,src:usize,dst:usize,
    age_stamp:u16,old:bool,charge:u8,from:(u8,u8,u8),left:(u8,u8,u8),carried_w:u8,
}
#[derive(Default)]
struct Audit {active:bool,start:u32,meals:[u64;6],precip:[u64;2],events:Vec<Grant>}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){
    arm(on);A.with(|a|*a.borrow_mut()=Audit{active:true,start,..Audit::default()});
}
pub(crate) fn rain(frozen:bool){A.with(|r|{let mut a=r.borrow_mut();if a.active{a.precip[usize::from(frozen)]+=1;}});}
pub(crate) fn bite(s:Species){
    use self::Species::{Fungus,TreeLeaf,TreeSeed};
    let j=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,Mite=>5,_=>5};
    A.with(|r|{let mut a=r.borrow_mut();if a.active{a.meals[j]+=1;}});
}
pub(super) fn meal_types()->[u64;6]{A.with(|a|a.borrow().meals)}
pub(super) fn climate_bodies()->[u64;2]{A.with(|a|a.borrow().precip)}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,from:(u8,u8,u8),charge:u8,left:(u8,u8,u8)){
    A.with(|q|{
        let mut a=q.borrow_mut();if !a.active{return;}
        let t=u.life_trial.as_ref().unwrap();
        let mother=t.positions[i].unwrap();let seed=t.positions[j].unwrap();
        let m=&t.records[mother];let s=&t.records[seed];
        assert!(m.living()&&m.species==Plant&&m.birth<=u.simulation_ticks);
        assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature|lifecycle::Stage::Old));
        assert!(mother<seed&&s.species==Seed&&!s.arrival&&s.parent==Some(mother)&&s.birth==u.simulation_ticks);
        let w=u8::from(from.1>0);
        assert_eq!(charge,if enabled(){12}else{30});
        assert!(from.0>=77&&from.2>0);
        assert_eq!(left,(from.0-charge,from.1-w,from.2-1));
        assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Seed,charge,botany::pack(w,0)));
        assert_eq!(u.birth[j],lifecycle::stamp(u.simulation_ticks));
        a.events.push(Grant{tick:u.simulation_ticks,seed,mother,src:i,dst:j,age_stamp:u.birth[i],
            old:matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Old),charge,from,left,carried_w:w});
    })
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    A.with(|q|{
        let a=q.borrow();
        let n=a.events.iter().map(|e|e.seed).collect::<BTreeSet<_>>();
        let mothers=a.events.iter().map(|e|e.mother).collect::<BTreeSet<_>>();
        assert_eq!(n.len(),a.events.len());
        for x in &a.events{
            let s=&t.records[x.seed];let m=&t.records[x.mother];
            assert_eq!((s.species,s.parent,s.birth,s.arrival),(Seed,Some(x.mother),x.tick,false));
            assert!(m.finish.is_none_or(|e|e.0>=x.tick));
        }
        println!("BRANCH_ENERGY_TOTAL {}",serde_json::json!({"on":enabled(),"start":a.start,"end":u.simulation_ticks,
            "count":a.events.len(),"unique":mothers.len(),"first":a.events.first().map(|e|e.tick)}));
        for x in &a.events{println!("BRANCH_ENERGY_EMIT {}",serde_json::json!(x));}
    });
}
