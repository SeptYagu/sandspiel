use rand::Rng;
thread_local!{
 static R233_HITS:RefCell<[u32;16]>=const{RefCell::new([0;16])};
 static R233_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R233_SEEN:RefCell<BTreeSet<(u32,usize,usize)>>=const{RefCell::new(BTreeSet::new())};
 static R233_LOG:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
}
fn r233_mode(on:bool){R233_SEEN.with(|a|a.borrow_mut().clear());R233_HITS.with(|a|*a.borrow_mut()=[0;16]);R233_ON.with(|a|*a.borrow_mut()=Some(on));R233_LOG.with(|a|a.borrow_mut().clear());}
fn r233_hit(k:usize){R233_HITS.with(|a|a.borrow_mut()[k]+=1);}
fn r233_stats()->[u32;16]{R233_HITS.with(|a|*a.borrow())}
fn r233_enabled()->bool{R233_ON.with(|a|a.borrow().unwrap_or(false))}
fn r233_take()->Vec<Value>{R233_LOG.with(|a|std::mem::take(&mut *a.borrow_mut()))}
pub(crate) fn r233_head(u:&mut Universe,i:usize,e:&mut u8,w:&mut u8,n:&mut u8,chance:i32){
 use Species::*;
 if R233_ON.with(|a|a.borrow().is_none()){return;}
 let h=u.height as usize;let bed=u.cells[i+1];if !matches!(bed.species,Soil|Organic){r233_hit(0);return;}
 if u.temperatures[i+1]<=0{r233_hit(1);return;}if !u.shared_bed.r233_available(i){r233_hit(2);return;}
 let mut look=u.rng.clone();if look.gen_range(0..chance)!=0{r233_hit(14);return;}r233_hit(15);
 let adj=faces(i,h,u.cells.len());let blocked:Vec<_>=[adj[3],adj[1],adj[2]].iter().flatten().map(|&k|u.cells[k].species as u8).collect();
 assert!(blocked.iter().all(|&x|x!=Empty as u8));let tick=u.simulation_ticks;let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let born=tr.records[owner].birth;
 assert!(tr.records[owner].finish.is_none()&&tick-born>=7*DAY&&*e>=77&&*w>0&&*n>0);if !r233_enabled()&&!R233_SEEN.with(|a|a.borrow_mut().insert((tick/DAY,owner,i))){r233_hit(13);return;}let before=[*e,*w,*n];let mut seed=None;
 if r233_enabled(){
  assert_eq!(u.rng.gen_range(0..chance),0);assert_eq!(u.rng.position,look.position);
  *e-=30;*w-=1;*n-=1;let id=u.life_trial.as_mut().unwrap().r233_parked_child(i,tick);
  let c=crate::Cell{species:Seed,ra:30,rb:botany::pack(1,0),clock:u.generation.wrapping_add(1)};
  u.shared_bed.r233_crown(i,c,u.temperatures[i],lifecycle::stamp(tick),Some(id));assert_eq!(u.shared_bed.r233_id(i),Some(id));
  let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[i],Some(owner));assert_eq!(tr.records[id].parent,Some(owner));assert_eq!(tr.records[id].birth,tick);assert!(!tr.records[id].arrival);
  u.grass_mineral_flow.record(crate::grass_mineral_flow::Event::ReserveToSeed);u.grass_seed_birth_observation.record(tick,true);
  seed=Some(id);
 }
 R233_LOG.with(|a|a.borrow_mut().push(json!({"tick":tick,"owner":owner,"born":born,"src":i,"target":i,"stamp":u.birth[i],"before":before,"after":[*e,*w,*n],"bed":bed,"bedT":u.temperatures[i+1],"neighbors":blocked,"emptySlot":true,"seed":seed})));
}
fn r233_fixture(mode:u8,on:bool,seed:u32)->(String,Vec<Value>,Value){
 use Species::*;
 let mut s=Scenario::new(11,9);let(x,y)=(5,3);let i=s.idx(x,y);s.set_with(x,y,Plant,if mode==7{48}else{95},botany::pack(if mode==4{0}else{2},if mode==5{0}else{2}));
 s.set(x-1,y,Stone);s.set(x+1,y,Stone);s.set(x,y-1,Stone);
 if mode==1{s.set(x,y+1,Stone);}else if mode==13{s.set_with(x,y+1,Organic,botany::pack(3,3),0);}else{s.set_with(x,y+1,Soil,3,3);}
 if mode==2{s.set(x,y-1,Empty);}if mode==3{s.set(x-1,y,Fire);}
 if mode==12{s.set_with(x+1,y,Mite,41,0);}if mode==10{s.set_with(x,y-1,Seed,30,botany::pack(1,0));}
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
 if mode==10{assert!(crate::shared_bed::try_park(&mut s.u,i-1));s.set(x,y-1,Stone);}
 s.u.seed_initial_simulation(seed);s.u.restore_simulation_ticks(if mode==6{8}else{8*DAY+8});s.u.temperatures.fill(18);
 if mode==8{s.u.temperatures[i+1]=0;}if mode==11{s.u.temperatures[i]=-13;}
 s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();r233_mode(on);let budget=s.u.ecology_stats()[25..=26].to_vec();let parent=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
 botany::step_cell(&mut s.u,x,y,if mode==9{0}else{100});let ev=r233_take();assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());s.u.life_trial.as_ref().unwrap().audit(&s.u);
 let hash=full_field_state(&s.u);let mut witness=Value::Null;
 if on && !ev.is_empty(){
  let child=s.u.shared_bed.r233_id(i).unwrap();assert_eq!(Some(parent),s.u.life_trial.as_ref().unwrap().positions[i]);
  // Existing checkpoint can round-trip one full-sized infant's real cell/temp/stamp, without a new save type.
  let words=s.u.shared_bed_checkpoint();assert_eq!(words.len(),3);assert_eq!(words[0],i as u32);assert_eq!(words[1].to_le_bytes()[0],Seed as u8);
  if mode==12 {
   // The actual living mite was included in both initial native fixtures, never substituted after the payment.
   let k=s.idx(x+1,y);assert_eq!(s.u.cells[k].species,Mite);
   let budget=s.u.ecology_stats()[25..=26].to_vec();assert!(crate::shared_bed::consume(&mut s.u,k,i));assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
   let tr=s.u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[i],Some(parent));assert_eq!(tr.records[child].finish,Some((s.u.simulation_ticks,Outcome::Eaten)));tr.audit(&s.u);witness=json!({"seed":child,"eaten":true,"host":parent});
  } else {
   // Physically remove only the authored overhead stone. Never move or replace the parent/seed. Ordinary bank handles emergence.
   s.set(x,y-1,Empty);let budget=s.u.ecology_stats()[25..=26].to_vec();let bedw=s.u.cells[i+1];let mut germ=None;
   for _ in 0..512{crate::shared_bed::step(&mut s.u);s.u.generation=s.u.generation.wrapping_add(1);if s.u.cells[i-1].species==Plant {germ=s.u.life_trial.as_ref().unwrap().positions[i-1];break;}}
   let germ=germ.unwrap();let tr=s.u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[i],Some(parent));assert_eq!(tr.records[germ].parent,Some(child));assert_eq!(tr.records[child].finish,Some((s.u.simulation_ticks,Outcome::Germinated)));tr.audit(&s.u);
   let after=s.u.cells[i+1];if bedw.species==Soil{assert_eq!((bedw.ra,bedw.rb),(after.ra+1,after.rb+1));}else{assert_eq!((botany::nutrient(bedw.ra),botany::water(bedw.ra)),(botany::nutrient(after.ra)+1,botany::water(after.ra)+1));}
   assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());witness=json!({"seed":child,"actualDaughter":germ,"host":parent,"bedDebits":[1,1]});
  }
 }else if (1..=11).contains(&mode){assert!(ev.is_empty());}
 (hash,ev,witness)
}
#[test] #[ignore]
fn r233_actual_parked_birth(){
 let(mut first,mut miss)=(None,None);let mut rows=Vec::new();
 for s in 1..=1500{let(a,p,_)=r233_fixture(0,false,s);let(b,q,w)=r233_fixture(0,true,s);if p.is_empty(){assert!(q.is_empty());assert_eq!(a,b);miss.get_or_insert(s);}else{assert_ne!(a,b);assert_eq!((p.len(),q.len()),(1,1));if first.is_none(){first=Some(s);rows.push(json!({"mode":0,"rng":s,"base":p,"pocket":q,"released":w}));}}if first.is_some()&&miss.is_some(){break;}}
 let s=first.unwrap();rows.push(json!({"normalMiss":miss.unwrap()}));
 for mode in 1..=11{let(a,p,_)=r233_fixture(mode,false,s);let(b,q,_)=r233_fixture(mode,true,s);assert_eq!((a,p),(b,q));rows.push(json!({"mode":mode,"exact":true}));}
 for mode in [12,13]{let(a,p,_)=r233_fixture(mode,false,s);let(b,q,w)=r233_fixture(mode,true,s);assert_ne!(a,b);assert_eq!((p.len(),q.len()),(1,1));rows.push(json!({"mode":mode,"base":p,"pocket":q,"released":w}));}
 fs::write(env::var("R233_GUARD").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
