// At every otherwise-eligible true founder terminal site, preserve its actual cap material and identity.
#[derive(serde::Serialize)]
struct R234Row(u32,usize,usize,Species,Option<usize>,u8,Option<usize>);
thread_local!{static R234_ROWS:RefCell<Option<Vec<R234Row>>>=const{RefCell::new(None)};}
fn r234_start(){R234_ROWS.with(|z|{assert!(z.borrow().is_none());*z.borrow_mut()=Some(Vec::new());});}
fn r234_original(tr:&Trial,id:usize)->bool{
 let v=&tr.records[id];if v.species!=Species::Plant||v.arrival {return false;}
 let Some(p)=v.parent else{return false;};if p>=100{return false;}
 let r=&tr.records[p];r.species==Species::Seed&&!r.arrival&&r.parent.is_none()
}
pub(crate) fn r234_visit(u:&Universe,i:usize,x:usize,y:usize,suitable:bool,lit:bool,mature:bool,generous:bool,e:u8,phase:usize){
 use Species::*;let h=u.height as usize;
 if !suitable||!lit||!mature||e<12||y==0||y+1>=h||u.cells[i+1].species!=Plant||
 (x+(u.simulation_ticks/DAY) as usize)%4!=0||(phase+x*13)%(if generous {96}else{192})!=0{return;}
 let Some(tr)=u.life_trial.as_ref() else{return;};let id=tr.positions[i].expect("actual living grass");
 if !r234_original(tr,id){return;} assert!(tr.records[id].finish.is_none());
 let cap=i-1;let cell=u.cells[cap];let other=tr.positions[cap];
 if cell.species==Seed{let c=&tr.records[other.expect("true grain occupying the top")];assert_eq!(c.species,Seed);assert!(c.finish.is_none());}
 let mut mask:u8=0;
 for (k,near) in [cap.checked_sub(h),(cap+h<u.cells.len()).then_some(cap+h)].iter().copied().enumerate(){
  if let Some(j)=near {if u.cells[j].species==Empty {mask|=1<<k;}
   if u.cells[j+1].species==Empty {mask|=1<<(k+2);}
   let soil=u.cells[j+2];if u.temperatures[j+2]>0&&match soil.species{Soil=>soil.ra>0&&soil.rb>0,Organic=>botany::water(soil.ra)>0&&botany::nutrient(soil.ra)>0,_=>false}{mask|=1<<(k+4);}
  }
 }
 R234_ROWS.with(|z|{if let Some(a)=z.borrow_mut().as_mut(){a.push(R234Row(u.simulation_ticks,id,i,cell.species,other,mask,None));}});
}
pub(crate) fn r234_confirm(u:&Universe,i:usize){
 let Some(tr)=u.life_trial.as_ref() else{return;};let child=tr.positions[i].expect("new in-place grain");
 let r=&tr.records[child];if let Some(m)=r.parent{if r234_original(tr,m){
  assert_eq!((r.species,r.birth),(Species::Seed,u.simulation_ticks));assert!(!r.arrival);
  R234_ROWS.with(|z|{if let Some(a)=z.borrow_mut().as_mut(){let q=a.last_mut().expect("native consultation first");
   assert_eq!((q.0,q.1,q.2),(u.simulation_ticks,m,i));assert!(matches!(q.3,Species::Empty|Species::Steam|Species::Cloud|Species::Gas));assert!(q.6.replace(child).is_none());
  }});
 }}
}
fn r234_take(u:&Universe)->Value {
 let rows=R234_ROWS.with(|z|z.borrow_mut().take().unwrap());let tr=u.life_trial.as_ref().unwrap();
 let ids:BTreeSet<_>=rows.iter().filter(|r|r.3==Species::Seed).map(|r|r.4.unwrap()).collect();
 let caps:Vec<_>=ids.into_iter().map(|id|{let v=&tr.records[id];assert_eq!(v.species,Species::Seed);json!([id,v.parent,v.birth,v.finish,v.arrival])}).collect();
 json!({"opportunities":rows,"blockingWholeSeeds":caps})
}
