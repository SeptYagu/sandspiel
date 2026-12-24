// Test-only placement inside the actual physical grain layer. The rule uses geometry, not cohort identity.
pub(crate) fn r264_begin(u:&mut Universe,m:&str){u.test_grains.r264_mode=match m{"stock"=>1,"same"=>2,"near"=>3,_=>panic!("unknown meal mode")};}
pub(crate) fn r264_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"opportunities":k.r264_op,"rootAndGrain":k.r264_meals})}
pub(crate) fn r264_before(u:&mut Universe,m:usize,j:usize,ring:[Option<usize>;8])->bool{
 let mode=u.test_grains.r264_mode;if mode==0||!u.test_grains.enabled||!u.test_partial_leaf_grazing{return false;}
 let(h,a,b)=(u.height as usize,u.cells[m],u.cells[j]);
 if a.species!=Species::Mite||!(73..=79).contains(&a.ra)||b.species!=Species::Plant||b.ra>=46||j%h+1>=h||!matches!(u.cells[j+1].species,Species::Soil|Species::Organic){return false;}
 u.test_grains.r264_op+=1;
 let real=|k:usize|{
  if (m/h).abs_diff(k/h)+(m%h).abs_diff(k%h)!=1{return None;}
  let(x,y)=(2*(k/h),2*(k%h));
  [(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().find_map(|p|u.test_grains.grains.get(p).copied().map(|g|(k,g)))
 };
 let pick=real(j).or_else(||ring.iter().flatten().find_map(|&k|real(k)));
 let Some((at,g))=pick else{return false;};let handled=mode==3||(mode==2&&at==j);
 let trial=u.life_trial.as_ref().expect("field receipt requires identity trial");
 let (plant,mite)=(trial.positions[j].expect("living basal owner"),trial.positions[m].expect("live mite"));
 let before=u.birth[j];let count=u.test_grains.grains.len();let tick=u.simulation_ticks;
 if handled{
  assert!(autonomous_bite(u,m,at));assert_eq!(u.test_grains.grains.len()+1,count);
  assert_eq!(u.test_grains.eaten.last(),Some(&g.id));assert_eq!((u.cells[m].ra,u.cells[j],u.birth[j]),(a.ra+7,b,before));
  let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[j],Some(plant));assert_eq!(tr.records[g.id].finish,Some((tick,Outcome::Eaten)));
 }
 u.test_grains.r264_meals.push([tick as i64,plant as i64,mite as i64,g.id as i64,g.owner as i64,m as i64,j as i64,at as i64,b.ra as i64,a.ra as i64,u.cells[m].ra as i64,i64::from(handled),before as i64,u.cells[j+1].species as i64,g.born as i64,g.w as i64]);
 handled
}
