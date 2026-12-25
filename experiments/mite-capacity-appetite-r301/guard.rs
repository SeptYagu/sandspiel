#[test]
fn r301_actual_capacity_defers_only_real_avoidable_overflow(){
 for (energy,ve,w,n,kind,expected) in [(79u8,32u8,2u8,1u8,Species::Mite,true),(70,32,2,1,Species::Mite,false),(77,46,2,1,Species::Mite,true),(76,46,2,1,Species::Mite,false),(79,32,2,0,Species::Mite,false),(79,32,1,1,Species::Mite,false),(79,32,2,1,Species::Predator,false)]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;
  r300_begin(&mut s.u);s.u.cells[i].ra=56;s.u.cells[i].rb=botany::pack(1,0);assert!(offer(&mut s.u,i,1,0,56));
  s.u.cells[root].ra=ve;s.u.cells[root].rb=botany::pack(1,1);
  let mite=root+h;let(mx,my)=(mite/h,mite%h);crate::lifetime::arrive(&mut s.u,mite,kind);s.set_with(mx,my,kind,energy,botany::pack(w,n));lifecycle::born(&mut s.u,mite);
  r301_begin(&mut s.u,"capacity");let before=state(&s.u);let budget=stock_plus_small(&s.u);
  assert_eq!(r301_capacity_defers(&mut s.u,mite,root),expected);assert_eq!(state(&s.u),before);assert_eq!(stock_plus_small(&s.u),budget);
  assert_eq!(s.u.test_grains.r301_capacity_counts[Species::Plant as usize],u64::from(expected));
  if expected{
   let nominal=if ve>=46{24}else{30};assert_eq!(s.u.test_grains.r301_capacity_potential_overflow[Species::Plant as usize],u64::from(energy+nominal-100));
  }else if kind==Species::Mite{
   crate::fauna::eat(&mut s.u,mite,root);let q=s.u.test_grains.r301_real_consumption[Species::Plant as usize];let nominal=if ve>=46{24}else{30};assert_eq!((q[0],q[1],q[2],q[3]),(1,u64::from(nominal),u64::from(nominal.min(100-energy)),u64::from(nominal-nominal.min(100-energy))));assert_eq!(stock_plus_small(&s.u),budget);
  }
 }
}
#[test]
fn r301_actual_appetite_prefers_sufficient_tiny_or_true_seed_and_keeps_root(){
 for (e,n,place,expected) in [(73u8,1u8,0,"quarter"),(73,0,0,"visibleWhole"),(60,1,1,"visibleWhole"),(73,1,2,"parkedWhole"),(72,1,3,"none"),(73,1,4,"none")]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;
  r300_begin(&mut s.u);s.u.cells[i].ra=56;s.u.cells[i].rb=botany::pack(1,0);assert!(offer(&mut s.u,i,1,0,56));s.u.cells[root].ra=32;
  let mite=root+h;let(mx,my)=(mite/h,mite%h);crate::lifetime::arrive(&mut s.u,mite,Species::Mite);s.set_with(mx,my,Species::Mite,e,botany::pack(2,n));lifecycle::born(&mut s.u,mite);
  let next=mite+h;let(nx,ny)=(next/h,next%h);
  if place==0||place==1{
   crate::lifetime::arrive(&mut s.u,next,Species::Seed);s.set_with(nx,ny,Species::Seed,30,botany::pack(1,0));lifecycle::born(&mut s.u,next);
  }else if place==2 {
   crate::lifetime::arrive(&mut s.u,next,Species::Plant);s.set_with(nx,ny,Species::Plant,40,0);lifecycle::born(&mut s.u,next);
   let top=next-1;crate::lifetime::arrive(&mut s.u,top,Species::Seed);s.set_with(nx,ny-1,Species::Seed,30,botany::pack(1,0));lifecycle::born(&mut s.u,top);assert!(crate::shared_bed::try_park(&mut s.u,top));
  }
  if place==0||place==3{
   let q=s.u.test_grains.grains.keys().find(|p|Kernel::grid(&s.u,**p)==i).copied().unwrap();let g=s.u.test_grains.grains.remove(&q).unwrap();let at=(2*(root/h),2*(root%h));assert!(s.u.test_grains.grains.insert(at,g).is_none());
  }
  r301_begin(&mut s.u,"priority");let rn=s.u.rng.position;let budget=stock_plus_small(&s.u);let before=s.u.cells[root];let root_id=s.u.life_trial.as_ref().unwrap().positions[root];
  let mut ring=[None;8];ring[0]=Some(root);ring[1]=Some(next);
  assert_eq!(r301_priority_before(&mut s.u,mite,root,ring),expected!="none");
  assert_eq!(s.u.cells[root],before);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],root_id);assert_eq!(stock_plus_small(&s.u),budget);assert_eq!(s.u.rng.position,rn);
  if expected=="none"{assert!(s.u.test_grains.r301_priority.is_empty());}
  else{let row=&s.u.test_grains.r301_priority[0];assert_eq!(row["kind"],expected);if expected=="quarter"{assert_eq!(s.u.cells[mite].ra,e+7);}else{assert_eq!(s.u.cells[mite].ra,e.saturating_add(30).min(100));}}
 }
}
