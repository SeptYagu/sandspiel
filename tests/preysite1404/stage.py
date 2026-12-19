"""Only applied in the Actions runner's temporary native tree, after exact archived O1 + 1349 ledger."""
from pathlib import Path as P
def rep(p,a,b):
 p=P(p);s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
l='crate/src/lib.rs';a='crate/src/fauna.rs';c='crate/src/colonization.rs';h='crate/src/lifetime.rs';r='crate/src/lifetime/ordinary0804.rs'
rep(l,'#[cfg(test)] o1_radius:u8,','#[cfg(test)] o1_radius:u8,\n    #[cfg(test)] prey_site_rule:u8,')
rep(l,'#[cfg(test)] o1_radius:0,','#[cfg(test)] o1_radius:0,\n            #[cfg(test)] prey_site_rule:0,')
rep(r,'    let tr=u.life_trial.as_ref().unwrap();tr.audit(&u);','''    u.prey_site_rule=env::var("PREY_RULE").unwrap().parse().unwrap();assert!(u.prey_site_rule<=2);
    let tr=u.life_trial.as_ref().unwrap();tr.audit(&u);''')
rep(a,'fn comfortable(u:&Universe,x:i32,y:i32,i:usize)->bool {','''// Exact existing immediate meal stencil; never probes movement or consumes a draw.
pub(super) fn prey_site_meal(u:&Universe,x:i32,y:i32)->bool {
    ADJ.iter().any(|&(dx,dy)|food(Species::Predator,species(u,x+dx,y+dy)))
}
fn comfortable(u:&Universe,x:i32,y:i32,i:usize)->bool {''')
rep(c,'    let s=match roll%4 {','''    let woody=p.leaves>=3 && p.stems>0;
    let prey=channel && p.mites>=3 && super::fauna::prey_site_meal(u,(i/h) as i32,y as i32-1);
    if prey {u.corridor_visits[9]+=1;if p.predators==0 {u.corridor_visits[10]+=1;if woody {u.corridor_visits[11]+=1;}}}
    let eligible=match u.prey_site_rule {0=>woody,1=>prey,2=>woody&&prey,_=>unreachable!()};
    let s=match roll%4 {''')
rep(c,'3 if p.leaves>=3 && p.stems>0 && p.predators==0=>Predator,','3 if eligible && p.predators==0=>Predator,')
rep(h,'#[serde(skip)] corridor_food:[u32;12],','#[serde(skip)] corridor_food:[u32;12],\n    #[serde(skip)] first_mite_meal_age:Option<u32>,')
rep(h,'Self {corridor_food:[0;12],','Self {first_mite_meal_age:None,corridor_food:[0;12],')
rep(h,'    t.records[id].corridor_food[col]+=1;', '''    if col==4 && t.records[id].first_mite_meal_age.is_none(){
       let age=u.simulation_ticks-t.records[id].birth;t.records[id].first_mite_meal_age=Some(age);
    }
    t.records[id].corridor_food[col]+=1;''')
rep(r,'"food":r.corridor_food','"food":r.corridor_food,"first_meal_age":r.first_mite_meal_age')
with P(c).open('a') as f:f.write("""
#[test]fn p1_paid_exact_attack_sites(){
  fn fixture(mode:u8, placements:&[(i32,i32,Species)]) -> (Universe,usize){
    let mut u=Universe::new(13,10);u.prey_site_rule=mode;
    for k in 0..u.cells.len(){u.cells[k]=Cell{species:Empty,ra:0,rb:0,clock:0};u.temperatures[k]=20;}
    let i=u.get_index(6,6);u.cells[i]=Cell{species:Soil,ra:4,rb:4,clock:0};
    for &(dx,dy,s) in placements {let j=u.get_index(6+dx,5+dy);u.cells[j]=Cell{species:s,ra:60,rb:pack(1,1),clock:0};}
    (u,i)
  }
  let good=[(1,-1,Mite),(2,0,Mite),(-2,0,Mite)];
  let test=|mode,items:&[(i32,i32,Species)],payment:bool,expect:bool|{
    let (mut u,i)=fixture(mode,items);if !payment{u.cells[i].rb=0;}
    let rng=u.simulation_random_state();let b=u.ecology_stats();let before=u.cells.clone();
    establish(&mut u,i,3);
    assert_eq!(u.simulation_random_state(),rng);
    assert_eq!(u.cells[i-1].species==Predator,expect);
    let after=u.ecology_stats();assert_eq!(&b[25..=26],&after[25..=26]);
    if expect {assert_eq!(u.cells[i].ra,before[i].ra-1);assert_eq!(u.cells[i].rb,before[i].rb-1);
        assert_eq!(before.iter().zip(u.cells.iter()).filter(|(a,b)|a!=b).count(),2);}
    else{assert_eq!(u.cells,before);}
  };
  test(1,&good,true,true);test(0,&good,true,false);test(2,&good,true,false);
  test(1,&[(1,0,Wall),(2,0,Mite),(-2,0,Mite),(0,2,Mite)],true,false);
  test(1,&[(1,-1,Mite),(2,0,Mite)],true,false);
  test(1,&[(1,-1,Mite),(2,0,Mite),(-2,0,Mite),(-1,0,Predator)],true,false);
  test(1,&[(1,-1,Mite),(2,0,Mite),(-2,0,Mite),(0,0,Stone)],true,false);
  test(1,&[(1,-1,Mite),(2,0,Mite),(-2,0,Mite),(-1,0,Fire)],true,false);
  test(1,&good,false,false);
  let mut both=good.to_vec();both.extend([(0,2,TreeStem),(-1,2,TreeLeaf),(1,2,TreeLeaf),(0,3,TreeLeaf)]);
  test(2,&both,true,true);
}
""")
