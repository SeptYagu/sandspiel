// R225 only observes or follows a real vertically moving sole Soil support.
thread_local!{
 static R225_ON:RefCell<bool>=const{RefCell::new(false)};
 static R225_EVENTS:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};
}
fn r225_mode(on:bool){R225_ON.with(|v|*v.borrow_mut()=on);R225_EVENTS.with(|v|*v.borrow_mut()=Some(Vec::new()));}
fn r225_enabled()->bool{R225_ON.with(|v|*v.borrow())}
fn r225_take()->Vec<Value>{R225_EVENTS.with(|v|v.borrow_mut().take().unwrap_or_default())}
pub(crate) struct R225Carry {
 x:i32,y:i32,body:usize,source:usize,dest:usize,owner:usize,parent:Option<usize>,born:u32,stamp:u16,
 plant:Cell,soil:Cell,plant_heat:i16,soil_heat:i16,old_heat:i16,at:usize
}
pub(crate) fn r225_before(u:&Universe,x:i32,y:i32,cell:Cell,below:Species)->Option<R225Carry>{
 use Species::*;
 if !R225_EVENTS.with(|v|v.borrow().is_some())||y<=0||y+1>=u.height||
    !matches!(below,Empty|Water){return None;}
 let h=u.height as usize;let source=u.get_index(x,y);let body=source-1;let dest=source+1;
 let p=u.cells[body];let soil=u.cells[source];
 if p.species!=Plant||p.ra==0||cell!=soil||soil.species!=Soil||u.cells[dest].species!=below{return None;}
 let nb=faces(body,h,u.cells.len());
 if nb.iter().flatten().any(|&i|u.cells[i].species==Plant)
    ||nb[1..3].iter().flatten().any(|&i|matches!(u.cells[i].species,Soil|Organic)){return None;}
 let tr=u.life_trial.as_ref()?;
 let owner=tr.positions[body].expect("actual rooted Plant tissue");
 let rec=&tr.records[owner];
 assert_eq!(rec.species,Plant);assert!(rec.finish.is_none());
 let parent=rec.parent;let born=rec.birth;let stamp=u.birth[body];
 let plant_heat=u.temperatures[body];let soil_heat=u.temperatures[source];let old_heat=u.temperatures[dest];
 let at=R225_EVENTS.with(|v|{
   let mut v=v.borrow_mut();let a=v.as_mut().unwrap();let k=a.len();
   a.push(json!({"tick":u.simulation_ticks,"owner":owner,"seedParent":parent,"nativeBorn":born,"birthStamp":stamp,
   "wholeSinglePlant":rec.parts[0]==1,"body":body,"source":source,"dest":dest,
   "plant":p,"soil":soil,"previousLower":u.cells[dest],"heat":[plant_heat,soil_heat,old_heat],"actualFollow":null}));k
 });
 if !r225_enabled(){return None;}
 Some(R225Carry{x,y,body,source,dest,owner,parent,born,stamp,plant:p,soil,plant_heat,soil_heat,old_heat,at})
}
pub(crate) fn r225_after(u:&mut Universe,carry:Option<R225Carry>){
 use Species::*;
 let Some(c)=carry else{return;};
 let bed=u.cells[c.dest];let displaced=u.cells[c.source];
 assert!(matches!(displaced.species,Empty|Water));
 assert_eq!((bed.species,bed.ra,bed.rb),(Soil,c.soil.ra,c.soil.rb));
 assert_eq!(u.cells[c.body],c.plant);
 assert_eq!((u.temperatures[c.body],u.temperatures[c.source],u.temperatures[c.dest]),(c.plant_heat,c.old_heat,c.soil_heat));
 assert_eq!(u.life_trial.as_ref().unwrap().positions[c.body],Some(c.owner));
 // The sole substrate already moved. Follow exactly once into its true
 // vacated old position; exchange the actually displaced fluid/air upward.
 // Stock movement retains resources, temperature and the original birth.
 crate::SandApi{x:c.x,y:c.y-1,universe:u}.move_to(0,1,c.plant,true);
 let owner=u.life_trial.as_ref().unwrap();let rec=&owner.records[c.owner];
 let p=u.cells[c.source];let up=u.cells[c.body];
 assert_eq!((owner.positions[c.body],owner.positions[c.source]),(None,Some(c.owner)));
 assert_eq!((rec.species,rec.parent,rec.birth),(Plant,c.parent,c.born));assert!(rec.finish.is_none());
 assert_eq!((p.species,p.ra,p.rb),(Plant,c.plant.ra,c.plant.rb));
 assert_eq!((up.species,up.ra,up.rb),(displaced.species,displaced.ra,displaced.rb));
 assert_eq!((u.temperatures[c.body],u.temperatures[c.source],u.temperatures[c.dest]),(c.old_heat,c.plant_heat,c.soil_heat));
 assert_eq!(u.birth[c.source],c.stamp);
 assert_eq!(u.cells[c.dest].species,Soil);
 R225_EVENTS.with(|v|{let mut v=v.borrow_mut();let e=&mut v.as_mut().unwrap()[c.at];
 e["actualFollow"]=json!({"owner":c.owner,"seedParent":c.parent,"nativeBorn":c.born,"birthStamp":u.birth[c.source],
   "plantDestination":c.source,"soilDestination":c.dest,"vacancyAbove":up,"displaced":displaced,"plantNow":p,"soilNow":u.cells[c.dest],
   "heatNow":[u.temperatures[c.body],u.temperatures[c.source],u.temperatures[c.dest]]});});
}
fn r225_one(mode:u8,on:bool)->(Scenario,Vec<Value>,usize,u32){
 use Species::*;
 let mut q=Scenario::new(12,12);q.u.seed_initial_simulation(40417837);
 let (x,y)=(5,3);let i=q.idx(x,y);let source=i+1;let dest=i+2;
 q.set_with(x,y,Seed,30,0);q.set_with(x,y+1,Soil,8,3);
 q.set(x,y+2,Wall);q.set(x,y+3,Wall);
 q.u.temperatures.fill(18);q.u.temperatures[source]=13;
 Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,i);
 let seed=q.u.life_trial.as_ref().unwrap().positions[i].unwrap();
 for _ in 0..32{
  if q.u.cells[i].species==Plant{break;}
  q.u.simulation_ticks+=8;q.u.generation=q.u.generation.wrapping_add(2);q.u.marks.clear();
  botany::step_cell(&mut q.u,x,y,100);
 }
 assert_eq!(q.u.cells[i].species,Plant);
 let t=q.u.life_trial.as_ref().unwrap();let body=t.positions[i].unwrap();let born=t.records[body].birth;
 assert_eq!(t.records[body].parent,Some(seed));
 assert!(q.u.cells[source].rb>0,"actual funded germination retains wet support");
 // Explicit guard-only terrain edit after genuine paid germination.
 // Daily field simulations never receive any of these edits.
 match mode{
  0|2|3|4=>q.set(x,y+2,Empty),
  1=>q.set(x,y+2,Water),
  5=>{lifecycle::on_change(&mut q.u,dest,Fungus);q.set_with(x,y+2,Fungus,55,botany::pack(1,1));},
  6=>{},
  _=>panic!("guard"),
 }
 q.u.temperatures[dest]=24;
 if mode==2 {q.set_with(x-1,y,Soil,5,3);}
 if mode==3 {let j=q.idx(x+1,y);lifecycle::on_change(&mut q.u,j,Plant);q.set_with(x+1,y,Plant,50,botany::pack(1,1));}
 if mode==4 {q.set_with(x+1,y,Organic,botany::pack(1,2),0);}
 let budget=q.u.ecology_stats()[25..=26].to_vec();
 r225_mode(on);
 q.u.generation=q.u.generation.wrapping_add(2);q.u.marks.clear();q.u.simulation_ticks+=1;
 let c=q.u.cells[source];c.update(crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut q.u});
 let tick=q.u.simulation_ticks;
 if mode==6 {assert_eq!(q.u.cells[source].species,Soil);}
 else {assert_eq!(q.u.cells[dest].species,Soil);}
 let moved=on&&mode<=1;
 if moved {assert_eq!(q.u.cells[source].species,Plant);assert_eq!(q.u.life_trial.as_ref().unwrap().positions[source],Some(body));}
 else {assert_eq!(q.u.cells[i].species,Plant);}
 q.u.simulation_ticks=tick+8;q.u.generation=q.u.generation.wrapping_add(2);q.u.marks.clear();
 botany::transport(&mut q.u);
 let t=q.u.life_trial.as_ref().unwrap();t.audit(&q.u);
 if moved {
  assert_eq!(t.positions[source],Some(body));assert_eq!(t.records[body].birth,born);assert!(t.records[body].finish.is_none());
 }else if mode<=1 {assert_eq!(t.records[body].finish,Some((tick+8,Outcome::Detached)));}
 assert_eq!(&q.u.ecology_stats()[25..=26],budget.as_slice());
 let rec=r225_take();
 assert_eq!(rec.len(),usize::from(mode<=1));
 assert_eq!(rec.iter().any(|r|!r["actualFollow"].is_null()),moved);
 (q,rec,body,born)
}
#[test]
#[ignore]
fn r225_real_vertical_root_follow(){
 let mut out=Vec::new();
 for mode in 0..=6{
  let(a,aa,ai,ab)=r225_one(mode,false);let(b,bb,bi,bborn)=r225_one(mode,true);
  assert_eq!((ai,ab),(bi,bborn));
  if mode>1 {assert_eq!(full_field_state(&a.u),full_field_state(&b.u));assert_eq!(aa,bb);}
  else{
   let mut x=aa[0].clone();let mut y=bb[0].clone();
   x["actualFollow"]=Value::Null;y["actualFollow"]=Value::Null;assert_eq!(x,y);
  }
  out.push(json!({"mode":mode,"base":aa,"candidate":bb,"same":full_field_state(&a.u)==full_field_state(&b.u),"preservedGenuineBorn":ab}));
 }
 fs::write(env::var("R225_GUARD").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
