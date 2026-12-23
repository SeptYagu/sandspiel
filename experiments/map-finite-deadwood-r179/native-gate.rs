
struct Payment{owner:usize,eater:usize,food:usize,tick:u32,planned:bool,wood_before:crate::Cell,litter_at_payment:crate::Cell}
#[derive(Default)]
struct Tape{plan:BTreeSet<usize>,wood:Vec<Payment>}
thread_local!{static R179_WOOD:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn begin_tape(plan:BTreeSet<usize>){R179_WOOD.with(|m|{assert!(m.borrow().is_none());*m.borrow_mut()=Some(Tape{plan,..Tape::default()});});}
fn start_tape(meta:&Value){
   let mut plan=BTreeSet::new();
   if meta["arm"]=="wood" {
      let a=meta["plan"].as_array().unwrap();
      for p in a {assert!(plan.insert(p["i"].as_u64().unwrap() as usize));}
      assert!(plan.len()>=4);
   }
   begin_tape(plan);
}
fn end_tape()->Tape{R179_WOOD.with(|m|m.borrow_mut().take().unwrap())}

pub(crate) fn r179_wood_paid(u:&Universe,eater:usize,wood:usize,wood_before:crate::Cell){
    R179_WOOD.with(|m|{
        let mut m=m.borrow_mut();let Some(t)=m.as_mut()else{return;};
        assert_ne!(eater,wood);
        assert_eq!((u.cells[eater].species,u.cells[wood].species),(Species::Fungus,Species::Organic));
        assert_eq!(wood_before.species,Species::Wood);
        let litter_at_payment=u.cells[wood];
        assert_eq!(botany::nutrient(litter_at_payment.ra),4);
        assert!(botany::water(litter_at_payment.ra)<=1);
        let trial=u.life_trial.as_ref().unwrap();let owner=trial.positions[eater].expect("true physical Fungus has owner");
        assert_eq!(trial.records[owner].species,Species::Fungus);assert!(trial.records[owner].finish.is_none());
        t.wood.push(Payment{owner,eater,food:wood,tick:u.simulation_ticks,planned:t.plan.contains(&wood),wood_before,litter_at_payment});
    });
}
#[test]
#[ignore]
fn r179_real_finite_deadwood_guard(){
 use Species::*;
 let mut count=0;let mut observed=None;let mut same_owner_immediate_colonization=0;
 for rng in 3..83{
    let mut same_ledger=None;
    for treatment in [false,true]{
       let mut s=Scenario::new(9,13);
       let (x,y)=(4,4);let i=s.idx(x,y);let wood=s.idx(x-1,y);
       s.set_with(x,y,Fungus,97,botany::pack(3,0));s.set(x,y+1,Stone);
       s.set_with(x-1,y+1,Soil,1,2);
       for d in 2..=7{s.set_with(x-1,y+d,Soil,if treatment&&(4..=7).contains(&d){2}else{3},1);}
       if treatment{s.set_with(x-1,y,Wood,50,0);}
       s.u.temperatures.fill(18);
       s.u.seed_initial_simulation(rng);s.u.restore_simulation_ticks(8);
       Trial::start(&mut s.u,false);s.u.marks.clear();
       let budget=s.u.ecology_stats()[25..=26].to_vec();
       if treatment{assert_eq!(same_ledger.as_ref(),Some(&budget));}else{same_ledger=Some(budget.clone());}
       let who=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
       let records=s.u.life_trial.as_ref().unwrap().records.len();
       let (pre_fungus,pre_food)=(s.u.cells[i],s.u.cells[wood]);
       begin_tape(if treatment{BTreeSet::from([wood])}else{BTreeSet::new()});
       botany::step_cell(&mut s.u,x,y,80);
       let tape=end_tape();let u=&s.u;u.life_trial.as_ref().unwrap().audit(u);
       assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
       if !treatment{assert!(tape.wood.is_empty());}
       if !tape.wood.is_empty(){
          assert_eq!(tape.wood.len(),1);
          let q=&tape.wood[0];assert_eq!((q.owner,q.eater,q.food,q.tick,q.planned),(who,i,wood,8,true));
          assert_eq!(pre_food,q.wood_before);
          assert_eq!((q.wood_before.species,q.litter_at_payment.species),(Wood,Organic));
          let t=u.life_trial.as_ref().unwrap();
          assert_eq!(t.positions[i],Some(who));
          assert_eq!(t.records.len(),records);
          match u.cells[wood].species{
              Organic=>assert_eq!(t.positions[wood],None),
              Fungus=>{assert_eq!(t.positions[wood],Some(who));same_owner_immediate_colonization+=1;},
              _=>panic!("actual paid litter did not remain litter or become same-owner native mycelium"),
          }
          count+=1;
          if observed.is_none(){observed=Some(json!({"rng":rng,"source":wood,"eater":i,"realOwner":who,
             "woodBefore":q.wood_before,"actualLitterAtPayment":q.litter_at_payment,"cellAtEndOfOriginalTick":u.cells[wood],"fungusBefore":pre_fungus,"fungusAfter":u.cells[i],"budget":budget}));}
       }
    }
 }
 assert!(count>=2);
 fs::write(env::var("R179_RESULT").unwrap(),serde_json::to_vec(&json!({"fieldOnly":true,"equalBudget":true,
    "realWoodDigestions":count,"immediateSameOwnerColonizations":same_owner_immediate_colonization,"handFixture":true,"manufacturedMeal":false,"firstActual":observed})).unwrap()).unwrap();
}
