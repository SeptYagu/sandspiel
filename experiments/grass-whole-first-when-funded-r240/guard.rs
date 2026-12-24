
#[test]
fn r240_single_paid_priority_and_negatives(){
    use Species::*;
    let pos=(2*SITE_X,2*SITE_Y+1);
    let mut ready_draws=0;let mut missed_draws=0;let mut positive=0;let mut crowded=0;
    for seed in [53021,73973,1049,32003,881,3421,9109,70001] {
        for solo in [true,false] {
            let mut a=r92_fixture(53021,true,solo,false);
            let mut b=r92_fixture(53021,true,solo,false);
            a.u.seed_initial_simulation(seed);b.u.seed_initial_simulation(seed);
            let i=a.idx(SITE_X,SITE_Y);let mat=stock_plus_small(&a.u);
            let g=*a.u.test_grains.grains.get(&pos).expect("authentic already born focal grain");
            let g0=*b.u.test_grains.grains.get(&pos).unwrap();assert_eq!(g,g0);
            assert_eq!(a.u.test_grains.r240_solo_ready(&a.u,pos,g),solo);
            let mut seen=false;
            for _ in 0..64 {
                let mut actual=std::mem::take(&mut a.u.test_grains);
                actual.r240_whole_first=true;
                let mut old=std::mem::take(&mut b.u.test_grains);
                let ok=actual.r240_choose(&mut a.u,pos,g);
                let reference=if solo {old.settle(&mut b.u,pos,g0)}else{old.begin_micro(&mut b.u,pos,g0)};
                a.u.test_grains=actual;b.u.test_grains=old;
                assert_eq!(ok,reference);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
                same_living_layer(&a,&b);verify(&a,mat);verify(&b,mat);
                assert_eq!(a.u.test_grains.micro,b.u.test_grains.micro);
                assert_eq!(a.u.test_grains.micro_roots,b.u.test_grains.micro_roots);
                if solo {ready_draws+=1;if !ok{missed_draws+=1;}}
                if ok{
                    if solo {
                        let e=a.u.test_grains.r240_contacts.last().unwrap();
                        assert_eq!(e[1],g.id as u32);assert_eq!(e[3],i as u32);assert_eq!(e[5]-e[6],1);assert_eq!(e[7]-e[8],1);assert_eq!(e[9],1);
                        assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],Some(e[2] as usize));positive+=1;
                    }else{
                        assert!(a.u.test_grains.r240_contacts.is_empty());assert_eq!(a.u.test_grains.density(&a.u,i),3);
                        assert_eq!(a.u.test_grains.micro_roots.last().unwrap()[0],g.id as u32);crowded+=1;
                    }
                    seen=true;break;
                }
                assert!(a.u.test_grains.r240_contacts.is_empty());
            }
            assert!(seen);
        }
    }
    let mut negatives=0;
    for k in ["dry","no-mineral","cold-soil","stone","occupied","heat","hazard","bank"] {
        let mut s=r92_fixture(53021,true,true,false);let i=s.idx(SITE_X,SITE_Y);let j=i+1;
        let g=*s.u.test_grains.grains.get(&pos).unwrap();
        match k {
          "dry"=>s.u.cells[j].rb=0, "no-mineral"=>s.u.cells[j].ra=0,
          "cold-soil"=>s.u.temperatures[j]=0, "stone"=>s.set(SITE_X,SITE_Y+1,Stone),
          "occupied"=>s.set(SITE_X,SITE_Y,Wall), "heat"=>s.u.temperatures[i]=70,
          "hazard"=>s.set(SITE_X+1,SITE_Y,Fire),
          "bank"=>{let w=u32::from_le_bytes([Seed as u8,30,botany::pack(1,1),0]);let stamp=lifecycle::stamp(s.u.simulation_ticks()) as u32;
             assert!(s.u.restore_shared_bed_checkpoint(vec![i as u32,w,(stamp<<16)|18]));},
          _=>unreachable!(),
        }
        let rng=s.u.simulation_random_state();assert!(!s.u.test_grains.r240_solo_ready(&s.u,pos,g),"{}",k);
        assert_eq!(rng,s.u.simulation_random_state());negatives+=1;
    }
    assert!(missed_draws>0);assert_eq!((positive,crowded,negatives),(8,8,8));
    println!("R240_GUARD {}",json!({"fundedSoloPaid":positive,"crowdedKeepsOriginalMicroAndSiblings":crowded,
      "exclusions":negatives,"fundedSingleDrawAttempts":ready_draws,"matchedFailedDrawsWithoutTryingSecondRoute":missed_draws}));
}
