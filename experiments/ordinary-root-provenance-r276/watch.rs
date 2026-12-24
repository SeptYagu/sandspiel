//! Test-only observation of real early original-seed grass support; no simulation mutation.
use super::*;
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::cell::RefCell;

#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Contact{root:usize,root_stamp:u16,substrate:usize,root_cell:Cell,substrate_cell:Cell}
#[derive(Clone,Debug,Serialize)]
struct Snapshot{seq:u64,tick:u32,parts:usize,engine_rooted:usize,tissues:Vec<(usize,u16)>,contacts:Vec<Contact>}
#[derive(Clone,Debug,Serialize)]
struct Departure{seq:u64,tick:u32,owner:usize,root:usize,root_stamp:u16,src:usize,dst:usize,substrate_cell:Cell,replacement:Cell,destination:Cell,root_remains:bool}
#[derive(Clone,Debug,Serialize)]
struct Loss{seq:u64,tick:u32,owner:usize,index:usize,stamp:u16,cell:Cell,cause:Outcome}
#[derive(Clone,Debug,Serialize)]
struct Terminal{owner:usize,seed:usize,birth:u32,tick:u32,last_rooted:Option<Snapshot>,last_direct:Option<Snapshot>,before_death:Option<Snapshot>,matching:Vec<Departure>,prior_losses:Vec<Loss>,classification:&'static str}
#[derive(Default,Serialize)]struct Owner{last_rooted:Option<Snapshot>,last_direct:Option<Snapshot>,unrooted:Option<Snapshot>,departures:Vec<Departure>,losses:Vec<Loss>}
#[derive(Default)]struct Watch{serial:u64,initial:u32,opening:usize,owners:BTreeMap<usize,Owner>,terminal:Vec<Terminal>}
thread_local!{static WATCH:RefCell<Option<Watch>>=RefCell::new(None);}

fn support(s:Species)->bool{matches!(s,Species::Soil|Species::Organic)}
fn adj(i:usize,h:usize,n:usize)->[Option<usize>;4]{[(i%h+1<h).then(||i+1),i.checked_sub(h),(i+h<n).then(||i+h),if i%h>0{Some(i-1)}else{None}]}
fn original(u:&Universe,i:usize,opening:usize,initial:u32)->Option<(usize,usize,u32)>{
 if u.cells[i].species!=Species::Plant{return None;}
 let t=u.life_trial.as_ref()?;let id=t.positions[i]?;let p=&t.records[id];let seed=p.parent?;
 if p.species==Species::Plant&&seed<opening&&t.records[seed].species==Species::Seed&&!p.arrival&&p.birth<=initial+4*super::super::climate::DAY_TICKS{Some((id,seed,p.birth))}else{None}
}
fn contact(u:&Universe,root:usize,substrate:usize)->Contact{Contact{root,root_stamp:u.birth[root],substrate,root_cell:u.cells[root],substrate_cell:u.cells[substrate]}}
fn contacts(u:&Universe,i:usize)->Vec<Contact>{adj(i,u.height as usize,u.cells.len())[..3].iter().flatten().copied().filter(|&j|support(u.cells[j].species)).map(|j|contact(u,i,j)).collect()}
pub(crate) fn begin(u:&Universe){let t=u.life_trial.as_ref().unwrap();WATCH.with(|w|{assert!(w.borrow_mut().replace(Watch{initial:u.simulation_ticks,opening:t.records.len(),..Default::default()}).is_none());});}

// Record the true paid original germination immediately after the Plant exists.
pub(crate) fn germinated(u:&Universe,i:usize){WATCH.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};let Some((id,_,_))=original(u,i,v.opening,v.initial)else{return;};let c=contacts(u,i);assert!(!c.is_empty());v.serial+=1;let s=Snapshot{seq:v.serial,tick:u.simulation_ticks,parts:1,engine_rooted:1,tissues:vec![(i,u.birth[i])],contacts:c};let o=v.owners.entry(id).or_default();o.last_rooted=Some(s.clone());o.last_direct=Some(s);});}

#[derive(Clone)]pub(crate) struct Pending{owner:usize,contact:Contact,dst:usize}
/// Only real Soil/Organic move/swaps, inspect actual contacts before the exchange.
pub(crate) fn before_move(u:&Universe,src:usize,dst:usize,swap:bool)->Vec<Pending>{WATCH.with(|w|{let b=w.borrow();let Some(v)=b.as_ref()else{return vec![];};let mut found=Vec::new();
 if u.simulation_ticks>v.initial+12*super::super::climate::DAY_TICKS{return found;}
 for (a,d,on)in [(src,dst,true),(dst,src,swap)]{if !on||!support(u.cells[a].species){continue;}
  // A real root contact can be above or laterally adjacent to this substrate.
  for i in adj(a,u.height as usize,u.cells.len())[1..].iter().flatten().copied(){
   if let Some((id,_,_))=original(u,i,v.opening,v.initial){found.push(Pending{owner:id,contact:contact(u,i,a),dst:d});}
  }
 }
 found
})}
pub(crate) fn after_move(u:&Universe,pending:Vec<Pending>){if pending.is_empty(){return;}WATCH.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};for p in pending{
 let c=p.contact;let root=c.root;if support(u.cells[c.substrate].species)||u.cells[p.dst].species!=c.substrate_cell.species{continue;}
 let root_remains=original(u,root,v.opening,v.initial).is_some_and(|(id,_,_)|id==p.owner)&&u.birth[root]==c.root_stamp;
 v.serial+=1;let seq=v.serial;v.owners.entry(p.owner).or_default().departures.push(Departure{seq,tick:u.simulation_ticks,owner:p.owner,root,root_stamp:c.root_stamp,src:c.substrate,dst:p.dst,substrate_cell:c.substrate_cell,replacement:u.cells[c.substrate],destination:u.cells[p.dst],root_remains});
}});}

/// Actual transport flood just before original unrooted tissue is converted to litter.
pub(crate) fn transport(u:&Universe,plants:&[usize],rooted:&[bool]){WATCH.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};if u.simulation_ticks>v.initial+12*super::super::climate::DAY_TICKS{return;}
 v.serial+=1;let seq=v.serial;let mut states:BTreeMap<usize,Snapshot>=BTreeMap::new();
 for &i in plants{if let Some((id,_,_))=original(u,i,v.opening,v.initial){let s=states.entry(id).or_insert(Snapshot{seq,tick:u.simulation_ticks,parts:0,engine_rooted:0,tissues:Vec::new(),contacts:Vec::new()});s.parts+=1;s.engine_rooted+=usize::from(rooted[i]);s.tissues.push((i,u.birth[i]));let c=contacts(u,i);if !c.is_empty(){assert!(rooted[i]);s.contacts.extend(c);}}}
 let t=u.life_trial.as_ref().unwrap();for (id,s) in states{assert_eq!(s.parts,t.records[id].parts[0]);let o=v.owners.entry(id).or_default();if s.engine_rooted>0{o.last_rooted=Some(s.clone());o.unrooted=None;}else{o.unrooted=Some(s.clone());}if !s.contacts.is_empty(){o.last_direct=Some(s);}}
});}

/// Existing lifetime removal before owner mutation. Partial bites do not call this hook.
pub(crate) fn lost(u:&Universe,i:usize,cause:Outcome){WATCH.with(|w|{let mut b=w.borrow_mut();let Some(v)=b.as_mut()else{return;};if u.simulation_ticks>v.initial+12*super::super::climate::DAY_TICKS{return;}
 let Some((id,seed,birth))=original(u,i,v.opening,v.initial)else{return;};let t=u.life_trial.as_ref().unwrap();let terminal=matches!(cause,Outcome::Detached)&&t.records[id].parts[0]==1;
 v.serial+=1;let seq=v.serial;let o=v.owners.entry(id).or_default();let loss=Loss{seq,tick:u.simulation_ticks,owner:id,index:i,stamp:u.birth[i],cell:u.cells[i],cause};
 if terminal{
  let last=o.last_rooted.clone();let before=o.unrooted.clone();let mut hits=Vec::new();let mut loss_hits=Vec::new();let mut total_contacts=0;
  if let (Some(l),Some(n))=(&last,&before){assert_eq!(n.tick,u.simulation_ticks);assert_eq!(n.engine_rooted,0);assert!(n.contacts.is_empty());
   total_contacts=l.contacts.len();for c in &l.contacts{
    // Must be the exact previously supported tissue and exact substrate position, no old-generation or radius approximation.
    if let Some(m)=o.departures.iter().rev().find(|e|e.seq>l.seq&&e.seq<n.seq&&e.root==c.root&&e.root_stamp==c.root_stamp&&e.src==c.substrate&&e.root_remains&&n.tissues.contains(&(c.root,c.root_stamp))){hits.push(m.clone());}
    else if let Some(e)=o.losses.iter().rev().find(|e|e.seq>l.seq&&e.seq<n.seq&&e.index==c.root&&e.stamp==c.root_stamp&&!matches!(e.cause,Outcome::Detached)&&!n.tissues.contains(&(c.root,c.root_stamp))){loss_hits.push(e.clone());}
   }
  }
  let classification=if total_contacts>0&&hits.len()==total_contacts{"all_last_direct_substrate_departures_observed"}else if total_contacts>0&&loss_hits.len()==total_contacts{"all_last_direct_tissues_removed_observed"}else if !hits.is_empty()||!loss_hits.is_empty(){"partial_direct_contact_loss_observed"}else if last.as_ref().is_some_and(|l|l.contacts.is_empty()){"previous_engine_rooted_without_own_direct_contact"}else if last.is_none(){"no_prior_rooted_observation"}else{"unresolved_direct_contact_loss"};
  v.terminal.push(Terminal{owner:id,seed,birth,tick:u.simulation_ticks,last_rooted:last,last_direct:o.last_direct.clone(),before_death:before,matching:hits,prior_losses:loss_hits,classification});
 }
 o.losses.push(loss);
});}
pub(crate) fn snapshot()->Value{WATCH.with(|w|{let v=w.borrow_mut().take().expect("missing trace");json!({"terminal":v.terminal,"originalOpening":v.opening,"tracked":v.owners.len(),"actualDepartureEvents":v.owners.values().map(|v|v.departures.len()).sum::<usize>(),"actualOwnTissueLossEvents":v.owners.values().map(|v|v.losses.len()).sum::<usize>(),"ownerTraces":v.owners})})}

// These are deliberately edited small physical fixtures, not field outcomes.
// The seed germination draw, Soil movement, feeding and root flood are native.
fn seed_fixture(with_mite:bool)->Scenario{
 let mut s=Scenario::new(7,7);s.set_with(3,4,Species::Soil,5,4);s.set(3,5,Species::Wall);s.set(3,3,Species::Seed);
 if with_mite{s.set_with(2,3,Species::Mite,20,botany::pack(0,0));}
 Trial::start(&mut s.u,false);begin(&s.u);
 for _ in 0..64{botany::step_cell(&mut s.u,3,3,100);if s.u.cells[s.idx(3,3)].species==Species::Plant{break;}}
 assert_eq!(s.u.cells[s.idx(3,3)].species,Species::Plant);s
}
#[test]
fn r276_actual_substrate_and_basal_tissue_loss_provenance(){
 for (fall,side)in [(true,false),(true,true),(false,false)]{
  let mut s=seed_fixture(false);let i=s.idx(3,3);let j=s.idx(3,4);let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  if side{s.set_with(2,3,Species::Soil,4,4);}botany::transport(&mut s.u);
  if fall{s.set(3,5,Species::Empty);}let before=s.u.ecology_stats();let rng=s.u.simulation_random_state();let c=s.u.cells[j];
  crate::species::update_soil(c,crate::SandApi{x:3,y:4,universe:&mut s.u});assert_eq!(s.u.simulation_random_state(),rng);
  botany::transport(&mut s.u);let budget=s.u.ecology_stats();assert_eq!((budget[25],budget[26]),(before[25],before[26]));let r=snapshot();let term=r["terminal"].as_array().unwrap();
  if fall&&!side{assert_eq!(term.len(),1);assert_eq!(term[0]["owner"],json!(id));assert_eq!(term[0]["classification"],"all_last_direct_substrate_departures_observed");assert_eq!(term[0]["matching"].as_array().unwrap().len(),1);}
  else{assert!(term.is_empty());assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(id));}
  assert_eq!(r["actualDepartureEvents"],json!(usize::from(fall)));
 }
 let mut s=seed_fixture(true);let root=s.idx(3,3);let leaf=s.idx(3,2);let mite=s.idx(2,3);let id=s.u.life_trial.as_ref().unwrap().positions[root].unwrap();
 // A two-tissue fixture with one true basal contact. Real native full eating then removes it.
 super::grow(&mut s.u,root,leaf,Species::Plant,false);s.u.cells[leaf]=Cell{species:Species::Plant,ra:30,rb:botany::pack(1,1),clock:s.u.generation};s.u.birth[leaf]=s.u.birth[root];
 botany::transport(&mut s.u);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[leaf],Some(id));s.u.cells[root].ra=30;s.u.cells[root].rb=botany::pack(0,0);
 let before=s.u.ecology_stats();crate::fauna::eat(&mut s.u,mite,root);assert_eq!(s.u.cells[root].species,Species::Empty);botany::transport(&mut s.u);let after=s.u.ecology_stats();assert_eq!((before[25],before[26]),(after[25],after[26]));
 let r=snapshot();let term=r["terminal"].as_array().unwrap();assert_eq!(term.len(),1);assert_eq!(term[0]["owner"],json!(id));assert_eq!(term[0]["classification"],"all_last_direct_tissues_removed_observed");assert_eq!(term[0]["prior_losses"][0]["cause"],"Eaten");
 println!("Actual paid original soil seed, actual support move / stable / alternate support and actual regular eaten basal tissue; strict attribution without field edits");
}
