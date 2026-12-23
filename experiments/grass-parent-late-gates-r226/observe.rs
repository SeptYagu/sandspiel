// A read-only meter for stock step_cell_impl. Count an eligible decision visit,
// not a real seed, unless one of the two actual stock emission sites fires.
#[derive(Default,serde::Serialize)]
struct R226Day { branch:BTreeMap<u16,u32>, terminal:BTreeMap<u16,u32>, actual:[u32;2] }
type R226Census=BTreeMap<usize,BTreeMap<u32,R226Day>>;
thread_local!{static R226_MAP:RefCell<Option<R226Census>>=const{RefCell::new(None)};}
fn r226_start(){R226_MAP.with(|x|{assert!(x.borrow().is_none());*x.borrow_mut()=Some(BTreeMap::new());});}
fn r226_take()->R226Census{R226_MAP.with(|x|x.borrow_mut().take().expect("active census"))}
fn r226_owner(u:&Universe,i:usize)->Option<(usize,u32)> {
 let tr=u.life_trial.as_ref()?; let id=tr.positions[i]?;let rec=&tr.records[id];
 if rec.species!=Species::Plant||rec.finish.is_some()||rec.arrival{return None;}
 let parent=rec.parent?;if parent>=100{return None;}
 let p=&tr.records[parent]; if p.species!=Species::Seed||p.parent.is_some()||p.arrival{return None;}
 Some((id,(u.simulation_ticks-rec.birth)/DAY))
}
fn r226_mask(gates:&[bool])->u16{
 gates.iter().enumerate().fold(0u16,|m,(k,v)|if *v {m}else{m|(1u16<<k)})
}
pub(crate) fn r226_visit(u:&Universe,i:usize,x:usize,y:usize,ns:&[Option<usize>;4],
 suitable:bool,lit:bool,adult:bool,mature:bool,generous:bool,e:u8,n:u8,phase:usize){
 let Some((id,day))=r226_owner(u,i) else{return;};
 use Species::*;
 let h=u.height as usize;
 let opening=[ns[3],ns[1],ns[2]].iter().flatten().any(|&j|u.cells[j].species==Empty);
 // Energy threshold for making an actual seed implies the lower branch energy threshold.
 let bm=r226_mask(&[suitable,lit,adult,e>=if generous{77}else{85},n>0,opening]);
 // Boundary and real material are one geometric gate per physical contact.
 let lower=y+1<h&&u.cells[i+1].species==Plant;
 let upper=y>0&&matches!(u.cells[i-1].species,Empty|Steam|Cloud|Gas);
 let tm=r226_mask(&[suitable,lit,mature,e>=12,lower,upper,
  (x+(u.simulation_ticks/DAY) as usize)%4==0,(phase+x*13)%(if generous{96}else{192})==0]);
 R226_MAP.with(|z|{let mut z=z.borrow_mut();if let Some(m)=z.as_mut(){
  let r=m.entry(id).or_default().entry(day).or_default();
  *r.branch.entry(bm).or_insert(0)+=1;
  *r.terminal.entry(tm).or_insert(0)+=1;
 }});
}
pub(crate) fn r226_emit(u:&Universe,i:usize,route:usize){
 let Some((id,day))=r226_owner(u,i) else{return;};
 R226_MAP.with(|z|{let mut z=z.borrow_mut();if let Some(m)=z.as_mut(){
  let r=m.get_mut(&id).and_then(|a|a.get_mut(&day)).expect("real route has prior visit");
  let gates=if route==0 {&r.branch}else{&r.terminal};assert!(gates.contains_key(&0),"real emission must be possible");
  r.actual[route]+=1;
 }});
}
