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
