
#[derive(Default)]
struct Benefit{
   count:u32,energy:u32,first:Option<Value>,first_site:usize,first_tick:u32,later_meal:Option<Value>,
}
#[derive(Default)]
struct Tape{
   share:bool,wood:u32,litter:u32,full_litter:u32,clipped:u32,physical_candidates:u32,
   benefits:BTreeMap<usize,Benefit>
}
thread_local!{static FUNGAL:RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn start_tape(share:bool){FUNGAL.with(|t|{assert!(t.borrow().is_none());*t.borrow_mut()=Some(Tape{share,..Tape::default()});});}
fn end_tape()->Tape{FUNGAL.with(|t|t.borrow_mut().take().unwrap())}
pub(crate) fn r178_after_actual_food(u:&mut Universe,i:usize,j:usize,e:u8,gain:u8,complete:bool){
    use Species::*;
    FUNGAL.with(|m|{
        let mut m=m.borrow_mut();let Some(t)=m.as_mut()else{return;};
        assert!(matches!(gain,8|26)&&i!=j);
        assert_eq!((u.cells[i].species,u.cells[j].species),(Fungus,Organic));
        let life=u.life_trial.as_ref().unwrap();
        let owner=life.positions[i].expect("known genuine eater");
        assert_eq!(life.records[owner].species,Fungus);
        let tick=u.simulation_ticks;
        if gain==26 {assert!(complete);t.wood+=1;}else{t.litter+=1;t.full_litter+=u32::from(complete);}
        if let Some(q)=t.benefits.get_mut(&owner){
            if q.later_meal.is_none()&&tick>q.first_tick&&i==q.first_site{
                q.later_meal=Some(json!([tick,i,j,gain,complete]));
            }
        }
        let overflow=(u16::from(e)+u16::from(gain)).saturating_sub(100) as u8;
        if !complete||overflow==0{return;}
        t.clipped+=1;
        let h=u.height as usize;
        let n=u.cells.len();
        let bounds=botany::TEMP_MIN..=botany::TEMP_MAX;
        let target=faces(i,h,n).iter().flatten().copied().find(|&k|{
            let c=u.cells[k];
            c.species==Fungus&&(1..=20).contains(&c.ra)&&botany::water(c.rb)>0
            && bounds.contains(&u.temperatures[k]) && k%h+1<h && u.cells[k+1].species!=Empty
            && !matches!(lifecycle::stage_at(u,k),lifecycle::Stage::Expired)
            && !faces(k,h,n).iter().flatten().copied().any(|q|matches!(u.cells[q].species,Fire|Lava))
        });
        let Some(k)=target else{return;};
        let recipient=life.positions[k].expect("real existing recipient, not a new founder");
        assert_eq!(life.records[recipient].species,Fungus);
        t.physical_candidates+=1;
        if !t.share{return;}
        let old=u.cells[k];
        let amount=overflow.min(44-old.ra);
        assert!(amount>0 && 100+u16::from(amount)<=u16::from(e)+u16::from(gain));
        u.cells[k].ra+=amount;
        let q=t.benefits.entry(recipient).or_default();q.count+=1;q.energy+=u32::from(amount);
        if q.first.is_none(){
           q.first_tick=tick;q.first_site=k;
           q.first=Some(json!([tick,i,j,k,owner,e,gain,overflow,old.ra,u.cells[k].ra,amount,owner==recipient,
                               u.temperatures[k],botany::water(old.rb),complete]));
        }
    });
}
#[test]
#[ignore]
fn r178_real_digestion_overflow_guard(){
 use Species::*;
 let mut out=Vec::new();
 for mode in ["wood","litter","below-cap","partial","dry-recipient","hot-recipient","no-neighbor","unsupported"]{
    let positive=matches!(mode,"wood"|"litter");
    let wood=matches!(mode,"wood"|"below-cap"|"no-neighbor");
    let mut paid_energy=0u32;let mut opportunities=0u32;let mut sample=None;
    for rng in 3..83 {
       let mut pair=Vec::new();
       for share in [false,true]{
          let mut s=Scenario::new(7,11);let (x,y)=(3,5);let i=s.idx(x,y);let meal=s.idx(2,y);let target=s.idx(4,y);
          s.set_with(x,y,Fungus,if mode=="below-cap"{40}else{97},botany::pack(3,0));
          s.set(x,y+1,Stone);
          if wood{s.set(2,y,Wood);}
          else{s.set_with(2,y,Organic,botany::pack(2,0),if mode=="partial"{crate::soil::DECAY_DONE-2}else{28});}
          s.set(2,y+1,Stone);
          if mode!="no-neighbor"{s.set_with(4,y,Fungus,3,botany::pack(if mode=="dry-recipient"{0}else{1},0));}
          if mode!="unsupported"{s.set(4,y+1,Stone);}
          s.u.temperatures.fill(18);
          if mode=="hot-recipient"{s.u.temperatures[target]=43;}
          s.u.seed_initial_simulation(rng);s.u.restore_simulation_ticks(8);
          Trial::start(&mut s.u,false);s.u.marks.clear();
          let budget=s.u.ecology_stats()[25..=26].to_vec();
          let before=full_field_state(&s.u);
          start_tape(share);
          botany::step_cell(&mut s.u,x,y,80);
          let t=end_tape();let u=&s.u;u.life_trial.as_ref().unwrap().audit(u);
          assert_eq!(&u.ecology_stats()[25..=26],budget.as_slice());
          let credited=t.benefits.values().map(|r|r.energy).sum::<u32>();
          let output=u.cells.clone();let donor=u.cells[i];let substrate=u.cells[meal];let recipient=u.cells[target];
          let heat=u.temperatures.clone();let birth=u.birth.clone();let rng=u.simulation_random_state();
          let trace=t.benefits.values().filter_map(|x|x.first.clone()).collect::<Vec<_>>();
          pair.push((before,budget,output,heat,birth,rng,donor,substrate,recipient,credited,t.wood,t.litter,t.physical_candidates,trace));
       }
       let (a,b)=(&pair[0],&pair[1]);
       assert_eq!((&a.0,&a.1,&a.3,&a.4,&a.5,a.6,a.7,a.9,a.10,a.11),
                  (&b.0,&b.1,&b.3,&b.4,&b.5,b.6,b.7,0,b.10,b.11));
       opportunities+=u32::from(a.10+a.11>0);
       if positive{assert!(b.12<=a.12);}else{assert_eq!(a.12,b.12);}
       if positive&&b.12>0 {
          assert!(b.9>0&&b.8.ra==a.8.ra+b.9 as u8);
          assert_eq!((a.8.species,a.8.rb,a.8.clock),(b.8.species,b.8.rb,b.8.clock));
          assert_eq!(a.2.iter().zip(&b.2).filter(|(v,z)|v!=z).count(),1);
          paid_energy+=b.9;
          if sample.is_none(){sample=Some(json!({"firstTransfers":b.13,"donor":b.6,"substrate":b.7,"recipientBefore":a.8,"recipientAfter":b.8,"ledger":b.1}));}
       }else{
          assert_eq!(b.9,0);assert_eq!(&a.2,&b.2);
       }
    }
    assert!(opportunities>=3);
    assert_eq!(paid_energy>0,positive);
    out.push(json!({"case":mode,"paidEnergy":paid_energy,"trueMealTrials":opportunities,"matched":!positive,"sourceExample":sample}));
 }
 fs::write(env::var("R178_RESULT").unwrap(),serde_json::to_vec(&json!({"guard":out,"fieldOnly":true})).unwrap()).unwrap();
}
