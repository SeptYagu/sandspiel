
#[test]
fn r244_root_responds_to_real_appetite(){
 for (e,me,k,d) in [(40u8,64u8,"root",16u8),(30,73,"root",7),(24,79,"root",1),(35,55,"root",0),(24,76,"root",0),(46,64,"root",0),(40,64,"rock",0),(40,64,"frozen",0),(40,64,"dry",0),(40,64,"soil_heat",0)] {
   let (mut a,p,m,owner)=fixture(53021,e,me,k);let wn=water_n(&a.u);let stamp=a.u.birth[p];begin("appetite");
   fauna::step(&mut a.u);a.u.life_trial.as_ref().unwrap().audit(&a.u);
   let tr=a.u.life_trial.as_ref().unwrap();
   assert_eq!(water_n(&a.u),wn);assert_eq!(actor_eaten_first(&a.u,m),1);
   if d>0{assert_eq!(tr.positions[p],Some(owner));assert_eq!(a.u.birth[p],stamp);assert_eq!(a.u.cells[p].ra,e-d);assert_eq!(a.u.cells[m].ra,80);let v=events();assert_eq!(v.len(),1);assert_eq!(v[0][8],u64::from(d));}
   else if e<46{assert!(tr.positions[p].is_none());assert_eq!(a.u.cells[m].ra,(me+30).min(100));}
   else{assert_eq!(a.u.cells[p].ra,e-24);}
 }
 begin("two");
}
