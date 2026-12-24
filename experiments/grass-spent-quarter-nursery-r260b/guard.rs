
#[test]
fn r260_one_intact_and_three_spent_quarters_can_pay_once(){
 for mode in ["standard","residue"]{for kind in ["wet","short","far","cold","dry","cover","organic","rich","rich-wall"]{
  let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let mite=s.idx(SITE_X+1,SITE_Y);
  let tick=s.u.simulation_ticks;s.set_with(SITE_X+1,SITE_Y,Species::Mite,10,botany::pack(0,0));if s.u.life_trial.as_ref().unwrap().positions[mite].is_none(){s.u.life_trial.as_mut().unwrap().register(mite,Species::Mite,tick,None);}lifecycle::born(&mut s.u,mite);
  let n=if matches!(kind,"rich"|"rich-wall"){2}else{0};let w=u8::from(kind!="dry");
  s.set_with(SITE_X,SITE_Y+1,if kind=="organic"{Species::Organic}else{Species::Soil},n,w);
  if kind=="cold"{s.u.temperatures[j]=0;}if matches!(kind,"cover"|"rich-wall"){s.set(SITE_X,SITE_Y-1,Species::Wall);}
  s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r260_begin(&mut s.u,mode);
  let budget=stock_plus_small(&s.u);assert!(offer(&mut s.u,mo,2,0,90));verify(&s,budget);
  let a=2*SITE_X;let b=2*SITE_Y;let dst=(a,b+1);let mut k=std::mem::take(&mut s.u.test_grains);
  let mut all=std::mem::take(&mut k.grains).into_values().collect::<Vec<_>>();let at=all.iter().position(|g|g.w==1).unwrap();let g=all.remove(at);
  assert!(k.grains.insert(dst,g).is_none());let sample=[(a,b),(a+1,b),(a+1,b+1)];
  for (n,(p,c)) in sample.iter().copied().zip(all.into_iter()).enumerate(){
   assert!(k.grains.insert(p,c).is_none());
   if kind=="short"&&n==2{
    let move_live=(a+4,b);let obj=k.grains.remove(&p).unwrap();assert!(k.grains.insert(move_live,obj).is_none());continue;
   }
   assert!(k.bite(&mut s.u,mite,p));assert_eq!(s.u.life_trial.as_ref().unwrap().records[c.id].finish,Some((tick,Outcome::Eaten)));
   if kind=="far"&&n==2{let real=k.husks.remove(&p).unwrap();assert!(k.husks.insert((a+4,b+1),real).is_none());}
  }
  let (q,_)=k.r260_shells(&s.u,i);assert_eq!(q,if matches!(kind,"short"|"far"){2}else{3});
  if matches!(kind,"cover"|"rich-wall"){assert_eq!(s.u.cells[i-1].species,Species::Wall);assert_eq!(crate::sprout::cover_blocker(&s.u,i,i%(s.u.height as usize)),0,"stock burial helper does not reject overhead walls");}
  let was=s.u.rng.position;let mut ok=false;
  for tries in 1..=64{ s.u.restore_simulation_ticks(tick+8*tries);if k.settle(&mut s.u,dst,g){ok=true;break;}}
  let hit=(kind=="wet"&&mode=="residue")||matches!(kind,"rich"|"rich-wall");assert_eq!(ok,hit,"mode={} condition={}",mode,kind);
  assert_eq!(k.r260_recycled.len(),usize::from(kind=="wet"&&mode=="residue"));
  if !matches!(kind,"rich"|"rich-wall") {assert_eq!(was,s.u.rng.position);}
  if hit{
   let child=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(s.u.life_trial.as_ref().unwrap().records[child].parent,Some(g.id));
   assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,botany::water(s.u.cells[i].rb)),(Species::Plant,19,2));
   assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(if matches!(kind,"rich"|"rich-wall"){1}else{0},0));
   if kind=="wet"{let (r,deb)=&k.r260_recycled[0];assert_eq!(r[1],g.id as u64);assert_eq!(r[2],child as u64);assert_eq!(&r[8..15],&[0,0,1,0,1,2,19]);assert_eq!(deb.iter().map(|r|r[2]-r[3]).sum::<u64>(),3);assert!(deb.iter().all(|r|r[4]==r[5]));assert_eq!(k.r260_shells(&s.u,i).0,0);}
   assert!(!k.grains.contains_key(&dst));assert!(!k.settle(&mut s.u,dst,g));
  }else{assert!(k.grains.contains_key(&dst));assert_eq!(k.r260_shells(&s.u,i).0,q);}
  s.u.test_grains=k;verify(&s,budget);
 }}
}
