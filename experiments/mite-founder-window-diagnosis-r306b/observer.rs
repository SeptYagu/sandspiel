//! Native diagnostic only. Logs actual entered F0 brood windows; no RNG,
//! material, terrain, mortality, vacancy or reproduction rule is changed.
use super::*;
use serde_json::{json,Value};
use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Screen {
    founders:BTreeSet<usize>,
    seen:BTreeSet<(usize,u32)>,
    pub(crate) rows:Vec<Value>,
}
impl Screen {
    pub(crate) fn new(ids:&[usize])->Self {
        assert_eq!(ids.len(),100);
        let founders=ids.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(founders.len(),100);
        Self{founders,..Default::default()}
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
