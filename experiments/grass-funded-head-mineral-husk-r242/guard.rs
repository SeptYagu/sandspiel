
#[test]
fn r242_paid_husk_and_fallbacks(){
 for active in [false,true] {
  for (e,w,n) in [(76u8,4u8,0u8),(78,5,1),(95,6,2),(84,6,3),(75,6,1),(90,3,1)] {
   let mut s=stem(true,true,false);let i=s.idx(X,Y);s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,n);
   r242_mode(&mut s.u,active);let pre=stock_plus_small(&s.u);let before=state(&s.u);let yes=e>=76&&w>=4&&(active||n==0);
   assert_eq!(offer(&mut s.u,i,w,n,e),yes);verify(&s,pre);
   if !yes{assert_eq!(before,state(&s.u));assert!(s.u.test_grains.r242_paid.is_empty());continue;}
   assert_eq!(s.u.test_grains.born.len(),1);assert_eq!(s.u.test_grains.grains.len(),4);
   assert_eq!(s.u.test_grains.husks.values().map(|r|r.q).sum::<u32>(),4*u32::from(n));
   assert_eq!(s.u.test_grains.husks.values().map(|r|r.w).sum::<u32>(),u32::from(w-4));
   if n>0{let row=s.u.test_grains.r242_paid[0];assert_eq!((row[5],row[7]-row[6]),(u32::from(n),4*u32::from(n)));}
   else{assert!(s.u.test_grains.r242_paid.is_empty());}
  }
 }
 // Only a newly registered real terminal whole seed may enter the observer.
 let mut baseline=stem(false,true,true);let mut watched=stem(false,true,true);r242_mode(&mut watched.u,false);
 let budget=stock_plus_small(&watched.u);baseline.run(8);watched.run(8);verify(&watched,budget);
 assert_eq!(state(&baseline.u),state(&watched.u));let i=watched.idx(X,Y);
 let row=watched.u.test_grains.r242_whole.iter().find(|r|r[1]==i as u32).unwrap();
 assert_eq!((row[0],row[3],row[7],row[8],row[10]),(T,0,1,0,1));assert_eq!(row[2],watched.u.life_trial.as_ref().unwrap().positions[i].unwrap() as u32);
 println!("R242_GUARD paid, resource and ordinary fallback identities verified");
}
