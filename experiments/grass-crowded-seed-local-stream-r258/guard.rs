#[test]
fn r258_seed_stream_advances_once_per_qualified_opportunity(){
 let mut wins=0;let mut misses=0;let mut multi=0;
 for seed in 1..=64u32{
  let mut a=crowded_paid_fixture(53021,false,true);let mut b=crowded_paid_fixture(53021,false,true);let i=a.idx(SITE_X,SITE_Y);let p=(2*SITE_X,2*SITE_Y+1);
  for (s,m) in [(&mut a,"global"),(&mut b,"local")]{
   let generation=s.u.generation;s.u.restore_simulation_random_state(seed,59,generation);
   r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");r258_begin(&mut s.u,m);
  }
  let before=a.u.rng.position;assert_eq!(before,b.u.rng.position);let mut refdraw=a.u.rng.clone();let odds=if a.u.generous_ecology(){2i32}else{4i32};let r=refdraw.gen_range(0..odds);
  let n=a.u.cells[i+1].ra;let w=a.u.cells[i+1].rb;let budget=stock_plus_small(&a.u);let orig=a.u.test_grains.grains.clone();
  for s in [&mut a,&mut b]{
   let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);s.u.test_grains=k;verify(s,budget);
  }
  let ka=&a.u.test_grains;let kb=&b.u.test_grains;assert_eq!(ka.r258_draws.len(),1);assert_eq!(kb.r258_draws.len(),1);assert_eq!(&ka.r258_draws[0][..11],&kb.r258_draws[0][..11]);assert_eq!(kb.r258_position,Some(refdraw.position));assert_eq!(ka.r258_position,None);
  assert_eq!(ka.grains,kb.grains);assert_eq!(ka.settled,kb.settled);assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],b.u.life_trial.as_ref().unwrap().positions[i]);
  assert_eq!(a.u.cells[i],b.u.cells[i]);assert_eq!(a.u.cells[i+1],b.u.cells[i+1]);assert_eq!(b.u.rng.position,before);
  if r==0{
   wins+=1;assert_eq!(a.u.rng.position,refdraw.position);assert_eq!(ka.r256_paid.len(),1);let (ra,sa)=&ka.r256_paid[0];let (rb,sb)=&kb.r256_paid[0];assert_eq!(&ra[..12],&rb[..12]);assert_eq!(sa,sb);assert_eq!(sa.len(),3);
   assert_eq!((a.u.cells[i+1].ra,a.u.cells[i+1].rb),(n-1,w-1));let g=orig[&p];assert_eq!(a.u.cells[i].species,Species::Plant);assert_eq!(b.u.life_trial.as_ref().unwrap().records[ra[2] as usize].parent,Some(g.id));for [x,y,id] in sa{assert_eq!(kb.grains[&(*x,*y)].id,*id);}
  }else{
   misses+=1;assert_eq!(a.u.rng.position,before);assert!(ka.r256_paid.is_empty()&&kb.r256_paid.is_empty());assert_eq!(kb.grains,orig);
   let old=refdraw.position;let r2=refdraw.gen_range(0..odds);let mut k=std::mem::take(&mut b.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut b.u,p,g);let row=k.r258_draws[1];assert_eq!((row[6],row[7],row[8],row[10],row[11]),(before,old,refdraw.position,r2 as u64,before));b.u.test_grains=k;verify(&b,budget);multi+=1;
  }
 }
 assert!(wins>0&&misses>0&&multi>0);
}
