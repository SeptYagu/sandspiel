use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};

#[derive(Default)]
struct Control{enabled:bool,commits:Vec<Value>}
thread_local!{static C:RefCell<Option<Control>>=const{RefCell::new(None)};}
fn start(enabled:bool){C.with(|a|{let mut a=a.borrow_mut();assert!(a.is_none());*a=Some(Control{enabled,commits:vec![]});});}
fn finish()->Control {C.with(|a|a.borrow_mut().take().unwrap())}
pub(crate) fn enabled()->bool{C.with(|a|a.borrow().as_ref().is_some_and(|a|a.enabled))}
// Candidate hook only evaluates exact stock-unrooted cells. Support must
// not make a fallable soil/plant pair hold itself in a floating loop.
fn route(u:&Universe,i:usize)->Option<(usize,usize,usize,usize)>{
    use Species::*;
    let h=u.height as usize;let y=i%h;
    if y==0||y+1>=h||u.cells[i].species!=Plant||u.cells[i].ra==0||
       !matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Young){return None;}
    let top=i-1;let soil=u.cells[top];
    if soil.species!=Soil||soil.ra==0||soil.rb==0||u.temperatures[top]<=0{return None;}
    let l=i.checked_sub(h);let r=(i+h<u.cells.len()).then_some(i+h);
    if [Some(i+1),l,r].iter().flatten().any(|&k|u.cells[k].species==Plant){return None;}
    for side in [l,r].iter().flatten().copied(){
        let side_top=side-1;let base=side+1;
        if matches!(u.cells[side_top].species,Soil|Wall|Stone)&&matches!(u.cells[side].species,Wall|Stone)&&
           matches!(u.cells[base].species,Wall|Stone|Soil){
           return Some((top,side_top,side,base));
        }
    }
    None
}
pub(crate) fn anchor(u:&Universe,i:usize)->bool{
    let Some((top,side_top,side,base))=route(u,i)else{return false;};
    let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();
    C.with(|p|p.borrow_mut().as_mut().unwrap().commits.push(json!({
        "tick":u.simulation_ticks,"i":i,"id":id,"source":u.cells[i],"soil":top,"soilCell":u.cells[top],
        "brace":[side_top,side,base],"braceCells":[u.cells[side_top],u.cells[side],u.cells[base]],
        "soilTemp":u.temperatures[top]
    })));
    true
}
fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
        "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
        "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "arrivals":u.natural_colony_arrivals(),"trial":u.life_trial.as_ref().unwrap(),
        "nativeSeeds":u.grass_seed_birth_observation(),"nativeGermination":u.grass_germination_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn budget(u:&Universe)->[u32;2]{
    let e=u.ecology_stats();let a=[u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()];
    assert_eq!(a,[e[25],e[26]]);a
}
#[test]
#[ignore]
fn r194_actual_braced_old_soil_and_seedling(){
    use Species::*;
    let mut outcomes=vec![];
    for name in ["real-left","real-right","unbraced-top","dry-top","frozen-after-payment","stone-only-above",
        "ordinary-real-bed","ordinary-side-root","older-than-young"]{
        let positive=matches!(name,"real-left"|"real-right");
        let normal_free=matches!(name,"ordinary-real-bed"|"ordinary-side-root");
        let mut pair=vec![];
        for enabled in [false,true]{
            let (x,y)=(6usize,8usize);let mut s=Scenario::new(14,16);
            let (i,t,n)=(s.idx(x,y),s.idx(x,y-1),s.idx(x,y+1));
            let side=if name=="real-left"{x-1}else{x+1};
            let j=s.idx(side,y);
            s.set_with(x,y,Seed,30,0);
            s.set_with(x,y+1,Soil,7,if name=="ordinary-real-bed"{2}else{1});
            s.set(x,y+2,Wall);
            if name=="stone-only-above"{s.set(x,y-1,Stone);}else{
                s.set_with(x,y-1,Soil,10,if name=="dry-top"{0}else{4});
            }
            if name!="unbraced-top"{
                s.set_with(side,y-1,Soil,9,4);
                if name=="ordinary-side-root"{s.set_with(side,y,Soil,8,3);}else{s.set(side,y,Stone);}
                s.set(side,y+1,Wall);
            }
            s.u.temperatures.fill(18);s.u.seed_initial_simulation(6102293);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
            let wn=budget(&s.u);
            for _ in 0..48{
                if s.u.cells[i].species!=Seed{break;}
                s.u.simulation_ticks+=8;s.u.marks.clear();
                botany::step_cell(&mut s.u,x,y,100);
            }
            assert_eq!(s.u.cells[i].species,Plant,"{name} must start with real old paid germination");
            let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            assert_eq!(s.u.life_trial.as_ref().unwrap().records[id].parent,Some(0));
            assert_eq!((s.u.cells[n].ra,s.u.cells[n].rb),(6,u8::from(name=="ordinary-real-bed")));
            let born_tick=s.u.simulation_ticks;
            if name=="older-than-young"{s.u.simulation_ticks+=4*crate::lifecycle::TICKS_PER_PHASE;}
            if name=="frozen-after-payment"{s.u.temperatures[t]=0;}
            s.u.simulation_ticks+=8;s.u.marks.clear();
            let stock_natal=s.u.cells[n];let natal_temp=s.u.temperatures[n];
            assert_eq!(s.u.cells[n].species,Soil);
            crate::species::update_soil(stock_natal,crate::SandApi{x:x as i32,y:(y+1) as i32,universe:&mut s.u});
            let drop=if name=="ordinary-real-bed"{assert_eq!(s.u.cells[n],stock_natal);None}else{
                let k=[s.idx(x-1,y+2),s.idx(x+1,y+2)].iter().copied().find(|&k|s.u.cells[k].species==Soil)
                     .expect("actual native depleted natal Soil moved");
                assert_eq!(s.u.cells[n].species,Empty);assert_eq!(s.u.temperatures[k],natal_temp);
                assert_eq!((s.u.cells[k].ra,s.u.cells[k].rb),(stock_natal.ra,stock_natal.rb));Some(k)
            };
            assert_eq!(budget(&s.u),wn);
            let pre=state(&s.u);let held=s.u.cells[i];let floor=s.u.cells[t];
            start(enabled);botany::transport(&mut s.u);let seen=finish();
            let last=s.u.life_trial.as_ref().unwrap().records[id].finish;
            let new=s.u.cells[i];let post=state(&s.u);
            assert_eq!(budget(&s.u),wn);
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            assert_eq!(seen.commits.len(),usize::from(enabled&&positive));
            let transition=if enabled&&positive{
                assert!(last.is_none());assert_eq!(new.species,Plant);
                assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(id));
                assert_eq!(botany::water(new.rb),botany::water(held.rb)+1);
                assert_eq!(s.u.cells[t].rb,floor.rb-1);
                assert_eq!(botany::nutrient(new.rb),botany::nutrient(held.rb)+1);
                assert_eq!(s.u.cells[t].ra,floor.ra-1);
                assert!(s.u.rooted_plants[i]);assert_eq!(s.u.cells[j].species,Stone);
                let old_phase=s.u.simulation_ticks;
                s.u.simulation_ticks+=8;s.u.marks.clear();
                s.u.generation=s.u.generation.wrapping_add(2);
                botany::step_cell(&mut s.u,x,y,100);
                let t2=s.u.life_trial.as_ref().unwrap();
                assert_eq!(s.u.cells[t].species,Plant,"old covered emergence must really make an attached tip");
                assert_eq!(t2.positions[t],Some(id));assert_eq!(t2.positions[i],Some(id));
                let stock_side=if side<x{s.idx(x+1,y-1)}else{s.idx(x-1,y-1)};
                assert_eq!(s.u.cells[stock_side].species,Soil,"native displaced the true upper material");
                assert_eq!(budget(&s.u),wn);
                // Treat anew as stock with the test hook entirely unavailable.
                botany::transport(&mut s.u);
                let t3=s.u.life_trial.as_ref().unwrap();t3.audit(&s.u);
                assert_eq!(t3.positions[i],Some(id));assert_eq!(t3.positions[t],Some(id));
                assert!(t3.records[id].finish.is_none()&&s.u.rooted_plants[t]&&s.u.rooted_plants[i]);
                assert_eq!(budget(&s.u),wn);
                Some(json!({"tick":old_phase+8,"oldStockRootedAfterSwitchOff":true,"actualSameOwnerNewTip":t,
                    "actualDisplacedSoil":stock_side,"oldPlant":s.u.cells[i],"nativeTip":s.u.cells[t],"stable":s.u.cells[stock_side]}))
            }else{
                if normal_free{assert!(last.is_none()&&new.species==Plant);}
                else{assert_eq!(last.map(|(_,z)|z),Some(Outcome::Detached));assert_eq!(new.species,Organic);}
                None
            };
            pair.push(json!({"on":enabled,"pre":pre,"firstPost":post,"preciseOldSeedGerminationTick":born_tick,
              "movedNatalSoil":drop,"closedWN":wn,"first":held,"firstAfter":new,"upperBefore":floor,"commits":seen.commits,
              "timeAndCause":last.map(|(t,c)|(t,format!("{c:?}"))),"ordinaryNativeHandoff":transition}));
        }
        assert_eq!(pair[0]["pre"],pair[1]["pre"]);
        if !positive{assert_eq!(pair[0]["firstPost"],pair[1]["firstPost"],"{name}");}
        outcomes.push(json!({"case":name,"controlledPositiveMechanism":positive,"arms":pair}));
    }
    fs::write(env::var("R194_RESULT").unwrap(),serde_json::to_vec(&json!({"onlyGuard":true,"cases":outcomes})).unwrap()).unwrap();
}
