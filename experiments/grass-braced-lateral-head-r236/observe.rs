// R236: mature heads with a nonvegetative cap and genuinely empty side air.
thread_local! {
 static R236_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R236_EVENTS:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R236_PENDING:RefCell<Option<(usize,u32)>>=const{RefCell::new(None)};
}
fn r236_mode(on:bool){R236_ON.with(|v|*v.borrow_mut()=Some(on));R236_EVENTS.with(|v|v.borrow_mut().clear());R236_PENDING.with(|v|*v.borrow_mut()=None);}
fn r236_enabled()->bool{R236_ON.with(|v|v.borrow().unwrap_or(false))}
fn r236_take()->Vec<Value>{assert!(R236_PENDING.with(|v|v.borrow().is_none()));R236_EVENTS.with(|v|std::mem::take(&mut *v.borrow_mut()))}
// Exact sufficient certificate: removing the center cannot eliminate an existing
// face-connected route to a real stock bed. Never assume a hanging crown is supported.
fn r236_witness(u:&Universe,i:usize)->Option<(u16,[u8;9],u8)>{
 use Species::*;let h=u.height as usize;let w=u.width as usize;let (x,y)=(i/h,i%h);
 let mk=|x:usize,y:usize,dx:isize,dy:isize|->Option<usize>{let a=x.checked_add_signed(dx)?;let b=y.checked_add_signed(dy)?;(a<w&&b<h).then(||a*h+b)};
 let mut plants=0u16;let mut roots=[0u8;9];let mut air=0u8;
 for n in 0..9{let dx=(n%3)as isize-1;let dy=(n/3)as isize-1;let Some(j)=mk(x,y,dx,dy)else{continue;};
  if n==3&&u.cells[j].species==Empty{air|=1;}if n==5&&u.cells[j].species==Empty{air|=2;}
  if u.cells[j].species!=Plant{continue;}
  if n!=4{plants|=1<<n;}
  for (d,q) in faces(j,h,u.cells.len())[..3].iter().enumerate(){
   if let Some(k)=q{if *k!=i&&matches!(u.cells[*k].species,Soil|Organic){roots[n]|=1<<d;}}
  }
 }
 if air==0||plants&(1<<1)==0||plants&(1<<7)==0{return None;}
 let immediate=plants&((1<<1)|(1<<3)|(1<<5)|(1<<7));let mut seen=0u16;let mut num=0u8;let mut grounded=true;
 for n in [1usize,3,5,7]{if immediate&(1<<n)==0||seen&(1<<n)!=0{continue;}num+=1;
  let mut stack=[0usize;8];let mut top=1usize;stack[0]=n;seen|=1<<n;let mut rooted=false;
  while top>0{top-=1;let q=stack[top];if roots[q]!=0{rooted=true;}
   for r in 0..9{if plants&(1<<r)==0||seen&(1<<r)!=0{continue;}
    if (r%3usize).abs_diff(q%3)+(r/3usize).abs_diff(q/3)!=1{continue;}
    seen|=1<<r;stack[top]=r;top+=1;
   }
  }grounded&=rooted;
 }
 // If all former neighbors reconnect without the center and it had no own root
 // edge, every external route remains. Otherwise require ALL pieces to own a real bed.
 ((num==1&&roots[4]==0)||grounded).then_some((plants,roots,air))
}
pub(crate) fn r236_open(u:&Universe,i:usize,x:usize,e:u8,a:u8,n:u8)->bool{
 use Species::*;let cap=u.cells[i-1];if matches!(cap.species,Empty|Steam|Cloud|Gas){return true;}
 if R236_ON.with(|v|v.borrow().is_none())||cap.species!=Plant||lifecycle::age(u.simulation_ticks,u.birth[i])<57||u.shared_bed.r236_claimed(i){return false;}
 let Some((mask,roots,air))=r236_witness(u,i)else{return false;};let h=u.height as usize;let gap=if air&1!=0{i-h}else{i+h};assert_eq!(x,i/h);
 let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let p=&tr.records[owner];assert_eq!(p.species,Plant);assert!(p.finish.is_none());
 let on=r236_enabled();assert!(u.simulation_ticks>=p.birth+7*DAY);
 R236_EVENTS.with(|v|v.borrow_mut().push(json!({"tick":u.simulation_ticks,"owner":owner,"parentBirth":p.birth,"source":i,"upper":cap,"upperId":tr.positions[i-1],"lower":u.cells[i+1],"lowerId":tr.positions[i+1],"gap":gap,"gapCell":u.cells[gap],"mask":mask,"roots":roots,"air":air,"seedW":a,"seedN":n,"seedE":e.min(30),"seedId":null})));
 if on{R236_PENDING.with(|v|{assert!(v.borrow_mut().replace((i,u.simulation_ticks)).is_none());});}on
}
pub(crate) fn r236_seed(u:&Universe,i:usize){
 let pending=R236_PENDING.with(|v|v.borrow_mut().take());
 let Some((pos,tick))=pending else{return};
 assert_eq!((pos,tick),(i,u.simulation_ticks));
 let tr=u.life_trial.as_ref().unwrap();let seed=tr.positions[i].unwrap();let r=&tr.records[seed];
 assert_eq!(r.species,Species::Seed);assert!(!r.arrival);assert_eq!(r.birth,tick);
 R236_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=v.last_mut().unwrap();
  assert_eq!(r.parent,Some(e["owner"].as_u64().unwrap() as usize));assert!(e["seedId"].is_null());
  assert_eq!(u.cells[i].species,Species::Seed);
  assert_eq!((u.cells[i].ra,u.cells[i].rb),(e["seedE"].as_u64().unwrap() as u8,botany::pack(e["seedW"].as_u64().unwrap() as u8,e["seedN"].as_u64().unwrap() as u8)));
  let gap=e["gap"].as_u64().unwrap() as usize;assert_eq!(e["upperId"],json!(tr.positions[i-1]));assert_eq!(e["lowerId"],json!(tr.positions[i+1]));
  assert_eq!(e["gapCell"],json!(u.cells[gap]));assert_eq!(e["upper"],json!(u.cells[i-1]));assert_eq!(e["lower"],json!(u.cells[i+1]));
  e["seedId"]=json!(seed);
 });
}
fn r236_fixture(mode:u8,on:bool)->(String,bool,Vec<Value>){
 use Species::*;let(x,y)=(4usize,2usize);let mut q=Scenario::new(10,7);let i=q.idx(x,y);let low=i+1;
 q.u.seed_initial_simulation(103);q.set_with(x,y+1,Plant,50,0);q.set_with(x,y+2,Soil,4,2);
 if mode!=5&&mode!=6{q.set_with(x,y-1,Plant,50,0);}else if mode==5{q.set(x,y-1,Stone);}
 // A left-hand full live bypass above/across/below the focal cell.
 if matches!(mode,0|3|4|7){for dy in 0..3{if mode!=3||dy!=2{q.set_with(x-1,y-1+dy,Plant,50,0);}}}
 if mode==1{q.set_with(x+1,y-1,Soil,4,2);} // two real individually grounded pieces.
 if mode==4{q.set(x+1,y,Stone);} // no side opening.
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,low);
 crate::lifetime::grow(&mut q.u,low,i,Plant,false);q.set_with(x,y,Plant,95,botany::pack(2,0));q.u.birth[i]=q.u.birth[low];
 q.u.temperatures.fill(18);
 let oid=q.u.life_trial.as_ref().unwrap().positions[low].unwrap();let upper=q.u.life_trial.as_ref().unwrap().positions[i-1];
 let day=if mode==7{4}else{8};let tick=(day*DAY..(day+1)*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
 q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
 let roots=|q:&Scenario|{let mut seen=BTreeSet::new();let mut queue=VecDeque::new();
  for (j,c) in q.u.cells.iter().enumerate(){if c.species==Plant&&faces(j,q.h,q.u.cells.len())[..3].iter().flatten().any(|&k|matches!(q.u.cells[k].species,Soil|Organic)){seen.insert(j);queue.push_back(j);}}
  while let Some(j)=queue.pop_front(){for &k in faces(j,q.h,q.u.cells.len()).iter().flatten(){if q.u.cells[k].species==Plant&&seen.insert(k){queue.push_back(k);}}}seen};
 let other:Vec<_>=q.u.cells.iter().enumerate().filter(|(j,c)|*j!=i&&c.species==Plant).map(|(j,c)|(j,*c,q.u.life_trial.as_ref().unwrap().positions[j])).collect();
 let before=roots(&q);let budget=q.u.ecology_stats()[25..=26].to_vec();let lower_cell=q.u.cells[low];let upper_cell=q.u.cells[i-1];
 r236_mode(on);botany::step_cell(&mut q.u,x,y,100);let ev=r236_take();let birth=q.u.cells[i].species==Seed;
 assert_eq!(birth,mode==6||(on&&mode<=1));assert_eq!(ev.len(),usize::from(mode<=1));
 assert_eq!((lower_cell,upper_cell),(q.u.cells[low],q.u.cells[i-1]));assert_eq!(&q.u.ecology_stats()[25..=26],budget.as_slice());
 let after=roots(&q);if mode<=1{for &(j,c,id) in &other{assert_eq!((q.u.cells[j],q.u.life_trial.as_ref().unwrap().positions[j]),(c,id));}assert!(before.contains(&i));for &j in &before{if j!=i{assert!(after.contains(&j),"root route was cut");}}}
 let tr=q.u.life_trial.as_ref().unwrap();tr.audit(&q.u);assert_eq!(tr.positions[low],Some(oid));assert_eq!(tr.positions[i-1],upper);assert!(tr.records[oid].finish.is_none());
 if birth{let kid=tr.positions[i].unwrap();assert_eq!(tr.records[kid].parent,Some(oid));assert_eq!(tr.records[kid].birth,tick);}
 (full_field_state(&q.u),birth,ev)
}
#[test]#[ignore]fn r236_real_side_braced(){
 let mut out=Vec::new();for mode in 0..8{let(a,before,shadow)=r236_fixture(mode,false);let(b,after,events)=r236_fixture(mode,true);
 if mode<=1{assert_ne!(a,b);let mut e=events[0].clone();assert!(!e["seedId"].is_null());e["seedId"]=Value::Null;assert_eq!(shadow[0],e);}
 else{assert_eq!((&a,before,&shadow),(&b,after,&events));}
 out.push(json!({"mode":mode,"before":before,"after":after,"stock":shadow,"candidate":events,"exact":a==b}));}
 fs::write(env::var("R236_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
