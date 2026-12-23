// Test-only finite descent of a real unrooted living grass body; no seed/reproduction or terrain change.
thread_local!{
 static R229_MODE:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R229_LOG:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R229_MOVED:RefCell<(u32,BTreeMap<usize,(usize,usize)>)>=const{RefCell::new((0,BTreeMap::new()))};
}
fn r229_mode(b:bool){R229_MODE.with(|v|*v.borrow_mut()=Some(b));R229_LOG.with(|v|v.borrow_mut().clear());R229_MOVED.with(|v|*v.borrow_mut()=(0,BTreeMap::new()));}
fn r229_enabled()->bool{R229_MODE.with(|v|v.borrow().unwrap_or(false))}
fn r229_take()->Vec<Value>{R229_LOG.with(|v|std::mem::take(&mut *v.borrow_mut()))}
pub(crate) fn r229_fell_this_tick(t:u32,i:usize)->bool{R229_MOVED.with(|p|{let q=p.borrow();q.0==t&&q.1.contains_key(&i)})}
pub(crate) fn r229_transport(u:&mut Universe,plants:&[usize],rooted:&[bool]){
 use Species::*;
 if R229_MODE.with(|v|v.borrow().is_none()){return;}
 let on=r229_enabled();let tick=u.simulation_ticks;let h=u.height as usize;let len=u.cells.len();
 let previous=R229_MOVED.with(|v|std::mem::replace(&mut *v.borrow_mut(),(tick,BTreeMap::new())));
 for (i,(owner,idx)) in previous.1 {
  if rooted[i]&&u.cells[i].species==Plant&&u.life_trial.as_ref().unwrap().positions[i]==Some(owner){
   assert!(previous.0<tick);R229_LOG.with(|l|l.borrow_mut()[idx]["rootAgainAt"]=json!(tick));
  }
 }
 let hazard=|k:usize|{
    let t=u.temperatures[k];
    !(-12..=55).contains(&t)||faces(k,h,len).iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava))
 };
 // Freeze geometry before ordinary detachment creates litter elsewhere. Isolated cells cannot share source/destination.
 let mut plans=Vec::new();
 for &i in plants {
  if rooted[i]||i%h+1>=h||u.cells[i].species!=Plant{continue;}
  let j=i+1;let c=u.cells[i];
  if c.ra<2||u.cells[j].species!=Empty||u.shared_bed.r229_claim(i)||u.shared_bed.r229_claim(j)
     ||matches!(lifecycle::stage_at(u,i),crate::lifecycle::Stage::Expired)||hazard(i)||hazard(j){continue;}
  let ns=faces(i,h,len);
  if ns.iter().flatten().any(|&n|u.cells[n].species==Plant){continue;}
  let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let rec=&tr.records[owner];
  assert!(rec.finish.is_none());assert_eq!(rec.species,Plant);
  plans.push((i,owner,rec.parent,rec.birth,rec.parts[0]==1,c,u.birth[i],u.temperatures[i],u.temperatures[j]));
 }
 for (i,owner,parent,born,unique,c,stamp,ts,td) in plans {
  let j=i+1;assert_eq!(u.cells[i],c);assert_eq!(u.cells[j].species,Empty);
  let idx=R229_LOG.with(|l|{let mut l=l.borrow_mut();let n=l.len();l.push(json!({"tick":tick,"owner":owner,"parent":parent,"born":born,"wholeOne":unique,"src":i,"dst":j,"stamp":stamp,"heat":[ts,td],"energy":c.ra,"reserves":c.rb,"actual":on,"rootAgainAt":null}));n});
  if on {
   let mut next=c;next.ra-=1;
   crate::SandApi{x:(i/h) as i32,y:(i%h) as i32,universe:u}.move_to(0,1,next,true);
   let tr=u.life_trial.as_ref().unwrap();let rec=&tr.records[owner];assert!(rec.finish.is_none());
   assert_eq!((tr.positions[i],tr.positions[j],rec.birth,rec.parent),(None,Some(owner),born,parent));
   assert_eq!((u.cells[i].species,u.cells[j].species,u.cells[j].ra,u.cells[j].rb,u.birth[j],u.temperatures[i],u.temperatures[j]),(Empty,Plant,c.ra-1,c.rb,stamp,td,ts));
   R229_MOVED.with(|p|assert!(p.borrow_mut().1.insert(j,(owner,idx)).is_none()));
  }
 }
}
fn r229_fixture(mode:u8,on:bool)->(String,Vec<Value>,bool){
 use Species::*;
 let mut s=Scenario::new(11,10);let (x,y)=(4,3);let i=s.idx(x,y);
 s.set_with(x,y,Seed,30,0);s.set_with(x,y+1,Soil,8,3);s.set(x,y+4,Wall);
 if mode==7{s.set_with(x+1,y-1,Seed,30,0);}
 if mode==8{s.set_with(x+1,y,Plant,55,botany::pack(2,2));}
 s.u.seed_initial_simulation(40417837);s.u.temperatures.fill(18);s.u.temperatures[i+2]=22;
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
 let seed=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
 for _ in 0..64 {
  if s.u.cells[i].species==Plant{break;}
  s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();botany::step_cell(&mut s.u,x,y,100);
 }
 assert_eq!(s.u.cells[i].species,Plant);
 let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[owner].parent,Some(seed));
 if mode==7{
  let p=s.idx(x+1,y-1);let c=s.u.cells[p];crate::SandApi{x:(x+1)as i32,y:(y-1)as i32,universe:&mut s.u}.move_to(-1,0,c,true);
  assert!(crate::shared_bed::try_park(&mut s.u,i-1));assert!(s.u.shared_bed.r229_claim(i));
 }
 if mode!=1{let c=s.u.cells[i+1];crate::SandApi{x:x as i32,y:(y+1)as i32,universe:&mut s.u}.move_to(0,2,c,true);}
 if mode==2{s.set(x,y+1,Stone);}
 if mode==3{s.set(x,y+1,Water);}
 if mode==4{s.u.cells[i].ra=1;}
 if mode==5{s.u.temperatures[i]=-30;}
 if mode==6{s.set(x+1,y+1,Fire);}
 if mode==9{s.u.restore_simulation_ticks(60*DAY);}
 r229_mode(on);let budget=s.u.ecology_stats()[25..=26].to_vec();
 for k in 0..3{
  s.u.simulation_ticks+=8;s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
  let rng=s.u.simulation_random_state();
  botany::transport(&mut s.u);assert_eq!(s.u.simulation_random_state(),rng);
  if mode==0&&on&&k<2{
   let j=i+k+1;assert_eq!(s.u.life_trial.as_ref().unwrap().positions[j],Some(owner));let now=s.u.cells[j];
   s.u.marks.clear();botany::step_cell(&mut s.u,x,y+k+1,100);assert_eq!(s.u.cells[j],now);assert_eq!(s.u.simulation_random_state(),rng);
  }
  assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());s.u.life_trial.as_ref().unwrap().audit(&s.u);
 }
 let re=s.u.life_trial.as_ref().unwrap().records[owner].finish.is_none();
 if mode==0 {assert_eq!(re,on);if on{let (root,food,_)=rooted_food(&s);assert!(root.contains(&owner)&&food.contains(&owner));}else{assert_eq!(s.u.life_trial.as_ref().unwrap().records[owner].finish.unwrap().1,Outcome::Detached);}}
 (full_field_state(&s.u),r229_take(),re)
}
#[test] #[ignore]
fn r229_rootless_descent_guard(){
 let mut rows=Vec::new();for mode in 0..=9{
  let (a,ea,la)=r229_fixture(mode,false);let (b,eb,lb)=r229_fixture(mode,true);
  if mode==0 {assert!(!la&&lb);assert_ne!(a,b);assert_eq!((ea.len(),eb.len()),(1,2));assert!(eb[0]["rootAgainAt"].is_null());assert!(eb[1]["rootAgainAt"].as_u64().is_some());assert_eq!(eb[0]["owner"],eb[1]["owner"]);assert_eq!(eb[0]["dst"],eb[1]["src"]);rows.push(json!({"mode":0,"base":ea,"fall":eb}));}
  else{assert_eq!((a,ea.clone(),la),(b,eb,lb));assert!(ea.is_empty());rows.push(json!({"mode":mode,"exact":true}));}
 }
 fs::write(env::var("R229_GUARD").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
