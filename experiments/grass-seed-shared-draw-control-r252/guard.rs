
#[test]
fn r252_shared_shadow_and_local_draw_have_exactly_different_physical_effects(){
 let mut wins=[0;4];let mut misses=[0;4];
 for (m,mode) in ["two","own","shadow","local"].iter().enumerate(){for seed in 1..=40u32{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,SITE_Y*2+1);
  let g0=s.u.generation;s.u.restore_simulation_random_state(seed,59,g0);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,if m==0{"two"}else{"own"});r252_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,mo,2,0,90));let t=s.u.simulation_ticks+8;s.u.restore_simulation_ticks(t);
  let (&old,&g)=s.u.test_grains.grains.iter().find(|(_,v)|v.w==1).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Soil,3,0);let budget=stock_plus_small(&s.u);let before=s.u.rng.position;
  let chance:i32=if s.u.generous_ecology(){2}else{4};let mut reference=s.u.rng.clone();let ordinary=reference.gen_range(0..chance);
  let mut k=std::mem::take(&mut s.u.test_grains);let paid=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,budget);
  let k=&s.u.test_grains;assert_eq!(k.r251_seen.len(),1);assert_eq!(k.r251_used.len(),usize::from(paid));
  if m==0{assert_eq!(k.r252_attempts,0);assert!(k.r252_first.is_none());assert!(!paid);}
  else{let r=k.r252_first.unwrap();assert_eq!(k.r252_attempts,1);assert_eq!(r[..6],[t as u64,g.id as u64,g.owner as u64,i as u64,m as u64,chance as u64]);
       assert_eq!(r[7],before);assert_eq!(r[8],s.u.rng.position);if m!=3{assert_eq!(r[6],ordinary as u64);}
       assert_eq!(paid,m!=2&&r[6]==0);assert_eq!(k.r252_zero,u64::from(r[6]==0));
       if r[6]==0{wins[m]+=1;}else{misses[m]+=1;}}
  if m==1||m==2{assert_eq!(s.u.rng.position,reference.position);assert_ne!(before,reference.position);}else{assert_eq!(s.u.rng.position,before);}
  if paid{let kid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[kid].parent,Some(g.id));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb,botany::water(s.u.cells[i].rb)),(2,0,1));}
  else{assert!(s.u.test_grains.grains.contains_key(&dst));assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(3,0));}
 }}
 for m in 1..=3{assert!(wins[m]>0&&misses[m]>0);}
 println!("R252 genuine opportunities over 40 seeded same fixtures per arm: global only/no-birth, global paid, local paid, untouched all match real physical and RNG receipts");
}
