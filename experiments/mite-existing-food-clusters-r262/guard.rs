    #[test]
    fn r262_real_mixed_mite_food_honors_all_prior_routes_and_actual_cost(){
        // Every new cohort must come from a real payment and have no parent.
        let original=[Plant,TreeLeaf,Seed,TreeSeed,Fungus];
        let run=|on:bool,types:[Species;4],wet:bool,blocked:bool,hot:bool,crowded:bool| {
            let (mut u,i,roll)=bed(Mite);
            for (dx,sp) in [-2,-1,1,2].into_iter().zip(types) {
                let j=u.get_index(5+dx,5);u.cells[j]=Cell{species:sp,ra:80,rb:pack(2,1),clock:0};u.temperatures[j]=20;
            }
            if crowded {for dx in [-1,1]{let j=u.get_index(5+dx,4);u.cells[j]=Cell{species:Mite,ra:50,rb:pack(1,1),clock:0};}}
            if !wet{u.cells[i].rb=0;}if blocked{u.cells[i-1].species=Wall;}if hot{let j=u.get_index(4,4);u.cells[j].species=Fire;}
            let t0=u.natural_colony_arrivals();let w=u.ecology_stats()[25..27].to_vec();let birth=u.animal_birth_observation();
            let donor=u.cells[i];let rng=u.simulation_random_state();r262::begin(on);
            let previous=u.cells[i-1];establish(&mut u,i,roll);let arrived=u.cells[i-1].species==Mite;
            assert_eq!(u.ecology_stats()[25..27],w);assert_eq!(u.simulation_random_state(),rng);assert_eq!(u.animal_birth_observation(),birth);
            let mut counts=t0.to_vec();counts[5]+=u32::from(arrived);assert_eq!(u.natural_colony_arrivals(),counts);
            if arrived {assert_eq!(u.cells[i].ra+1,donor.ra);assert_eq!(u.cells[i].rb+1,donor.rb);}
            else{assert_eq!(donor,u.cells[i]);assert_eq!(previous,u.cells[i-1]);} arrived
        };
        for food in original{assert_eq!(run(false,[food;4],true,false,false,false),food==Plant);assert!(run(true,[food;4],true,false,false,false));}
        let mix=[TreeLeaf,Seed,TreeSeed,Fungus];assert!(run(true,mix,true,false,false,false));assert!(!run(false,mix,true,false,false,false));
        assert!(!run(true,[TreeLeaf,Seed,Fungus,Stone],true,false,false,false));assert!(!run(true,mix,false,false,false,false));
        assert!(!run(true,mix,true,true,false,false));assert!(!run(true,mix,true,false,true,false));assert!(!run(true,mix,true,false,false,true));
        let (mut u,i,roll)=bed(Mite);for dx in [-2,-1,1,2]{let j=u.get_index(5+dx,5);u.cells[j].species=Seed;}
        Trial::start(&mut u,false);r262::begin(true);let start=u.life_trial.as_ref().unwrap().records.len();
        u.cells[i].ra=0;establish(&mut u,i,roll);assert_eq!(u.cells[i-1].species,Empty);assert_eq!(u.life_trial.as_ref().unwrap().records.len(),start);
        u.cells[i].ra=4;establish(&mut u,i,roll);let t=u.life_trial.as_ref().unwrap();assert_eq!(t.positions[i-1],Some(start));assert_eq!(t.records[start].parent,None);
        assert_eq!(t.surviving_founders(Mite),0);let facts=r262::facts();assert_eq!(facts["paid"].as_array().unwrap().len(),1);
        assert_eq!(facts["paid"][0][3].as_u64(),Some(start as u64));assert_eq!(u.animal_birth_observation()[2],0);
        // Returning before the supplemental mite route must preserve the established predator route.
        for mode in [false,true] {r262::begin(mode);let(mut u,i,r)=bed(Predator);establish(&mut u,i,r);assert_eq!(u.cells[i-1].species,Predator);}
    }
