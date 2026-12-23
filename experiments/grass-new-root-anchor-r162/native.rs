use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};
const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=42;
const CUT:u32=28;
const SHORT:u32=120;
#[derive(Default)]
struct Tape {
 fixture:bool, roots:BTreeMap<usize,NewRoot>, watch:BTreeMap<usize,BTreeSet<usize>>,
}
struct NewRoot {
 child:usize, grain:usize, mother:Option<usize>, birth:u32, origin:usize, bed:usize,
 direct:bool, prior:Cell, after:Cell, paid:[u8;2], last_own:Vec<usize>,
 rooted_passes:u32, moves:Vec<Value>, first_unrooted:Option<u32>,
 last_at_loss:Vec<usize>, last_seen_after_loss:Option<u32>, returned:Option<(u32,Species)>,
}
thread_local!{static TAPE:RefCell<Option<Tape>>=const {RefCell::new(None)};}
pub(crate) fn is_active()->bool {TAPE.with(|s|s.borrow().is_some())}
fn active(on:bool,fixture:bool){TAPE.with(|s|*s.borrow_mut()=on.then(||Tape{fixture,..Tape::default()}));}
fn take()->Option<Tape>{TAPE.with(|s|s.borrow_mut().take())}
fn anchor_contacts(u:&Universe,i:usize)->[Option<usize>;3]{
 let h=u.height as usize;
 [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),if i+h<u.cells.len(){Some(i+h)}else{None}]
}
fn actual_founder(t:&Trial,i:usize)->bool {
 let r=&t.records[i];
 r.species==Species::Plant&&!r.arrival&&r.parent.is_some_and(|j|{
    let s=&t.records[j];s.species==Species::Seed&&!s.arrival&&s.parent.is_none()
 })
}
fn soil_like(s:Species)->bool{matches!(s,Species::Soil|Species::Organic)}
pub(crate) fn germinated(u:&Universe,i:usize,j:usize,prior:Cell,dw:u8,dn:u8,direct:bool){
 TAPE.with(|r|{
   let mut r=r.borrow_mut();let Some(r)=r.as_mut()else{return;};
   let Some(t)=u.life_trial.as_ref() else{return;};
   let child=t.positions[i].expect("actual new germinant position");
   let v=&t.records[child];assert_eq!(v.species,Species::Plant);
   let grain=v.parent.expect("separate paid grass seed");
   let g=&t.records[grain];assert_eq!(g.species,Species::Seed);
   let mother=g.parent;
   if !direct || (!r.fixture&&!mother.is_some_and(|p|actual_founder(t,p))){return;}
   assert_eq!(u.cells[i].species,Species::Plant);
   let after=u.cells[j];assert_eq!(prior.species,after.species);assert!(soil_like(prior.species));
   let stores=|c:Cell|match c.species{Species::Soil=>(c.rb,c.ra),_=>(botany::water(c.ra),botany::nutrient(c.ra))};
   let (w,n)=stores(prior);let (a,b)=stores(after);
   assert_eq!((w-a,n-b),(dw,dn));
   let last_own=anchor_contacts(u,i).iter().flatten().copied().filter(|&k|soil_like(u.cells[k].species)).collect::<Vec<_>>();
   assert!(last_own.contains(&j));
   for &k in &last_own{r.watch.entry(k).or_default().insert(child);}
   assert!(r.roots.insert(child,NewRoot{child,grain,mother,birth:u.simulation_ticks,origin:i,bed:j,direct,prior,after,
      paid:[dw,dn],last_own,rooted_passes:0,moves:Vec::new(),first_unrooted:None,last_at_loss:Vec::new(),last_seen_after_loss:None,returned:None}).is_none());
 });
}
pub(crate) fn moved(u:&Universe,src:usize,dst:usize,dx:i32,dy:i32,swap:bool,from:Cell,was:Cell,heat:i16,below:Option<Species>){
 TAPE.with(|r|{
   let mut r=r.borrow_mut();let Some(r)=r.as_mut()else{return;};
   let Some(ids)=r.watch.get(&src)else{return;};
   if !soil_like(from.species)||src==dst{return;}
   let real=u.cells[dst];let now=u.cells[src];
   if (real.species,real.ra,real.rb,u.temperatures[dst])!=(from.species,from.ra,from.rb,heat)||now.species==from.species{return;}
   let k=if from.species==Species::Soil&&!swap&&dx!=0&&dy==1&&from.rb==0&&was.species==Species::Empty{"dryDiagonalSoil"}
      else if from.species==Species::Soil&&dx==0&&dy==1&&swap&&was.species==Species::Water{"soilDownWater"}
      else if from.species==Species::Soil&&dx==0&&dy==1&&swap{"soilDownOther"}
      else if from.species==Species::Organic&&dx==0&&dy==1&&swap{"litterDown"}
      else{"otherPhysicalMove"};
   let tick=u.simulation_ticks;
   for &id in ids {
     let x=r.roots.get_mut(&id).unwrap();
     if tick<x.birth||tick>x.birth+SHORT||x.first_unrooted.is_some()||!x.last_own.contains(&src){continue;}
     assert!(x.moves.len()<64);
     x.moves.push(json!({"tick":tick,"src":src,"dst":dst,"kind":k,"dx":dx,"dy":dy,"swap":swap,
       "beforeParticle":from,"targetBefore":was,"oldDirectBelow":below,"sourceAfter":now,
       "heat":heat,"paidBed":src==x.bed,"currentLastOwnContacts":x.last_own}));
   }
 });
}
pub(crate) fn root_phase(u:&Universe,plants:&[usize],rooted:&[bool]){
 TAPE.with(|r|{
   let mut r=r.borrow_mut();let Some(r)=r.as_mut()else{return;};
   let Some(t)=u.life_trial.as_ref()else{return;};
   let now=u.simulation_ticks;
   let mut views:BTreeMap<usize,(usize,Vec<usize>)>=BTreeMap::new();
   for &i in plants{
      let child=t.positions[i].expect("actual grass while stock root flood runs");
      let Some(view)=r.roots.get(&child)else{continue;};
      if now>view.birth+SHORT||view.first_unrooted.is_some(){continue;}
      let v=views.entry(child).or_default();
      if rooted[i]{
         v.0+=1;
         for &k in anchor_contacts(u,i).iter().flatten(){
            if soil_like(u.cells[k].species)&&!v.1.contains(&k){v.1.push(k);}
         }
      }
   }
   let mut watches=Vec::new();
   for (id,(count,new)) in views{
      let g=r.roots.get_mut(&id).unwrap();
      if count>0{
         g.rooted_passes+=1;g.last_own=new;
         for &k in &g.last_own{watches.push((k,id));}
      }else{
         g.first_unrooted=Some(now);g.last_at_loss=g.last_own.clone();
      }
   }
   for (k,id) in watches{r.watch.entry(k).or_default().insert(id);}
   // Later support is merely a physically observed at-site return, not living-plant resurrection.
   for g in r.roots.values_mut(){
      if let Some(lost)=g.first_unrooted{
         if now>lost && now<=lost+SHORT {
            g.last_seen_after_loss=Some(now);
            if g.returned.is_none(){
                let k=u.cells[g.bed];
                if soil_like(k.species) && u.temperatures[g.bed]>0 {g.returned=Some((now,k.species));}
            }
         }
      }
   }
 });
}
fn seal(t:Tape,u:&Universe)->Value{
 let tr=u.life_trial.as_ref().unwrap();
 json!(t.roots.into_values().map(|g|{
    let death=tr.records[g.child].finish.map(|(tick,c)|(tick,format!("{c:?}")));
    json!({"child":g.child,"grain":g.grain,"mother":g.mother,"birth":g.birth,"origin":g.origin,
      "paidBed":g.bed,"viaOrdinaryVisible":g.direct,"bedBefore":g.prior,"bedAfter":g.after,"paid":g.paid,
      "ownContactsAtLastRoot":g.last_at_loss,"rootedRounds":g.rooted_passes,
      "movements":g.moves,"firstAllDisconnected":g.first_unrooted,"actualTerminal":death,
      "lastReadAfterLoss":g.last_seen_after_loss,"originalSiteTrueBedReturned":g.returned})
 }).collect::<Vec<_>>())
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
fn open(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R162_OPEN").unwrap());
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
    (s,m)
}


#[test]
#[ignore]
fn r162_native_anchor_guard(){
 let go=|mode:u8,on:bool|{
   let mut s=Scenario::new(7,9);s.u.seed_initial_simulation(6102293);
   let (x,y)=(3,3);let i=s.idx(x,y);let k=s.idx(x,y+1);
   s.set_with(x,y,Species::Seed,30,0);s.set(x,y+2,Species::Wall);
   s.set_with(x,y+1,Species::Soil,4,if mode==1{2}else{1});
   if mode==2{s.set_with(x-1,y,Species::Soil,4,4);}
   s.u.temperatures.fill(18);
   Trial::start(&mut s.u,false);
   lifecycle::born(&mut s.u,i);
   let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
   let budget=s.u.ecology_stats()[25..=26].to_vec();
   active(on,true);
   for _ in 0..48{
      s.u.simulation_ticks+=8;s.u.marks.clear();
      if s.u.cells[i].species!=Species::Seed{break;}
      botany::step_cell(&mut s.u,x,y,100);
   }
   assert_eq!(s.u.cells[i].species,Species::Plant);
   let child=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
   assert_eq!(s.u.life_trial.as_ref().unwrap().records[child].parent,Some(id));
   assert_eq!(s.u.cells[k].rb,if mode==1{1}else{0});
   let prior=s.u.cells[k];let heat=s.u.temperatures[k];
   s.u.simulation_ticks+=8;s.u.marks.clear();
   crate::species::update_soil(prior,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
   if mode==1{assert_eq!(s.u.cells[k],prior);}
   else{
     assert_eq!(s.u.cells[k].species,Species::Empty);
     let dest=[s.idx(x-1,y+2),s.idx(x+1,y+2)].iter().copied().find(|&p|s.u.cells[p].species==Species::Soil).unwrap();
     let c=s.u.cells[dest];assert_eq!((c.ra,c.rb,s.u.temperatures[dest]),(prior.ra,prior.rb,heat));
   }
   botany::transport(&mut s.u);
   let tr=s.u.life_trial.as_ref().unwrap(); tr.audit(&s.u);
   assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
   let death=tr.records[child].finish.map(|(t,c)|(t,format!("{c:?}")));
   let merged=take().map(|t|seal(t,&s.u));
   (digest(&s.u),death,s.u.cells[i].species,merged)
 };
 let mut results=Vec::new();
 for mode in 0..=2{
    let (a,death,cell,r)=go(mode,true);let(b,end,g,none)=go(mode,false);
    assert_eq!((a,&death,cell),(b,&end,g));assert!(none.is_none());
    let r=r.unwrap();let q=&r[0];assert_eq!(r.as_array().unwrap().len(),1);
    if mode==0{
      assert_eq!(death.as_ref().unwrap().1,"Detached");assert_eq!(cell,Species::Organic);
      assert_eq!(q["movements"][0]["kind"],json!("dryDiagonalSoil"));
      assert_eq!(q["movements"][0]["paidBed"],json!(true));
      assert_eq!(q["firstAllDisconnected"],q["actualTerminal"][0]);
    }else{
      assert!(death.is_none());assert_eq!(cell,Species::Plant);assert!(q["firstAllDisconnected"].is_null());
      assert_eq!(q["movements"].as_array().unwrap().len(),usize::from(mode==2));
    }
    results.push(json!({"case":mode,"body":r}));
 }
 let j=json!({"native":true,"exactPairs":3,"noTreatment":true,"results":results});
 fs::write(env::var("R162_RESULT").unwrap(),serde_json::to_vec(&j).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r162_ordinary_anchor_fates(){
 let label=env::var("R162_CASE").unwrap();let arm=env::var("R162_ARM").unwrap();
 let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("invalid arm")};
 let (mut s,input)=open(&label);
 let start=s.u.simulation_ticks;let reserve=s.u.ecology_stats()[25..=26].to_vec();
 s.u.start_grass_mineral_flow_observation();s.u.start_water_flow_observation();
 active(on,false);
 let mut check=Vec::new();
 for d in 0..=END {
    if d>0{s.run(DAY);}
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
    assert!(!t.no_expiry);
    assert_eq!(u.simulation_ticks, start+d*DAY);
    assert_eq!(&u.ecology_stats()[25..=26],reserve.as_slice());
    check.push(json!([d,u.simulation_ticks,digest(u),u.simulation_random_state(),reserve]));
 }
 let u=&s.u;let t=u.life_trial.as_ref().unwrap();
 let tr=t.records.iter().enumerate().filter_map(|(i,r)|{
    if !(r.species==Species::Plant&&!r.arrival&&r.birth<=start+CUT*DAY){return None;}
    let grain=r.parent?;let g=&t.records[grain];let mother=g.parent?;
    if g.species!=Species::Seed||g.arrival||!actual_founder(t,mother){return None;}
    Some(json!([i,grain,mother,r.birth,r.finish.map(|(t,c)|(t,format!("{c:?}")))]))
 }).collect::<Vec<_>>();
 let traced=take().map(|t|seal(t,u));
 let out=json!({"case":label,"arm":arm,"normalAge":true,"opening":input,"checks":check,"trueGerminants":tr,"trace":traced});
 fs::write(env::var("R162_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
