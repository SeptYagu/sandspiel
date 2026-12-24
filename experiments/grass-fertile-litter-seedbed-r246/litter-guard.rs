
#[test]
fn r246_wet_organic_requires_payment_and_preserves_decay(){
 for mode in ["two","litter"]{for bad in ["good","dry","empty-n","frozen","stone","crowded","water","cover"]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let d=s.idx(SITE_X,SITE_Y);let j=d+1;
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r246_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,donor,2,0,90));let start=s.u.simulation_ticks;s.u.restore_simulation_ticks(start+8);
  let (&at,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).unwrap();let dest=(2*SITE_X,2*SITE_Y+1);
  assert_eq!(s.u.cells[d].species, Species::Empty);assert!(s.u.test_grains.grains.remove(&at).is_some());assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  s.u.cells[j]=Cell{species:Species::Organic,ra:botany::pack(if bad=="dry"{0}else{3},if bad=="empty-n"{0}else{4}),rb:27,clock:s.u.generation};
  if bad=="frozen"{s.u.temperatures[j]=0;}if bad=="stone"{s.u.cells[j].species=Species::Wall;}if bad=="water"{s.u.cells[j].species=Species::Water;}
  if bad=="crowded"{let (&other,&v)=s.u.test_grains.grains.iter().find(|(_,v)|v.id!=g.id).unwrap();s.u.test_grains.grains.remove(&other);assert!(s.u.test_grains.grains.insert((dest.0+1,dest.1),v).is_none());}
  if bad=="cover"{s.u.cells[d-1]=Cell{species:Species::Water,ra:0,rb:0,clock:0};s.u.temperatures[d-1]=0;}
  let budget=stock_plus_small(&s.u);let initial=s.u.cells[j];let mut success=false;
  for _ in 0..32{let mut k=std::mem::take(&mut s.u.test_grains);let got=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,budget);if got{success=true;break;}if bad!="good"||mode=="two"{break;}}
  assert_eq!(success,mode=="litter"&&bad=="good");
  assert_eq!(s.u.test_grains.r246_ready.len(),usize::from(bad=="good"));
  if success{assert_eq!(s.u.cells[j].species,Species::Organic);assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(botany::pack(2,3),27));let rec=s.u.test_grains.r246_paid[0];assert_eq!(rec[1],g.id as u32);assert_eq!(rec[6..12],[botany::pack(3,4) as u32,botany::pack(2,3) as u32,27,27,0,1]);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[d],Some(rec[2] as usize));}
  else{assert_eq!(s.u.cells[j],initial);assert!(s.u.test_grains.grains.contains_key(&dest));assert!(s.u.test_grains.r246_paid.is_empty());}
 }}
 println!("R246 physical drying/sterility/freezing/solid/crowding/frozen-cover/water exclusions; one real grain paid packed Organic W1,N1 with unchanged decay stamp");
}
