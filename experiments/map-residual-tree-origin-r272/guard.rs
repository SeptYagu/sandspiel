#[test]
fn r272_actual_residual_leaf_seed_preserves_physics_and_strict_parent_identity(){
    use rand::Rng;
    for ended in [false,true] {
        let mut s=Scenario::new(7,7);
        s.soil(0,4,7,7,5,6);
        s.set(3,3,TreeSeed);
        Trial::start(&mut s.u,false);
        let stem=s.idx(3,3);let root=s.idx(3,4);let leaf=s.idx(3,2);let destination=s.idx(2,2);
        for _ in 0..128 {
            s.run(8);
            if s.u.cells[stem].species!=TreeSeed{break;}
        }
        assert_eq!(s.u.cells[stem].species,TreeStem);assert_eq!(s.u.cells[root].species,Species::TreeRoot);
        let owner=s.u.life_trial.as_ref().unwrap().positions[stem].unwrap();
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],Some(owner));
        assert_eq!(s.u.cells[leaf].species,Species::Empty);assert_eq!(s.u.cells[destination].species,Species::Empty);
        // Fixed controlled physical mature foliage fixture; subsequent
        // seed emission, root loss and resource payments are native rules.
        s.set_with(3,2,Species::TreeLeaf,90,botany::pack(3,3));
        s.u.temperatures[leaf]=15;s.u.birth[leaf]=s.u.birth[stem];
        s.u.life_trial.as_mut().unwrap().attach(owner,leaf,Species::TreeLeaf);
        s.u.restore_simulation_ticks(7*DAY_TICKS);
        if ended {
            s.u.cells[root].ra=0;s.u.cells[root].clock=s.u.generation;
            woodland::step(&mut s.u,3,4,0);
            assert_eq!(s.u.cells[root].species,Species::Organic);
        }
        let prior=s.u.life_trial.as_ref().unwrap().records[owner].finish;
        assert_eq!(prior,if ended{Some((7*DAY_TICKS,Outcome::Exhausted))}else{None});
        s.u.restore_simulation_ticks(7*DAY_TICKS+8);
        s.u.cells[leaf].clock=s.u.generation;
        assert!(matches!(lifecycle::stage_at(&s.u,leaf),lifecycle::Stage::Mature));
        let chance=if s.u.generous_ecology(){40}else{128};
        let seed=(0u64..10000).find(|p|crate::SimulationRandom::new(*p).gen_range(0..chance)==0).unwrap();
        s.u.rng=crate::SimulationRandom::new(seed);
        let before=s.u.ecology_stats()[25..=26].to_vec();
        let c=s.u.cells[leaf];
        woodland::step(&mut s.u,3,2,0);
        let after=s.u.cells[leaf];let child_cell=s.u.cells[destination];
        assert_eq!(child_cell.species,TreeSeed);assert_eq!(child_cell.ra,25);assert_eq!(child_cell.rb,botany::pack(1,0));
        assert_eq!((c.ra-after.ra,botany::water(c.rb)-botany::water(after.rb),botany::nutrient(c.rb)-botany::nutrient(after.rb)),(36,1,1));
        assert_eq!(s.u.ecology_stats()[25..=26],before);
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let id=t.positions[destination].unwrap();let seed=&t.records[id];
        assert!(!seed.ordinary_founder()&&!seed.arrival);assert_eq!(t.surviving_founders(TreeSeed),0);
        assert_eq!(t.records[owner].finish,prior);
        if ended {
            assert!(seed.parent.is_none());let origin=seed.residual_tree_origin.as_ref().unwrap();
            assert_eq!((origin.owner,origin.source,origin.destination,origin.whole_finish,origin.source_cell),(owner,leaf,destination,prior.unwrap(),c));
            let mut bad=t.clone();bad.records[id].residual_tree_origin=None;bad.records[id].parent=Some(owner);
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||bad.audit(&s.u))).is_err(),"ordinary posthumous parent must still fail strict audit");
            let mut bad=t.clone();bad.records[id].residual_tree_origin.as_mut().unwrap().source_cell.species=Species::Plant;
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||bad.audit(&s.u))).is_err(),"invalid residual physical source must fail audit");
        } else {
            assert_eq!(seed.parent,Some(owner));assert!(seed.residual_tree_origin.is_none());
        }
        let restored:Trial=serde_json::from_slice(&serde_json::to_vec(t).unwrap()).unwrap();assert_eq!(restored,*t);
    }
}
