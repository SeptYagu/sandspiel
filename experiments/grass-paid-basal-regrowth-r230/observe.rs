// Added to exact historical R145b physical model, not a new species, hidden free biomass, or waived normal age.
thread_local! {
 static FIELD:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
 static LAST_LOSS:RefCell<Vec<(usize,u32,Outcome)>>=const{RefCell::new(Vec::new())};
}
pub(crate) fn field_mode()->bool{
 let b=match std::env::var("R230_MODE").unwrap().as_str(){"base"=>false,"root"=>true,_=>panic!("unknown R230 arm")};
 FIELD.with(|s|s.set(b));if b{enable();}b
}
pub(crate) fn loss(id:usize,role:Species,tick:u32,remaining:usize,why:Outcome){
 if role!=Species::Plant||remaining!=1||!FIELD.with(|f|f.get()){return;}
 if LAYER.with(|s|s.borrow().as_ref().is_some_and(|g|g.roots.contains_key(&id))){
   LAST_LOSS.with(|l|l.borrow_mut().push((id,tick,why)));
 }
}
pub(crate) fn field_enroll(u:&mut Universe,rooted:&[usize]){
 if !FIELD.with(|f|f.get()){return;}
 let h=u.height as usize;
 for &i in rooted{
  let c=u.cells[i];if c.species!=Species::Plant||c.ra<76||i%h+1>=h||!genuine_support(u,i+1)
    ||u.cells[i+1].ra==0||u.cells[i+1].rb==0||u.shared_bed.r230_claim(i+1)
    ||matches!(lifecycle::stage_at(u,i),crate::lifecycle::Stage::Expired){continue;}
  let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();
  if t.records[id].parts[0]!=1||t.records[id].finish.is_some(){continue;}
  if let Some(owner)=establish(u,i){assert_eq!(owner,id);assert_eq!(u.cells[i].ra,c.ra-30);assert!(u.cells[i].ra>=46);}
 }
}
pub(crate) fn pool()->[u32;4]{
 LAYER.with(|s|{let r=s.borrow();let Some(g)=r.as_ref()else{return [0;4];};let mut p=[0;4];
  for root in g.roots.values(){p[0]+=u32::from(root.w);p[1]+=1;}
  for &(w,n) in g.debris.values(){p[2]+=w;p[3]+=n;}
  p})
}
pub(crate) fn state()->serde_json::Value{
 LAYER.with(|s|{let r=s.borrow();let g=r.as_ref().unwrap();
  assert_eq!(g.roots.len(),g.host.len());
  let roots=g.roots.iter().map(|(&id,v)|{
   assert_eq!(g.host.get(&v.soil),Some(&id));
   (id,v.soil,v.above,v.stamp,v.e,v.w,v.invalid,v.quiet)
  }).collect::<Vec<_>>();
  json!([roots,g.debris,g.ever])
 })
}
pub(crate) fn finish(b:bool)->serde_json::Value{
 if !b{return json!({"paid":[],"recovery":[],"terminal":[],"loss":[]});}
 FIELD.with(|s|s.set(false));let g=take();let loss=LAST_LOSS.with(|s|std::mem::take(&mut *s.borrow_mut()));
 json!({"paid":g.paid,"recovery":g.recovery,"terminal":g.terminal,"loss":loss})
}
