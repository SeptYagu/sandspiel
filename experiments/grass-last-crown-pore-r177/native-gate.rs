
#[derive(Default)]
struct CrownOwner{
    possible:u32,kept:u32,days:BTreeSet<u32>,first:Option<Value>,first_kept:Option<Value>,
    first_later_vent:Option<Value>,later_vents:u32,
}
struct CrownTape{
    change:bool,owners:BTreeMap<usize,CrownOwner>,watch:BTreeMap<usize,(usize,u32)>,
}
thread_local!{static CROWNS:RefCell<Option<CrownTape>>=const{RefCell::new(None)};}
fn start_tape(change:bool){
 CROWNS.with(|t|{assert!(t.borrow().is_none());*t.borrow_mut()=Some(CrownTape{change,owners:BTreeMap::new(),watch:BTreeMap::new()});});
}
fn end_tape()->CrownTape{CROWNS.with(|t|t.borrow_mut().take().unwrap())}
fn near8(i:usize,h:usize,len:usize)->impl Iterator<Item=usize> {
    let (x,y)=(i/h,i%h);let w=len/h;
    (x.saturating_sub(1)..=(x+1).min(w-1)).flat_map(move|xx|
        (y.saturating_sub(1)..=(y+1).min(h-1)).map(move|yy|xx*h+yy)).filter(move|&j|j!=i)
}
fn actual_can_vent_through(u:&Universe,leaf:usize,filled:Option<usize>)->bool{
    use Species::*;
    let h=u.height as usize;
    if near8(leaf,h,u.cells.len()).any(|k|Some(k)!=filled&&u.cells[k].species==Empty){return true;}
    for k in (leaf-leaf%h..leaf).rev(){
        let species=u.cells[k].species;
        if Some(k)==filled||crate::porosity::porous(species){continue;}
        return species==Empty;
    }
    false
}
fn last_own_crown_leaf(u:&Universe,i:usize,j:usize,owner:usize)->Option<(usize,u8)>{
    use Species::*;
    let h=u.height as usize;let life=u.life_trial.as_ref()?;
    for k in near8(j,h,u.cells.len()){
        if k==i||u.cells[k].species!=Plant||life.positions[k]!=Some(owner)||!u.rooted_plants.get(k).copied().unwrap_or(false){
            continue;
        }
        let c=u.cells[k];let t=u.temperatures[k];
        if c.ra<46||botany::water(c.rb)==0||!(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t)
            ||matches!(lifecycle::stage_at(u,k),lifecycle::Stage::Expired){continue;}
        if faces(k,h,u.cells.len()).iter().flatten().copied().any(|q|matches!(u.cells[q].species,Fire|Lava)){continue;}
        if actual_can_vent_through(u,k,Some(j)){continue;}
        assert!(actual_can_vent_through(u,k,None));
        let light=crate::climate::light_at(u,k/h,k%h);
        if light>=botany::LIGHT_MIN{return Some((k,light));}
    }
    None
}
pub(crate) fn r177_keep(u:&Universe,i:usize,j:usize,w:u8,n:u8,e:u8)->bool{
    CROWNS.with(|t|{
       let mut t=t.borrow_mut();let Some(t)=t.as_mut()else{return false;};
       assert!(n>0&&e>=65&&u.cells[j].species==Species::Empty);
       let owner=u.life_trial.as_ref().unwrap().positions[i].expect("true actual clonal parent");
       let Some((leaf,light))=last_own_crown_leaf(u,i,j,owner) else{return false;};
       let tick=u.simulation_ticks;
       let record=json!([tick,i,j,leaf,w,n,e,light,botany::water(u.cells[leaf].rb),u.cells[leaf].ra]);
       let a=t.owners.entry(owner).or_default();a.possible+=1;a.days.insert(tick/DAY);
       if a.first.is_none(){a.first=Some(record.clone());}
       if !t.change{return false;}
       if a.first_kept.is_none(){a.first_kept=Some(record);}
       a.kept+=1;t.watch.insert(leaf,(owner,tick));
       true
    })
}
pub(crate) fn r177_real_vent(u:&Universe,i:usize,j:usize,w:u8,e:u8){
 CROWNS.with(|t|{
    let mut t=t.borrow_mut();let Some(t)=t.as_mut()else{return;};
    let Some((owner,before))=t.watch.get(&i).copied()else{return;};
    let tick=u.simulation_ticks;
    if tick<=before{return;}
    t.watch.remove(&i);
    if tick-before>DAY||u.life_trial.as_ref().unwrap().positions[i]!=Some(owner){return;}
    assert_ne!(i,j);
    assert_eq!((u.cells[j].species,u.cells[j].rb,u.temperatures[j]),
        (Species::Steam,crate::climate::HUMID_VAPOR,u.temperatures[i]));
    let a=t.owners.get_mut(&owner).unwrap();a.later_vents+=1;
    if a.first_later_vent.is_none(){a.first_later_vent=Some(json!([before,tick,i,j,w,e]));}
 });
}
#[test]
#[ignore]
fn r177_real_last_crown_pore_guard(){
 use Species::*;
 let mut result=Vec::new();
 for mode in ["exact","near-elsewhere","axial-elsewhere","foreign","shade","weak","no-neighbor"]{
    let mut counts=[0u32;3];
    let mut later=None;let mut representative=None;
    for rng in 100..140{
       let mut outcomes=Vec::new();
       let mut stock_kind=Empty;let mut saved_possible=false;
       for change in [false,true]{
          let mut s=Scenario::new(7,11);let (x,y)=(2,5);let i=s.idx(x,y);let dst=i-1;let leaf=s.idx(3,4);
          for xx in 2..=4{for yy in 3..=5{s.set(xx,yy,Wall);}}
          s.set(2,3,Cloud);s.set(3,3,if mode=="shade"{Wall}else{Cloud});
          s.set(2,4,Empty);
          s.set_with(x,y,Plant,100,botany::pack(4,3));s.set_with(2,6,Soil,4,3);
          s.set_with(3,6,Soil,4,3);
          if mode=="near-elsewhere"{s.set(4,4,Empty);}
          if mode=="axial-elsewhere"{s.set_with(3,3,Plant,0,0);}
          if mode=="foreign"{s.set_with(3,4,Plant,63,botany::pack(2,1));}
          s.u.temperatures.fill(18);s.u.seed_initial_simulation(rng);
          Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
          let live=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
          let born=s.u.birth[i];
          for (xx,yy,energy) in [(3,5,58),(3,4,if mode=="weak"{2}else{64})]{
              if yy==4&&matches!(mode,"foreign"|"no-neighbor"){continue;}
              s.set_with(xx,yy,Plant,energy,botany::pack(2,1));let k=s.idx(xx,yy);
              s.u.life_trial.as_mut().unwrap().attach(live,k,Plant);s.u.birth[k]=born;
          }
          s.u.temperatures.fill(18);
          let tick=2*DAY+8;
          s.u.restore_simulation_ticks(tick);s.u.marks.clear();
          let amounts=|u:&Universe|u.ecology_stats()[25..=26].to_vec();
          let budget=amounts(&s.u);
          botany::transport(&mut s.u);
          assert_eq!(amounts(&s.u),budget);
          let before_state=full_field_state(&s.u);
          let pre=last_own_crown_leaf(&s.u,i,dst,live).is_some();
          assert_eq!(pre,mode=="exact", "scope fixture {mode}");
          start_tape(change);
          let light=crate::climate::light_at(&s.u,x,y);
          assert!(light>=botany::LIGHT_MIN);
          botany::step_cell(&mut s.u,x,y,light);
          assert_eq!(amounts(&s.u),budget);
          let turf=s.u.cells[dst].species;
          if !change{stock_kind=turf;saved_possible=pre;}
          let want=change&&mode=="exact"&&stock_kind==Plant;
          if want{
             assert_eq!(turf,Empty);assert!(actual_can_vent_through(&s.u,leaf,None));
          }else if !change&&mode=="exact"&&turf==Plant{
             assert!(!actual_can_vent_through(&s.u,leaf,None));
          }
          let u=&s.u;let state=full_field_state(u);let rs=u.simulation_random_state();let body=u.cells[i];
          s.u.life_trial.as_ref().unwrap().audit(&s.u);
          if want&&later.is_none(){
              let later_tick=(tick+8..tick+DAY).step_by(8)
                 .find(|&tt|botany::transpiration_window(leaf,(tt/8) as usize)
                      &&crate::climate::daylight(tt)>=60).unwrap();
              s.u.restore_simulation_ticks(later_tick);s.u.marks.clear();
              let lt=crate::climate::light_at(&s.u,3,4);assert!(lt>=botany::LIGHT_MIN);
              botany::step_cell(&mut s.u,3,4,lt);
              assert_eq!(s.u.cells[dst].species,Steam);
              assert_eq!(amounts(&s.u),budget);
          }
          let t=end_tape();
          let kept=t.owners.values().map(|o|o.kept).sum::<u32>();
          assert_eq!(kept,u32::from(want));
          if want{
              assert!(saved_possible);
              if let Some(v)=t.owners.get(&live).unwrap().first_later_vent.clone(){later=Some(v);}
          }
          outcomes.push((before_state,state,rs,body,kept,turf));
       }
       let (a,b)=(&outcomes[0],&outcomes[1]);
       assert!(a.0==b.0&&a.2==b.2);
       if mode=="exact"&&a.5==Plant{
          assert_ne!(&a.1,&b.1);assert_eq!(b.4,1);
          assert_eq!((b.3.ra-a.3.ra,botany::water(b.3.rb)-botany::water(a.3.rb),
                      botany::nutrient(b.3.rb)-botany::nutrient(a.3.rb)),(30,1,1));
          counts[0]+=1;if representative.is_none(){representative=Some(json!([rng,a.3,b.3,a.2]));}
       }else{
          assert_eq!((&a.1,a.4,a.5),(&b.1,b.4,b.5));
          if a.5==Plant{counts[1]+=1;}if a.5==Seed{counts[2]+=1;}
       }
    }
    result.push(json!({"case":mode,"realPreventedClones":counts[0],"realClones":counts[1],"realSeedParity":counts[2],
                       "paidLaterVent":later.is_some(),"laterVentReceipt":later,"representative":representative}));
 }
 fs::write(env::var("R177_RESULT").unwrap(),serde_json::to_vec(&json!({"guard":result,"fieldOnly":true})).unwrap()).unwrap();
}
