
#[test]
fn r249_only_spent_paid_singleton_seats_on_next_actual_substrate(){
 for mode in ["control","seated"]{for condition in ["soil","organic","other-grain","remaining-water","remaining-N","wall","water","empty","unfunded","ordinary-soil"]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dest=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r246_begin(&mut s.u,"litter");r247_begin(&mut s.u,"resting");r249_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,donor,2,0,90));let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);
  let (&src,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).unwrap();s.u.test_grains.grains.remove(&src);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  let bw=if condition=="remaining-water"{2}else if condition=="unfunded"{0}else{1};let bn=if condition=="remaining-N"{2}else{1};
  if condition=="ordinary-soil"{s.set_with(SITE_X,SITE_Y+1,Species::Soil,1,1);}else{s.set_with(SITE_X,SITE_Y+1,Species::Organic,botany::pack(bw,bn),27);}
  let floor=match condition{"wall"=>Species::Wall,"water"=>Species::Water,"empty"=>Species::Empty,"organic"=>Species::Organic,_=>Species::Soil};
  s.set_with(SITE_X,SITE_Y+2,floor,0,0);s.u.temperatures[i]=17;s.u.temperatures[j]=14;
  if condition=="other-grain"{let (&other,&v)=s.u.test_grains.grains.iter().find(|(_,v)|v.id!=g.id).unwrap();s.u.test_grains.grains.remove(&other);assert!(s.u.test_grains.grains.insert((dest.0,dest.1+1),v).is_none());}
  let budget=stock_plus_small(&s.u);let stock_floor=s.u.cells[j+1];let mut ok=false;
  for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);ok=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,budget);if ok{break;}}
  assert_eq!(ok,!matches!(condition,"empty"|"unfunded"));assert_eq!(stock_floor,s.u.cells[j+1]);
  let possible=matches!(condition,"soil"|"organic");assert_eq!(s.u.test_grains.r249_sites.len(),usize::from(possible));
  if !ok{assert!(s.u.test_grains.grains.contains_key(&dest));continue;}
  let moved=possible&&mode=="seated";let root=if moved{j}else{i};let child=s.u.life_trial.as_ref().unwrap().positions[root].unwrap();let t=s.u.life_trial.as_ref().unwrap();assert_eq!(t.records[child].parent,Some(g.id));assert_eq!(t.records[g.id].parent,Some(g.owner));
  assert_eq!((s.u.cells[root].species,s.u.temperatures[root]),(Species::Plant,17));assert_eq!(s.u.temperatures[if moved{i}else{j}],14);assert_eq!(s.u.cells[root].rb,botany::pack(g.w+1,0));
  if moved{assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,s.u.cells[i].rb),(Species::Organic,0,27));assert!(t.positions[i].is_none());}
  if possible{let a=s.u.test_grains.r249_sites[0];assert_eq!(a[14],s.u.cells[i].species as i64);assert_eq!(a[15],s.u.cells[j].species as i64);assert_eq!(a[10],a[18]);}
 }}
 println!("R249 full local budgets, real parent/state/temperatures and intact decaying litter; no motion over non-substrate, retained W/N, occupied grain or missing payment");
}
