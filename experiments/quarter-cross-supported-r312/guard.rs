
// Actual existing ripe head condition, not a fabricated packet payment.
#[test]
fn r312_cross_supported_actual_mother_keeps_remaining_true_parts(){
    fn world(mode:u8,active:bool)->(Scenario,usize,usize,usize){
        let mut s=Scenario::new(10,12);let i=s.idx(X,Y);let j=s.idx(X,Y+1);let side=s.idx(X-1,Y);
        s.soil(0,Y+2,10,11,4,4);for x in 0..10{s.set(x,11,Species::Wall);}
        s.set_with(X,Y+1,Species::Plant,40,botany::pack(2,0));
        if mode==1{s.set_with(X-1,Y+1,Species::Soil,4,4);s.set_with(X-1,Y,Species::Plant,40,botany::pack(2,0));}
        if mode==2{s.set_with(X,Y,Species::Plant,95,botany::pack(4,0));}
        Trial::start(&mut s.u,false);
        let below=s.u.life_trial.as_ref().unwrap().positions[j].unwrap();
        let owner=if mode==1{s.u.life_trial.as_ref().unwrap().positions[side].unwrap()}else if mode==2{s.u.life_trial.as_ref().unwrap().positions[i].unwrap()}else{below};
        lifecycle::born(&mut s.u,j);
        if mode==1{lifecycle::born(&mut s.u,side);}
        if mode!=2{
            s.set_with(X,Y,Species::Plant,95,botany::pack(4,0));
            s.u.life_trial.as_mut().unwrap().attach(owner,i,Species::Plant);
        }
        lifecycle::born(&mut s.u,i);s.u.temperatures.fill(18);s.u.seed_initial_simulation(53021);
        r300_begin(&mut s.u);
        if active{r312_begin(&mut s.u);}
        s.u.restore_simulation_ticks(T);s.u.marks.clear();s.u.generation=s.u.generation.wrapping_add(2);
        assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Mature));
        (s,owner,below,i)
    }
    for mode in 0..=2{
        let (mut a,parent,other,i)=world(mode,false);let(mut b,p2,o2,i2)=world(mode,true);
        assert_eq!((parent,other,i),(p2,o2,i2));assert_eq!(state(&a.u),state(&b.u));
        assert_eq!(a.u.birth[i],a.u.birth[i+1]);assert_eq!(parent==other,mode==0);
        let before=stock_plus_small(&a.u);
        // Both invoke the exact existing stock mature terminal head path.
        botany::step_cell(&mut a.u,X,Y,100);botany::step_cell(&mut b.u,X,Y,100);
        verify(&a,before);verify(&b,before);
        let ta=a.u.life_trial.as_ref().unwrap();let tb=b.u.life_trial.as_ref().unwrap();
        assert_eq!(ta.records[parent].parts,tb.records[parent].parts);
        assert_eq!(ta.records[parent].finish,tb.records[parent].finish);
        assert_eq!(a.u.cells[i+1],b.u.cells[i+1]);
        assert_eq!(ta.positions[i+1],tb.positions[i+1]);assert_eq!(ta.records[other],tb.records[other]);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        if mode==1{
            assert_eq!(a.u.cells[i].species,Species::Seed);let old_seed=ta.positions[i].unwrap();assert_eq!(ta.records[old_seed].parent,Some(parent));
            assert_eq!(b.u.cells[i].species,Species::Empty);assert_eq!(b.u.test_grains.grains.len(),4);
            assert_eq!(b.u.test_grains.r312_cross_paid.len(),1);assert!(tb.records[parent].finish.is_none());
            for g in b.u.test_grains.grains.values(){assert_eq!(g.owner,parent);assert_ne!(g.owner,other);}
        }else{
            assert_eq!(state(&a.u),state(&b.u));assert_eq!(a.u.test_grains.grains,b.u.test_grains.grains);assert!(b.u.test_grains.r312_cross_paid.is_empty());
            if mode==0{assert_eq!(b.u.test_grains.grains.len(),4);}
            else{assert_eq!(a.u.cells[i].species,Species::Seed);assert_eq!(b.u.test_grains.r312_sole_rejected,1);}
        }
        println!("R312_TRUE_SOURCE mode={} previousStock={} newQuarter={} actualParent={} actualLower={}",mode,a.u.cells[i].species==Species::Seed,b.u.test_grains.grains.len(),parent,other);
    }
}
