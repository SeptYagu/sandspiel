#[test]
fn r302_actual_urgent_water_mineral_not_displaced_by_less_nutritious_food(){
 // All independent small grains here come from actual four-child paid offer.
 // E73 makes one actual seven-energy quarter sufficient for hunger as before.
 for (aw,an,ve,bw,bn,gw,whole,expected) in [
  (2u8,0u8,32u8,1u8,1u8,1u8,None,"none"), // original whole could supply required mineral
  (2,0,46,1,0,1,None,"quarter"),             // zero reserve does not exclude if old partial provides no mineral
  (0,1,46,1,0,0,None,"none"),                // thirsty old partial provides real water
  (0,1,46,1,0,1,None,"quarter"),             // genuine sufficient water
  (2,0,32,1,1,1,Some(1),"visibleWhole"),     // genuine mineral from real alternate whole
  (0,0,32,2,1,1,Some(0),"none"),             // both alternatives insufficient for actual urgent material
  (1,1,32,4,1,1,None,"quarter"),             // minimum needed water, not all old water
  (2,1,32,1,1,0,None,"quarter"),             // adequate reserve, preserve existing smaller meal
 ]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;
  r300_begin(&mut s.u);s.u.cells[i].ra=56;s.u.cells[i].rb=botany::pack(1,0);assert!(offer(&mut s.u,i,1,0,56));
  s.u.cells[root].ra=ve;s.u.cells[root].rb=botany::pack(bw,bn);
  let q=s.u.test_grains.grains.iter().find(|(p,g)|Kernel::grid(&s.u,**p)==i&&g.w==gw).map(|(p,_)|*p).expect("actual paid grain with tested W");
  let g=s.u.test_grains.grains.remove(&q).unwrap();let at=(2*(root/h),2*(root%h));assert!(s.u.test_grains.grains.insert(at,g).is_none());
  let mite=root+h;let(mx,my)=(mite/h,mite%h);
  crate::lifetime::arrive(&mut s.u,mite,Species::Mite);s.set_with(mx,my,Species::Mite,73,botany::pack(aw,an));lifecycle::born(&mut s.u,mite);
  let next=mite+h;let(nx,ny)=(next/h,next%h);
  if let Some(w)=whole{crate::lifetime::arrive(&mut s.u,next,Species::Seed);s.set_with(nx,ny,Species::Seed,30,botany::pack(w,0));lifecycle::born(&mut s.u,next);}
  r301_begin(&mut s.u,"adequate");let rn=s.u.rng.position;let budget=stock_plus_small(&s.u);let before=s.u.cells[root];let root_id=s.u.life_trial.as_ref().unwrap().positions[root];
  let mut ring=[None;8];ring[0]=Some(root);ring[1]=Some(next);
  assert_eq!(r301_priority_before(&mut s.u,mite,root,ring),expected!="none");
  assert_eq!(s.u.cells[root],before);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],root_id);assert_eq!(stock_plus_small(&s.u),budget);assert_eq!(s.u.rng.position,rn);
  if expected=="none"{
   assert!(s.u.test_grains.r301_priority.is_empty());assert!(s.u.test_grains.r302_first_rejected.is_some());
   // Existing food remains reachable and usable; no invented nutrients.
   crate::fauna::eat(&mut s.u,mite,root);assert_eq!(stock_plus_small(&s.u),budget);
   if an==0&&(ve<46||bn>0){assert!(botany::nutrient(s.u.cells[mite].rb)>0);}
   if aw<2&&bw>0{assert!(botany::water(s.u.cells[mite].rb)>aw);}
  }else{
   let row=&s.u.test_grains.r301_priority[0];assert_eq!(row["kind"],expected);
   if expected=="quarter"{assert_eq!(s.u.cells[mite].ra,80);}else{assert_eq!(s.u.cells[mite].ra,100);assert!(botany::nutrient(s.u.cells[mite].rb)>0);}
  }
 }
}
