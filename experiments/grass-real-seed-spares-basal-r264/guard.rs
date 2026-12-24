#[test]
fn r264_satiating_existing_seed_is_consumed_in_place_of_actual_root_destruction(){
 for (mode,location,expected) in [("stock",0,false),("same",0,true),("same",1,false),("near",1,true),("near",2,false),("near",3,false),("near",4,false),("near",5,false),("near",6,false)] {
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let root=i+1;let h=s.u.height as usize;
  r243_mode(&mut s.u,"two");r261_begin(&mut s.u,"share");let (ww,ee)=(1,56);
  s.u.cells[i].ra=ee;s.u.cells[i].rb=botany::pack(ww,0);assert!(offer(&mut s.u,i,ww,0,ee));
  let mite=root+h;let(mx,my)=(mite/h,mite%h);let kind=if location==6{Species::Predator}else{Species::Mite};
  crate::lifetime::arrive(&mut s.u,mite,kind);s.set_with(mx,my,kind,if location==3{72}else{73},botany::pack(0,0));lifecycle::born(&mut s.u,mite);
  let gsite=match location{1=>mite+h,2=>mite+h+1,_=>root};
  let field=s.u.test_grains.grains.keys().find(|p|Kernel::grid(&s.u,**p)==i).copied().unwrap();let g=s.u.test_grains.grains.remove(&field).unwrap();
  let proposed=(2*(gsite/h),2*(gsite%h));assert!(s.u.test_grains.grains.insert(proposed,g).is_none());
  if location==4 {s.u.cells[root].ra=46;}else{s.u.cells[root].ra=32;}
  if location==5 {s.u.cells[root+1].species=Species::Stone;}
  let mut ring=[None;8];ring[0]=Some(root);ring[1]=Some(gsite);
  r264_begin(&mut s.u,mode);let rn=s.u.rng.position;let before=stock_plus_small(&s.u);let state=s.u.cells[root];let id=s.u.life_trial.as_ref().unwrap().positions[root];
  assert_eq!(r264_before(&mut s.u,mite,root,ring),expected,"{mode} location {location}");
  assert_eq!(s.u.test_grains.grains.contains_key(&proposed),!expected);assert_eq!(s.u.rng.position,rn);
  assert_eq!(s.u.cells[root],state);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],id);assert_eq!(stock_plus_small(&s.u),before);
  if expected{assert_eq!(s.u.cells[mite].ra,80);assert_eq!(s.u.test_grains.eaten.last(),Some(&g.id));assert_eq!(s.u.life_trial.as_ref().unwrap().records[g.id].finish,Some((s.u.simulation_ticks,Outcome::Eaten)));}
 }
}
