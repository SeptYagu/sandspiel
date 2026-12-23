use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs,collections::BTreeMap};
#[derive(Default)]
struct Model {
    active:bool,
    eligible:BTreeMap<usize,Value>,
    paid:BTreeMap<usize,Value>,
}
thread_local!{static R167:RefCell<Option<Model>>=const{RefCell::new(None)};}
fn start(active:bool){R167.with(|x|*x.borrow_mut()=Some(Model{active,..Model::default()}));}
fn finish()->Model{R167.with(|x|x.borrow_mut().take().unwrap())}
pub(crate) fn select(u:&Universe,i:usize,y:usize,faces:&[Option<usize>;4])->Option<usize>{
    use Species::*;
    R167.with(|m|{
        let mut m=m.borrow_mut();
        let state=m.as_mut()?;
        let lower=*faces[0].as_ref()?;
        if !matches!(u.cells[lower].species,Stone|Wall|Sand|Plant|Seed)
            || crate::sprout::cover_blocker(u,i,y)!=0 {return None;}
        let sides=[faces[1],faces[2]];
        // Between two acceptable real donors, preserve spatial symmetry without a second random draw.
        let order=if (u.simulation_ticks/8) % 2==0{[0,1]}else{[1,0]};
        let donor=order.iter().copied().filter_map(|j|sides[j]).find(|&j|{
            let c=u.cells[j];c.species==Soil && u.temperatures[j]>0 && c.ra>0 && c.rb>0
        })?;
        let owner=u.life_trial.as_ref()?.positions[i]?;
        state.eligible.entry(owner).or_insert_with(||json!({"tick":u.simulation_ticks,"cell":i,
             "donor":donor,"lower":u.cells[lower].species as u8,"soilW":u.cells[donor].rb,"soilN":u.cells[donor].ra,
             "soilT":u.temperatures[donor],"seedT":u.temperatures[i]}));
        state.active.then_some(donor)
    })
}
pub(crate) struct Due{seed:usize,root:crate::Cell,body:crate::Cell,dw:u8,dn:u8,heat:i16,stamp:u16}
pub(crate) fn before(u:&Universe,i:usize,j:usize,dw:u8,dn:u8)->Due{
    let t=u.life_trial.as_ref().expect("guard tracks physical lineage");
    let seed=t.positions[i].expect("actual old grain");
    Due{seed,root:u.cells[j],body:u.cells[i],dw,dn,heat:u.temperatures[i],stamp:u.birth[i]}
}
pub(crate) fn after(u:&Universe,i:usize,j:usize,d:Due){
    let t=u.life_trial.as_ref().unwrap();
    let child=t.positions[i].expect("actual paid new grass");
    let p=t.records[child].parent;
    let end=t.records[d.seed].finish;
    let now=u.simulation_ticks;
    let s=u.cells[j];
    assert_eq!(u.cells[i].species,Species::Plant);
    assert!(child>d.seed);
    assert_eq!((p,end),(Some(d.seed),Some((now,Outcome::Germinated))));
    assert_eq!((s.species,s.rb,s.ra),(Species::Soil,d.root.rb-d.dw,d.root.ra-d.dn));
    assert_eq!(u.cells[i].rb,botany::pack(botany::water(d.body.rb)+d.dw,botany::nutrient(d.body.rb)+d.dn));
    assert_eq!(u.temperatures[i],d.heat);
    assert_eq!(u.birth[i],lifecycle::stamp(now));
    R167.with(|m|{
        let mut m=m.borrow_mut();let m=m.as_mut().unwrap();
        assert!(m.paid.insert(d.seed,json!({"seed":d.seed,"child":child,"tick":now,"cell":i,"sideSoil":j,
            "actualDebit":[d.dw,d.dn],"soilBefore":[d.root.rb,d.root.ra],"soilAfter":[s.rb,s.ra],"seedStamp":d.stamp,
            "childStamp":u.birth[i],"seedReserve":d.body.rb,"childReserve":u.cells[i].rb})).is_none());
    });
}
fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
        "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),
        "weather":u.weather_checkpoint(),"trial":u.life_trial,"bed":u.shared_bed_checkpoint(),
        "germ":u.grass_germination_observation(),"grassBirth":u.grass_seed_birth_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn native_guard(case:u8,enabled:bool)->(Value,Model){
    use Species::*;
    let mut s=Scenario::new(9,9);s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(279840443);
    // Stock mature offshoot converts in place via the real HEAD rule. The controlled placement
    // below takes place afterwards and is shared by both arms; it is not claimed as dispersal.
    let (origin_x,y)=(4,2);
    let x=if case==1{3}else{5};
    let donor_x=if case==1{2}else{6};
    let old=s.idx(origin_x,y);let cell=s.idx(x,y);let donor=s.idx(donor_x,y);
    s.set_with(origin_x,y,Plant,86,botany::pack(2,0));
    s.set_with(origin_x,y+1,Plant,62,botany::pack(1,0));
    s.set_with(origin_x,y+2,Soil,10,8);
    s.set(origin_x,y+3,Wall);
    if case!=5{s.set(x,y+1,if case==6{Water}else if case==7||case==8{Soil}else{Stone});}
    if case==7 || case==8 {
        s.set_with(x,y+1,Soil,5,if case==8{0}else{5});
        s.set(x,y+2,Wall);
    }
    s.set_with(donor_x,y,Soil,if case==3{0}else{12},if case==2{0}else{10});
    s.set_with(donor_x,y+1,Soil,12,10);
    s.set(donor_x,y+2,Wall);
    if case==9{s.set(x,y-1,Fire);}
    if case==10{s.set_with(x,y-1,Soil,6,6);}
    s.u.temperatures.fill(18);
    if case==4{s.u.temperatures[donor]=0;}
    if case==10{s.u.temperatures[cell-1]=0;}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,old);lifecycle::born(&mut s.u,old+1);
    let parent=s.u.life_trial.as_ref().unwrap().positions[old].unwrap();
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    s.u.simulation_ticks=4960;s.u.marks.clear();
    botany::step_cell(&mut s.u,origin_x,y,100);
    assert_eq!(s.u.cells[old].species,Seed);
    let seed=s.u.life_trial.as_ref().unwrap().positions[old].unwrap();
    assert_eq!(s.u.life_trial.as_ref().unwrap().records[seed].parent,Some(parent));
    assert_eq!(s.u.cells[cell].species,Empty);
    let grain=s.u.cells[old];
    let rng_at_placement=s.u.simulation_random_state();
    crate::SandApi{x:origin_x as i32,y:y as i32,universe:&mut s.u}.move_to(x as i32-origin_x as i32,0,grain,false);
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[cell],Some(seed));
    assert_eq!(s.u.simulation_random_state(),rng_at_placement);
    assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());
    let pre=state(&s.u);
    start(enabled);
    for _ in 0..64 {
        if s.u.cells[cell].species!=Seed{break;}
        s.u.simulation_ticks+=8;
        s.u.marks.clear();
        botany::step_cell(&mut s.u,x,y,100);
    }
    let u=&s.u;let tr=u.life_trial.as_ref().unwrap();
    let last=tr.records[seed].finish.map(|(t,k)|(t,format!("{k:?}")));
    let child=tr.positions[cell].filter(|&j|tr.records[j].species==Plant);
    let fixed_birth_tick=s.u.simulation_ticks;
    if case<=1&&enabled {
        let c=child.expect("lateral mature grain paid to germinate");
        botany::transport(&mut s.u);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[cell],Some(c));
        s.run(lifecycle::TICKS_PER_PHASE+8);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[cell],Some(c));
        assert_eq!(s.u.cells[donor].species,Soil);
        assert!(s.u.life_trial.as_ref().unwrap().records[c].finish.is_none());
        assert!(s.u.cells[cell].ra>=46);
        assert!(s.u.cells[cell-1].species==Empty||s.u.cells[cell+s.h].species==Empty||s.u.cells[cell-s.h].species==Empty,
          "physical open edible face");
    }
    let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);
    assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
    let result=json!({"case":case,"pre":pre,"final":state(u),"parent":parent,"nativeDirectSeed":seed,
       "sameCell":cell,"sideSoil":donor,"candidateChild":child,"originalSeedEnd":last,"budgets":budget,
       "firstCommitOrEnd":fixed_birth_tick,"lastTick":u.simulation_ticks,"edibleVigor":u.cells[cell].ra});
    (result,finish())
}

#[ignore]
#[test]
fn r167_native_lateral_seed_root_guard(){
    let mut cases=Vec::new();
    for case in 0..=10 {
        let (off,o)=native_guard(case,false);let (on,c)=native_guard(case,true);
        assert_eq!(off["pre"],on["pre"]);
        assert_eq!(off["budgets"],on["budgets"]);
        assert!(o.paid.is_empty());
        if case<=1 {
            assert_eq!((o.eligible.len(),c.eligible.len(),c.paid.len()),(1,1,1));
            assert_eq!(o.eligible,c.eligible);
            assert!(off["candidateChild"].is_null());
            assert_eq!(on["originalSeedEnd"][1],json!("Germinated"));
            let row=c.paid.values().next().unwrap();
            assert_eq!(row["actualDebit"],json!([1,1]));
            assert_eq!(row["sideSoil"],on["sideSoil"]);
            assert_eq!(row["child"],on["candidateChild"]);
            assert_eq!(row["cell"],on["sameCell"]);
            assert_eq!(row["seed"],on["nativeDirectSeed"]);
        }else{
            assert!(o.eligible.is_empty()&&c.eligible.is_empty()&&c.paid.is_empty());
            assert_eq!(off,on,"disabled measured route must leave all actual state and RNG unchanged");
            if case==7 {assert_eq!(on["originalSeedEnd"][1],json!("Germinated"));}
            if case==9 {assert_eq!(on["originalSeedEnd"][1],json!("Hazard"));}
        }
        cases.push(json!({"stock":off,"lateral":on,"stockObserved":o.eligible,
            "lateralObserved":c.eligible,"lateralPayments":c.paid}));
    }
    fs::write(env::var("R167_RESULT").unwrap(),serde_json::to_vec(&json!({
         "physicalGuardOnly":true,"noProductRuleChange":true,"cases":cases
    })).unwrap()).unwrap();
}
