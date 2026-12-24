
#[test]
fn r253_virtual_occupant_does_not_consume_or_block_real_wet_germination(){
 for mode in ["unlimited","bounded"] {
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dst=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"shadow");r253_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,mo,2,0,90));let t=s.u.simulation_ticks+8;s.u.restore_simulation_ticks(t);
  let (&old,&g)=s.u.test_grains.grains.iter().find(|(_,v)|v.w==1).unwrap();s.u.test_grains.grains.remove(&old);assert!(s.u.test_grains.grains.insert(dst,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Soil,3,0);s.set_with(SITE_X-3,SITE_Y+1,Species::Soil,3,2);let donor=s.idx(SITE_X-3,SITE_Y+1);
  let budget=stock_plus_small(&s.u);let chance:i32=if s.u.generous_ecology(){2}else{4};
  let pos=(1..1000u64).find(|&n|{let mut probe=crate::SimulationRandom::new(n);probe.gen_range(0..chance)!=0&&probe.gen_range(0..chance)==0}).unwrap();
  let gen0=s.u.generation;s.u.restore_simulation_random_state(pos as u32,(pos>>32) as u32,gen0);
  for attempt in 0..3{
   let before=s.u.rng.position;let mut k=std::mem::take(&mut s.u.test_grains);assert!(!k.settle(&mut s.u,dst,g));s.u.test_grains=k;verify(&s,budget);
   let k=&s.u.test_grains;assert_eq!(k.r253_won.len(),usize::from(attempt>=1));assert_eq!(k.r253_repeat,u64::from(attempt==2));assert_eq!(k.r253_skip,u64::from(mode=="bounded"&&attempt==2));
   assert_eq!(s.u.rng.position==before,mode=="bounded"&&attempt==2);assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(3,0));assert!(k.grains.contains_key(&dst)&&k.r251_used.is_empty());
   if attempt>=1{assert_eq!(k.r253_won[&g.id],[t as u64,g.id as u64,g.owner as u64,i as u64]);}
  }
  let n=s.u.test_grains.r252_attempts;
  s.u.cells[donor].rb-=1;s.u.cells[j].rb+=1;verify(&s,budget);
  let mut paid=false;for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);paid=k.settle(&mut s.u,dst,g);s.u.test_grains=k;verify(&s,budget);if paid{break;}}
  assert!(paid);let kid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[kid].parent,Some(g.id));
  assert_eq!((s.u.cells[i].ra,botany::water(s.u.cells[i].rb),s.u.cells[j].ra,s.u.cells[j].rb),(19,2,2,0));assert_eq!(s.u.test_grains.r252_attempts,n);assert!(s.u.test_grains.r251_used.is_empty());
 }
}
