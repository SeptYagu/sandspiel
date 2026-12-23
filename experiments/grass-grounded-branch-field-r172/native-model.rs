use super::*;
use serde_json::{Value,json};
use std::cell::{Cell as Toggle,RefCell};
thread_local!{
    static ENABLED:Toggle<bool>=const{Toggle::new(false)};
    static PAID:RefCell<Option<Vec<Value>>>=const{RefCell::new(None)};
}
fn mode(on:bool) {
    ENABLED.with(|t|t.set(on));
    PAID.with(|t|*t.borrow_mut()=Some(Vec::new()));
}
fn finish()->Vec<Value> {
    ENABLED.with(|t|t.set(false));
    PAID.with(|t|t.borrow_mut().take().unwrap())
}
fn ground(u:&Universe,idx:usize)->bool {
    let c=u.cells[idx];
    u.temperatures[idx]>0 && match c.species {
        Species::Soil=>c.ra>0&&c.rb>0,
        Species::Organic=>botany::nutrient(c.ra)>0&&botany::water(c.ra)>0,
        _=>false,
    }
}
fn footing(u:&Universe,i:usize)->bool {
    let h=u.height as usize;
    i%h+2<h && ground(u,i+1) &&
        matches!(u.cells[i+2].species,Species::Soil|Species::Organic|Species::Stone|Species::Wall)
}
pub(crate) fn choose(u:&Universe,i:usize,nominal:usize,s:Species,young:bool)->usize {
    if !ENABLED.with(Toggle::get) || !young || s!=Species::Plant || nominal+1!=i || !footing(u,i) {
        return nominal;
    }
    let h=u.height as usize;let x=i/h;
    let left=i.checked_sub(h);
    let right=(x+1<u.width as usize).then(||i+h);
    let order=if x%2==0 {[left,right]} else {[right,left]};
    order.iter().flatten().copied().find(|&side|u.cells[side].species==Species::Empty &&
        (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[side]) && footing(u,side))
        .unwrap_or(nominal)
}
pub(crate) fn real_paid(u:&Universe,i:usize,nominal:usize,j:usize,s:Species){
    if j==nominal{return;}
    assert!(ENABLED.with(Toggle::get)&&s==Species::Plant);
    let t=u.life_trial.as_ref().expect("active physical lineage experiment");
    let owner=t.positions[i].expect("live actual mother");
    let h=u.height as usize;assert_eq!(j.abs_diff(i),h);
    assert_eq!(t.positions[j],Some(owner));
    assert_eq!(u.cells[j].species,s);
    assert_eq!(u.birth[i],u.birth[j]);
    let child=u.cells[j];
    let bed=u.cells[j+1];
    PAID.with(|v|v.borrow_mut().as_mut().unwrap().push(json!({"owner":owner,"at":u.simulation_ticks,
      "source":i,"ordinaryDestination":nominal,"paidClonalDestination":j,"ageStamp":u.birth[j],
      "physicalChildResources":[child.ra,child.rb],"actualBed":[bed.species as u8,bed.ra,bed.rb,u.temperatures[j+1]]})));
}

fn individual_step(case:u8,rng:u32,on:bool) -> (Value,Vec<Value>) {
    use Species::*;
    let mut s=Scenario::new(11,10);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(rng);
    let (x,y)=(5,4);let i=s.idx(x,y);let side=s.idx(x-1,y);let upper=s.idx(x,y-1);
    s.set_with(x,y,Plant,90,botany::pack(2,4));
    s.set_with(x,y+1,Soil,9,4);
    s.set(x,y+2,Wall);
    let ground_species=if case==1 {Sand}else{Soil};
    s.set_with(x-1,y+1,ground_species,if case==4{0}else{9},if case==3{0}else{4});
    if case!=5{s.set(x-1,y+2,Wall);}
    if case==6{s.set(x-1,y,Wall);}
    s.u.temperatures.fill(18);
    if case==2{s.u.temperatures[side+1]=0;}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    s.u.simulation_ticks=if case==7{5376}else{16};
    assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Young)==(case!=7));
    let before=s.u.ecology_stats()[25..=26].to_vec();
    let start=guard_state(&s.u);
    mode(on);
    botany::step_cell(&mut s.u,x,y,100);
    let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
    let mat=|k:usize|{let c=s.u.cells[k];[c.species as u8,c.ra,c.rb,c.clock]};
    let owner=t.positions[i].expect("the original plant is actually still alive");
    let m=json!({"start":start,"end":guard_state(&s.u),"rng":s.u.simulation_random_state(),"ledger":before,
        "mother":mat(i),"above":mat(upper),"side":mat(side),"aboveOwner":t.positions[upper],
        "sideOwner":t.positions[side],"owner":owner,"seeds":s.count(Seed)});
    (m,finish())
}
fn guard_state(u:&Universe)->Value {
    json!({"cells":u.cells,"temperature":u.temperatures,"birth":u.birth,
      "wind":u.winds,"weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),"sourceTicks":u.simulation_ticks,
      "family":u.life_trial.as_ref().unwrap(),"sharedBed":u.shared_bed_checkpoint()})
}
#[test]
#[ignore]
fn r171_grounded_branch_keeps_exact_native_payment(){
    use Species::*;
    let mut summaries=Vec::new();
    let eq=|a:&Value,b:&Value|[a["rng"].clone(),a["ledger"].clone(),a["mother"].clone()]==
        [b["rng"].clone(),b["ledger"].clone(),b["mother"].clone()];
    for c in 0..=7{
        let mut successes=0usize;let mut switched=0usize;let mut seeds=0usize;let mut first=None;
        for rng in 0..48{
            let (off,none)=individual_step(c,rng,false);assert!(none.is_empty());
            let (on,change)=individual_step(c,rng,true);
            assert_eq!(off["start"],on["start"]);assert!(eq(&off,&on));
            let grew=off["above"][0]==json!(Plant as u8);
            let seed=off["above"][0]==json!(Seed as u8);
            successes+=grew as usize;seeds+=seed as usize;
            if grew&&c==0{
                assert_eq!(change.len(),1);switched+=1;
                assert_eq!(on["above"][0],json!(Empty as u8));assert_eq!(off["side"][0],json!(Empty as u8));
                assert_eq!(on["side"],off["above"]);assert_eq!(off["aboveOwner"],off["owner"]);
                assert_eq!(on["sideOwner"],on["owner"]);
                assert_eq!(on["side"][1],json!(30));assert_eq!(on["side"][2],json!(1));
                assert_eq!(on["mother"][1],json!(59));assert_eq!(on["mother"][2],json!(botany::pack(1,3)));
                assert_eq!(on["seeds"],json!(0));
                let mut outside_base=off["end"].clone();
                let mut outside_side=on["end"].clone();
                let slots=["ordinaryDestination","paidClonalDestination"].map(|key|change[0][key].as_u64().unwrap() as usize);
                assert_ne!(slots[0],slots[1]);
                for frame in [&mut outside_base,&mut outside_side].iter_mut(){
                    for k in ["cells","temperature","birth"].iter() {
                        for pos in slots.iter().copied(){frame[*k][pos]=Value::Null;}
                    }
                    for pos in slots.iter().copied(){frame["family"]["positions"][pos]=Value::Null;}
                }
                assert_eq!(outside_base,outside_side,"only the two actual alternative growth destinations can differ");
                if first.is_none(){first=Some(json!({"rng":rng,"actualClone":change[0],"normalParent":off["mother"],
                        "sideParent":on["mother"],"normalChild":off["above"],"sideChild":on["side"],"exactWholeLedger":on["ledger"],
                        "allOutsideDestinationsExact":true}));}
            } else {
                assert!(change.is_empty());assert_eq!(off,on);
            }
        }
        assert!(successes>0);
        assert_eq!(switched,if c==0{successes}else{0});
        if c==7{assert!(seeds>0);}else{assert_eq!(seeds,0);}
        summaries.push(json!({"case":c,"actualClonalBranches":successes,"actualRedirectedClones":switched,"actualSeedsUnaffected":seeds,"firstReal":first}));
    }
    std::fs::write(std::env::var("R171_RESULT").unwrap(),serde_json::to_vec(&json!({"individualFrames":384,"newParentsOrSeedsCredited":0,"realCases":summaries})).unwrap()).unwrap();
}
