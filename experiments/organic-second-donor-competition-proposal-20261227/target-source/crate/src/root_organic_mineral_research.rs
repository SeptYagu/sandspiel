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
    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]
    competition::attempt(u,i,x,y,w,h,n,donor);
    let Some(j)=donor else{return;};
    let before=u.cells[j];let cn=nutrient(before.ra);let cw=water(before.ra);
    u.cells[j].ra=pack(cw,cn-1);
    u.cells[i].rb=pack(water(c.rb),n+1);
    // Existing grass_mineral_flow SoilToReserve does not describe Organic;
    // preserve that original telemetry schema rather than misclassify it.
    #[cfg(test)] census::paid(u,i,j,c,before);
    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]
    competition::payment(u,i,j,c,before);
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

// Test-only actual same-transport-tick observation. No new physics, ordering,
// stock, eligibility state, age, movement, random draw, or lineage gate.
#[cfg(all(test,feature="grass-root-organic-second-reserve"))]
mod competition {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use serde_json::{json,Value};
    struct Exhausted { payer_site:usize,payer_owner:usize,donor_after:[u8;4],tick:u32 }
    struct Probe { tick:Option<u32>,exhausted:BTreeMap<usize,Exhausted>,rows:Vec<Value> }
    thread_local!{static PROBE:RefCell<Option<Probe>>=RefCell::new(None);}
    pub(crate) fn begin(){PROBE.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some(Probe{tick:None,exhausted:BTreeMap::new(),rows:Vec::new()});});}
    pub(crate) fn drain()->Vec<Value>{PROBE.with(|v|std::mem::take(&mut v.borrow_mut().as_mut().expect("active actual observation").rows))}
    pub(crate) fn finish(){PROBE.with(|v|{assert!(v.borrow_mut().take().unwrap().rows.is_empty());});}
    fn raw(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
    fn next_tick(p:&mut Probe,t:u32){if p.tick!=Some(t){p.tick=Some(t);p.exhausted.clear();}}
    fn owner(u:&Universe,i:usize)->usize {
        let trial=u.life_trial.as_ref().expect("true tracked plant only");
        let o=trial.positions[i].expect("actual plant owner");
        assert_eq!(trial.records[o].species,Species::Plant);
        assert!(trial.records[o].finish.is_none());
        o
    }
    fn contact(u:&Universe,i:usize)->Value {
        let c=u.cells[i];
        let o=(c.species==Species::Plant).then(||owner(u,i));
        json!({"site":i,"cell":raw(c),"temperature":u.temperatures[i],
            "owner":o,"actualRootedThisPass":u.rooted_plants.get(i).copied().unwrap_or(false),"birthStamp":u.birth[i]})
    }
    fn protected_last(u:&Universe,j:usize,h:usize)->bool {
        j%h>0&&(u.shared_bed.has_claim(j-1)||u.cells[j-1].species==Species::Seed)
    }
    pub(super) fn payment(u:&Universe,i:usize,j:usize,root:Cell,before:Cell){
        if nutrient(root.rb)!=1{return;}
        PROBE.with(|v|{
            let mut v=v.borrow_mut();let Some(p)=v.as_mut()else{return;};
            next_tick(p,u.simulation_ticks);
            let after=u.cells[j];let (w,h)=(u.width as usize,u.height as usize);
            assert_eq!(u.cells[i].species,Species::Plant);assert_eq!(nutrient(u.cells[i].rb),2);
            assert_eq!(before.species,Species::Organic);assert_eq!(after.species,Species::Organic);
            assert_eq!(nutrient(before.ra),nutrient(after.ra)+1);
            assert_eq!(water(before.ra),water(after.ra));
            let payer=owner(u,i);let remaining=nutrient(after.ra);
            if remaining==0 {
                assert!(!protected_last(u,j,h));
                assert!(p.exhausted.insert(j,Exhausted{payer_site:i,payer_owner:payer,donor_after:raw(after),tick:u.simulation_ticks}).is_none());
            }
            // Inverse of the exact allowed root contacts below/left/right:
            // only roots left/right/above this real donor can use it.
            let potential:Vec<_>=near(j/h,j%h,w,h)[1..].iter().flatten().copied().filter(|&k|k!=i).map(|k|contact(u,k)).collect();
            let adjacent_fungus:Vec<_>=near(j/h,j%h,w,h).iter().flatten().copied().filter(|&k|u.cells[k].species==Species::Fungus).map(|k|contact(u,k)).collect();
            p.rows.push(json!({"kind":"actual-second-payment","tick":u.simulation_ticks,"payer":payer,"payerSite":i,"rootBefore":raw(root),"rootAfter":raw(u.cells[i]),
                "donorSite":j,"donorBefore":raw(before),"donorAfter":raw(after),"donorTemperature":u.temperatures[j],
                "exhaustedLastRealN":remaining==0,"protectedLastClaimNow":protected_last(u,j,h),
                "otherPhysicalContactsAtPayment":potential,"adjacentFungusAtPayment":adjacent_fungus}));
        });
    }
    pub(super) fn attempt(u:&Universe,i:usize,x:usize,y:usize,w:usize,h:usize,n:u8,actual_choice:Option<usize>){
        if n!=0{return;}
        PROBE.with(|v|{
            let mut v=v.borrow_mut();let Some(p)=v.as_mut()else{return;};
            next_tick(p,u.simulation_ticks);
            if p.exhausted.is_empty(){return;}
            let c=u.cells[i];assert_eq!(c.species,Species::Plant);assert!(water(c.rb)>0);assert_eq!(nutrient(c.rb),0);
            let mut sites=Vec::new();
            for j in near(x,y,w,h)[..3].iter().flatten().copied(){
                let Some(old)=p.exhausted.get(&j)else{continue;};
                let d=u.cells[j];
                assert_eq!(old.tick,u.simulation_ticks);
                // Verify the real prior depletion did not move/transform and
                // all original N0 eligibility conditions except absent stock
                // hold at this ACTUAL subsequent attempt, not merely earlier.
                let admissible=raw(d)==old.donor_after&&d.species==Species::Organic&&nutrient(d.ra)==0&&water(d.ra)>0
                    &&u.temperatures[j]>0&&!protected_last(u,j,h);
                sites.push(json!({"donorSite":j,"actualEarlierPayer":old.payer_owner,"actualEarlierPayerSite":old.payer_site,
                    "actualDonor":raw(d),"actualDonorTemperature":u.temperatures[j],"sameOneRealMineralDepleted":admissible,
                    "sameTrueOwner":old.payer_owner==owner(u,i)}));
            }
            if sites.is_empty(){return;}
            let actual_alternative=actual_choice.map(|j|json!({"site":j,"cell":raw(u.cells[j]),"temperature":u.temperatures[j]}));
            p.rows.push(json!({"kind":"actual-later-zero-reserve-attempt","tick":u.simulation_ticks,"owner":owner(u,i),
                "rootSite":i,"rootCell":raw(c),"actualRootedThisPass":u.rooted_plants.get(i).copied().unwrap_or(false),
                "rootBirthStamp":u.birth[i],"actualOrdinaryChoice":actual_alternative,
                "actualNoOtherEligibleDonor":actual_choice.is_none(),"previouslyExhaustedPhysicalContacts":sites}));
        });
    }
}
#[cfg(all(test,feature="grass-root-organic-second-reserve"))]
pub(crate) use self::competition::{begin as competition_begin,drain as competition_drain,finish as competition_finish};

// New real ordered transport controls. Actual field observation separately
// determines whether this mechanism exists in ordinary worlds.
#[cfg(all(test,feature="grass-root-organic-second-reserve"))]
mod competition_controls {
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    use Species::*;
    #[test]
    fn actual_same_tick_competition_observer_controls(){
        let mut observed=0;let mut neutral=0;
        for case in 0..4u8 {for rng in 1..=16u32 {
            let mut q=Scenario::new(7,8);
            q.u.seed_initial_simulation(rng);q.u.temperatures.fill(18);
            q.u.test_shared_bed=true;
            let payer=q.idx(3,4);let donor=q.idx(3,5);let lower=q.idx(2,5);
            q.set_with(3,4,Plant,95,pack(2,1));q.set_with(2,5,Plant,95,pack(2,0));
            q.set_with(3,5,Organic,pack(2,if case==3{2}else{1}),32);
            // Actual independent alternative for case2; below contact chosen
            // first by the real lower root, same exhausted side donor still adjacent.
            if case==2 {q.set_with(2,6,Organic,pack(2,1),32);}
            q.u.temperatures.fill(18);
            Trial::start(&mut q.u,false);
            lifecycle::born(&mut q.u,payer);lifecycle::born(&mut q.u,lower);
            q.u.restore_simulation_ticks(5376);
            let ledger=q.u.ecology_stats()[25..=26].to_vec();
            let random=q.u.simulation_random_state();
            competition_begin();super::begin();
            let order=if case==1 {[lower,payer]}else{[payer,lower]};
            transport_at(&mut q.u,&order);
            let actual=super::drain();super::finish();
            let events=competition_drain();competition_finish();
            assert_eq!(q.u.ecology_stats()[25..=26],ledger[..]);assert_eq!(q.u.simulation_random_state(),random);
            let second=events.iter().filter(|r|r["kind"]=="actual-second-payment").collect::<Vec<_>>();
            let later=events.iter().filter(|r|r["kind"]=="actual-later-zero-reserve-attempt").collect::<Vec<_>>();
            if case==1 {
                assert_eq!(nutrient(q.u.cells[payer].rb),1);assert_eq!(nutrient(q.u.cells[lower].rb),1);
                assert_eq!((actual.len(),second.len(),later.len()),(1,0,0));
                neutral+=1;
            }else{
                assert_eq!(nutrient(q.u.cells[payer].rb),2);assert_eq!(nutrient(q.u.cells[lower].rb),if case==0{0}else{1});
                assert_eq!(second.len(),1);
                assert_eq!(second[0]["donorSite"].as_u64().unwrap(),donor as u64);
                assert_eq!(second[0]["exhaustedLastRealN"],case!=3);
                if case==3 {assert!(later.is_empty());neutral+=1;}
                else {
                    assert_eq!(later.len(),1);
                    assert_eq!(later[0]["rootSite"].as_u64().unwrap(),lower as u64);
                    assert_eq!(later[0]["actualNoOtherEligibleDonor"],case==0);
                    let contacts=later[0]["previouslyExhaustedPhysicalContacts"].as_array().unwrap();
                    assert_eq!(contacts.len(),1);
                    assert_eq!(contacts[0]["sameOneRealMineralDepleted"],true);
                    assert_eq!(contacts[0]["sameTrueOwner"],false);
                    if case==0{observed+=1;}else{neutral+=1;}
                }
            }
            assert_eq!(nutrient(q.u.cells[donor].ra),0);
            q.u.life_trial.as_ref().unwrap().audit(&q.u);
            println!("ACTUAL_DONOR_COMPETITION_CONTROL {}",json!({"case":case,"seed":rng,"actualPaid":actual,"actualObservation":events,
                "materialLedger":ledger,"rngExact":true,"truePayer":payer,"trueLower":lower,"donor":donor}));
        }}
        assert_eq!((observed,neutral),(16,48));
        println!("ACTUAL_DONOR_COMPETITION_CONTROLS observedUnserved=16 correctNeutralOrActualAlternative=48 allRealPhysicalReceiptsAndLedger=true");
    }
}
