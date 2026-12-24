// Call the native grain phase on a real terminal seed with its registered owner,
// including positive/negative wind, calm, thresholds, obstacles and unchanged receiver.
#[test]
fn r265_real_wind_can_only_turn_an_unobstructed_falling_grain(){
 for (mode,wx,location,shift) in [("wind",36,0,1),("wind",-36,0,-1),("stock",70,0,0),("wind",35,0,0),("wind",0,0,0),("wind",-35,0,0),("wind",70,1,0),("wind",70,2,0),("wind",-70,3,0),("wind",70,4,0)]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);
  r243_mode(&mut s.u,"two");r261_begin(&mut s.u,"share");
  s.u.cells[i].ra=56;s.u.cells[i].rb=botany::pack(1,0);assert!(offer(&mut s.u,i,1,0,56));
  let mut k=std::mem::take(&mut s.u.test_grains);let keys:Vec<_>=k.grains.keys().copied().collect();assert_eq!(keys.len(),4);
  let g=k.grains.remove(&keys[0]).unwrap();let old=if location==3{(0,3)}else{(9,3)};let down=(old.0,old.1+1);
  assert!(k.grains.insert(old,g).is_none());
  // Park sibling fixtures high in free air: no unrelated landing roll can consume RNG.
  for (n,p) in keys[1..].iter().enumerate(){let a=k.grains.remove(p).unwrap();assert!(k.grains.insert((12+2*n,0),a).is_none());}
  if location==1{let j=Kernel::grid(&s.u,(old.0+1,old.1));s.u.cells[j].species=Species::Stone;}
  if location==2{let j=Kernel::grid(&s.u,(old.0+1,old.1+1));s.u.cells[j].species=Species::Stone;}
  if location==4{let q=k.grains.remove(&(12,0)).unwrap();assert!(k.grains.insert((old.0+1,old.1),q).is_none());}
  s.u.test_grains=k;r265_begin(&mut s.u,mode);s.u.climate.wind_x.fill(wx);s.u.climate.wind_y.fill(0);
  s.u.restore_simulation_ticks(g.born+8);
  let before=stock_plus_small(&s.u);let rng=s.u.rng.position;
  let mut k=std::mem::take(&mut s.u.test_grains);
  assert!(Kernel::air(&s.u,old)&&Kernel::air(&s.u,down)&&!k.occupied(&down));
  let target=k.r265_fall(&s.u,old,down,g);
  assert_eq!(target,((old.0 as i32+shift) as usize,down.1),"{mode} {wx} {location}");
  let eligible=wx.unsigned_abs()>35&&location==0;assert_eq!(k.r265_open,u64::from(eligible));k.r265_bins=[0;5];k.r265_open=0;k.r265_rows.clear();
  // Full native transport in the ordinary empty fixture; intentionally stationary obstruction
  // in location=4 is checked above, since an actual second seed could fall earlier in the sweep.
  if location!=4{
   k.phase(&mut s.u);assert_eq!(k.grains.get(&target),Some(&g));assert_eq!(k.grains.len(),4);
   assert!(k.grains.values().all(|s|s.id!=g.id||*s==g));
  }
  s.u.test_grains=k;assert_eq!(s.u.rng.position,rng);assert_eq!(stock_plus_small(&s.u),before);
  let a=&s.u.life_trial.as_ref().unwrap().records[g.id];assert_eq!(a.parent,Some(g.owner));assert!(a.finish.is_none());
 }
}
