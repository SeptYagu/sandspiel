
#[test]
fn r255_four_spent_physical_quarters_join_only_one_accepting_native_litter_cell(){
 for mode in ["soil","litter"]{for case in ["adjacent","same","full","cold","hot","wall","separate","soil-first"]{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let at=s.idx(SITE_X,SITE_Y);let below=at+1;
  let mite=s.idx(SITE_X+1,SITE_Y);let t=s.u.simulation_ticks;
  for x in 0..10 {if x!=SITE_X{s.set(x,SITE_Y+1,Species::Wall);}}
  let n=if case=="full"{15}else{2};let progress=soil::DECAY_DONE;let j=if case=="same"{at}else{below};
  s.set_with(SITE_X,SITE_Y+1,Species::Organic,botany::pack(1,n),progress);
  if case=="same"{s.set_with(SITE_X,SITE_Y,Species::Organic,botany::pack(1,n),progress);s.set(SITE_X,SITE_Y+1,Species::Wall);}
  if case=="wall"{s.set(SITE_X,SITE_Y+1,Species::Wall);}
  if case=="soil-first"{s.set_with(SITE_X,SITE_Y,Species::Soil,1,0);}
  if case=="cold"{s.u.temperatures[j]=0;}if case=="hot"{s.u.temperatures[j]=46;}
  s.set_with(SITE_X+1,SITE_Y,Species::Mite,10,botany::pack(0,0));if s.u.life_trial.as_ref().unwrap().positions[mite].is_none(){s.u.life_trial.as_mut().unwrap().register(mite,Species::Mite,t,None);}lifecycle::born(&mut s.u,mite);
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r255_begin(&mut s.u,mode);
  let budget=stock_plus_small(&s.u);assert!(offer(&mut s.u,mo,2,0,90));verify(&s,budget);
  let mut k=std::mem::take(&mut s.u.test_grains);let gs=std::mem::take(&mut k.grains);assert_eq!(gs.len(),4);
  let slots:Vec<_>=gs.into_iter().enumerate().map(|(a,(_,g))|{let mut pos=(2*SITE_X+a%2,2*SITE_Y+a/2);
      if case=="separate"&&a==3{pos=(2*(SITE_X+1)+1,2*(SITE_Y-1)+1);}k.grains.insert(pos,g);pos}).collect();
  let cell=s.u.cells[j];let measured_temperature=s.u.temperatures[j];let rng=s.u.simulation_random_state();let mut ids=Vec::new();
  for (a,p) in slots.iter().enumerate(){
    ids.push(k.grains[p].id);assert!(k.bite(&mut s.u,mite,*p));k.return_to_actual_soil(&mut s.u);
    if a<3 {assert!(k.r255_pay.is_empty());assert_eq!(s.u.cells[j].ra,cell.ra);}
  }
  let hit=matches!(case,"adjacent"|"same");let paid=hit&&mode=="litter";
  assert_eq!(k.r255_first.len(),usize::from(hit));assert_eq!(k.r255_pay.len(),usize::from(paid));
  assert_eq!(k.eaten,ids);assert!(k.grains.is_empty());assert_eq!(rng,s.u.simulation_random_state());
  if hit{assert_eq!((s.u.cells[j].species,s.u.cells[j].ra,s.u.cells[j].rb),(Species::Organic,botany::pack(1,n+u8::from(paid)),progress));}
  if paid {let(r,deb)=&k.r255_pay[0];assert_eq!(*r,[t as u64,j as u64,4,0,2,3,1,1,progress as u64,progress as u64,measured_temperature as u64,1]);assert_eq!(deb.len(),4);assert!(deb.iter().all(|q|q[2]==1&&q[3]==0));}
  if case=="soil-first"{assert_eq!(s.u.cells[at].ra,2);assert_eq!(s.u.cells[below].ra,cell.ra);}
  k.return_to_actual_soil(&mut s.u);assert_eq!(k.r255_pay.len(),usize::from(paid));s.u.test_grains=k;verify(&s,budget);
  if case=="adjacent"{soil::step_rows(&mut s.u,SITE_Y+1..SITE_Y+2);assert_eq!((s.u.cells[below].species,s.u.cells[below].ra,s.u.cells[below].rb),(Species::Soil,n+u8::from(paid),1));verify(&s,budget);}
 }}
}
