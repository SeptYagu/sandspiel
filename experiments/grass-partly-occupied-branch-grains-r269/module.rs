// A real N1 branch payment is already permitted. A partially occupied
// coarse Empty slot need not block every remaining physical subslot.
// No clone or overlap, no new free energy/water/structural mineral.
#[derive(Clone,Debug,serde::Serialize)]
struct R269Birth {
 tick:u32,mother:usize,mother_birth:u32,src:usize,dst:usize,
 capacity:usize,occupied_before:usize,slots:Vec<Pos>,ids:Vec<usize>,
 before:[u8;3],after:[u8;3],water:Vec<u8>,energy:Vec<u8>,
 residue_q:u32,bed:u8,seed_threshold:u8,rng_before:u64,rng_after:u64,
}
pub(crate) fn r269_begin(u:&mut Universe,m:&str){
 u.test_grains.r269_mode=match m{"stock"=>1,"one"=>2,"two"=>3,_=>panic!("R269 mode")};
}
pub(crate) fn r269_facts(u:&Universe)->serde_json::Value{
 let k=&u.test_grains;let t=u.life_trial.as_ref().unwrap();
 let ids=k.r269_births.iter().flat_map(|b|b.ids.iter().copied()).collect::<std::collections::BTreeSet<_>>();
 let mut children:BTreeMap<usize,Vec<(usize,u32,Option<(u32,Outcome)>)>>=BTreeMap::new();
 for (id,r) in t.records.iter().enumerate(){
  if r.species==Species::Plant&&!r.arrival {
   if let Some(p)=r.parent.filter(|p|ids.contains(p)){children.entry(p).or_default().push((id,r.birth,r.finish));}
  }
 }
 let fates:Vec<_>=ids.into_iter().map(|id|{
  let r=&t.records[id];let c=children.remove(&id).unwrap_or_default();
  assert_eq!(r.species,Species::Seed);assert!(!r.arrival);
  if let Some((at,Outcome::Germinated))=r.finish {assert_eq!(c.len(),1);assert_eq!(c[0].1,at);}else{assert!(c.is_empty());}
  if r.finish.is_none(){assert!(k.grains.values().any(|g|g.id==id));}
  serde_json::json!([id,r.parent.unwrap(),r.birth,r.finish,c])
 }).collect();
 serde_json::json!({"visits":k.r269_visits,"opportunityParents":k.r269_parents,"births":k.r269_births,"fates":fates})
}
pub(crate) fn r269_branch(u:&mut Universe,i:usize,ns:[Option<usize>;3],a:&mut u8,n:&mut u8,e:&mut u8,adult:bool,threshold:u8,chance:i32)->bool {
 let mode=u.test_grains.r269_mode;
 if mode==0||!u.test_grains.enabled||u.life_trial.is_none()||!adult||*n==0||*e<threshold||chance<=0{return false;}
 let h=u.height as usize;
 if u.cells[i].species!=Species::Plant||i%h+1>=h||!matches!(u.cells[i+1].species,Species::Soil|Species::Organic)||u.temperatures[i+1]<=0{return false;}
 let k=&u.test_grains;
 // Ordinary whole-output route always retains its old priority.
 if ns.iter().flatten().any(|&j|u.cells[j].species==Species::Empty&&k.physical_count(u,j)==0){return false;}
 let room:Vec<_>=ns.iter().flatten().copied().filter_map(|j|{
  if u.cells[j].species!=Species::Empty||k.physical_count(u,j)==0{return None;}
  let(x,y)=(2*(j/h),2*(j%h));let slots:Vec<_>=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().copied().filter(|p|!k.occupied(p)).collect();
  if slots.is_empty(){None}else{Some((j,slots))}
 }).collect();
 if room.is_empty(){return false;}
 let cap2=room.iter().any(|(_,slots)|slots.len()>=2);
 let t=u.life_trial.as_ref().unwrap();let parent=t.positions[i].unwrap();let born=t.records[parent].birth;
 assert!(t.records[parent].finish.is_none());
 let rng_before=u.rng.position;let mut look=crate::SimulationRandom::new(rng_before);
 let win=look.gen_range(0..chance)==0;
 let k=&mut u.test_grains;k.r269_visits[0]+=1;k.r269_visits[1]+=u64::from(cap2);k.r269_visits[2]+=u64::from(win);k.r269_visits[3]+=u64::from(win&&cap2);
 k.r269_parents.entry(parent).or_insert([0;4]).iter_mut().zip([true,cap2,win,win&&cap2]).for_each(|(x,v)|*x+=u64::from(v));
 if mode==1||!win{return false;}
 let count=if mode==3{2}else{1};
 let Some((j,p))=room.into_iter().find(|(_,slots)|slots.len()>=count)else{return false;};
 if k.grains.len()+k.micro.len()+count>MAX_BODIES{return false;}
 let capacity=p.len();let occupied=4-capacity;assert!(occupied>0);
 let before=[*a,*n,*e];let w=u8::from(*a>0);
 let mut water=vec![0u8;count];water[0]=w;let energy=vec![30/count as u8;count];
 assert_eq!(u.rng.gen_range(0..chance),0);assert_eq!(u.rng.position,look.position);
 *a-=w;*n-=1;*e-=30;
 let tick=u.simulation_ticks;let temp=u.temperatures[i];let bed=u.cells[i+1].species as u8;
 let t=u.life_trial.as_mut().unwrap();let mut ids=Vec::new();let slots=p.into_iter().take(count).collect::<Vec<_>>();
 for (p,(w,e)) in slots.iter().copied().zip(water.iter().copied().zip(energy.iter().copied())){
  let id=t.records.len();let mut r=Individual::new(Species::Seed,Some(parent),tick);r.parts=[1,0,0];
  t.records.push(r);ids.push(id);
  assert!(k.grains.insert(p,Grain{id,owner:parent,born:tick,temp,w,e}).is_none());
  u.grass_seed_birth_observation.record(tick,true);
 }
 let residue_q=4-count as u32;k.husks.entry(slots[0]).or_default().q+=residue_q;
 assert_eq!(t.positions[i],Some(parent));assert!(t.records[parent].finish.is_none());
 u.grass_mineral_flow.record(crate::grass_mineral_flow::Event::ReserveToSeed);
 k.r269_births.push(R269Birth{tick,mother:parent,mother_birth:born,src:i,dst:j,capacity,occupied_before:occupied,slots,ids,before,after:[*a,*n,*e],water,energy,residue_q,bed,seed_threshold:threshold,rng_before,rng_after:u.rng.position});
 true
}
