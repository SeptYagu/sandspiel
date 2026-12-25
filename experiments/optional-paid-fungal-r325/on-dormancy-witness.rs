
// Supplemental actual ON semantics for the sole originally failing
// mature-litter inherited-stamp assertion; the production source is unaltered.
#[cfg(all(test,feature="paid-fungal-litter-daughter"))]
fn actual_paid_fungal_litter_option_dormancy_and_assigned_expiry(){
    use crate::lifetime::Trial;
    use Species::*;
    let mut samples=[0u32;2];
    for age in [1u32,4u32]{
        for seed in 0..96{
            let mut u=Universe::new(4,4);u.seed_initial_simulation(seed);
            let i=5;let j=9;
            u.cells[i]=new_cell(Fungus,95,pack(1,0),0);
            u.cells[j]=new_cell(Organic,pack(2,4),0,0);
            lifecycle::born(&mut u,i);Trial::start(&mut u,false);
            let founder=u.life_trial.as_ref().unwrap().positions[i].unwrap();
            let original_stamp=u.birth[i];
            let parent_limit=lifecycle::assigned_limit_ticks(Fungus,0);
            let birth_tick=age*lifecycle::TICKS_PER_PHASE;
            u.restore_simulation_ticks(birth_tick);
            assert!(if age==1{matches!(lifecycle::stage_at(&u,i),Stage::Young)}else{matches!(lifecycle::stage_at(&u,i),Stage::Mature)});
            let ledger=u.ecology_stats()[25..=26].to_vec();
            let base_cost=u8::from(!u.generous_ecology()||((u.simulation_ticks/8)as usize+i)%2==0);
            step_cell(&mut u,1,1,LIGHT_MIN);
            assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
            if u.cells[j].species!=Fungus{continue;}
            let child=u.life_trial.as_ref().unwrap().positions[j].unwrap();
            assert_eq!(u.life_trial.as_ref().unwrap().positions[i],Some(founder));
            assert_eq!(u.birth[i],original_stamp);
            assert_eq!(u.cells[i].ra+u.cells[j].ra,105-base_cost);
            assert_eq!(nutrient(u.cells[j].rb)+1,4);
            samples[if age==4{1}else{0}]+=1;
            let child_stamp=u.birth[j];
            if age==1{
                assert_eq!(child,founder);
                assert_eq!(child_stamp,original_stamp);
                assert_eq!(u.cells[j].ra,20);
            }else{
                assert_ne!(child,founder);
                assert_eq!(u.life_trial.as_ref().unwrap().records[child].parent,Some(founder));
                assert_eq!(child_stamp,lifecycle::stamp(birth_tick));
                assert_eq!(u.cells[j].ra,30);
            }
            u.temperatures[j]=0;
            u.restore_simulation_ticks(parent_limit);
            u.generation=u.generation.wrapping_add(2);
            assert!(matches!(lifecycle::stage_at(&u,i),Stage::Expired));
            if age==1{assert!(matches!(lifecycle::stage_at(&u,j),Stage::Expired));}
            else{assert!(!matches!(lifecycle::stage_at(&u,j),Stage::Expired));}
            step_cell(&mut u,1,1,0);step_cell(&mut u,2,1,0);
            assert_eq!(u.cells[i].species,Organic);
            assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
            u.life_trial.as_ref().unwrap().audit(&u);
            if age==1{
                assert_eq!(u.cells[j].species,Organic);
                assert_eq!(u.life_trial.as_ref().unwrap().records[founder].finish,Some((parent_limit,Outcome::Expired)));
            }else{
                assert_eq!(u.cells[j].species,Fungus);
                assert_eq!(u.birth[j],child_stamp);
                assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(child));
                assert_eq!(u.life_trial.as_ref().unwrap().records[founder].finish,Some((parent_limit,Outcome::Expired)));
                assert!(u.life_trial.as_ref().unwrap().records[child].finish.is_none());
                let child_limit=birth_tick+lifecycle::assigned_limit_ticks(Fungus,birth_tick);
                assert!(child_limit>parent_limit);
                u.restore_simulation_ticks(child_limit);
                u.generation=u.generation.wrapping_add(2);
                assert!(matches!(lifecycle::stage_at(&u,j),Stage::Expired));
                step_cell(&mut u,2,1,0);
                assert_eq!(u.cells[j].species,Organic);
                assert_eq!(u.life_trial.as_ref().unwrap().records[child].finish,Some((child_limit,Outcome::Expired)));
                assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
                u.life_trial.as_ref().unwrap().audit(&u);
            }
        }
    }
    assert!(samples.iter().all(|&n|n>0));
    println!("R325B_ACTUAL_OPTION_DORMANCY_AND_ASSIGNED_EXPIRY cases=192 vegetative_same_age={} paid_independent_own_age={} material_closed=true",samples[0],samples[1]);
}
