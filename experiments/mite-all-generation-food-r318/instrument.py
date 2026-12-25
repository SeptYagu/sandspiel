"""Read-only actual all-generation Mite meal receipts; same already measured policies."""
from pathlib import Path
import subprocess,sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);base=lab.parent/'mite-metabolic-demand-r315'
if '--already-transformed' not in sys.argv[3:]:
    subprocess.run([sys.executable,str(base/'instrument.py'),str(src),str(base)],check=True)
fauna=src/'fauna.rs';obs=src/'fauna/mite_window_observation.rs';field=src/'lifetime/mite_founder_window_diagnosis.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(obs,'    pub(crate) litter_supplements:Vec<Value>,','    pub(crate) litter_supplements:Vec<Value>,\n    pub(crate) all_mite_meals:Vec<Value>,\n    r318_litter_windows:BTreeMap<(usize,u32),[u32;8]>,')
ch(obs,'''pub(crate) struct Meal{parent:usize,a:Cell,b:Cell}
pub(crate) fn life_meal_before(u:&Universe,i:usize,j:usize)->Option<Meal>{
    let id=founder(u,i)?;Some(Meal{parent:id,a:u.cells[i],b:u.cells[j]})
}''','''// Keep original F0 accounting and observe every other actual Mite meal
// using true registered individual lineage; no inferred ancestry from stamps.
fn meal_lineage(u:&Universe,id:usize)->(&'static str,usize,usize){
    let screen=u.habitat.mite_window_observer.as_ref().unwrap();
    let t=u.life_trial.as_ref().unwrap();
    let mut k=id;let mut depth=0;
    loop{
        if screen.founders.contains(&k){return(match depth{0=>"F0",1=>"F1",_=>"F2+"},k,depth);}
        let r=&t.records[k];assert_eq!(r.species,Species::Mite);
        if let Some(p)=r.parent {
            assert!(p<k);assert_eq!(t.records[p].species,Species::Mite);k=p;depth+=1;
        }else{return(if r.actual_arrival(){"OtherNatural"}else{"OtherResident"},k,depth);}
    }
}
pub(crate) struct Meal{parent:usize,a:Cell,b:Cell,prey:Option<usize>,lineage:(&'static str,usize,usize),stage:u8,tick:u32}
pub(crate) fn life_meal_before(u:&Universe,i:usize,j:usize)->Option<Meal>{
    u.habitat.mite_window_observer.as_ref()?;
    if u.cells[i].species!=Species::Mite{return None;}
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].expect("actual meal needs a true eater identity");
    let stage=match lifecycle::stage_at(u,i){Stage::Young=>0,Stage::Mature=>1,Stage::Old=>2,Stage::Expired=>3};
    Some(Meal{parent:id,a:u.cells[i],b:u.cells[j],prey:t.positions[j],lineage:meal_lineage(u,id),stage,tick:u.simulation_ticks})
}''')
ch(obs,'''    assert_eq!(founder(u,i),Some(r.parent));let a=res(r.a);let b=res(r.b);let a1=res(u.cells[i]);''','''    assert_eq!(u.life_trial.as_ref().unwrap().positions[i],Some(r.parent));
    assert_eq!(r.tick,u.simulation_ticks);assert_eq!(u.cells[i].species,Species::Mite);
    let a=res(r.a);let b=res(r.b);let a1=res(u.cells[i]);''')
ch(obs,'''    let meter=account(u,r.parent);
    for (t,x) in meter.food_gain.iter_mut().zip(gain){*t+=x;}
    let values=[1,u64::from(partial),gain[0],gain[1],gain[2],b[0],partial_lost];
    for(t,x)in meter.food_types.entry(format!("{:?}",r.b.species)).or_default().iter_mut().zip(values){*t+=x;}''','''    let values=[1,u64::from(partial),gain[0],gain[1],gain[2],b[0],partial_lost];
    if founder(u,i)==Some(r.parent){
        let meter=account(u,r.parent);
        for (t,x) in meter.food_gain.iter_mut().zip(gain){*t+=x;}
        for(t,x)in meter.food_types.entry(format!("{:?}",r.b.species)).or_default().iter_mut().zip(values){*t+=x;}
    }
    let row=json!({"actualTick":r.tick,"actualMite":r.parent,"actualFoodIdentity":r.prey,"actualMitePosition":i,"actualFoodPosition":j,
        "actualLineageCategory":r.lineage.0,"actualAncestor":r.lineage.1,"actualDepth":r.lineage.2,"actualStage":r.stage,
        "actualMiteBefore":r.a,"actualMiteAfter":u.cells[i],"actualFoodBefore":r.b,"actualFoodAfter":u.cells[j],
        "actualPartial":partial,"actualGainEWN":gain,"actualPhysicalMealValues":values});
    u.habitat.mite_window_observer.as_mut().unwrap().all_mite_meals.push(row);''')
ch(fauna,'    if !u.habitat.f0_litter{return;}\n    let a=u.cells[i];','    if !u.habitat.f0_litter{return;}\n    mite_window_observation::r318_litter_availability(u,i,x,y,mature,t);\n    let a=u.cells[i];')
with obs.open('a')as f:f.write(r"""
// Observe actual mineral-only deficits before the unchanged paid litter
// policy, separating physical local spare from its timing/vacancy gate.
pub(crate) fn r318_litter_availability(u:&mut Universe,i:usize,x:i32,y:i32,mature:bool,t:i16){
    let Some(id)=founder(u,i)else{return;};let a=u.cells[i];
    if !mature||!(super::super::botany::TEMP_MIN..=super::super::botany::TEMP_MAX).contains(&t)||
       a.ra<72||water(a.rb)==0||nutrient(a.rb)>0{return;}
    let(mut spare,mut single)=(false,false);
    for j in ADJ.iter().filter_map(|&(dx,dy)|index(u,x+dx,y+dy)){
        if u.cells[j].species==Species::Organic{let n=nutrient(u.cells[j].ra);spare|=n>=2;single|=n==1;}
    }
    let single_only=single&&!spare;
    let vacancy=ADJ.iter().any(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy)&&species(u,x+dx,y+dy)==Species::Empty);
    let due=brood_window(Species::Mite,u.birth[i],u.simulation_ticks);
    let period=super::super::climate::DAY_TICKS/8;let interval=u.simulation_ticks/period;
    let row=u.habitat.mite_window_observer.as_mut().unwrap().r318_litter_windows.entry((id,interval)).or_default();
    for(t,x)in row.iter_mut().zip([1,u32::from(spare),u32::from(spare&&vacancy),u32::from(due),u32::from(due&&spare&&vacancy),u32::from(single_only),u32::from(single_only&&vacancy),u32::from(due&&single_only&&vacancy)]){*t+=x;}
}
pub(crate) fn r318_litter_report(screen:&Screen)->Vec<Value>{
    screen.r318_litter_windows.iter().map(|(&(id,interval),counts)|json!({"actualF0":id,"actualExistingBroodInterval":interval,"actualCounts":counts})).collect()
}
""")
ch(field,'"actualMiteDiscountReceipts":screen.mite_discount_rows','"actualMiteDiscountReceipts":screen.mite_discount_rows,"actualAllMiteMealReceipts":screen.all_mite_meals,"actualMineralOnlyAdjacentLitterAvailability":fauna::mite_window_observation::r318_litter_report(screen)')
