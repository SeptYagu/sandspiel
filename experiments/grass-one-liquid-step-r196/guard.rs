use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,env,fs};

#[derive(Default)]
struct Control{enable:bool,first:Option<Value>}
thread_local!{static C:RefCell<Option<Control>>=const{RefCell::new(None)};}
fn begin(enable:bool){C.with(|q|{let mut q=q.borrow_mut();assert!(q.is_none());*q=Some(Control{enable,..Control::default()});});}
fn end()->Control{C.with(|q|q.borrow_mut().take().unwrap())}
pub(crate) fn enabled()->bool{C.with(|q|q.borrow().as_ref().is_some_and(|q|q.enable))}
fn path(u:&Universe,i:usize)->Option<(usize,usize)>{
    use Species::*;
    let h=u.height as usize;let y=i%h;
    if y==0||y+2>=h||u.cells[i].species!=Seed||u.cells[i+1].species!=Water||
       !matches!(u.cells[i-1].species,Empty|Gas|Steam|Cloud)||
       !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||
       u.temperatures[i+1]<=0||u.temperatures[i+2]<=0||
       matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Expired){
       return None;
    }
    let soil=u.cells[i+2];let(w,n)=match soil.species{
        Soil=>(soil.rb,soil.ra),Organic=>(botany::water(soil.ra),botany::nutrient(soil.ra)),_=>return None
    };
    if w==0||n==0{return None;}
    // Use the actual old heat/fire neighborhood at both existing positions.
    let danger=|a:usize|{
        [a.checked_sub(h),(a+h<u.cells.len()).then_some(a+h),Some(a-1),Some(a+1)]
           .iter().flatten().any(|&b|matches!(u.cells[b].species,Fire|Lava))
    };
    if danger(i)||danger(i+1){return None;}
    Some((i+1,i+2))
}
pub(crate) fn gate(u:&Universe,i:usize)->bool{
    let Some((water,bed))=path(u,i)else{return false;};
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();
    C.with(|q|{
        let mut q=q.borrow_mut();let a=q.as_mut().unwrap();
        if a.first.is_none(){
          a.first=Some(json!({"tick":u.simulation_ticks,"seed":i,"water":water,"bed":bed,"trueID":id,
             "seedState":u.cells[i],"waterState":u.cells[water],"bedState":u.cells[bed],
             "exactHeat":[u.temperatures[i],u.temperatures[water],u.temperatures[bed]]}));
        }
    });
    true
}
fn ledger(u:&Universe)->[u32;2]{
    let q=u.ecology_stats();let v=[u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()];
    assert_eq!(v,[q[25],q[26]]);v
}
fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
        "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
        "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "arrivals":u.natural_colony_arrivals(),"trial":u.life_trial.as_ref().unwrap(),
        "nativeSeeds":u.grass_seed_birth_observation(),"nativeGermination":u.grass_germination_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}

#[test]
#[ignore]
fn r196_same_paid_true_grain_and_single_liquid_interface(){
    use Species::*;
    fn base(seed:u32,name:&str)->Scenario{
        let mut s=Scenario::new(15,18);
        let x=if name=="real-warm-litter"{3}else{5};let y=5usize;
        s.set_with(4,6,Plant,94,botany::pack(2,2));s.set_with(4,7,Soil,7,4);
        let bed=if name=="deep-liquid"{y+3}else{y+2};
        s.soil(x,bed,x+1,16,4,8);
        match name{
            "real-warm-litter"=>s.set_with(x,bed,Organic,botany::pack(4,8),0),
            "dry"=>s.set_with(x,bed,Soil,8,0),
            "sterile"=>s.set_with(x,bed,Soil,0,4),
            "hard-bed"=>s.set(x,bed,Stone),
            _=>{}
        }
        if name!="ordinary-air-first"{s.set(x,y+1,Water);}
        if name=="deep-liquid"{s.set(x,y+2,Water);}
        if name=="already-submerged"{s.set(x,y-1,Water);}
        if name=="tree-unchanged"{s.set_with(10,5,TreeSeed,30,0);s.set(10,6,Water);s.set_with(10,7,Soil,8,4);}
        // Real fixtures mark where the existing target pool can disperse after the atomic move.
        for k in 8..=16{s.set(x+1,k,Wall);s.set(x-1,k,Wall);}
        s.set(x,16,Wall);s.u.temperatures.fill(18);
        let floor=s.idx(x,bed);if name=="frozen-real-bed"{s.u.temperatures[floor]=0;}
        let water=s.idx(x,y+1);
        if name=="near-freezing-water"{s.u.temperatures[water]=0;}
        if matches!(name,"real-warm-soil"|"real-warm-litter"){s.u.temperatures[water]=12;}
        s.u.seed_initial_simulation(seed);
        Trial::start(&mut s.u,false);
        let root=s.idx(4,6);lifecycle::born(&mut s.u,root);
        let wn=ledger(&s.u);s.u.simulation_ticks=8;s.u.marks.clear();
        botany::step_cell(&mut s.u,4,6,100);
        assert_eq!(ledger(&s.u),wn);
        s
    }
    let native_seed=(1..=128).find(|&seed|{let s=base(seed,"real-warm-soil");s.u.cells[s.idx(4,5)].species==Plant}).unwrap();
    let mut out=vec![];
    for name in ["real-warm-soil","real-warm-litter","dry","sterile","frozen-real-bed","near-freezing-water",
        "hard-bed","deep-liquid","already-submerged","ordinary-air-first","tree-unchanged"]{
        let should=matches!(name,"real-warm-soil"|"real-warm-litter");
        let mut pair=vec![];
        for on in [false,true]{
            let mut s=base(native_seed,name);
            let (head,stem)=(s.idx(4,5),s.idx(4,6));
            let t=s.u.life_trial.as_ref().unwrap();let mother=t.positions[stem].unwrap();
            assert_eq!(t.positions[head],Some(mother));
            let wn=ledger(&s.u);
            s.u.generation=s.u.generation.wrapping_add(2);
            s.u.simulation_ticks=8032;s.u.marks.clear();
            let light=crate::climate::light_at(&s.u,4,5);
            assert!(light>=botany::LIGHT_MIN);
            botany::step_cell(&mut s.u,4,5,light);
            assert_eq!(s.u.cells[head].species,Seed);
            let paid=s.u.life_trial.as_ref().unwrap().positions[head].unwrap();
            assert_eq!(s.u.life_trial.as_ref().unwrap().records[paid].parent,Some(mother));
            assert_eq!(ledger(&s.u),wn);
            let x=if name=="real-warm-litter"{3_i32}else if name=="tree-unchanged"{10}else{5};
            let (source,j,k)=(s.idx(x as usize,5),s.idx(x as usize,6),s.idx(x as usize,7));
            if name!="tree-unchanged"{
                let old=s.u.cells[head];assert_eq!(s.u.cells[source].species,Empty);
                crate::SandApi{x:4,y:5,universe:&mut s.u}.move_to(x-4,0,old,false);
                assert_eq!(s.u.life_trial.as_ref().unwrap().positions[source],Some(paid));
            }
            let old=s.u.cells[source];let water=s.u.cells[j];let original_bed=s.u.cells[k];
            let id=s.u.life_trial.as_ref().unwrap().positions[source].unwrap();
            let exact_birth=s.u.birth[source];let temp=(s.u.temperatures[source],s.u.temperatures[j]);
            if should{assert_eq!(temp,(18,12),"the two real moving bodies carry distinct heat");}
            let pre_site=botany::visible_seed_condition_map(&s.u)[source];
            if should{assert_eq!(pre_site,2,"native NoBed while genuinely shallow");}
            let before=state(&s.u);
            begin(on);crate::species::update_seed(old,crate::SandApi{x,y:5,universe:&mut s.u});let ctrl=end();
            let after=state(&s.u);assert_eq!(ledger(&s.u),wn);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            assert_eq!(ctrl.first.is_some(),on&&should);
            let transfer=if should&&on{
                assert_eq!(s.u.cells[source].species,Water);
                assert_eq!((s.u.cells[source].ra,s.u.cells[source].rb),(water.ra,water.rb));
                assert_eq!(s.u.cells[j].species,Seed);
                assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(old.ra,old.rb));
                assert_eq!((s.u.temperatures[j],s.u.temperatures[source]),temp);
                assert_eq!(s.u.birth[j],exact_birth);
                assert_eq!(s.u.life_trial.as_ref().unwrap().positions[j],Some(id));
                assert_eq!(s.u.cells[k],original_bed);
                assert_eq!(botany::visible_seed_condition_map(&s.u)[j],1,"native Ready after moving the actual one layer");

                s.u.generation=s.u.generation.wrapping_add(2);
                for _ in 0..48 {
                    if s.u.cells[j].species!=Seed{break;}
                    s.u.simulation_ticks+=8;s.u.marks.clear();
                    let light=crate::climate::light_at(&s.u,x as usize,6);
                    botany::step_cell(&mut s.u,x as usize,6,light);
                }
                assert_eq!(s.u.cells[j].species,Plant,"old stock germination after real Water cover");
                let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
                let child=t.positions[j].unwrap();
                assert!(child>id&&child!=mother);
                assert_eq!(t.records[child].parent,Some(id));
                assert_eq!(t.records[id].finish,Some((s.u.simulation_ticks,Outcome::Germinated)));
                let current=s.u.cells[k];
                if current.species==Soil{assert_eq!((current.rb, current.ra),(original_bed.rb-1,original_bed.ra-1));}
                else{
                    assert_eq!(current.species,Organic);
                    assert_eq!(current.ra,botany::pack(botany::water(original_bed.ra)-1,botany::nutrient(original_bed.ra)-1));
                }
                assert_eq!(ledger(&s.u),wn);botany::transport(&mut s.u);
                assert!(s.u.rooted_plants[j]&&s.u.life_trial.as_ref().unwrap().positions[j]==Some(child));
                Some(json!({"trueOriginalMother":mother,"sameSeed":id,"exactNativeNewChild":child,"tick":s.u.simulation_ticks,
                   "realPaidBedBefore":original_bed,"realPaidBedAfter":current,"stockSupportedChild":true}))
            }else{
                if should{assert_eq!(s.u.cells[source].species,Seed);assert_eq!(s.u.life_trial.as_ref().unwrap().positions[source],Some(id));}
                None
            };
            pair.push(json!({"on":on,"pre":before,"physicalAfterSwapOnly":after,"totalWN":wn,"nativePositive":transfer,
                "originalSiteGate":pre_site,"originalOpportunity":ctrl.first,"existingPaidMother":mother,"existingPaidSeed":paid,"testedSeedOrTree":id}));
        }
        assert_eq!(pair[0]["pre"],pair[1]["pre"]);
        if !should{assert_eq!(pair[0]["physicalAfterSwapOnly"],pair[1]["physicalAfterSwapOnly"],"{name}");}
        out.push(json!({"case":name,"directedActualWaterSwapPositive":should,"arms":pair}));
    }
    fs::write(env::var("R196_RESULT").unwrap(),serde_json::to_vec(&json!({"guardOnly":true,"genuineOpeningParentSeed":native_seed,"cases":out})).unwrap()).unwrap();
}
