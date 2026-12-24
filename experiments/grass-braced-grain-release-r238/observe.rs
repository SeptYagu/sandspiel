// R238: record actual new earned braced grains; separate in-situ and optional physical release.
thread_local! {
 static R238_RELEASE:RefCell<bool>=const{RefCell::new(false)};
 static R238_LANES:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R238_ON:RefCell<Option<bool>>=const{RefCell::new(None)};
 static R238_EVENTS:RefCell<Vec<Value>>=const{RefCell::new(Vec::new())};
 static R238_PENDING:RefCell<Option<(usize,u32)>>=const{RefCell::new(None)};
}
fn r238_release_mode(on:bool){R238_RELEASE.with(|z|*z.borrow_mut()=on);R238_LANES.with(|z|z.borrow_mut().clear());}
fn r238_fates(u:&Universe)->Vec<Value>{let mut v=R238_LANES.with(|a|std::mem::take(&mut *a.borrow_mut()));
 let tr=u.life_trial.as_ref().unwrap();for r in &mut v{let id=r["newSeed"].as_u64().unwrap()as usize;r["finish"]=json!(tr.records[id].finish);}v}
fn r238_lane(u:&Universe,src:usize,dx:i32)->Option<(usize,usize)>{
 use Species::*;let h=u.height as usize;let sx=(src/h).checked_add_signed(dx as isize)?;
 if sx>=u.width as usize{return None;}let j=sx*h+src%h;let mut k=j;
 while k<(sx+1)*h&&u.cells[k].species==Empty{if u.shared_bed.r238_claimed(k){return None;}k+=1;}
 if k>=(sx+1)*h||k<j+2||u.shared_bed.r238_claimed(k){return None;}
 let b=u.cells[k];let wet=match b.species{Soil=>b.ra>0&&b.rb>0,Organic=>botany::water(b.ra)>0&&botany::nutrient(b.ra)>0,_=>false};if !wet{return None;}
 let warm=|t:i16|(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t);if !warm(u.temperatures[k])||!warm(u.temperatures[k-1]){return None;}
 Some((j,k))
}
fn r238_grain(u:&mut Universe,i:usize,seed:usize,t:u32){
 use Species::*;let h=u.height as usize;let x=i/h;let y=i%h;let dir=if (x+(t/8)as usize)%2==0{1}else{-1};
 let Some((dx,(gap,bed)))=[dir,-dir].iter().copied().find_map(|d|r238_lane(u,i,d).map(|a|(d,a)))else{return;};
 let grain=u.cells[i];let stamp=u.birth[i];let temp=u.temperatures[i];let before=u.cells[bed];let bt=u.temperatures[bed];let lt=u.temperatures[bed-1];
 let tr=u.life_trial.as_ref().unwrap();let p=&tr.records[seed];assert_eq!((p.species,p.birth,p.arrival),(Seed,t,false));assert!(p.finish.is_none());let mommy=p.parent.unwrap();
 let up=(u.cells[i-1],tr.positions[i-1]);let lo=(u.cells[i+1],tr.positions[i+1]);assert_eq!((up.0.species,lo.0.species),(Plant,Plant));assert_eq!(u.cells[gap].species,Empty);
 let movement=R238_RELEASE.with(|v|*v.borrow());
 R238_LANES.with(|p|p.borrow_mut().push(json!({"tick":t,"source":i,"newSeed":seed,"mother":mommy,"seed":grain,"stamp":stamp,"temperature":temp,"gap":gap,"bed":bed,"substrate":before,"bedTemp":bt,"landingTemp":lt,"moved":movement})));
 if !movement{return;}
 crate::SandApi{x:x as i32,y:y as i32,universe:u}.move_to(dx,0,grain,false);
 let tr=u.life_trial.as_ref().unwrap();assert_eq!((tr.positions[i],tr.positions[gap]),(None,Some(seed)));assert_eq!(u.cells[i].species,Empty);
 assert_eq!((u.cells[gap].species,u.cells[gap].ra,u.cells[gap].rb,u.birth[gap],u.temperatures[gap]),(Seed,grain.ra,grain.rb,stamp,temp));
 assert_eq!((u.cells[i-1],tr.positions[i-1]),up);assert_eq!((u.cells[i+1],tr.positions[i+1]),lo);assert_eq!((u.cells[bed],u.temperatures[bed]),(before,bt));
}
fn r238_mode(on:bool){R238_ON.with(|v|*v.borrow_mut()=Some(on));R238_EVENTS.with(|v|v.borrow_mut().clear());R238_PENDING.with(|v|*v.borrow_mut()=None);}
fn r238_enabled()->bool{R238_ON.with(|v|v.borrow().unwrap_or(false))}
fn r238_take()->Vec<Value>{assert!(R238_PENDING.with(|v|v.borrow().is_none()));R238_EVENTS.with(|v|std::mem::take(&mut *v.borrow_mut()))}
// Exact sufficient certificate: removing the center cannot eliminate an existing
// face-connected route to a real stock bed. Never assume a hanging crown is supported.
fn r238_witness(u:&Universe,i:usize)->Option<(u16,[u8;9],u8)>{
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
pub(crate) fn r238_open(u:&Universe,i:usize,x:usize,e:u8,a:u8,n:u8)->bool{
 use Species::*;let cap=u.cells[i-1];if matches!(cap.species,Empty|Steam|Cloud|Gas){return true;}
 if R238_ON.with(|v|v.borrow().is_none())||cap.species!=Plant||lifecycle::age(u.simulation_ticks,u.birth[i])<57||u.shared_bed.r238_claimed(i){return false;}
 let Some((mask,roots,air))=r238_witness(u,i)else{return false;};let h=u.height as usize;let gap=if air&1!=0{i-h}else{i+h};assert_eq!(x,i/h);
 let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let p=&tr.records[owner];assert_eq!(p.species,Plant);assert!(p.finish.is_none());
 let on=r238_enabled();assert!(u.simulation_ticks>=p.birth+7*DAY);
 R238_EVENTS.with(|v|v.borrow_mut().push(json!({"tick":u.simulation_ticks,"owner":owner,"parentBirth":p.birth,"source":i,"upper":cap,"upperId":tr.positions[i-1],"lower":u.cells[i+1],"lowerId":tr.positions[i+1],"gap":gap,"gapCell":u.cells[gap],"mask":mask,"roots":roots,"air":air,"seedW":a,"seedN":n,"seedE":e.min(30),"seedId":null})));
 if on{R238_PENDING.with(|v|{assert!(v.borrow_mut().replace((i,u.simulation_ticks)).is_none());});}on
}
pub(crate) fn r238_seed(u:&mut Universe,i:usize){
 let pending=R238_PENDING.with(|v|v.borrow_mut().take());
 let Some((pos,tick))=pending else{return};
 assert_eq!((pos,tick),(i,u.simulation_ticks));
 let tr=u.life_trial.as_ref().unwrap();let seed=tr.positions[i].unwrap();let r=&tr.records[seed];
 assert_eq!(r.species,Species::Seed);assert!(!r.arrival);assert_eq!(r.birth,tick);
 R238_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=v.last_mut().unwrap();
  assert_eq!(r.parent,Some(e["owner"].as_u64().unwrap() as usize));assert!(e["seedId"].is_null());
  assert_eq!(u.cells[i].species,Species::Seed);
  assert_eq!((u.cells[i].ra,u.cells[i].rb),(e["seedE"].as_u64().unwrap() as u8,botany::pack(e["seedW"].as_u64().unwrap() as u8,e["seedN"].as_u64().unwrap() as u8)));
  let gap=e["gap"].as_u64().unwrap() as usize;assert_eq!(e["upperId"],json!(tr.positions[i-1]));assert_eq!(e["lowerId"],json!(tr.positions[i+1]));
  assert_eq!(e["gapCell"],json!(u.cells[gap]));assert_eq!(e["upper"],json!(u.cells[i-1]));assert_eq!(e["lower"],json!(u.cells[i+1]));
  e["seedId"]=json!(seed);
 });
 r238_grain(u,i,seed,tick);
}
fn r238_fixture(mode:u8,on:bool,release:bool)->(String,bool,Vec<Value>,Vec<Value>){
 use Species::*;let(x,y)=(4usize,2usize);let mut q=Scenario::new(10,7);let i=q.idx(x,y);let low=i+1;
 q.u.seed_initial_simulation(103);q.set_with(x,y+1,Plant,50,0);q.set_with(x,y+2,Soil,4,2);
 if mode!=5&&mode!=6{q.set_with(x,y-1,Plant,50,0);}else if mode==5{q.set(x,y-1,Stone);}
 // A left-hand full live bypass above/across/below the focal cell.
 if matches!(mode,0|3|4|7|8..=14){for dy in 0..3{if mode!=3||dy!=2{q.set_with(x-1,y-1+dy,Plant,50,0);}}}
 if mode==1{q.set_with(x+1,y-1,Soil,4,2);} // two real individually grounded pieces.
 if mode==4{q.set(x+1,y,Stone);} // no side opening.
 if (8..=14).contains(&mode){
  let bed=if mode==9{Organic}else{Soil};q.set_with(x+1,y+3,bed,if mode==9{botany::pack(3,2)}else if mode==12{0}else{3},if mode==11{0}else{2});
  if mode==10{q.set(x+1,y+1,Wall);}if mode==14{q.set_with(x+1,y+1,Soil,3,2);}
 }
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,low);
 crate::lifetime::grow(&mut q.u,low,i,Plant,false);q.set_with(x,y,Plant,95,botany::pack(2,0));q.u.birth[i]=q.u.birth[low];
 q.u.temperatures.fill(18);if mode==13{let j=q.idx(x+1,y+2);q.u.temperatures[j]=0;}
 let oid=q.u.life_trial.as_ref().unwrap().positions[low].unwrap();let upper=q.u.life_trial.as_ref().unwrap().positions[i-1];
 let day=if mode==7{4}else{8};let tick=(day*DAY..(day+1)*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
 q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
 let roots=|q:&Scenario|{let mut seen=BTreeSet::new();let mut queue=VecDeque::new();
  for (j,c) in q.u.cells.iter().enumerate(){if c.species==Plant&&faces(j,q.h,q.u.cells.len())[..3].iter().flatten().any(|&k|matches!(q.u.cells[k].species,Soil|Organic)){seen.insert(j);queue.push_back(j);}}
  while let Some(j)=queue.pop_front(){for &k in faces(j,q.h,q.u.cells.len()).iter().flatten(){if q.u.cells[k].species==Plant&&seen.insert(k){queue.push_back(k);}}}seen};
 let other:Vec<_>=q.u.cells.iter().enumerate().filter(|(j,c)|*j!=i&&c.species==Plant).map(|(j,c)|(j,*c,q.u.life_trial.as_ref().unwrap().positions[j])).collect();
 let before=roots(&q);let budget=q.u.ecology_stats()[25..=26].to_vec();let lower_cell=q.u.cells[low];let upper_cell=q.u.cells[i-1];
 r238_mode(on);r238_release_mode(release);botany::step_cell(&mut q.u,x,y,100);let ev=r238_take();let dr=r238_fates(&q.u);let can=mode<=1||mode>=8;let actual=release&&on&&matches!(mode,8|9);
 let birth=q.u.cells[i].species==Seed||actual;
 assert_eq!(birth,mode==6||(on&&can));assert_eq!(ev.len(),usize::from(can));assert_eq!(dr.len(),usize::from(on&&matches!(mode,8|9)));
 if let Some(r)=dr.first(){assert_eq!(r["moved"],json!(actual));assert_eq!(r["newSeed"],ev[0]["seedId"]);}
 let key=if actual{q.idx(x+1,y)}else{i};if actual{assert_eq!(q.u.cells[i].species,Empty);assert_eq!(q.u.cells[key].species,Seed);}
 assert_eq!((lower_cell,upper_cell),(q.u.cells[low],q.u.cells[i-1]));assert_eq!(&q.u.ecology_stats()[25..=26],budget.as_slice());
 let after=roots(&q);if can{for &(j,c,id) in &other{assert_eq!((q.u.cells[j],q.u.life_trial.as_ref().unwrap().positions[j]),(c,id));}assert!(before.contains(&i));for &j in &before{if j!=i{assert!(after.contains(&j),"root route was cut");}}}
 let tr=q.u.life_trial.as_ref().unwrap();tr.audit(&q.u);assert_eq!(tr.positions[low],Some(oid));assert_eq!(tr.positions[i-1],upper);assert!(tr.records[oid].finish.is_none());
 if birth{let kid=tr.positions[key].unwrap();assert_eq!(tr.records[kid].parent,Some(oid));assert_eq!(tr.records[kid].birth,tick);}
 (full_field_state(&q.u),birth,ev,dr)
}
#[test]#[ignore]fn r238_real_side_braced(){
 let mut out=Vec::new();for mode in 0..15{
  let(a,old,_,_)=r238_fixture(mode,false,false);
  let(b,prev,e,d)=r238_fixture(mode,true,false);let(c,now,f,g)=r238_fixture(mode,true,true);
  assert_eq!(prev,now);assert_eq!(e,f);if matches!(mode,8|9){assert_ne!(b,c);assert_eq!((d.len(),g.len()),(1,1));
   let mut proof=g[0].clone();proof["moved"]=json!(false);assert_eq!(proof,d[0]);}else{assert_eq!(b,c);assert_eq!(d,g);}
  out.push(json!({"mode":mode,"stock":old,"braced":prev,"release":now,"stockEqualsBraced":a==b,"bracedEqualsRelease":b==c,"possible":d.len(),"physicallyMoved":g.iter().filter(|q|q["moved"]==true).count()}));
 }fs::write(env::var("R238_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
