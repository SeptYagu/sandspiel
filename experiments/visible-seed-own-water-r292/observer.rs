// Test-only actual visit and payment receipts, not a second ecology rule.
#[derive(Default,serde::Serialize)]
struct R292Census {active:bool,first:BTreeMap<usize,[u64;9]>,paid:Vec<[u64;14]>,rejected_visits:u64,rejected_first:BTreeMap<usize,[u64;9]>,unsupported_visits:u64,unsupported_first:BTreeMap<usize,[u64;10]>,paid_support:Vec<[u64;5]>}
thread_local!{static R292:RefCell<Option<R292Census>>=const{RefCell::new(None)};}
fn r292_begin(m:&str){R292.with(|v|{let mut v=v.borrow_mut();assert!(v.is_none());*v=Some(R292Census{active:match m{"old"=>false,"active"=>true,_=>panic!("unknown R292 mode")},..Default::default()});});}
pub(crate) fn r292_active()->bool{R292.with(|v|v.borrow().as_ref().map_or(true,|c|c.active))}
// Called only on the original real Seed update after hazard/age checks,
// before its sole original germination lottery, never from a UI probe.
pub(crate) fn r292_visit(u:&Universe,i:usize,y:usize,suitable:bool,visible:bool)->Option<([u64;9],i32)>{
    if !R292.with(|v|v.borrow().is_some())||!visible||!suitable||y==0||y+1>=u.height as usize{return None;}
    use Species::*;let seed=u.cells[i];let soil=u.cells[i+1];
    if soil.species!=Soil||soil.rb!=0||soil.ra==0||u.temperatures[i+1]<=0||botany::water(seed.rb)==0||
        !matches!(u.cells[i-1].species,Empty|Gas|Steam|Cloud)||crate::sprout::cover_blocker(u,i,y)!=0{return None;}
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();let g=&t.records[id];assert_eq!(g.species,Seed);assert!(g.finish.is_none());
    let row=[u.simulation_ticks as u64,id as u64,g.parent.map_or(u64::MAX,|x|x as u64),i as u64,(i+1) as u64,botany::water(seed.rb)as u64,botany::nutrient(seed.rb)as u64,soil.ra as u64,soil.rb as u64];
    if soil.ra!=1 {
        R292.with(|v|{let mut v=v.borrow_mut();let c=v.as_mut().unwrap();c.rejected_visits+=1;c.rejected_first.entry(id).or_insert(row);});return None;
    }
    let h=u.height as usize;let root=botany::grass_root_water_near(u,i/h,y,u.width as usize,h);
    if row[5]==1&&root<=0 {
        let mut extended=[0u64;10];extended[..9].copy_from_slice(&row);extended[9]=u64::try_from(root).expect("own dry warm soil itself is contact");
        R292.with(|v|{let mut v=v.borrow_mut();let c=v.as_mut().unwrap();c.unsupported_visits+=1;c.unsupported_first.entry(id).or_insert(extended);});return None;
    }
    R292.with(|v|{v.borrow_mut().as_mut().unwrap().first.entry(id).or_insert(row);});Some((row,root))
}
pub(crate) fn r292_paid(u:&Universe,before:Option<([u64;9],i32)>,dw:u8,dn:u8){
    let Some((r,root))=before else{return;};assert!(r292_active());let[tick,sid,mom,i,j,oldw,oldn,bedn,bedw]=r;
    let i=i as usize;let j=j as usize;assert_eq!(bedw,0);assert_eq!(dw,0);assert!(oldw>0);assert_eq!(bedn,1);assert!(root>=0&&(oldw>1||root>0));
    let t=u.life_trial.as_ref().unwrap();let child=t.positions[i].unwrap();assert_eq!(t.records[child].parent,Some(sid as usize));assert_eq!(t.records[sid as usize].parent.map_or(u64::MAX,|p|p as u64),mom);
    assert_eq!(t.records[sid as usize].finish,Some((tick as u32,Outcome::Germinated)));assert_eq!(t.records[child].birth,tick as u32);
    assert_eq!(u.cells[i].species,Species::Plant);assert_eq!(u.cells[i].ra,55);assert_eq!(botany::water(u.cells[i].rb)as u64,oldw);assert_eq!(botany::nutrient(u.cells[i].rb)as u64,oldn+u64::from(dn));
    assert_eq!(u.cells[j].species,Species::Soil);assert_eq!(u.cells[j].ra as u64+u64::from(dn),bedn);assert_eq!(u.cells[j].rb,0);
    R292.with(|v|{let mut r=v.borrow_mut();let c=r.as_mut().unwrap();
        c.paid.push([tick,sid,mom,i as u64,j as u64,oldw,oldn,bedn,bedw,child as u64,botany::water(u.cells[i].rb)as u64,botany::nutrient(u.cells[i].rb)as u64,u.cells[j].ra as u64,u.cells[j].rb as u64]);
        c.paid_support.push([tick,sid,child as u64,oldw,root as u64]);});
}
fn r292_take()->serde_json::Value{R292.with(|v|{let r=v.borrow_mut().take().expect("R292 observer active");serde_json::json!({"mode":if r.active{"active"}else{"old"},"firstActualEligible":r.first.values().collect::<Vec<_>>(),"paid":r.paid,"realBroadReadyButLastMineralRejectedVisits":r.rejected_visits,"firstActualRejectedBroadEligible":r.rejected_first.values().collect::<Vec<_>>(),"unsupportedLastWaterVisits":r.unsupported_visits,"firstUnsupportedLastWater":r.unsupported_first.values().collect::<Vec<_>>(),"paidRootSupport":r.paid_support})})}
