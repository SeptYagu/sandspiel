#[test]
fn r269_only_actual_remaining_partly_occupied_branch_subslots_are_paid(){
 // Existing original head packet creates independent physical occupants of a known real Empty target.
 for (mode,occupied,neg,expected) in [("stock",1,0,false),("one",3,0,true),("two",2,0,true),("two",3,0,false),("one",4,0,false),("one",1,1,false),("one",1,2,false),("one",1,3,false),("one",1,4,false),("one",1,5,false),("one",1,6,false),("one",1,7,false),("one",1,8,true)] {
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;let dst=root+h;
  r243_mode(&mut s.u,"two");r261_begin(&mut s.u,"share");
  s.u.cells[i].ra=56;s.u.cells[i].rb=botany::pack(1,0);assert!(offer(&mut s.u,i,1,0,56));
  // Root remains real; fill its original up/left outlets with actual stone fixtures,
  // leaving the right coarse Empty intentionally occupied by some independent seed bodies.
  s.u.cells[i].species=Species::Stone;s.u.cells[root-h].species=Species::Stone;
  let mut k=std::mem::take(&mut s.u.test_grains);let old:Vec<_>=k.grains.keys().copied().collect();assert_eq!(old.len(),4);
  let(x,y)=(2*(dst/h),2*(dst%h));let target=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)];let mut prior=Vec::new();
  for (j,p)in old.into_iter().enumerate(){
   let g=k.grains.remove(&p).unwrap();let q=if j<occupied{target[j]}else{(14+j,1)};
   assert!(k.grains.insert(q,g).is_none());prior.push((q,g));
  }
  s.u.test_grains=k;r269_begin(&mut s.u,mode);
  if neg==1{s.u.cells[dst].species=Species::Stone;}
  if neg==2{s.u.cells[root+1].species=Species::Stone;}
  if neg==3{s.u.temperatures[root+1]=0;}
  if neg==4{s.u.cells[root-h].species=Species::Empty;}
  let(mut a,mut n,mut e)=(if neg==8{0}else{2},if neg==5{0}else{2},if neg==6{76}else{80});
  let adult=neg!=7;s.u.cells[root].ra=e;s.u.cells[root].rb=botany::pack(a,n);
  let state=s.u.cells[root];let owner=s.u.life_trial.as_ref().unwrap().positions[root];
  let birth=s.u.birth[root];let tick=s.u.simulation_ticks;let before=stock_plus_small(&s.u);let rn=s.u.rng.position;
  assert_eq!(r269_branch(&mut s.u,root,[Some(i),Some(root-h),Some(dst)],&mut a,&mut n,&mut e,adult,77,1),expected,"{mode} occupied={occupied} neg={neg}");
  assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],owner);assert_eq!(s.u.birth[root],birth);
  assert_eq!(s.u.cells[root],state);
  s.u.cells[root].ra=e;s.u.cells[root].rb=botany::pack(a,n);
  for (q,g)in prior {assert_eq!(s.u.test_grains.grains.get(&q),Some(&g));}
  if expected{
   let r=s.u.test_grains.r269_births.last().unwrap();assert_eq!(r.ids.len(),if mode=="one"{1}else{2});
   assert_eq!(r.before,[botany::water(state.rb),botany::nutrient(state.rb),state.ra]);assert_eq!(r.after,[a,n,e]);
   assert_eq!((e,n),(50,1));assert_eq!(a,if neg==8{0}else{1});assert_eq!(r.residue_q,4-r.ids.len()as u32);
   assert_eq!(r.energy.iter().sum::<u8>(),30);assert_eq!(r.water.iter().sum::<u8>(),u8::from(neg!=8));
   for id in &r.ids{let p=&s.u.life_trial.as_ref().unwrap().records[*id];assert_eq!(p.parent,owner);assert_eq!(p.birth,tick);assert!(p.finish.is_none());assert!(is_small_id(&s.u,*id));}
  }else{assert!(s.u.test_grains.r269_births.is_empty());assert_eq!(s.u.rng.position,rn);}
  assert_eq!(stock_plus_small(&s.u),before);
 }
}
