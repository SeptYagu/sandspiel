
thread_local! {
 static R245_ONLY:RuntimeCell<bool>=RuntimeCell::new(false);
 static R245_SEE:ObsCell<Vec<[u64;8]>>=ObsCell::new(Vec::new());
}
pub(crate) fn r245_begin(mode:&str){assert!(matches!(mode,"two"|"appetite"|"isolated"));R245_ONLY.with(|m|m.set(mode=="isolated"));R245_SEE.with(|v|v.borrow_mut().clear());}
fn r245_limited()->bool{R245_ONLY.with(RuntimeCell::get)}
fn r245_neighbors(u:&Universe,j:usize)->u8{
 let h=u.height as usize;let len=u.cells.len();
 let ns=[if j%h+1<h{Some(j+1)}else{None},j.checked_sub(h),if j+h<len{Some(j+h)}else{None},if j%h>0{Some(j-1)}else{None}];
 ns.iter().enumerate().fold(0u8,|b,(i,p)|b|if p.is_some_and(|k|u.cells[k].species==Plant){1u8<<i}else{0})
}
fn r245_record(u:&Universe,j:usize,m:&R244Mark){
 let t=u.life_trial.as_ref().unwrap();let n=t.records[m.owner].parts[0];
 assert_eq!(n+usize::from(m.dose.is_none()),m.r245_parts);
 let died=t.records[m.owner].finish==Some((u.simulation_ticks,Outcome::Eaten));assert_eq!(died,n==0);
 R245_SEE.with(|f|f.borrow_mut().push([u64::from(u.simulation_ticks),m.owner as u64,j as u64,u64::from(m.r245_mask),m.r245_parts as u64,n as u64,u64::from(died),u64::from(m.dose.unwrap_or(0))]));
}
pub(crate) fn r245_events()->Vec<[u64;8]>{R245_SEE.with(|f|f.borrow().clone())}
#[test]
fn r245_only_isolated_tissues_get_reduced_portion(){
 for (kind,kept) in [("solitary",true),("connected",false),("unrelated",false),("diagonal",true),("duplicate_but_remote",true)]{
   let (mut s,p,m,owner)=fixture(53021,30,73,"root");
   if kind!="solitary"{
     let (x,y)=match kind{"diagonal"=>(16,12),"duplicate_but_remote"=>(18,13),_=>(16,13)};
     let j=s.idx(x,y);assert_eq!(s.u.cells[j].species,Species::Empty);
     if kind=="unrelated"{super::arrive(&mut s.u,j,Plant);}else{super::grow(&mut s.u,p,j,Plant,false);}
     s.set_with(x,y,Plant,35,botany::pack(2,1));
     if kind=="unrelated"{lifecycle::born(&mut s.u,j);}else{s.u.birth[j]=s.u.birth[p];}
   }
   let wn=water_n(&s.u);begin("appetite");r245_begin("isolated");fauna::eat(&mut s.u,m,p);
   s.u.life_trial.as_ref().unwrap().audit(&s.u);let z=r245_events();assert_eq!(z.len(),1);assert_eq!(z[0][3]==0,kept);
   assert_eq!(s.u.life_trial.as_ref().unwrap().positions[p]==Some(owner),kept);assert_eq!(s.u.cells[m].ra,if kept{80}else{100});
   assert_eq!(water_n(&s.u),wn);
   if kind=="duplicate_but_remote"{assert_eq!(z[0][4],2);} // visible geometry, never a test-ID oracle
   if kind=="unrelated"{assert_eq!(z[0][4],1);assert_eq!(z[0][6],1);}
 }
 r245_begin("two");begin("two");
}
