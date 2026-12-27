// Independent default-off factor: a genuinely supported root with carried W
// and exhausted working mineral can draw one real unit from warm wet litter.
// Ordinary Soil access runs first; this does not alter seed payment, water,
// decay, physical motion, light, age, growth schedule, or random draws.
use super::*;
#[cfg(feature="grass-root-organic-mineral")]
pub(super) fn draw(u:&mut Universe,i:usize,x:usize,y:usize,w:usize,h:usize){
    let c=u.cells[i];
    if water(c.rb)==0||nutrient(c.rb)!=0{return;}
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
    u.cells[i].rb=pack(water(c.rb),1);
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
            assert_eq!((root.ra,root.clock,water(root.rb),nutrient(root.rb)),(now.ra,now.clock,water(now.rb),0));
            assert_eq!(nutrient(now.rb),1);assert_eq!((donor.rb,donor.clock,water(donor.ra)),(after.rb,after.clock,water(after.ra)));
            assert_eq!(nutrient(donor.ra),nutrient(after.ra)+1);
            rows.push(json!({"tick":u.simulation_ticks,"rootSite":i,"donorSite":j,"owner":owner,
                "rootEnergy":root.ra,"rootWater":water(root.rb),"rootMineralBefore":0,"rootMineralAfter":1,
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
            let should_pay=enabled&&matches!(case,0|1|2|10|13|14);
            assert_eq!((after.species,water(after.ra),after.rb,after.clock),(Organic,water(pre.ra),pre.rb,pre.clock));
            assert_eq!(nutrient(pre.ra)-nutrient(after.ra),u8::from(should_pay),"actual root donor case={case} seed={random}");
            let expected_root=root_n+u8::from(should_pay||case==9);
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
            let ids:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Seed&&r.parent==Some(owner)&&r.birth==5376).map(|(id,_)|id).collect();
            assert!(ids.len()<=1);if should_pay{direct+=ids.len() as u32;}
            println!("ORGANIC_ROOT_ACTUAL {}",json!({"case":case,"seed":random,"feature":enabled,"receiptPaid":nutrient(pre.ra)-nutrient(after.ra)==1,
                "rootAfter":cell(root_after),"donorBefore":cell(pre),"donorAfter":cell(after),"directTrueSeedIds":ids,
                "finalCell":cell(q.u.cells[i]),"cells":q.u.cells.iter().copied().map(cell).collect::<Vec<_>>(),
                "rng":q.u.simulation_random_state(),"stock":stock,"shared":q.u.shared_bed_checkpoint(),
                "birth":q.u.birth,"temperature":q.u.temperatures,"priorRootId":owner}));
        }}
        assert_eq!(organic_paid,if enabled{6*64}else{0});
        if enabled{assert!(direct>0,"real newly paid side-branch seed mechanism");}
        println!("ORGANIC_ROOT_COMPLETE feature={enabled} payments={organic_paid} trueSeedFromPayingFixtures={direct}");
    }
}
