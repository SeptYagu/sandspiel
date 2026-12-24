
use std::cell::RefCell as ObsCell;
#[derive(Default)]
struct R244 { enabled:bool, appetite:bool, meals:[u64;5], calories:[u64;5],
    greens:[u64;4], raw:Vec<[u64;12]>, watched:Vec<(usize,usize,u16,u32,bool)> }
thread_local!{static R244_DATA:ObsCell<R244>=ObsCell::new(R244::default());}
pub(crate) fn begin(mode:&str){
 assert!(matches!(mode,"two"|"fixed"|"appetite"));set_field_arm(mode=="fixed");
 R244_DATA.with(|s|*s.borrow_mut()=R244{enabled:true,appetite:mode=="appetite",..Default::default()});
}
pub(crate) struct R244Mark {pub(crate) dose:Option<u8>,owner:usize,mite:usize,stamp:u16,wn:[u32;2],asks:u8}
fn physical_wn(u:&Universe,i:usize,j:usize)->[u32;2]{
 let(a,b)=crate::mineral_ledger::modeled_units(u.cells[i]);let(c,d)=crate::mineral_ledger::modeled_units(u.cells[j]);[a+c,b+d]
}
pub(crate) fn before(u:&Universe,i:usize,j:usize,grazes:bool)->Option<R244Mark>{
 let(enabled,appetite)=R244_DATA.with(|p|{let k=p.borrow();(k.enabled,k.appetite)});
 if (!enabled&&!is_candidate())||!grazes{return None;}
 let (a,b)=(u.cells[i],u.cells[j]);if a.species!=Mite||b.species!=Plant||b.ra>=46||a.ra>79{return None;}
 let needed=80-a.ra;let fixed_ok=b.ra>=36&&needed<=24;
 let appetite_ok=needed<=24&&b.ra>=22+needed;
 if (!fixed_ok&&!appetite_ok)||!botany::rooted_crown_can_keep_growing(u,j){return None;}
 let t=u.life_trial.as_ref()?;let owner=t.positions[j]?;let mite=t.positions[i]?;
 let dose=if appetite&&appetite_ok{Some(needed)}else if is_candidate()&&fixed_ok{Some(24)}else{None};
 Some(R244Mark{dose,owner,mite,stamp:u.birth[j],wn:physical_wn(u,i,j),asks:needed})
}
pub(crate) fn after_r244(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,mark:Option<R244Mark>){
 R244_DATA.with(|s|{
 let mut s=s.borrow_mut();if !s.enabled&&mark.is_none(){return;}
 let cat=match (a.species,b.species){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,_)=>3,(Predator,Mite)=>4,_=>return};
 let got=u.cells[i].ra.checked_sub(a.ra).expect("realistic net energy");
 s.meals[cat]+=1;s.calories[cat]+=u64::from(got);
 if a.species==Mite&&b.species==Plant {let k=if b.ra>=46{0}else if b.ra>=36{1}else if b.ra>=22{2}else{3};s.greens[k]+=1;}
 if let Some(m)=mark{
   let t=u.life_trial.as_ref().unwrap();let preserved=m.dose.is_some();
   assert_eq!(physical_wn(u,i,j),m.wn);assert_eq!(t.positions[i],Some(m.mite));
   if let Some(d)=m.dose{assert_eq!(t.positions[j],Some(m.owner));assert_eq!(u.birth[j],m.stamp);assert_eq!(got,d.min(100-a.ra));
     assert_eq!(u.cells[j].ra,b.ra-d);assert!(u.cells[i].ra>=80);
     if s.appetite{assert_eq!(d,m.asks);assert!(u.cells[j].ra>=22);assert_eq!(u.cells[i].ra,80);}
   }else{assert!(t.positions[j].is_none());assert_eq!(got,30.min(100-a.ra));}
   assert!(s.raw.len()<100000);s.raw.push([u.simulation_ticks as u64,m.owner as u64,j as u64,u64::from(m.stamp),m.mite as u64,u64::from(b.ra),u64::from(a.ra),u64::from(m.asks),u64::from(m.dose.unwrap_or(0)),u64::from(got),if preserved{u64::from(u.cells[j].ra)}else{0},u64::from(t.records[m.owner].birth)]);
   s.watched.push((m.owner,j,m.stamp,u.simulation_ticks,preserved));
 }});
}
pub(crate) fn snapshot(u:&Universe)->serde_json::Value{
 R244_DATA.with(|s|{
   let mut s=s.borrow_mut();let tr=u.life_trial.as_ref().unwrap();
   let checked:Vec<_>=s.watched.drain(..).map(|(id,j,born,when,keep)| {
      let same=u.cells[j].species==Plant&&tr.positions[j]==Some(id)&&u.birth[j]==born;
      let rooted=same && j%(u.height as usize)+1<(u.height as usize)&&u.cells[j+1].species==Species::Soil;
      [when as u64,id as u64,j as u64,u64::from(keep),u64::from(same),u64::from(rooted),if same{u64::from(u.cells[j].ra)}else{0}]
   }).collect();
   json!({"tick":u.simulation_ticks,"meals":s.meals,"calories":s.calories,"greenReserveBands":s.greens,"atNextDailySample":checked})
 })
}
pub(crate) fn events()->Vec<[u64;12]>{R244_DATA.with(|s|s.borrow().raw.clone())}
