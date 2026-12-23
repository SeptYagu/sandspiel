use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};

#[derive(Clone,Copy)]
struct Optics {i:usize,stock:u8,probe:u8,count:usize,last:Option<usize>}
#[derive(Default)]
struct Owner {
    first:Option<Value>,
    latest:u32,
    periods:BTreeMap<u32,u32>,
    missed:u64,
    first_paid:Option<(u32,usize,usize)>,
    first_following_payment:Option<(u32,usize,usize)>,
    paid:u64,
}
#[derive(Default)]
struct Tape{
    on:bool,
    optics:Option<Optics>,
    cloud_visits:u64,
    actual_new_cloud:u64,
    first_cloud:Option<Value>,
    marginal_calls:u64,
    opportunity:u64,
    fields:BTreeSet<usize>,
    owners:BTreeMap<usize,Owner>,
}
thread_local!{static TAPE:RefCell<Option<Tape>>=const{RefCell::new(None)};}
pub(crate) fn on()->bool{TAPE.with(|p|p.borrow().as_ref().is_some_and(|v|v.on))}
fn begin(on:bool){TAPE.with(|p|{let mut q=p.borrow_mut();assert!(q.is_none());*q=Some(Tape{on,..Tape::default()});});}
fn end()->Tape{TAPE.with(|p|p.borrow_mut().take().unwrap())}
pub(crate) fn enter(i:usize,stock:u8,probe:u8,count:usize,last:Option<usize>){
 TAPE.with(|p|{
  let mut p=p.borrow_mut();let s=p.as_mut().expect("active actual climate entry");
  assert!(s.on&&s.optics.is_none()&&probe>=stock);
  assert_eq!(count>0,last.is_some());s.optics=Some(Optics{i,stock,probe,count,last});
 });
}
pub(crate) fn exit(){TAPE.with(|p|p.borrow_mut().as_mut().unwrap().optics=None);}
pub(crate) fn physical_cloud(u:&Universe,i:usize,old:Species){
 TAPE.with(|p|{
    let mut p=p.borrow_mut();let v=p.as_mut().unwrap();
    assert_eq!(u.cells[i].species,Species::Cloud);
    v.cloud_visits+=1;
    if old==Species::Steam{
      v.actual_new_cloud+=1;
      if v.first_cloud.is_none(){
         v.first_cloud=Some(json!({"i":i,"tick":u.simulation_ticks,"post":u.cells[i],"thermal":u.temperatures[i]}));
      }
    }
 });
}
pub(crate) fn marginal(i:usize,light:u8)->bool{
 TAPE.with(|p|{
    let mut p=p.borrow_mut();let Some(v)=p.as_mut().filter(|v|v.on)else{return false;};
    let Some(o)=v.optics else{return false;};
    assert_eq!((o.i,o.stock),(i,light));
    let yes=o.count>0&&o.stock<botany::LIGHT_MIN&&o.probe>=botany::LIGHT_MIN;
    if yes{v.marginal_calls+=1;}
    yes
 })
}
pub(crate) fn opportunity(u:&Universe,i:usize,j:usize,bright_e:u8,dark_e:u8){
 let t=u.life_trial.as_ref().unwrap();
 let id=t.positions[i].unwrap();
 let r=&t.records[id];
 assert_eq!(r.species,Species::Plant);assert!(r.finish.is_none());
 assert_eq!(u.cells[i].species,Species::Plant);assert_eq!(u.cells[j].species,Species::Empty);
 assert!(botany::water(u.cells[i].rb)>0);
 if !u.rooted_plants.get(i).copied().unwrap_or(false)||r.arrival{return;}
 TAPE.with(|p|{
    let mut p=p.borrow_mut();let v=p.as_mut().unwrap();let o=v.optics.unwrap();
    v.opportunity+=1;v.fields.insert(i);
    let target=v.owners.entry(id).or_default();let tick=u.simulation_ticks;
    target.missed+=1;target.latest=tick;target.periods.entry((tick-r.birth)/DAY_TICKS).or_insert(tick);
    if target.first.is_none(){
       target.first=Some(json!({"tick":tick,"birth":r.birth,"i":i,"id":id,"trueEmptyVent":j,
         "actualStockLight":o.stock,"opticalProbeNotApplied":o.probe,"fineMistCellsThroughColumn":o.count,"lastPhysicalMist":o.last,
         "rawAfterOldDarkUpkeep":dark_e,"prospectiveBrightUpkeepNotApplied":bright_e,
         "trueHeldWater":botany::water(u.cells[i].rb),"temperature":u.temperatures[i],"physicalBefore":u.cells[i]}));
    }
 });
}
pub(crate) fn paid(u:&Universe,i:usize,j:usize,before:Cell,e:u8,a:u8){
 let t=u.life_trial.as_ref().unwrap();
 let id=t.positions[i].unwrap();
 assert_eq!(before.species,Species::Plant);
 assert_eq!(u.cells[j].species,Species::Steam);
 assert_eq!(u.cells[j].rb,crate::climate::HUMID_VAPOR);
 assert_eq!(botany::water(before.rb),a+1);
 assert!(e>9);
 TAPE.with(|p|{
    let mut p=p.borrow_mut();let v=p.as_mut().unwrap();
    let q=v.owners.entry(id).or_default();q.paid+=1;
    let row=(u.simulation_ticks,i,j);
    if q.first_paid.is_none(){q.first_paid=Some(row);}
    if q.first_following_payment.is_none()&&q.first.as_ref().is_some_and(|a|a["tick"].as_u64().unwrap()<u64::from(u.simulation_ticks)){q.first_following_payment=Some(row);}
 });
}
fn result(u:&Universe,s:Tape)->Value{
 assert!(s.optics.is_none());
 let t=u.life_trial.as_ref().unwrap();
 let data=s.owners.into_iter().filter_map(|(id,x)|{
   let first=x.first?;
   let r=&t.records[id];
   Some(json!({"id":id,"first":first,"last":x.latest,"days":x.periods.into_iter().collect::<Vec<_>>(),
        "samePlantShots":x.missed,"firstActualPaid":x.first_paid,
        "firstFollowingActualPaid":x.first_following_payment,"allObservedPaid":x.paid,
        "nativeActualEnd":r.finish.map(|(a,b)|(a,format!("{b:?}")))}))
 }).collect::<Vec<_>>();
 json!({"nativeSparseWarmMistPostVisits":s.cloud_visits,"actualSteamToSparseWarmMist":s.actual_new_cloud,
     "firstNewMist":s.first_cloud,"marginalActualOpticsEntries":s.marginal_calls,
     "allMateriallyEligibleOldLightBlocks":s.opportunity,"uniqueExistingPlantPositions":s.fields.len(),"owners":data})
}

fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
        "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
        "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "arrivals":u.natural_colony_arrivals(),"trial":u.life_trial.as_ref().unwrap(),
        "trueSeeds":u.grass_seed_birth_observation(),"animals":u.animal_birth_observation(),"death":u.animal_death_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn ledger(u:&Universe)->[u32;2]{
    let s=u.ecology_stats();
    let wn=[u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()];
    assert_eq!(wn,[s[25],s[26]]);wn
}

#[test]
#[ignore]
fn r193_stock_real_mist_and_old_grass_optics_guard(){
    use Species::*;
    let cases=["native-fine","bright-no-overhead","dense-native-fine","old-brush-cloud","actually-dark",
        "no-real-own-water","no-physical-vapor-exit"];
    fn root(seed:u32)->Scenario{
        let mut s=Scenario::new(11,108);
        let p=s.idx(4,79);let j=s.idx(4,80);
        s.set_with(4,79,Seed,30,botany::pack(0,0));
        s.set_with(4,80,Soil,9,5);s.set(4,81,Wall);
        s.u.temperatures.fill(18);s.u.seed_initial_simulation(seed);
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,p);
        let wn=ledger(&s.u);s.u.simulation_ticks=8;s.u.marks.clear();
        botany::step_cell(&mut s.u,4,79,100);
        assert_eq!(ledger(&s.u),wn);
        if s.u.cells[p].species==Plant{
            assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(8,4));
            let t=s.u.life_trial.as_ref().unwrap();let q=t.positions[p].unwrap();
            assert_eq!(t.records[q].parent,Some(0));
            assert_eq!(t.records[0].finish,Some((8,Outcome::Germinated)));
        }
        s
    }
    let seed=(1..=128).find(|&seed|{let s=root(seed);s.u.cells[s.idx(4,79)].species==Plant}).unwrap();
    let mut rows=vec![];
    for name in cases{
        let mut states=vec![];let mut twins=vec![];
        for observe in [false,true]{
            let mut s=root(seed);let p=s.idx(4,79);
            let cloud_x=if name=="bright-no-overhead"{1}else{4};
            let a=s.idx(cloud_x,8);
            if name=="old-brush-cloud"{s.set_with(cloud_x,8,Cloud,110,0);}
            else{s.set_with(cloud_x,8,Steam,110,crate::climate::HUMID_VAPOR);}
            if name=="dense-native-fine"{
               s.set_with(3,8,Cloud,110,0);s.set_with(5,8,Cloud,110,0);
            }
            if name=="no-physical-vapor-exit"{
               for x in 3..=5 {for y in 78..=80{
                  if (x,y)!=(4,79)&&(x,y)!=(4,80){s.set(x,y,Gas);}
               }}
            }
            s.u.temperatures.fill(18);s.u.temperatures[a]=4;
            s.u.climate.soak(cloud_x,8,95);
            let wanted=|light:u8|if name=="actually-dark"{light==0}else{(46..=51).contains(&light)};
            let tick=(16..2*DAY_TICKS).step_by(8).find(|&t|wanted(crate::climate::daylight(t))&&botany::transpiration_window(p,(t/8) as usize)).unwrap();
            s.u.simulation_ticks=tick;s.u.marks.clear();
            botany::transport(&mut s.u);
            assert!(s.u.rooted_plants[p]);
            if name=="no-real-own-water"{
               let old=s.u.cells[p].rb;let here=s.idx(4,80);
               s.u.cells[here].rb+=botany::water(old);s.u.cells[p].rb=botany::pack(0,botany::nutrient(old));
            }
            let id=s.u.life_trial.as_ref().unwrap().positions[p].unwrap();
            let own=|u:&Universe|{
                let t=u.life_trial.as_ref().unwrap();
                t.positions.iter().enumerate().filter_map(|(i,&owner)|{
                    if owner!=Some(id){return None;}
                    assert_eq!(u.cells[i].species,Plant);
                    Some((i,botany::water(u.cells[i].rb)))
                }).collect::<Vec<_>>()
            };
            let before=s.u.cells[p];let own_before=own(&s.u);let wn=ledger(&s.u);let pre=state(&s.u);
            begin(observe);crate::climate::step(&mut s.u);let data=end();
            let post=state(&s.u);assert_eq!(ledger(&s.u),wn);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let after=s.u.cells[p];assert_eq!(after.species,Plant);
            let mist=s.u.cells[a];assert_eq!(mist.species,Cloud,"actual native condensate {name}");
            assert_eq!(mist.rb&crate::climate::MIST!=0,name!="old-brush-cloud");
            let bright=name=="bright-no-overhead";
            assert_eq!(data.opportunity,u64::from(observe&&name=="native-fine"),"{name}");
            if observe{
               let t=s.u.life_trial.as_ref().unwrap();
               let paid=data.owners.get(&t.positions[p].unwrap()).map_or(0,|x|x.paid);
               assert_eq!(paid,u64::from(bright),"{name}");
            }
            let own_after=own(&s.u);
            let sum=|x:&[(usize,u8)]|x.iter().map(|&(_,w)|u32::from(w)).sum::<u32>();
            assert_eq!(sum(&own_before),sum(&own_after)+u32::from(bright),"{name}");
            assert_eq!(s.u.life_trial.as_ref().unwrap().positions[p],Some(id));
            let other_after=own_after.iter().filter(|&&(i,_)|i!=p).map(|&(_,w)|u32::from(w)).sum::<u32>();
            assert_eq!(u32::from(botany::water(before.rb)),u32::from(botany::water(after.rb))+other_after+u32::from(bright),"{name}");
            twins.push(json!({"observe":observe,"wn":wn,"actualCloud":mist,"actualLeafBefore":before,"actualLeafAfter":after,
              "trueOwner":id,"sameOwnerPhysicalWaterBefore":own_before,"sameOwnerPhysicalWaterAfter":own_after,
              "brightnessAtTop":crate::climate::daylight(tick),"evidence":result(&s.u,data)}));
            states.push([pre,post]);
        }
        assert_eq!(states[0],states[1],"instrument leaves actual optics and growth unchanged: {name}");
        rows.push(json!({"case":name,"identicalStockHashes":states[0],"rows":twins}));
    }
    fs::write(env::var("R193_RESULT").unwrap(),serde_json::to_vec(&json!({"observationOnly":true,"trueSeedGerminationSeed":seed,"cases":rows})).unwrap()).unwrap();
}

fn open(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R193_OPEN").unwrap());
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
fn r193_stock_ordinary_mist_and_rooted_grass_optics(){
    use Species::*;
    let label=env::var("R193_CASE").unwrap();let arm=env::var("R193_ARM").unwrap();
    let on=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("old run optical probe mode")};
    let (mut s,opening)=open(&label);
    let start=s.u.simulation_ticks();let budget=ledger(&s.u);
    let base=s.u.life_trial.as_ref().unwrap();
    let original:BTreeSet<_>=base.records.iter().enumerate().filter_map(|(i,r)|
        (r.species==Seed&&!r.arrival&&r.parent.is_none()&&r.birth==start).then_some(i)).collect();
    assert_eq!(original.len(),opening["Seed"].as_u64().unwrap() as usize);
    begin(on);
    let mut days=vec![];
    for day in 0..=21 {
        if day>0{s.run(DAY_TICKS);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
        assert_eq!(u.simulation_ticks(),start+day*DAY_TICKS);
        assert_eq!(ledger(u),budget);assert!(!t.no_expiry);
        let q=u.ecology_stats();
        days.push(json!({"day":day,"tick":u.simulation_ticks(),"state":state(u),"wn":budget,"grass":q[Plant as usize],
            "fungi":q[Fungus as usize],"litter":q[Organic as usize],"mites":q[Mite as usize],"predators":q[Predator as usize],
            "water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger()}));
    }
    let observational_optics=result(&s.u,end());
    let t=s.u.life_trial.as_ref().unwrap();
    let old_seeds=t.records.iter().enumerate().filter_map(|(i,r)|{
        let p=r.parent?;let source=&t.records[p];
        (r.species==Seed&&!r.arrival&&source.species==Plant&&!source.arrival&&source.parent.is_some_and(|n|original.contains(&n)))
          .then(||json!([i,p,r.birth]))
    }).collect::<Vec<_>>();
    let open_parents=t.records.iter().enumerate().filter_map(|(i,r)|{
        (r.species==Plant&&!r.arrival&&r.parent.is_some_and(|n|original.contains(&n)))
          .then(||json!([i,r.parent,r.birth,r.finish.map(|(a,b)|(a,format!("{b:?}")))]))
    }).collect::<Vec<_>>();
    let output=json!({"case":label,"arm":arm,"normalAge":true,"opening":opening,"originalSeeds":original,
        "days":days,"actualOriginalPlants":open_parents,"actualStockDirectSeeds":old_seeds,"opticsObservation":observational_optics});
    fs::write(env::var("R193_RESULT").unwrap(),serde_json::to_vec(&output).unwrap()).unwrap();
}
