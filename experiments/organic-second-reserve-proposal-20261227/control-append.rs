
// Independent actual original root transport, then finite carried-stock branch
// exposure, without another mineral draw. The latter is a controlled process,
// not a complete ecology world or a prediction of lifetime/field fecundity.
#[cfg(test)]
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
