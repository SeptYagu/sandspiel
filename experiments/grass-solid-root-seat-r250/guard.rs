
#[test]
fn r250_real_spent_litter_moves_only_onto_solid_root_contact(){
 for mode in ["broad","firm"]{for floor in [Species::Soil,Species::Organic,Species::Wall]{
  let mut s=stem(true,true,false);let donor=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let dest=(2*SITE_X,2*SITE_Y+1);
  s.u.cells[donor].ra=90;s.u.cells[donor].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r246_begin(&mut s.u,"litter");r247_begin(&mut s.u,"resting");r249_begin(&mut s.u,"seated");r250_begin(&mut s.u,mode);
  assert!(offer(&mut s.u,donor,2,0,90));let now=s.u.simulation_ticks;s.u.restore_simulation_ticks(now+8);
  let (&src,&g)=s.u.test_grains.grains.iter().find(|(_,g)|g.w==0).unwrap();s.u.test_grains.grains.remove(&src);assert!(s.u.test_grains.grains.insert(dest,g).is_none());
  s.set_with(SITE_X,SITE_Y+1,Species::Organic,botany::pack(1,1),33);s.set_with(SITE_X,SITE_Y+2,floor,0,0);
  let old=stock_plus_small(&s.u);let mut ok=false;for _ in 0..64{let mut k=std::mem::take(&mut s.u.test_grains);ok=k.settle(&mut s.u,dest,g);s.u.test_grains=k;verify(&s,old);if ok{break;}}assert!(ok);
  let moved=floor==Species::Soil||(mode=="broad"&&floor==Species::Organic);let left=mode=="firm"&&floor==Species::Organic;
  let k=&s.u.test_grains;assert_eq!(k.r250_left.len(),usize::from(left));assert_eq!(k.r249_sites.len(),usize::from(moved));assert_eq!(k.r246_paid.len(),1);
  let target=if moved{j}else{i};let litter=if moved{i}else{j};let a=s.u.life_trial.as_ref().unwrap();let child=a.positions[target].unwrap();assert_eq!(a.records[child].parent,Some(g.id));
  assert_eq!((s.u.cells[litter].species,s.u.cells[litter].ra,s.u.cells[litter].rb),(Species::Organic,0,33));assert_eq!(s.u.cells[target].species,Species::Plant);assert_eq!(s.u.cells[j+1].species,floor);
 }}
 println!("R250 same seed germinates and pays above real Soil, second Organic or Wall; firm changes only placement over a second Organic");
}
