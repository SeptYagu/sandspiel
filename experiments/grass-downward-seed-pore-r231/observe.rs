use rand::Rng;
thread_local!{
 static R231_HITS:RefCell<[u32;16]>=const{RefCell::new([0;16])};
 static R231_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R231_LOG:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R231_PENDING:RefCell<Option<(usize,usize,u32,Vec<u32>)>>=const{RefCell::new(None)};
}
pub(crate) fn r231_hit(k:usize){if R231_ON.with(|a|a.borrow().is_some()){R231_HITS.with(|a|a.borrow_mut()[k]+=1);}}
fn r231_stats()->[u32;16]{R231_HITS.with(|a|*a.borrow())}
fn r231_mode(on:bool){R231_HITS.with(|a|*a.borrow_mut()=[0;16]);R231_ON.with(|a|*a.borrow_mut()=Some(on));R231_LOG.with(|a|a.borrow_mut().clear());R231_PENDING.with(|a|*a.borrow_mut()=None);}
fn r231_enabled()->bool{R231_ON.with(|a|a.borrow().unwrap_or(false))}
fn r231_take()->Vec<Value>{assert!(R231_PENDING.with(|a|a.borrow().is_none()));R231_LOG.with(|a|std::mem::take(&mut *a.borrow_mut()))}
pub(crate) fn r231_offer(u:&Universe,i:usize,j:usize,e:u8,a:u8,n:u8,chance:i32)->Option<usize>{
 if R231_ON.with(|a|a.borrow().is_none())||crate::lifecycle::age(u.simulation_ticks,u.birth[i])<57{return None;}
 let mut look=u.rng.clone();if look.gen_range(0..chance)!=0{r231_hit(14);return None;}r231_hit(15);
 let expected=vec![look.position as u32,(look.position>>32)as u32,u.generation as u32];let h=u.height as usize;let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let t=u.simulation_ticks;
 assert_eq!(j,i+1);assert!(j%h+1<h);assert!(a>0&&n>0&&e>=77&&tr.records[owner].finish.is_none());

 // Explicit geometrical checks use the true existing four-faced algorithm, not wrapped coordinates.
 let adj=faces(i,h,u.cells.len());let blocked:Vec<_>=[adj[3],adj[1],adj[2]].iter().flatten().map(|&k|u.cells[k].species as u8).collect();assert!([adj[3],adj[1],adj[2]].iter().flatten().all(|&k|u.cells[k].species!=Species::Empty));
 let bed=u.cells[j+1];let stamp=u.birth[i];let on=r231_enabled();
 R231_LOG.with(|w|w.borrow_mut().push(json!({"tick":t,"owner":owner,"born":tr.records[owner].birth,"src":i,"target":j,"stamp":stamp,"before":[e,a,n],"bed":bed,"bedT":u.temperatures[j+1],"neighbors":blocked,"seed":null})));
 if on {R231_PENDING.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some((i,j,t,expected));});Some(j)}else{None}
}
pub(crate) fn r231_after(u:&Universe,i:usize,j:usize,role:Species,e:u8,a:u8,n:u8){
 let Some((src,dst,tick,rng))=R231_PENDING.with(|p|p.borrow_mut().take())else{return;};
 assert_eq!((src,dst,tick),(i,j,u.simulation_ticks));assert_eq!(role,Species::Seed);assert_eq!(rng,u.simulation_random_state());
 let tr=u.life_trial.as_ref().unwrap();let parent=tr.positions[i].unwrap();let seed=tr.positions[j].unwrap();
 assert_eq!(tr.records[seed].parent,Some(parent));assert_eq!(tr.records[seed].birth,tick);assert!(!tr.records[seed].arrival);
 assert_eq!(u.cells[j].species,Species::Seed);assert_eq!((u.cells[j].ra,u.cells[j].rb),(30,botany::pack(1,0)));
 R231_LOG.with(|l|{let mut l=l.borrow_mut();let z=l.last_mut().unwrap();assert_eq!(z["before"],json!([e+30,a+1,n+1]));assert_eq!(z["owner"],json!(parent));assert_eq!(z["bed"],json!(u.cells[j+1]));z["seed"]=json!(seed);z["after"]=json!([e,a,n]);});
}
fn r231_fixture(mode:u8,on:bool,seed:u32)->(String,Vec<Value>){
 use Species::*;
 let mut q=Scenario::new(11,9);let(x,y)=(5,3);let i=q.idx(x,y);
 q.set_with(x,y,Plant,95,botany::pack(if mode==4{0}else{2},if mode==5{0}else{2}));
 q.set_with(x-1,y,Soil,0,0);q.set(x+1,y,Stone);q.set(x,y-1,Stone);
 q.set_with(x,y+2,Soil,if mode==2{0}else{3},if mode==1{0}else{3});
 if mode==3 {q.set(x,y+1,Stone);}
 if mode==6 {q.set(x+1,y,Empty);}
 if mode==7 {q.set(x-1,y,Stone);}
 if mode==8 {q.set(x-1,y+1,Fire);}
 if mode==9 {q.set_with(x,y,Plant,48,botany::pack(2,2));}
 if mode==13{q.set_with(x,y-1,Seed,30,0);q.set_with(x,y+1,Soil,3,3);}if mode==14{q.set_with(x,y+2,Organic,botany::pack(3,3),0);}
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,i);
 if mode==13{assert!(crate::shared_bed::try_park(&mut q.u,i-1));assert!(q.u.shared_bed.r231_claim(i));let b=q.u.cells[i+1];crate::SandApi{x:x as i32,y:(y+1)as i32,universe:&mut q.u}.move_to(1,0,b,true);assert_eq!(q.u.cells[i+1].species,Empty);q.set(x,y-1,Stone);}
 q.u.seed_initial_simulation(seed);q.u.restore_simulation_ticks(if mode==10{8}else{8*DAY+8});q.u.temperatures.fill(18);
 if mode==11{let k=q.idx(x,y+2);q.u.temperatures[k]=0;}
 q.u.generation=q.u.generation.wrapping_add(2);q.u.marks.clear();r231_mode(on);let b=q.u.ecology_stats()[25..=26].to_vec();
 botany::step_cell(&mut q.u,x,y,if mode==12{0}else{100});let ev=r231_take();
 assert_eq!(&q.u.ecology_stats()[25..=26],b.as_slice());q.u.life_trial.as_ref().unwrap().audit(&q.u);
 if (1..=13).contains(&mode){assert!(ev.is_empty());}
 (full_field_state(&q.u),ev)
}
#[test] #[ignore]
fn r231_downward_paid_seed(){
 let(mut first,mut no)=(None,None);let mut rows=Vec::new();
 for s in 1..=1000{let(base,v)=r231_fixture(0,false,s);let(pore,z)=r231_fixture(0,true,s);
  if v.is_empty(){assert!(z.is_empty());assert_eq!(base,pore);no.get_or_insert(s);}
  else{assert_eq!((v.len(),z.len()),(1,1));assert!(v[0]["seed"].is_null()&&!z[0]["seed"].is_null());assert_ne!(base,pore);
    if first.is_none(){first=Some(s);rows.push(json!({"mode":0,"seed":s,"base":v,"pore":z}));}}
  if first.is_some()&&no.is_some(){break;}
 }
 let s=first.unwrap();rows.push(json!({"normalMiss":no.unwrap()}));
 for mode in 1..=13{let(a,p)=r231_fixture(mode,false,s);let(b,q)=r231_fixture(mode,true,s);assert_eq!((a,p),(b,q));rows.push(json!({"mode":mode,"exact":true}));}
 let (a,p)=r231_fixture(14,false,s);let(b,q)=r231_fixture(14,true,s);assert_ne!(a,b);assert_eq!((p.len(),q.len()),(1,1));assert_eq!(q[0]["bed"]["species"],"Organic");rows.push(json!({"mode":14,"base":p,"pore":q}));
 fs::write(env::var("R231_GUARD").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
