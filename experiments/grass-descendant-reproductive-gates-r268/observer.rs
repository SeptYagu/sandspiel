// Passive native-only records of actual decision inputs, not another growth rule.
// Follow genuine direct G1, reference actual F0 separately; do not count unrelated arrivals.
#[derive(Default,serde::Serialize)]
struct R268Day{
 branch:BTreeMap<u16,u32>,terminal:BTreeMap<u16,u32>,
 tissue:[u32;3],terminalObserved:[u32;3],branchObserved:[u32;3]
}
type R268Census=BTreeMap<usize,BTreeMap<u32,R268Day>>;
thread_local!{static R268_MAP:RefCell<Option<R268Census>>=const{RefCell::new(None)};}
fn r268_begin(){R268_MAP.with(|x|{assert!(x.borrow().is_none());*x.borrow_mut()=Some(BTreeMap::new());});}
fn r268_take()->R268Census{R268_MAP.with(|x|x.borrow_mut().take().expect("R268 passive observation active"))}
type R268Mark=Option<(usize,u32)>;
fn r268_owner(u:&Universe,i:usize)->R268Mark{
 let t=u.life_trial.as_ref()?;let id=t.positions[i]?;let rec=&t.records[id];
 if rec.species!=Species::Plant||rec.arrival||rec.finish.is_some(){return None;}
 let sid=rec.parent?;let s=&t.records[sid];
 if s.species!=Species::Seed||s.arrival||s.finish!=Some((rec.birth,Outcome::Germinated)){return None;}
 let orig=|i:usize|i<100&&t.records[i].species==Species::Seed&&t.records[i].parent.is_none()&&!t.records[i].arrival;
 if !orig(sid){
  let par=s.parent?;let mother=&t.records[par];
  if mother.species!=Species::Plant||mother.arrival||!mother.parent.is_some_and(orig){return None;}
 }
 Some((id,(u.simulation_ticks-rec.birth)/DAY))
}
fn r268_mask(gates:&[bool])->u16{
 gates.iter().enumerate().fold(0u16,|m,(i,v)|if *v{m}else{m|(1u16<<i)})
}
fn r268_row<F:FnOnce(&mut R268Day)>(m:R268Mark,f:F){
 if let Some((id,day))=m{R268_MAP.with(|x|if let Some(v)=x.borrow_mut().as_mut(){f(v.entry(id).or_default().entry(day).or_default());});}
}
pub(crate) fn r268_visit(u:&Universe,i:usize,x:usize,y:usize,ns:&[Option<usize>;4],suitable:bool,lit:bool,adult:bool,mature:bool,generous:bool,e:u8,n:u8,phase:usize)->R268Mark{
 if !adult||!R268_MAP.with(|x|x.borrow().is_some()){return None;}
 let m=r268_owner(u,i);if m.is_none(){return m;}
 use Species::*;
 let coarse_open=[ns[3],ns[1],ns[2]].iter().flatten().any(|&j|u.cells[j].species==Empty);
 let true_open=[ns[3],ns[1],ns[2]].iter().flatten().any(|&j|u.cells[j].species==Empty&&!crate::lifetime::seed_grains_r70::blocks_whole(u,j));
 assert!(!true_open||coarse_open);
 // Sixth bit = no coarse opening; seventh = all actual coarse-empty openings are occupied by existing physical small bodies.
 // Keep separate rather than double counting coarse absence.
 let bm=r268_mask(&[suitable,lit,e>=if generous{77}else{85},n>0,coarse_open,!coarse_open||true_open]);
 let h=u.height as usize;let lower=y+1<h&&u.cells[i+1].species==Plant;
 let upper=y>0&&matches!(u.cells[i-1].species,Empty|Steam|Cloud|Gas);
 let tm=r268_mask(&[suitable,lit,mature,e>=12,lower,upper,
   (x+(u.simulation_ticks/DAY) as usize)%4==0,(phase+x*13)%(if generous{96}else{192})==0]);
 let same_lower=lower&&u.life_trial.as_ref().unwrap().positions[i+1]==Some(m.unwrap().0);
 let basal=y+1<h&&matches!(u.cells[i+1].species,Soil|Organic);
 r268_row(m,|r|{*r.branch.entry(bm).or_insert(0)+=1;*r.terminal.entry(tm).or_insert(0)+=1;
  r.tissue[0]+=u32::from(basal);r.tissue[1]+=u32::from(lower);r.tissue[2]+=u32::from(same_lower);});
 m
}
// The following meters are called on the original execution path, after the sole
// real predicate/draw. They never call a gate a second time.
pub(crate) fn r268_block(m:R268Mark,blocked:bool){r268_row(m,|r|{assert!(r.terminal.contains_key(&0));r.terminalObserved[0]+=u32::from(blocked);});}
pub(crate) fn r268_offer(m:R268Mark,packet:bool){r268_row(m,|r|{assert!(r.terminal.contains_key(&0));r.terminalObserved[if packet{2}else{1}]+=1;});}
pub(crate) fn r268_branch(m:R268Mark,qualified:bool,seed:bool){r268_row(m,|r|{
 if qualified {assert!(r.branch.contains_key(&0));r.branchObserved[if seed{2}else{1}]+=1;}else{assert!(!seed);r.branchObserved[0]+=1;}
});}
