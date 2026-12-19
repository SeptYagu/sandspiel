
#[test]
fn n2_shed_geometry_identity_and_controls(){
 use crate::Species::*;
 fn scene(x:i32,k:Species,b:Species,b2:Species,mask:u8,on:bool)->Universe{
   let n=8;let y=2;let mut u=Universe::new(n,n);u.reset();u.cells.fill(crate::EMPTY_CELL);
   let i=u.get_index(x,y);
   u.cells[i]=Cell{species:k,ra:43,rb:crate::botany::pack(1,2),clock:0};u.cells[i+1].species=b;u.cells[i+2].species=b2;
   for (j,(dx,dy)) in [(-1,0),(-1,1),(1,0),(1,1)].iter().copied().enumerate(){
        if x+dx>=0&&x+dx<n{let to=u.get_index(x+dx,y+dy);u.cells[to].species=if mask&(1<<j)!=0{Empty}else{Stone};}}
   u.test_shared_bed=true;u.test_n2_shed=on;Trial::start(&mut u,false);u.birth[i]=22;u.temperatures[i]=29;u
 }
 fn step(u:&mut Universe,x:i32){let c=u.get_cell(x,2);crate::species::update_seed(c,crate::SandApi{x,y:2,universe:u});}
 for x in [0i32,2,5,7] {for m in 0..16u8 {
   let mut u=scene(x,Seed,Plant,Plant,m,true);let i=u.get_index(x,2);
   let before=u.cells.clone();let ids=u.life_trial.clone().unwrap().positions;let rng=u.simulation_random_state();let stats=u.ecology_stats();
   let left=x>0&&m&3==3;let right=x<7&&m&12==12;let dx=if left&&(!right||(x+2+22)%2==0){-1}else if right{1}else{0};
   step(&mut u,x);assert_eq!(rng,u.simulation_random_state());assert_eq!(stats,u.ecology_stats());
   if dx==0{assert!(u.cells==before);assert!(u.life_trial.as_ref().unwrap().positions==ids);}
   else{let dst=u.get_index(x+dx,3);let t=u.life_trial.as_ref().unwrap();assert_eq!(t.positions[dst],ids[i]);assert_eq!(t.positions[i],None);
     assert_eq!((u.cells[dst].species,u.cells[dst].ra,u.cells[dst].rb,u.birth[dst],u.temperatures[dst]),(Seed,before[i].ra,before[i].rb,22,29));
     assert_eq!(u.cells[i].species,Empty);assert!(u.marks.skip(dst,u.cells[dst].clock,u.generation),"destination could update twice in native scan");
     for j in 0..before.len(){if j!=i&&j!=dst{assert_eq!(before[j],u.cells[j]);assert_eq!(t.positions[j],ids[j]);}}
   }
   u.life_trial.as_ref().unwrap().audit(&u);
 }}
 for (k,b,b2) in [(TreeSeed,Plant,Plant),(Seed,Plant,Soil),(Seed,Plant,Organic),(Seed,Soil,Plant),(Seed,Water,Plant),(Seed,Organic,Plant),(Seed,Stone,Plant),(Seed,Empty,Plant)]{
   let mut a=scene(3,k,b,b2,15,false);let mut v=scene(3,k,b,b2,15,true);step(&mut a,3);step(&mut v,3);parity(&a,&v);assert_eq!(a.life_trial,v.life_trial);
   if b==Plant&&k==Seed{assert_eq!(v.shared_bed.n2_slots().len(),1);}
 }
}
