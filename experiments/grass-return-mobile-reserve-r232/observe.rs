#[derive(Default)]
struct R232State {on:Option<bool>, tick:Option<u32>, map:BTreeMap<usize,(usize,usize,usize)>,fresh:Option<(usize,usize)>, counts:BTreeMap<(usize,usize),[u64;5]>, seeds:Vec<Value>}
// Counts by real upper/lower owner: eligible, actual transferred, reached later real branch, genuine seed, genuine clone.
thread_local!{static R232:RefCell<R232State>=RefCell::new(R232State::default());}
fn r232_mode(on:bool){R232.with(|z|*z.borrow_mut()=R232State{on:Some(on),..R232State::default()});}
fn r232_enabled()->bool{R232.with(|z|z.borrow().on.unwrap_or(false))}
fn r232_take()->Value{R232.with(|z|{let q=z.borrow();let rows:Vec<_>=q.counts.iter().map(|((a,b),v)|json!([a,b,v])).collect();json!({"owners":rows,"seeds":q.seeds})})}
pub(crate) fn r232_reflux(u:&Universe,upper:usize,lower:usize,an:u8,bn:u8)->bool{
 R232.with(|z|{let mut q=z.borrow_mut();let Some(on)=q.on else{return false;};
 assert_eq!(upper+1,lower);assert_eq!(upper/u.height as usize,lower/u.height as usize);assert!(an>=3&&bn==0&&botany::nutrient(u.cells[upper].rb)==an);
 let tr=u.life_trial.as_ref().unwrap();let a=tr.positions[upper].unwrap();let b=tr.positions[lower].unwrap();assert!(tr.records[a].finish.is_none()&&tr.records[b].finish.is_none());
 if q.tick!=Some(u.simulation_ticks){q.map.clear();q.tick=Some(u.simulation_ticks);}
 let c=q.counts.entry((a,b)).or_default();c[0]+=1;if !on{return false;}c[1]+=1;
 assert!(q.fresh.is_none());q.fresh=Some((upper,lower));q.map.remove(&upper);q.map.insert(lower,(upper,a,b));true})
}
pub(crate) fn r232_exchange(u:&Universe,upper:usize,lower:usize,an:u8,bn:u8){R232.with(|z|{let mut q=z.borrow_mut();if q.on!=Some(true){return;}
 if q.fresh.take()==Some((upper,lower)){assert_eq!(an+1,botany::nutrient(u.cells[upper].rb));assert_eq!(bn,1);return;}
 if botany::nutrient(u.cells[upper].rb)!=an{q.map.remove(&upper);}if botany::nutrient(u.cells[lower].rb)!=bn{q.map.remove(&lower);}
});}
pub(crate) fn r232_soil_change(u:&Universe,i:usize,n:u8){R232.with(|z|{let mut q=z.borrow_mut();if q.on==Some(true)&&n!=botany::nutrient(u.cells[i].rb){q.map.remove(&i);}});}
pub(crate) fn r232_branch(u:&Universe,i:usize,j:usize,role:Species,original_n:u8){R232.with(|z|{let mut q=z.borrow_mut();
 if q.on!=Some(true)||q.tick!=Some(u.simulation_ticks){return;}
 let Some((src,a,b))=q.map.remove(&i)else{return;};let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[i],Some(b));assert_eq!(original_n,1);
 let c=q.counts.get_mut(&(a,b)).unwrap();c[2]+=1;
 if role==Species::Seed{c[3]+=1;let id=tr.positions[j].unwrap();assert_eq!(tr.records[id].parent,Some(b));assert_eq!(tr.records[id].birth,u.simulation_ticks);
 q.seeds.push(json!({"upper":src,"lower":i,"target":j,"donor":a,"owner":b,"seed":id,"tick":u.simulation_ticks}));}
 else{assert_eq!(role,Species::Plant);assert_eq!(tr.positions[j],Some(b));c[4]+=1;}
 });}
fn r232_guard_setup(mode:u8,trial_seed:u32,on:bool)->(Scenario,usize,usize){
 use Species::*;let mut s=Scenario::new(11,9);let (x,y)=(5,3);let l=s.idx(x,y);let a=if mode==2{s.idx(x-1,y)}else{s.idx(x,y-1)};
 s.set_with(x,y,Plant,if mode==6{40}else{98},botany::pack(if mode==5{0}else{3},if mode==4{1}else{0}));s.set_with(x,y+1,Soil,0,0);
 if mode==8{s.set_with(a/s.h,a%s.h,Plant,98,botany::pack(2,3));}
 Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,l);let b=s.u.birth[l];if mode!=8{
 super::grow(&mut s.u,l,a,Plant,false);s.set_with(a/s.h,a%s.h,Plant,98,botany::pack(2,if mode==3{2}else{3}));}
 s.u.birth[a]=if mode==1{b+1}else{b};s.u.seed_initial_simulation(trial_seed);s.u.restore_simulation_ticks(if mode==7{8}else{8*DAY+8});
 s.u.temperatures.fill(18);if mode==9{s.u.temperatures[a]=0;}if mode==10{s.u.temperatures[l]=0;}
 s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();r232_mode(on);
 (s,a,l)
}
#[test]#[ignore]
fn r232_native_reverse_mobile_mineral(){
 let mut receipt=Vec::new();let mut good=None;
 for trial_seed in 1..=1000 {
  let(mut s,a,l)=r232_guard_setup(0,trial_seed,true);let g=s.u.ecology_stats()[25..=26].to_vec();let r=s.u.simulation_random_state();
  botany::r232_native_reserves(&mut s.u,a,l,true);assert_eq!(r,s.u.simulation_random_state());
  assert_eq!((botany::nutrient(s.u.cells[a].rb),botany::nutrient(s.u.cells[l].rb)),(2,1));
  let x=l/s.h;let y=l%s.h;botany::step_cell(&mut s.u,x,y,100);
  s.u.life_trial.as_ref().unwrap().audit(&s.u);assert_eq!(&s.u.ecology_stats()[25..=26],g.as_slice());let v=r232_take();
  if !v["seeds"].as_array().unwrap().is_empty(){let k=v["seeds"][0]["target"].as_u64().unwrap() as usize;
   assert_eq!(s.u.cells[k].species,Species::Seed);assert_eq!((s.u.cells[k].ra,s.u.cells[k].rb),(30,botany::pack(1,0)));assert_eq!(botany::nutrient(s.u.cells[l].rb),0);assert_eq!(v["owners"][0][2],json!([1,1,1,1,0]));
   good=Some(trial_seed);receipt.push(json!({"paid":v,"seed":trial_seed,"donorLeft":2,"lowerSpent":1}));break;}
 }
 let seed=good.unwrap();let(mut old,a,b)=r232_guard_setup(0,seed,false);let x=b/old.h;let y=b%old.h;botany::r232_native_reserves(&mut old.u,a,b,true);botany::step_cell(&mut old.u,x,y,100);assert_eq!(r232_take()["owners"][0][2],json!([1,0,0,0,0]));assert_eq!(botany::nutrient(old.u.cells[a].rb),3);
 for mode in [1u8,2,3,4,5,6,7,9,10]{let mut values=Vec::new();for on in [false,true]{let(mut s,a,l)=r232_guard_setup(mode,seed,on);let v=mode!=2;
 botany::r232_native_reserves(&mut s.u,a,l,v);assert!(r232_take()["owners"].as_array().unwrap().is_empty());s.u.life_trial.as_ref().unwrap().audit(&s.u);values.push(full_field_state(&s.u));}assert_eq!(values[0],values[1]);receipt.push(json!({"mode":mode,"exact":true}));}
 // Same coarse birth stamp does not prove same owner. Keep measurable unrelated transfer in this positive discriminator and reject it as a field success.
 let(mut s,a,l)=r232_guard_setup(8,seed,true);botany::r232_native_reserves(&mut s.u,a,l,true);let r=r232_take();assert_ne!(r["owners"][0][0],r["owners"][0][1]);assert_eq!(r["owners"][0][2],json!([1,1,0,0,0]));receipt.push(json!({"crossOwnerDetected":r}));
 fs::write(env::var("R232_GUARD").unwrap(),serde_json::to_vec(&receipt).unwrap()).unwrap();
}
