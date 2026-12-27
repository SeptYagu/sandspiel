// Independent default-off factor: a genuinely supported root with carried W
// and exhausted working mineral can draw one real unit from warm wet litter.
// Ordinary Soil access runs first; this does not alter seed payment, water,
// decay, physical motion, light, age, growth schedule, or random draws.
use super::*;
#[cfg(feature="grass-root-organic-mineral")]
pub(super) fn draw(u:&mut Universe,i:usize,x:usize,y:usize,w:usize,h:usize){
    let c=u.cells[i];
    let n=nutrient(c.rb);
    let limit=if cfg!(feature="grass-root-organic-second-reserve"){2}else{1};
    if water(c.rb)==0||n>=limit{return;}
    // Use only the same below/side physical contacts as the root-support
    // graph. Organic stores the actual nutrient and water in ra, not rb.
    let donor=near(x,y,w,h)[..3].iter().flatten().copied().find(|&j|{
        let b=u.cells[j];
        if b.species!=Species::Organic||u.temperatures[j]<=0||water(b.ra)==0||nutrient(b.ra)==0{return false;}
        // Do not spend the last unit of an actual visible seed or shared-bed
        // claim above this very litter contact. Existing seed path owns its
        // unchanged ordinary payment. Rich litter can still donate one.
        nutrient(b.ra)>1||j%h==0||(!u.shared_bed.has_claim(j-1)&&u.cells[j-1].species!=Species::Seed)
    });
    let Some(j)=donor else{return;};
    let before=u.cells[j];let cn=nutrient(before.ra);let cw=water(before.ra);
    u.cells[j].ra=pack(cw,cn-1);
    u.cells[i].rb=pack(water(c.rb),n+1);
    // Existing grass_mineral_flow SoilToReserve does not describe Organic;
    // preserve that original telemetry schema rather than misclassify it.
    #[cfg(test)] census::paid(u,i,j,c,before);
}
#[cfg(test)]
mod census {
    use super::*;
    use std::cell::RefCell;
    use serde_json::{json,Value};
    thread_local!{static ACTIVE:RefCell<Option<Vec<Value>>>=RefCell::new(None);}
    pub(crate) fn begin(){ACTIVE.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some(Vec::new());});}
    pub(crate) fn drain()->Vec<Value>{ACTIVE.with(|v|std::mem::take(v.borrow_mut().as_mut().expect("active receipt observer")))}
    pub(crate) fn finish(){ACTIVE.with(|v|{let p=v.borrow_mut().take().unwrap();assert!(p.is_empty());});}
    #[cfg(feature="grass-root-organic-mineral")]
    pub(super) fn paid(u:&Universe,i:usize,j:usize,root:Cell,donor:Cell){
        ACTIVE.with(|v|{let mut v=v.borrow_mut();let Some(rows)=v.as_mut()else{return;};
            let tr=u.life_trial.as_ref().expect("actual tracked field only");let owner=tr.positions[i].expect("real root identity");
            assert_eq!(tr.records[owner].species,Species::Plant);
            let now=u.cells[i];let after=u.cells[j];
            assert_eq!((root.species,now.species,donor.species,after.species),(Species::Plant,Species::Plant,Species::Organic,Species::Organic));
            assert_eq!((root.ra,root.clock,water(root.rb)),(now.ra,now.clock,water(now.rb)));
            let n=nutrient(root.rb);assert!(n==0||(cfg!(feature="grass-root-organic-second-reserve")&&n==1));
            assert_eq!(nutrient(now.rb),n+1);assert_eq!((donor.rb,donor.clock,water(donor.ra)),(after.rb,after.clock,water(after.ra)));
            assert_eq!(nutrient(donor.ra),nutrient(after.ra)+1);
            rows.push(json!({"tick":u.simulation_ticks,"rootSite":i,"donorSite":j,"owner":owner,
                "rootEnergy":root.ra,"rootWater":water(root.rb),"rootMineralBefore":n,"rootMineralAfter":nutrient(now.rb),
                "donorWater":water(donor.ra),"donorMineralBefore":nutrient(donor.ra),"donorMineralAfter":nutrient(after.ra),
                "donorDecay":donor.rb,"donorTemperature":u.temperatures[j]}));
        });
    }
}
#[cfg(test)] pub(crate) use self::census::{begin,drain,finish};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lifetime::{self,Trial},scenarios::Scenario};
    use Species::*;
    use serde_json::json;
    fn cell(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
    #[test]
    fn actual_root_organic_mineral_payment_and_true_branch_controls(){
        let enabled=cfg!(feature="grass-root-organic-mineral");
        let mut direct=0u32;let mut organic_paid=0u32;
        for case in 0..16u8 {for random in 1..=64u32 {
            let (x,y)=(3usize,4usize);let mut q=Scenario::new(7,8);let i=q.idx(x,y);
            q.u.seed_initial_simulation(random);q.u.test_shared_bed=true;q.u.temperatures.fill(18);
            let root_w=if case==3{0}else{2};let root_n=if case==7{1}else{0};
            q.set_with(x,y,Plant,95,pack(root_w,root_n));
            // Side contexts include a genuine old non-fertile supporting Soil;
            // the root remains rooted under original physics.
            let (dx,dy)=match case {1|2=>(2,4),8=>(3,3),9|12|14=>(4,4),15=>(5,4),_=>(3,5)};
            let j=q.idx(dx,dy);
            if (dx,dy)!=(3,5){q.set_with(3,5,Soil,if case==9{2}else{0},0);}
            let donor_n=match case{6=>0,10|11|12=>1,13|14=>2,_=>3};
            let donor_w=if case==4{0}else{2};
            q.set_with(dx,dy,Organic,pack(donor_w,donor_n),32);
            if case==2{q.set_with(4,4,Organic,pack(2,3),32);}
            if case==15{q.set(4,4,Wall);}
            if matches!(case,11|13){q.set_with(3,3,Seed,30,pack(1,0));}
            if matches!(case,12|14){q.set_with(4,3,Seed,30,pack(1,0));}
            q.u.temperatures.fill(18);if case==5{q.u.temperatures[j]=0;}
            Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,i);
            let owner=q.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            if matches!(case,11|13){
                let k=q.idx(3,3);lifecycle::born(&mut q.u,k);
                assert!(crate::shared_bed::try_park(&mut q.u,k));
                assert!(q.u.shared_bed.has_claim(i));
            }
            if matches!(case,12|14){let k=q.idx(4,3);lifecycle::born(&mut q.u,k);}
            q.u.restore_simulation_ticks(5376);
            assert!(matches!(lifecycle::stage_at(&q.u,i),Stage::Mature));
            q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
            let stock=q.u.ecology_stats()[25..=26].to_vec();
            let pre=q.u.cells[j];let root_pre=q.u.cells[i];let rng=q.u.simulation_random_state();
            transport_at(&mut q.u,&[i]);
            let after=q.u.cells[j];let root_after=q.u.cells[i];
            let should_pay=enabled&&(matches!(case,0|1|2|10|13|14)||(cfg!(feature="grass-root-organic-second-reserve")&&matches!(case,7|9)));
            assert_eq!((after.species,water(after.ra),after.rb,after.clock),(Organic,water(pre.ra),pre.rb,pre.clock));
            assert_eq!(nutrient(pre.ra)-nutrient(after.ra),u8::from(should_pay),"actual root donor case={case} seed={random}");
            let expected_root=root_n+u8::from(should_pay)+u8::from(case==9);
            assert_eq!(nutrient(root_after.rb),expected_root);
            assert_eq!((root_after.ra,water(root_after.rb),root_after.clock),(root_pre.ra,water(root_pre.rb),root_pre.clock));
            assert_eq!(q.u.simulation_random_state(),rng);assert_eq!(q.u.ecology_stats()[25..=26],stock[..]);
            if case==2{assert_eq!(nutrient(q.u.cells[q.idx(4,4)].ra),3);}
            organic_paid+=u32::from(should_pay);
            q.u.life_trial.as_ref().unwrap().audit(&q.u);
            // Let only the original botanical branch make the genuine payment;
            // no new seed is placed or selected by this feature or test.
            step_cell(&mut q.u,x,y,100);
            q.u.life_trial.as_ref().unwrap().audit(&q.u);
            assert_eq!(q.u.ecology_stats()[25..=26],stock[..]);
            let tr=q.u.life_trial.as_ref().unwrap();
            let ids:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Seed&&r.parent==Some(owner)).map(|(id,r)|{assert_eq!(serde_json::to_value(r).unwrap()["birth"].as_u64(),Some(5376));id}).collect();
            assert!(ids.len()<=1);if should_pay{direct+=ids.len() as u32;}
            println!("ORGANIC_ROOT_ACTUAL {}",json!({"case":case,"seed":random,"feature":enabled,"receiptPaid":nutrient(pre.ra)-nutrient(after.ra)==1,
                "rootAfter":cell(root_after),"donorBefore":cell(pre),"donorAfter":cell(after),"directTrueSeedIds":ids,
                "finalCell":cell(q.u.cells[i]),"cells":q.u.cells.iter().copied().map(cell).collect::<Vec<_>>(),
                "rng":q.u.simulation_random_state(),"stock":stock,"shared":q.u.shared_bed_checkpoint(),
                "birth":q.u.birth,"temperature":q.u.temperatures,"priorRootId":owner}));
        }}
        assert_eq!(organic_paid,if cfg!(feature="grass-root-organic-second-reserve"){8*64}else if enabled{6*64}else{0});
        if enabled{assert!(direct>0,"real newly paid side-branch seed mechanism");}
        println!("ORGANIC_ROOT_COMPLETE feature={enabled} payments={organic_paid} trueSeedFromPayingFixtures={direct}");
    }
}

// Independent actual original root transport, then finite carried-stock branch
// exposure, without another mineral draw. The latter is a controlled process,
// not a complete ecology world or a prediction of lifetime/field fecundity.
#[cfg(all(test,feature="grass-root-organic-mineral"))]
mod second_reserve_controls {
    use super::*;
    use crate::{lifetime::{self,Trial},scenarios::Scenario};
    use Species::*;
    use serde_json::{json,Value};
    fn state(u:&Universe)->Value{
        json!({"cells":u.cells.iter().map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),
            "temperature":u.temperatures,"birth":u.birth,"rng":u.simulation_random_state(),
            "shared":u.shared_bed_checkpoint(),"stock":u.ecology_stats()[25..=26],
            "trial":u.life_trial.as_ref().unwrap()})
    }
    #[test]
    fn actual_second_reserve_paid_stock_controls(){
        let enabled=cfg!(feature="grass-root-organic-second-reserve");
        assert!(cfg!(feature="grass-root-organic-mineral"));
        let mut paid=0usize;let mut second=0usize;
        for case in 0..18u8 {for random in 1..=32u32 {
            let (x,y)=(3usize,4usize);let mut q=Scenario::new(7,8);let i=q.idx(x,y);
            q.u.seed_initial_simulation(random);q.u.test_shared_bed=true;
            let root_w=if case==5{0}else{3};let root_n=if matches!(case,3|16){0}else if case==4{2}else{1};
            q.set_with(x,y,Plant,95,pack(root_w,root_n));
            let (dx,dy)=match case{1=>(2,4),2|9|11|16|17=>(4,4),14=>(3,3),_=>(3,5)};
            let j=q.idx(dx,dy);
            if (dx,dy)!=(3,5){q.set_with(3,5,Soil,if matches!(case,16|17){1}else{0},0);}
            let donor_n=match case{8=>0,9|10|13=>1,_=>3};
            let donor_w=if case==6{0}else{2};
            if case==15{q.set_with(dx,dy,Soil,0,0);}
            else{q.set_with(dx,dy,Organic,pack(donor_w,donor_n),32);}
            if matches!(case,10|12){q.set_with(3,3,Seed,30,pack(1,0));}
            if matches!(case,9|11){q.set_with(4,3,Seed,30,pack(1,0));}
            q.u.temperatures.fill(18);if case==7{q.u.temperatures[j]=0;}
            Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,i);
            let owner=q.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            if matches!(case,10|12){
                let k=q.idx(3,3);lifecycle::born(&mut q.u,k);
                assert!(crate::shared_bed::try_park(&mut q.u,k));
                assert!(q.u.shared_bed.has_claim(i));
            }
            if matches!(case,9|11){let k=q.idx(4,3);lifecycle::born(&mut q.u,k);}
            q.u.restore_simulation_ticks(5376);
            assert!(matches!(lifecycle::stage_at(&q.u,i),Stage::Mature));
            q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
            let stock=q.u.ecology_stats()[25..=26].to_vec();let before=state(&q.u);
            let donor_before=q.u.cells[j];let root_before=q.u.cells[i];
            let rng=q.u.simulation_random_state();
            census::begin();transport_at(&mut q.u,&[i]);let receipts=census::drain();census::finish();
            let should_old=case==3;
            let should_second=enabled&&matches!(case,0|1|2|11|12|13|16);
            let should_pay=should_old||should_second;let soil=matches!(case,16|17);
            assert_eq!(receipts.len(),usize::from(should_pay),"case={case} seed={random}");
            let now=q.u.cells[i];let donor_after=q.u.cells[j];
            assert_eq!(nutrient(now.rb),root_n+u8::from(soil)+u8::from(should_pay));
            assert_eq!((now.species,now.ra,now.clock,water(now.rb)),(Plant,root_before.ra,root_before.clock,root_w));
            assert_eq!(q.u.simulation_random_state(),rng);
            if should_pay{
                assert_eq!(donor_after.species,Organic);
                assert_eq!((water(donor_before.ra),donor_before.rb,donor_before.clock),(water(donor_after.ra),donor_after.rb,donor_after.clock));
                assert_eq!(nutrient(donor_before.ra),nutrient(donor_after.ra)+1);
                let r=&receipts[0];assert_eq!(r["owner"].as_u64(),Some(owner as u64));
                assert_eq!(r["rootMineralBefore"].as_u64(),Some(if should_second{1}else{0}));
                assert_eq!(r["rootMineralAfter"].as_u64(),Some(if should_second{2}else{1}));
            }else{assert_eq!([donor_before.species as u8,donor_before.ra,donor_before.rb,donor_before.clock],[donor_after.species as u8,donor_after.ra,donor_after.rb,donor_after.clock]);}
            assert_eq!(q.u.ecology_stats()[25..=26],stock[..]);
            q.u.life_trial.as_ref().unwrap().audit(&q.u);
            let after_transport=state(&q.u);
            paid+=usize::from(should_pay);second+=usize::from(should_second);
            // Original branch path only; neither a different seed draw nor a
            // newly placed seed by this fixture. No additional transport calls.
            // Energy/water come from original carried tissue and its actual
            // photosynthesis. Other entities remain fixed controlled context.
            for k in 0..64u32{
                q.u.restore_simulation_ticks(5376+8*k);
                q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
                if q.u.cells[i].species!=Plant{break;}
                step_cell(&mut q.u,x,y,100);
                assert_eq!(q.u.ecology_stats()[25..=26],stock[..]);
            }
            q.u.life_trial.as_ref().unwrap().audit(&q.u);
            let tr=q.u.life_trial.as_ref().unwrap();
            let seeds:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Seed&&r.parent==Some(owner)).map(|(id,r)|json!({"id":id,"birth":serde_json::to_value(r).unwrap()["birth"]})).collect();
            println!("ACTUAL_SECOND_RESERVE_CONTROL {}",json!({"case":case,"seed":random,"enabled":enabled,"owner":owner,
                "root":i,"donor":j,"shouldOldPay":should_old,"soilFirst":soil,"receipts":receipts,
                "before":before,"afterTransport":after_transport,"afterFiniteBranch":state(&q.u),"trueDirectSeedIds":seeds}));
        }}
        assert_eq!(paid,if enabled{8*32}else{32});
        assert_eq!(second,if enabled{7*32}else{0});
        println!("ACTUAL_SECOND_RESERVE_COMPLETE enabled={enabled} actualOrganicPays={paid} actualSecondPays={second}");
    }
}

// Independent native public-tick snapshots compared with a real compiled
// WASM public Universe using the same concrete field and ordinary ticks.
// No runtime API or simulation flags are added.
#[cfg(test)]
mod public_paid_root_tick {
    use super::*;
    use serde_json::{json,Value};
    use sha2::{Digest,Sha256};
    fn sha(b:&[u8])->String {format!("{:x}",Sha256::digest(b))}
    fn snap(u:&Universe,i:usize,j:usize)->Value {
        let c=&u.cells;
        let read=|k:usize|[c[k].species as u8,c[k].ra,c[k].rb,c[k].clock];
        let cells:Vec<_>=c.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect();
        let birth:Vec<_>=u.birth.iter().flat_map(|x|x.to_le_bytes()).collect();
        let temps:Vec<_>=u.temperatures.iter().flat_map(|x|x.to_le_bytes()).collect();
        let wind:Vec<_>=u.winds.iter().flat_map(|w|[w.dx,w.dy,w.pressure,w.density]).collect();
        let burn:Vec<_>=u.burns.iter().flat_map(|w|[w.dx,w.dy,w.pressure,w.density]).collect();
        json!({"tick":u.simulation_ticks(),"root":read(i),"donor":read(j),"cellsSha":sha(&cells),
            "birthSha":sha(&birth),"temperatureSha":sha(&temps),"windSha":sha(&wind),"burnSha":sha(&burn),
            "stats":u.ecology_stats(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
            "water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger(),
            "seed":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
            "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),"shared":u.shared_bed_checkpoint(),
            "arrivals":u.natural_colony_arrivals()})
    }
    #[test]
    fn actual_public_paid_root_native_wasm_review(){
        use Species::*;
        for case in 0..9u8{for random in 1..=16u32{
            let n=9usize;let i=4*n+4;let j=match case{2|8=>5*n+4,7=>i-1,_=>i+1};
            let mut u=Universe::new(n as i32,n as i32);
            u.test_shared_bed=true;
            u.cells.fill(new_cell(Wall,0,0,0));u.temperatures.fill(20);
            let rn=if case==1{0}else if case==3{2}else{1};
            let rw=if case==4{0}else{3};
            u.cells[i]=new_cell(Plant,95,pack(rw,rn),0);
            if j!=i+1{u.cells[i+1]=new_cell(Soil,0,0,0);}
            let dn=if case==6{0}else if case==8{1}else{3};
            let dw=if case==5{0}else{2};
            u.cells[j]=new_cell(Organic,pack(dw,dn),32,0);
            if case==8{u.cells[j-1]=new_cell(Seed,30,pack(1,0),0);}
            u.seed_initial_simulation(random);u.restore_simulation_ticks(5376);u.flush_undos();
            let stock=u.ecology_stats()[25..=26].to_vec();let mut snaps=vec![snap(&u,i,j)];
            let mut elapsed=0;
            for stop in [8,16,32]{
                while elapsed<stop{u.tick();elapsed+=1;}
                assert_eq!(u.ecology_stats()[25..=26],stock[..]);
                snaps.push(snap(&u,i,j));
            }
            println!("ACTUAL_PUBLIC_ROOT {}",json!({"case":case,"seed":random,"rootSite":i,"donorSite":j,"stock":stock,"snaps":snaps}));
        }}
    }
}
