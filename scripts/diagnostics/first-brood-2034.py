"""Test harness instrumentation only. Never edit, compile or ship production files."""
import sys,pathlib
src=pathlib.Path(sys.argv[1])/'crate/src'
def once(s,a,b):
    assert s.count(a)==1,(a,s.count(a))
    return s.replace(a,b)
p=src/'lifetime.rs'
s=p.read_text()
head,body=s.split('fn organic_substrate_source_sink_screen()')
body=once(body,'for seed in [269,317,443,509,607,733] {','for seed in if std::env::var("PANEL").unwrap()=="holdout"{[811,907,1009,1151,1201,1361]}else{[269,317,443,509,607,733]} {')
body=once(body,'s.u.habitat.fungal_arrival_trial=Some(0); // unchanged stock arrival in both arms','''// Only the separately labelled moisture challenge alters fixture setup; in each paired arm the budget is identical.
            let moisture=std::env::var("MOIST").unwrap();
            if moisture!="stock" {
                let water=match moisture.as_str(){"dry"=>1,"wet"=>super::soil::CAPACITY,_=>unreachable!()};
                for c in s.u.cells.iter_mut(){if c.species==Species::Soil{c.rb=water;}}
            }
            first_brood::reset();
            s.u.habitat.fungal_arrival_trial=Some(0); // unchanged stock arrival in both arms''')
body=once(body,'println!("SHARED_EVENTS ','''println!("FIRST_BROOD {}",serde_json::json!({"season":season,"off":no_expiry,"seed":seed,"scene":scene,"day_ticks":DAY_TICKS,"rows":first_brood::collect(&s.u)}));
            println!("SHARED_EVENTS ''')
s=head+'fn organic_substrate_source_sink_screen()'+body
s+=r'''
#[cfg(test)]
pub(crate) mod first_brood {
 use super::*;
 use std::{cell::RefCell,collections::BTreeMap};
 #[derive(Default,serde::Serialize)]
 struct Meter {
    first:[Option<u32>;7], // mature, window, ready, won, first birth, first dry attempt, first energy-limited attempt (all ages in ticks)
    n:[u32;9], // young turns, mature turns, old/expired turns, brood branch mature, mature window, ready, scheduled, won, born (until first brood inclusive)
    mask:[u32;16], // actual failed-resource/temperature masks, at real, mature, evaluated in-window decisions
    deficit_e:u32,
    // per chronological day of age: mature turns, windows reached, ready, scheduled, won, birth
    by_age:[[u32;6];13],
 }
 thread_local!{static M:RefCell<BTreeMap<usize,Meter>>=RefCell::new(Default::default());}
 pub(super) fn reset(){M.with(|m|m.borrow_mut().clear());}
 pub(crate) fn mark(u:&Universe,i:usize,evt:usize,flags:usize,def:u32){
    if u.cells[i].species!=Predator{return;}
    if let Some(t)=&u.life_trial{
      let id=t.positions[i].expect("untracked predator");let r=&t.records[id];
      if r.last_brood.is_some(){return;}
      let age=u.simulation_ticks-r.birth;let bin=(age/DAY_TICKS).min(12) as usize;
      M.with(|m|{let mut m=m.borrow_mut();let e=m.entry(id).or_default();e.n[evt]+=1;
        if evt==1{e.first[0].get_or_insert(age);e.by_age[bin][0]+=1;}
        if evt==4{e.first[1].get_or_insert(age);e.mask[flags]+=1;e.deficit_e+=def;e.by_age[bin][1]+=1;
          if flags&1!=0{e.first[5].get_or_insert(age);} if flags&2!=0{e.first[6].get_or_insert(age);}}
        if evt==5{e.first[2].get_or_insert(age);e.by_age[bin][2]+=1;}
        if evt==6{e.by_age[bin][3]+=1;}
        if evt==7{e.first[3].get_or_insert(age);e.by_age[bin][4]+=1;}
        if evt==8{e.first[4].get_or_insert(age);e.by_age[bin][5]+=1;}
      });
    }
 }
 pub(super) fn collect(u:&Universe)->Vec<serde_json::Value>{
   let trial=u.life_trial.as_ref().unwrap();
   let mut broods:BTreeMap<usize,Vec<u32>>=BTreeMap::new();
   for r in trial.records.iter().filter(|x|x.species==Predator){
      if let Some(pid)=r.parent {broods.entry(pid).or_default().push(r.birth);}
   }
   M.with(|map|{
     let map=map.borrow();let zero=Meter::default();
     trial.records.iter().enumerate().filter(|(_,r)|r.species==Predator).map(|(id,r)|{
       let e=map.get(&id).unwrap_or(&zero);let kids=broods.get(&id);
       assert_eq!(e.first[4],kids.and_then(|ks|ks.iter().min()).map(|v|v-r.birth));
       assert_eq!(e.n[4],e.mask.iter().sum::<u32>());assert_eq!(e.n[5],e.mask[0]);
       let now=u.simulation_ticks;
       serde_json::json!({"id":id,"parent":r.parent,"arrival":r.arrival,"tickBorn":r.birth,"ageEnd":r.finish.map_or(now,|v|v.0)-r.birth,
         "end":r.finish.map(|v|format!("{:?}",v.1)),"broods":kids.map_or(0,Vec::len),"meter":e})
     }).collect()
   })
 }
}
'''
p.write_text(s)
p=src/'fauna.rs'
s=p.read_text()
s=once(s,'    let mature=matches!(stage,Stage::Mature);','''    #[cfg(test)] super::lifetime::first_brood::mark(u,i,match stage{Stage::Young=>0,Stage::Mature=>1,_=>2},0,0);
    let mature=matches!(stage,Stage::Mature);''')
s=once(s,'    // More opportunities for the prey population to recover after a dry','''    #[cfg(test)] if c.species==Species::Predator && mature {
        use super::lifetime::first_brood::mark;
        mark(u,i,3,0,0);
        if !paced || brood_window(c.species,u.birth[i],u.simulation_ticks,frequent_mites) {
          let min_e:u8=if prey_recovery{56}else if generous{72}else{85};
          let flags=usize::from(water(a.rb)==0)+2*usize::from(a.ra<min_e)+4*usize::from(nutrient(a.rb)==0)
            +8*usize::from(!(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t));
          mark(u,i,4,flags,min_e.saturating_sub(a.ra).into());
          if ready{mark(u,i,5,0,0);}if scheduled{mark(u,i,6,0,0);}
        }
    }
    // More opportunities for the prey population to recover after a dry''')
s=once(s,'        // Only an adult leaving a cell behind can displace living tissue.','''        #[cfg(test)] super::lifetime::first_brood::mark(u,i,7,0,0);
        // Only an adult leaving a cell behind can displace living tissue.''')
s=once(s,'fn reproduce(u:&mut Universe,i:usize,j:usize) {','''fn reproduce(u:&mut Universe,i:usize,j:usize) {
    #[cfg(test)] super::lifetime::first_brood::mark(u,i,8,0,0);''')
p.write_text(s)
