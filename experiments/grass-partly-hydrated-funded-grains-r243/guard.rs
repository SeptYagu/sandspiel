
#[test]
fn r243_real_dry_body_settlement_and_maternal_gates(){
 for mode in ["crown","three","two"] {
  for w in 0u8..=6 {
   let mut s=stem(true,true,false);let i=s.idx(X,Y);let e=90u8;
   s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,0);r243_mode(&mut s.u,mode);
   let budget=stock_plus_small(&s.u);let before=state(&s.u);let floor=r243_floor(&s.u.test_grains);
   assert_eq!(offer(&mut s.u,i,w,0,e),w>=floor);verify(&s,budget);
   if w<floor {assert_eq!(before,state(&s.u));continue;}
   let k=&s.u.test_grains;assert_eq!(k.grains.len(),4);
   assert_eq!(k.grains.values().map(|g|g.w).sum::<u8>(),w.min(4));
   assert!(k.grains.values().all(|g|g.e==19&&g.w<=1));assert_eq!(k.r243_paid.len(),usize::from(w<4));
   assert_eq!(k.husks.values().map(|b|b.w).sum::<u32>(),u32::from(w.saturating_sub(4)));
  }
 }
 for w in [2u8,3u8] {for bad in ["good","dry-soil","no-mineral","too-cold"]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let d=s.idx(SITE_X,SITE_Y);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(w,0);r243_mode(&mut s.u,if w==2{"two"}else{"three"});
  assert!(offer(&mut s.u,donor,w,0,90));let start=s.u.simulation_ticks;s.u.restore_simulation_ticks(start+8);
  let (&at,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).expect("actual already born dry body");
  assert_eq!(s.u.cells[d].species,Species::Empty);assert_eq!(s.u.cells[d+1].species,Species::Soil);
  let dest=(2*SITE_X,2*SITE_Y+1);s.u.test_grains.grains.remove(&at);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  if bad=="dry-soil"{s.u.cells[d+1].rb=0;}if bad=="no-mineral"{s.u.cells[d+1].ra=0;}if bad=="too-cold"{s.u.temperatures[d+1]=0;}
  let budget=stock_plus_small(&s.u);let mut success=false;
  for _ in 0..32 {
   let mut k=std::mem::take(&mut s.u.test_grains);let yes=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,budget);
   if yes{success=true;break;}if bad!="good"{break;}
  }
  assert_eq!(success,bad=="good");
  if success{let (id,child,_,gw,leafw,oldn,newn,oldw,neww)=s.u.test_grains.r243_settled[0];
   assert_eq!((id,gw,leafw,oldn-newn,oldw-neww),(g.id,0,1,1,1));assert_eq!(s.u.life_trial.as_ref().unwrap().positions[d],Some(child));}
  else{assert!(s.u.test_grains.grains.contains_key(&dest));assert!(s.u.test_grains.r243_settled.is_empty());}
 }}
 println!("R243_GUARD 21 funding cases; 2 actually born zero-water seeds independently established off real soil; 6 no-grant exclusions");
}
