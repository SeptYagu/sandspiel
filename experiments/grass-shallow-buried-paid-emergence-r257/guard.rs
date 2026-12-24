
#[test]
fn r257_shallow_seed_keeps_actual_identity_and_pays_its_own_soil(){
 let mut wins=0;let mut misses=0;
 for why in ["shallow","off","lower","dry","no-mineral","cold-bed","cold-air","occupied","litter","blocked-cover","crumb-in-air"]{
  for seed in 1..=24u32{
   let mut s=stem(true,true,false);let mo=s.idx(X,Y);let i=s.idx(SITE_X,SITE_Y);let j=i+1;let generation=s.u.generation;s.u.restore_simulation_random_state(seed,59,generation);
   let p=(2*SITE_X,2*(SITE_Y+1)+usize::from(why=="lower"));let q=(2*SITE_X,2*SITE_Y+1);
   s.set(SITE_X,SITE_Y,if why=="occupied"{Species::Wall}else{Species::Empty});
   s.set_with(SITE_X,SITE_Y+1,if why=="litter"{Species::Organic}else{Species::Soil},if why=="no-mineral"{0}else{3},if why=="dry"{0}else{2});
   if why=="cold-bed"{s.u.temperatures[j]=0;}if why=="cold-air"{s.u.temperatures[i]=0;}
   if why=="blocked-cover"{s.set_with(SITE_X,SITE_Y-1,Species::Soil,1,1);s.u.temperatures[i-1]=0;}
   s.u.cells[mo].ra=90;s.u.cells[mo].rb=botany::pack(2,0);r243_mode(&mut s.u,"two");r251_begin(&mut s.u,"own");r252_begin(&mut s.u,"local");r256_begin(&mut s.u,"normal");r257_begin(&mut s.u,if why=="off"{"stock"}else{"shallow"});
   let before_birth=stock_plus_small(&s.u);assert!(offer(&mut s.u,mo,2,0,90));verify(&s,before_birth);let t=s.u.simulation_ticks+8;s.u.restore_simulation_ticks(t);
   let mut k=std::mem::take(&mut s.u.test_grains);let (&old,&g)=k.grains.iter().find(|(_,gg)|gg.w==1).unwrap();k.grains.remove(&old);assert!(k.grains.insert(p,g).is_none());
   let other=if why=="crumb-in-air"{let (&old2,&g2)=k.grains.iter().find(|(_,gg)|gg.id!=g.id).unwrap();let pt=(q.0+1,q.1);k.grains.remove(&old2);assert!(k.grains.insert(pt,g2).is_none());Some((pt,g2))}else{None};
   let before=s.u.rng.position;let mut refdraw=s.u.rng.clone();let odds:i32=if s.u.generous_ecology(){2}else{4};let draw=refdraw.gen_range(0..odds);
   let W=s.u.cells[j].rb;let N=s.u.cells[j].ra;k.r257_shallow_sprout(&mut s.u,p,g);let yes=why=="shallow"&&draw==0;
   assert_eq!(k.r257_paid.len(),usize::from(yes));assert_eq!(k.r257_ready.len(),usize::from(matches!(why,"shallow"|"off")));
   if yes{wins+=1;let row=k.r257_paid[0];let kid=row[2] as usize;assert_eq!((row[0],row[1],row[8],row[9]),(t as u64,g.id as u64,i as u64,j as u64));assert_eq!((row[4],row[5],row[6],row[7]),(p.0 as u64,p.1 as u64,q.0 as u64,q.1 as u64));
    assert_eq!(s.u.rng.position,refdraw.position);assert_ne!(before,s.u.rng.position);assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(N-1,W-1));assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,botany::water(s.u.cells[i].rb)),(Species::Plant,g.e,g.w+1));assert_eq!(s.u.life_trial.as_ref().unwrap().records[kid].parent,Some(g.id));assert_eq!(s.u.life_trial.as_ref().unwrap().records[g.id].finish,Some((t,Outcome::Germinated)));assert!(!k.grains.contains_key(&p));assert!(!k.grains.contains_key(&q));}
   else{if why=="shallow"{misses+=1;}assert_eq!(s.u.rng.position,before);assert_eq!(k.grains[&p],g);assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(N,W));assert!(s.u.life_trial.as_ref().unwrap().records[g.id].finish.is_none());}
   if let Some((pt,g2))=other{assert_eq!(k.grains[&pt],g2);}s.u.test_grains=k;verify(&s,before_birth);
  }
 }
 assert!(wins>0&&misses>0);
}
