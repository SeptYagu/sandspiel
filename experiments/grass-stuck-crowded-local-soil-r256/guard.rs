
#[test]
fn r256_forced_crowd_has_no_free_transport_or_duplicate_germination(){
 for seed in [53021,73973]{
  let mut a=crowded_paid_fixture(seed,false,true);let mut b=crowded_paid_fixture(seed,false,true);let i=a.idx(SITE_X,SITE_Y);
  r251_begin(&mut a.u,"own");r251_begin(&mut b.u,"own");r252_begin(&mut a.u,"local");r252_begin(&mut b.u,"local");r256_begin(&mut a.u,"normal");r256_begin(&mut b.u,"stuck");
  let budget=stock_plus_small(&a.u);let orig=a.u.test_grains.grains.clone();let mut got=false;
  for _ in 0..96{a.run(8);b.run(8);verify(&a,budget);verify(&b,budget);
   if !b.u.test_grains.r256_paid.is_empty(){got=true;break;}
   same_living_layer(&a,&b);
  }
  assert!(got);assert!(a.u.test_grains.r256_paid.is_empty());assert_eq!(b.u.test_grains.r256_paid.len(),1);let (r,rest)=b.u.test_grains.r256_paid[0].clone();
  assert_eq!((r[4],r[5],r[6],r[7]-r[8],r[9]-r[10]),(i as u64,(i+1)as u64,4,1,1));assert_ne!(r[11],r[12]);assert_eq!(rest.len(),3);
  let kid=r[2] as usize;let sid=r[1] as usize;assert_eq!(b.u.life_trial.as_ref().unwrap().records[kid].parent,Some(sid));assert_eq!(b.u.life_trial.as_ref().unwrap().positions[i],Some(kid));
  for [x,y,z] in &rest{let p=(*x,*y);assert_eq!(b.u.test_grains.grains[&p],orig[&p]);assert_eq!(orig[&p].id,*z);}
  for x in [SITE_X-1,SITE_X+1]{b.set(x,SITE_Y,Species::Empty);}
  let mut moved=false;for _ in 0..40{b.run(8);verify(&b,budget);moved|=rest.iter().any(|v|b.u.test_grains.grains.iter().any(|(&p,g)|g.id==v[2]&&p!=(v[0],v[1])));}
  assert!(moved);assert_eq!(b.u.test_grains.settled.iter().filter(|v|v.3==i).count(),1);
 }
 for why in ["open","dry","mineral","cold","occupied","upper","draw"]{
  let mut s=crowded_paid_fixture(53021,false,true);let i=s.idx(SITE_X,SITE_Y);r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"stuck");
  let p=(2*SITE_X,2*SITE_Y+usize::from(why!="upper"));
  match why{"open"=>s.set(SITE_X-1,SITE_Y,Species::Empty),"dry"=>s.u.cells[i+1].rb=0,"mineral"=>s.u.cells[i+1].ra=0,"cold"=>s.u.temperatures[i+1]=0,"occupied"=>s.set(SITE_X,SITE_Y,Species::Wall),_=>{}}
  if why=="draw"{for _ in 0..64{let mut test=s.u.rng.clone();if test.gen_range(0..if s.u.generous_ecology(){2i32}else{4i32})!=0{break;}let _:u32=s.u.rng.gen();}}
  let before=s.u.rng.position;let budget=stock_plus_small(&s.u);let mut k=std::mem::take(&mut s.u.test_grains);let g=k.grains[&p];k.r256_after_transport(&mut s.u,p,g);
  assert_eq!(k.grains[&p],g);assert!(k.r256_paid.is_empty());assert_eq!(before,s.u.rng.position);assert_eq!(k.r256_ready.len(),usize::from(why=="draw"));s.u.test_grains=k;verify(&s,budget);
 }
}
