use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
type Resource=[u8;3]; // W, N, E in real grass registers
type ResourcePair=(Resource,Resource);
#[derive(Clone,Copy,Default)]
struct Touch { lost:bool, gained:bool, identifiable_loss:bool, identifiable_gain:bool, fed_upward_loss:bool }
#[derive(Default)]
struct Survey {
 start:u32, epoch:Option<u32>, touched:BTreeMap<usize,Touch>,
 // gift into first/second by direction, identity class, and material
 volumes:[[[u64;6];3];2], event_tiles:[[u64;3];2],
 in_family_pairs:BTreeSet<(usize,usize)>, foreign_pairs:BTreeSet<(usize,usize)>,
 donors:BTreeSet<(usize,u32)>, recipients:BTreeSet<(usize,u32)>,
 identifiable_donors:BTreeSet<(usize,u32)>, identifiable_recipients:BTreeSet<(usize,u32)>,
 fed_upward_donors:BTreeSet<(usize,u32)>, actual_gifts_to_zero:BTreeSet<(usize,u32)>,
 opportunity_events:[u64;5], sample:Vec<Value>, decisions:Vec<Value>,
}
thread_local!{static TRACE:RefCell<Option<Survey>>=const{RefCell::new(None)};}
fn enabled()->bool {TRACE.with(|r|r.borrow().is_some())}
fn res(u:&Universe,i:usize)->Resource {
 [botany::water(u.cells[i].rb),botany::nutrient(u.cells[i].rb),u.cells[i].ra]
}
pub(crate) fn before(u:&Universe,a:usize,b:usize)->Option<ResourcePair> {
 enabled().then(||(res(u,a),res(u,b)))
}
fn direct_bed(u:&Universe,i:usize)->bool {
 let (w,h)=(u.width as usize,u.height as usize);
 let (x,y)=(i/h,i%h);
 [if y+1<h{Some(i+1)}else{None},
  if x>0{Some(i-h)}else{None},if x+1<w{Some(i+h)}else{None}]
 .iter().flatten().copied().any(|j|matches!(u.cells[j].species,Species::Soil|Species::Organic))
}
pub(crate) fn after(u:&Universe,a:usize,b:usize,v:bool,reference:Option<ResourcePair>) {
 let Some((old_a,old_b))=reference else{return;};
 let (new_a,new_b)=(res(u,a),res(u,b));
 if old_a==new_a&&old_b==new_b{return;}
 let Some(tr)=&u.life_trial else{return;};
 let (pa,pb)=(tr.positions[a].expect("true left/up grass identity"),tr.positions[b].expect("true right/down grass identity"));
 let (wa,wb)=(u.birth[a],u.birth[b]);
 let cat=if pa==pb{0}else if wa==wb{1}else{2};
 assert_eq!(tr.records[pa].species,Species::Plant);
 assert_eq!(tr.records[pb].species,Species::Plant);
 let step=u.simulation_ticks;
 TRACE.with(|t| {
   let mut hold=t.borrow_mut(); let s=hold.as_mut().expect("observer");
   if s.epoch!=Some(step){s.epoch=Some(step);s.touched.clear();}
   let dir=usize::from(v);
   let parents=(pa.min(pb),pa.max(pb));
   if cat==0{s.in_family_pairs.insert(parents);}else{s.foreign_pairs.insert(parents);}
   s.event_tiles[dir][cat]+=1;
   for k in 0..3{
     let (first,second)=(new_a[k] as i32-old_a[k] as i32,new_b[k] as i32-old_b[k] as i32);
     assert_eq!(first+second,0,"real reserves do not close inside a stock bond");
     s.volumes[dir][cat][2*k]+=first.max(0) as u64;
     s.volumes[dir][cat][2*k+1]+=second.max(0) as u64;
   }
   if cat>0&&new_a[1]!=old_a[1]{
     let endpoints=if new_a[1]<old_a[1]{
       [(a,old_a[1],new_a[1],true),(b,old_b[1],new_b[1],false)]
     }else{
       [(b,old_b[1],new_b[1],true),(a,old_a[1],new_a[1],false)]
     };
     let observable=cat==2&&direct_bed(u,a)&&direct_bed(u,b);
     let day=(step-s.start)/DAY;
     for (i,was,now,donated) in endpoints{
       if donated&&was==1&&now==0{
         let q=s.touched.entry(i).or_default();q.lost=true;q.identifiable_loss|=observable;
         q.fed_upward_loss|=observable&&v&&i==b&&old_a[1]>0;
       }
       if !donated&&was==0&&now==1{
         let q=s.touched.entry(i).or_default();q.gained=true;q.identifiable_gain|=observable;
         s.actual_gifts_to_zero.insert((if i==a{pa}else{pb},day));
       }
     }
   }
   if s.sample.len()<128{
     s.sample.push(json!({"before":[old_a,old_b],"after":[new_a,new_b],"p":[a,b],"ids":[pa,pb],
        "stamps":[wa,wb],"trueDirectBed":[direct_bed(u,a),direct_bed(u,b)],"vertical":v,"tick":step,"class":cat}));
   }
 });
}
pub(crate) fn at_decision(u:&Universe,i:usize,x:usize,y:usize,h:usize,suitable:bool,lit:bool,
 head_age:bool,branch_age:bool,e:u8,n:u8,phase:usize,generous:bool,ns:[Option<usize>;4]){
 if !branch_age||!suitable||!lit||e<(if generous{77}else{85})||
    ![ns[3],ns[1],ns[2]].iter().flatten().any(|&j|u.cells[j].species==Species::Empty){return;}
 let head=head_age&&y>0&&y+1<h&&u.cells[i+1].species==Species::Plant&&
    matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)&&
    (x+(u.simulation_ticks/DAY) as usize)%4==0&&(phase+x*13)%(if generous{96}else{192})==0;
 if head{return;}
 TRACE.with(|t|{
   let mut hold=t.borrow_mut();let Some(s)=hold.as_mut()else{return;};
   if s.epoch!=Some(u.simulation_ticks){return;}
   let Some(q)=s.touched.get(&i).copied()else{return;};
   let Some(tr)=&u.life_trial else{return;};
   let owner=tr.positions[i].expect("active mature tissue identity");
   assert_eq!(tr.records[owner].species,Species::Plant);
   let day=(u.simulation_ticks-s.start)/DAY;
   if q.lost&&n==0{
     s.opportunity_events[0]+=1;s.donors.insert((owner,day));
     if q.identifiable_loss{s.opportunity_events[2]+=1;s.identifiable_donors.insert((owner,day));}
     if q.fed_upward_loss{s.opportunity_events[4]+=1;s.fed_upward_donors.insert((owner,day));}
     if s.decisions.len()<128{s.decisions.push(json!([u.simulation_ticks,i,owner,"donor-no-reserve",q.identifiable_loss,e,n,q.fed_upward_loss]));}
   }
   if q.gained&&n>0{
     s.opportunity_events[1]+=1;s.recipients.insert((owner,day));
     if q.identifiable_gain{s.opportunity_events[3]+=1;s.identifiable_recipients.insert((owner,day));}
     if s.decisions.len()<128{s.decisions.push(json!([u.simulation_ticks,i,owner,"recipient-has-reserve",q.identifiable_gain,e,n]));}
   }
 });
}
fn observe(on:bool,start:u32){TRACE.with(|t|*t.borrow_mut()=on.then(||Survey{start,..Survey::default()}));}
fn close()->Option<Survey>{TRACE.with(|t|t.borrow_mut().take())}
fn seal(s:Survey)->Value {
 json!({"directions":["horizontal-first-is-left","vertical-first-is-upper"],"owner":["same","distinct-same-stamp","distinct-different-stamp"],
    "volumes":s.volumes,"bondEvents":s.event_tiles,"trueSamePairs":s.in_family_pairs.len(),"trueForeignPairs":s.foreign_pairs.len(),
    "trueDonorDays":s.donors,"trueRecipientDays":s.recipients,"bothDirectBedsDifferentStampDonorDays":s.identifiable_donors,
    "bothDirectBedsDifferentStampRecipientDays":s.identifiable_recipients,
    "lowerLastMineralDonorsWithAlreadyFedUpperPlant":s.fed_upward_donors,
    "actualForeignGiftsToNoReserveAnyAge":s.actual_gifts_to_zero,"decisionEvents":s.opportunity_events,
    "firstBonds":s.sample,"firstDecisions":s.decisions})
}
fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
     "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
     "track":u.life_trial,"bed":u.shared_bed_checkpoint(),"waterFlow":u.water_flow_observation(),
     "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
     "animalDeath":u.animal_death_observation(),"grassBirth":u.grass_seed_birth_observation(),
     "germ":u.grass_germination_observation(),"arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    let p=PathBuf::from(env::var("R158_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m,false)
}

#[test]
#[ignore]
fn r158_native_contact_guard(){
 let run=|which:u8,on:bool|{
   let mut s=Scenario::new(4,5);
   let (a,b)=if which==1{((1,2),(2,2))}else{((1,1),(1,2))};
   s.soil(0,3,4,4,0,0);
   s.set_with(b.0,b.1,Species::Plant,100,botany::pack(2,if which==1{0}else{1}));
   if which==0||which==1{s.set_with(a.0,a.1,Species::Plant,100,botany::pack(2,1));}
   if which>=3{s.set(0,1,Species::Soil);let anchor=s.idx(0,1);s.u.cells[anchor].ra=0;s.u.cells[anchor].rb=0;}
   s.u.temperatures.fill(20);
   let (ai,bi)=(s.idx(a.0,a.1),s.idx(b.0,b.1));
   Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,bi);
   if which==2 {
     super::grow(&mut s.u,bi,ai,Species::Plant,false);
     s.set_with(a.0,a.1,Species::Plant,100,botany::pack(2,1));
     let born=s.u.birth[bi];s.u.birth[ai]=born;
   }else{
     if which>=3{
       let tick=lifecycle::TICKS_PER_PHASE;
       s.u.restore_simulation_ticks(tick);
       s.set_with(a.0,a.1,Species::Plant,100,botany::pack(2,u8::from(which==3)));
       s.u.life_trial.as_mut().unwrap().register(ai,Species::Plant,tick,None);
     }
     lifecycle::born(&mut s.u,ai);
   }
   s.u.restore_simulation_ticks(5376);
   let ledger=s.u.ecology_stats()[25..=26].to_vec();
   observe(on,0);
   botany::transport(&mut s.u);
   let physical=(res(&s.u,ai),res(&s.u,bi),s.u.birth[ai],s.u.birth[bi]);
   if which==0||which>=3{botany::step_cell(&mut s.u,b.0,b.1,100);}
   let trace=close();
   assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
   s.u.life_trial.as_ref().unwrap().audit(&s.u);
   (digest(&s.u),physical,trace)
 };
 let mut rows=Vec::new();
 for i in 0..=4{
   let (dg,a,trace)=run(i,true);let (old,b,none)=run(i,false);
   assert_eq!((dg,a),(old,b));assert!(none.is_none());
   let s=trace.unwrap();
   match i {
      0=>{assert_eq!((a.0[1],a.1[1],a.2==a.3),(2,0,true));
           assert_eq!(s.volumes[1][1][2],1);assert_eq!(s.foreign_pairs.len(),1);
           assert_eq!(s.opportunity_events,[1,0,0,0,0]);}
      1=>{assert_eq!((a.0[1],a.1[1]),(1,0));
           assert_eq!(s.event_tiles,[[0;3];2]);assert!(s.donors.is_empty());}
      2=>{assert_eq!((a.0[1],a.1[1]),(2,0));
           assert_eq!(s.volumes[1][0][2],1);assert!(s.foreign_pairs.is_empty());}
      3=>{assert_eq!((a.0[1],a.1[1],a.2==a.3),(2,0,false));
           assert_eq!(s.volumes[1][2][2],1);assert_eq!(s.opportunity_events,[1,0,1,0,1]);
           assert!(s.actual_gifts_to_zero.is_empty());}
      _=>{assert_eq!((a.0[1],a.1[1],a.2==a.3),(1,0,false));
           assert_eq!(s.volumes[1][2][2],1);assert_eq!(s.opportunity_events,[1,0,1,0,0]);
           assert_eq!(s.actual_gifts_to_zero.len(),1);}
   }
   rows.push(json!({"case":i,"physicalAfterTransport":a,"survey":seal(s)}));
 }
 let guard=json!({"native":true,"parityPairs":5,"cases":rows,"noTreatment":true});
 fs::write(env::var("R158_RESULT").unwrap(),serde_json::to_vec(&guard).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r158_native_stock_contact_audit(){
 let label=env::var("R158_CASE").unwrap();
 let arm=env::var("R158_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
 let (mut s,opening,_)=open(&label);
 let start=s.u.simulation_ticks;
 let resource=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
 observe(on,start);
 let mut steps=Vec::new();
 for day in 0..=END{
   if day>0{s.run(DAY);}
   let u=&s.u;
   let tr=u.life_trial.as_ref().unwrap();
   tr.audit(u);assert!(!tr.no_expiry);
   assert_eq!(&u.ecology_stats()[25..=26],resource.as_slice());
   assert_eq!(u.simulation_ticks,start+day*DAY);
   steps.push((day,u.simulation_ticks,digest(u),u.simulation_random_state(),resource.clone()));
 }
 let tr=s.u.life_trial.as_ref().unwrap();
 let fond=|r:&Individual|r.species==Species::Plant&&!r.arrival&&r.parent.is_some_and(|k|
    tr.records[k].species==Species::Seed&&tr.records[k].parent.is_none()&&!tr.records[k].arrival);
 let founders=tr.records.iter().enumerate().filter(|(_,r)|fond(r)).map(|(k,r)|json!([k,r.birth,r.finish.map(|(tick,c)|(tick,format!("{c:?}")))]))
   .collect::<Vec<_>>();
 let seeds=tr.records.iter().enumerate().filter(|(_,r)|r.species==Species::Seed&&!r.arrival&&r.parent.is_some())
    .map(|(k,r)|json!([k,r.parent.unwrap(),r.birth,fond(&tr.records[r.parent.unwrap()])])).collect::<Vec<_>>();
 let survey=close().map(seal);
 let result=json!({"survey":survey,"opening":opening,"checks":steps,"normalAge":true,"case":label,
   "arm":arm,"actualOpeningParents":founders,"actualParentSeeds":seeds});
 fs::write(env::var("R158_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
