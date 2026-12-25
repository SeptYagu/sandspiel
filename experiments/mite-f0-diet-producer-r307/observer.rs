//! Native diagnostic only. Logs actual entered F0 brood windows; no RNG,
//! material, terrain, mortality, vacancy or reproduction rule is changed.
use super::*;
use serde_json::{json,Value};
use std::collections::{BTreeSet,BTreeMap};

#[derive(Default)]
pub(crate) struct Screen {
    founders:BTreeSet<usize>,
    seen:BTreeSet<(usize,u32)>,
    pub(crate) rows:Vec<Value>,
    pub(crate) accounts:BTreeMap<usize,Account>,
    pub(crate) crown_releases:Vec<Value>,
    pending_crown:Option<(usize,usize,u32,usize,usize)>,
    pub(crate) wet_targets_suppressed:[u64;2],
}
impl Screen {
    pub(crate) fn new(u:&Universe,ids:&[usize])->Self {
        assert_eq!(ids.len(),100);
        let founders=ids.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(founders.len(),100);
        let t=u.life_trial.as_ref().unwrap();
        let accounts=t.positions.iter().enumerate().filter_map(|(i,id)| id.filter(|p|founders.contains(p)).map(|p|(p,Account{initial:res(u.cells[i]),..Default::default()}))).collect::<BTreeMap<_,_>>();
        assert_eq!(accounts.len(),100);
        Self{founders,accounts,..Default::default()}
    }
}
pub(crate) fn begin(u:&mut Universe,i:usize,x:i32,y:i32,stage:&Stage,mature:bool)->Option<usize>{
    if u.cells[i].species!=Species::Mite||!brood_window(Species::Mite,u.birth[i],u.simulation_ticks){return None;}
    let screen=u.habitat.mite_window_observer.as_ref()?;
    let id=u.life_trial.as_ref().unwrap().positions[i].expect("registered founder has no identity");
    if !screen.founders.contains(&id){return None;}
    let cell=u.cells[i];
    let life=match stage {Stage::Young=>0,Stage::Mature=>1,Stage::Old=>2,Stage::Expired=>3};
    let tick=u.simulation_ticks;
    let row=json!({"parent":id,"tick":tick,"birthStamp":u.birth[i],"x":x,"y":y,
        "stage":life,"adultReady":mature,"temperature":u.temperatures[i],
        "enteredEnergy":cell.ra,"enteredWater":water(cell.rb),"enteredMineral":nutrient(cell.rb),
        "outcome":"entered"});
    let screen=u.habitat.mite_window_observer.as_mut().unwrap();
    assert!(screen.seen.insert((id,tick)),"duplicate actual founder update in same window");
    let slot=screen.rows.len();screen.rows.push(row);Some(slot)
}
fn row(u:&mut Universe,slot:usize)->&mut Value{
    &mut u.habitat.mite_window_observer.as_mut().unwrap().rows[slot]
}
pub(crate) fn terminate(u:&mut Universe,slot:Option<usize>,why:&str){
    if let Some(slot)=slot{
        let row=row(u,slot);assert_eq!(row["outcome"],"entered");row["outcome"]=json!(why);
    }
}
fn facts(u:&Universe,i:usize,x:i32,y:i32,mature:bool)->Value {
    let a=u.cells[i];let t=u.temperatures[i];
    let vacant=ADJ.iter().filter(|&&(dx,dy)|{
        let(a,b)=(x+dx,y+dy);
        safe(u,a,b)&&support(u,a,b)&&species(u,a,b)==Species::Empty
    }).count();
    json!({"adultReady":mature,"thermalReady":(super::super::botany::TEMP_MIN..=super::super::botany::TEMP_MAX).contains(&t),
        "energy":a.ra,"water":water(a.rb),"mineral":nutrient(a.rb),"supportedVacancies":vacant})
}
pub(crate) fn meal_before(u:&mut Universe,slot:Option<usize>,i:usize,j:usize,x:i32,y:i32,mature:bool){
    if let Some(k)=slot{
        let v=facts(u,i,x,y,mature);let prey=u.cells[j];
        let r=row(u,k);r["mealBefore"]=v;r["mealResource"]=json!({"species":prey.species,"energy":prey.ra,"rawMineralWater":prey.rb});
    }
}
pub(crate) fn meal_after(u:&mut Universe,slot:Option<usize>,i:usize,shared:bool){
    if let Some(k)=slot{
        let a=u.cells[i];assert_eq!(a.species,Species::Mite);
        let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();let r=row(u,k);
        assert_eq!(r["parent"],json!(id));r["mealAfter"]=json!({"energy":a.ra,"water":water(a.rb),"mineral":nutrient(a.rb)});
        r["sharedBed"]=json!(shared);terminate(u,slot,"meal-return")
    }
}
pub(crate) fn brood_state(u:&mut Universe,slot:Option<usize>,i:usize,x:i32,y:i32,mature:bool,ready:bool,scheduled:bool){
    if let Some(k)=slot{
        let v=facts(u,i,x,y,mature);
        let r=row(u,k);r["actualBroodState"]=v;r["actualReady"]=json!(ready);r["actualScheduled"]=json!(scheduled);
        assert_eq!(r["outcome"],"entered");
        if !scheduled{r["outcome"]=json!("not-ready-or-not-scheduled");}
    }
}
pub(crate) fn roll_no_birth(u:&mut Universe,slot:Option<usize>,why:&str){
    if let Some(k)=slot{
        let r=row(u,k);
        if r["actualScheduled"]==true {assert_eq!(r["outcome"],"entered");r["outcome"]=json!(why);}
    }
}
pub(crate) fn actual_birth(u:&mut Universe,slot:Option<usize>,i:usize,j:usize){
    if let Some(k)=slot{
        let t=u.life_trial.as_ref().unwrap();
        let p=t.positions[i].unwrap();let id=t.positions[j].unwrap();assert_eq!(t.records[id].parent,Some(p));
        assert_eq!(u.cells[j].species,Species::Mite);
        let a=u.cells[i];let b=u.cells[j];
        let detail=json!({"child":id,"vacancy":j,"parentAfter":{"energy":a.ra,"water":water(a.rb),"mineral":nutrient(a.rb)},
            "childAfter":{"energy":b.ra,"water":water(b.rb),"mineral":nutrient(b.rb)}});
        let r=row(u,k);
        assert_eq!(r["parent"],json!(p));assert_eq!(r["outcome"],"entered");r["actualBirth"]=detail;r["outcome"]=json!("actual-birth");
    }
}

// Whole ordinary-life receipt for every actual F0 food payment and animal
// metabolic event. A parked Seed is observed inside actual fauna::eat after
// shared-bed projection, rather than misclassified as the coarse Plant host.
#[derive(Default,Debug,serde::Serialize)]
pub(crate) struct Account {
    pub(crate) initial:[u64;3], // E, W, stored N (structural N not counted as reserve)
    pub(crate) food_gain:[u64;3],
    pub(crate) maintenance:u64,
    pub(crate) drinking:u64,
    pub(crate) vent:u64,
    pub(crate) brood_debit:[u64;3],
    pub(crate) actual_births:u64,
    // count, partial, energy, water, stored mineral, prey actual E, partial lost E
    pub(crate) food_types:BTreeMap<String,[u64;7]>,
}
fn res(a:Cell)->[u64;3]{[u64::from(a.ra),u64::from(water(a.rb)),u64::from(nutrient(a.rb))]}
fn founder(u:&Universe,i:usize)->Option<usize>{
    let screen=u.habitat.mite_window_observer.as_ref()?;
    if u.cells[i].species!=Species::Mite{return None;}
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();
    screen.founders.contains(&id).then_some(id)
}
fn account(u:&mut Universe,id:usize)->&mut Account{u.habitat.mite_window_observer.as_mut().unwrap().accounts.get_mut(&id).unwrap()}
pub(crate) struct Meal{parent:usize,a:Cell,b:Cell}
pub(crate) fn life_meal_before(u:&Universe,i:usize,j:usize)->Option<Meal>{
    let id=founder(u,i)?;Some(Meal{parent:id,a:u.cells[i],b:u.cells[j]})
}
pub(crate) fn life_meal_after(u:&mut Universe,meal:Option<Meal>,i:usize,j:usize,partial:bool){
    let Some(r)=meal else{return;};
    assert_eq!(founder(u,i),Some(r.parent));let a=res(r.a);let b=res(r.b);let a1=res(u.cells[i]);
    let gain:[u64;3]=std::array::from_fn(|x|a1[x].checked_sub(a[x]).unwrap());
    let mut partial_lost=0;
    if partial {
        let b1=res(u.cells[j]);assert_eq!(u.cells[j].species,r.b.species);
        assert_eq!(gain[1]+b1[1],b[1]);assert_eq!(gain[2]+b1[2],b[2]);
        partial_lost=b[0]-b1[0]-gain[0];
    } else {
        let c=u.cells[j];assert!(matches!(c.species,Species::Empty|Species::Organic));
        let residual=if c.species==Species::Empty{[0,0]}else{[u64::from(water(c.ra)),u64::from(nutrient(c.ra))]};
        assert_eq!(gain[1]+residual[0],b[1]);assert_eq!(gain[2]+residual[1],b[2]+1);
    }
    let meter=account(u,r.parent);
    for (t,x) in meter.food_gain.iter_mut().zip(gain){*t+=x;}
    let values=[1,u64::from(partial),gain[0],gain[1],gain[2],b[0],partial_lost];
    for(t,x)in meter.food_types.entry(format!("{:?}",r.b.species)).or_default().iter_mut().zip(values){*t+=x;}
}
pub(crate) fn life_maintenance(u:&mut Universe,i:usize,old_energy:u8){
    if let Some(id)=founder(u,i){let used=u64::from(old_energy-u.cells[i].ra);account(u,id).maintenance+=used;}
}
pub(crate) fn life_drink(u:&mut Universe,i:usize){
    if let Some(id)=founder(u,i){account(u,id).drinking+=1;}
}
pub(crate) fn life_vent(u:&mut Universe,i:usize){
    if let Some(id)=founder(u,i){account(u,id).vent+=1;}
}
pub(crate) fn life_brood(u:&mut Universe,i:usize,j:usize,old:Cell){
    if let Some(id)=founder(u,i){
        let t=u.life_trial.as_ref().unwrap();let child=t.positions[j].unwrap();
        assert_eq!(t.records[child].parent,Some(id));
        let a=res(old);let b=res(u.cells[i]);let c=res(u.cells[j]);
        let debit:[u64;3]=std::array::from_fn(|x|a[x].checked_sub(b[x]).unwrap());
        assert_eq!(debit,[36,c[1],1]);assert_eq!((c[0],c[2]),(35,0));
        let meter=account(u,id);meter.actual_births+=1;
        for(t,x)in meter.brood_debit.iter_mut().zip(debit){*t+=x;}
    }
}
pub(crate) fn close_account(a:&Account,endpoint:Cell)->([u64;3],[i64;3]){
    let [e,w,n]=a.initial;let [ge,gw,gn]=a.food_gain;let [be,bw,bn]=a.brood_debit;
    let actual=res(endpoint);
    // Preserve actual endpoint even if a later strict independent closure
    // check uncovers an additional physical debit. Never underflow or hide it.
    let expected=[e as i64+ge as i64-a.maintenance as i64-be as i64,w as i64+gw as i64+a.drinking as i64-a.vent as i64-bw as i64,n as i64+gn as i64-bn as i64];
    (actual,expected)
}

// Producer source observer only. Exact existing physical chute function
// remains the one that actually moves the real preceding seed.
pub(crate) fn crown_release(u:&mut Universe,head:usize,cap:usize,old_seed:Option<usize>){
    let Some(id)=old_seed else{return;};
    let Some(screen)=u.habitat.mite_window_observer.as_mut()else{return;};
    let t=u.life_trial.as_ref().unwrap();let parent=t.positions[head].unwrap();
    let h=u.height as usize;let x=cap/h;
    let moved=[cap.checked_sub(h),(x+1<u.width as usize).then_some(cap+h)].iter().flatten().copied().find(|&j|t.positions[j]==Some(id)).expect("actual original seed did not move into real side");
    assert!(t.positions[cap].is_none());assert_eq!(u.cells[moved].species,Species::Seed);
    assert!(screen.pending_crown.replace((parent,id,u.simulation_ticks,head,moved)).is_none());
}
pub(crate) fn crown_new_seed(u:&mut Universe,head:usize){
    let Some(screen)=u.habitat.mite_window_observer.as_mut()else{return;};
    let Some((parent,old,tick,i,moved))=screen.pending_crown.take()else{return;};
    assert_eq!((tick,i),(u.simulation_ticks,head));let t=u.life_trial.as_ref().unwrap();
    let id=t.positions[head].unwrap();assert_ne!(id,old);assert_eq!(t.records[id].parent,Some(parent));
    assert_eq!(u.cells[head].species,Species::Seed);
    screen.crown_releases.push(json!({"parent":parent,"old":old,"actualNewSeed":id,"tick":tick,"head":i,"realOldSeedDestination":moved}));
}
pub(crate) fn wet_target(u:&mut Universe,i:usize,target:Option<(i32,i32)>){
    if target.is_none(){return;}
    let is_founder=founder(u,i).is_some();
    if let Some(screen)=u.habitat.mite_window_observer.as_mut(){
        screen.wet_targets_suppressed[0]+=1;screen.wet_targets_suppressed[1]+=u64::from(is_founder);
    }
}
