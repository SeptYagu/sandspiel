
#[derive(Default)]
struct PoreOwner {
    possible:u32,paid:u32,days:BTreeSet<u32>,first:Option<Value>,first_paid:Option<Value>,
}
struct PoreReceipt{
    source:usize,old_vapor:usize,dest:usize,owner:usize,tick:u32,old_air:Cell,old_heat:i16,w:u8,e:u8,
}
struct PoreTape{change:bool,owners:BTreeMap<usize,PoreOwner>,pending:Option<PoreReceipt>}
thread_local!{static PORE:RefCell<Option<PoreTape>>=const{RefCell::new(None)};}
fn start_tape(change:bool){PORE.with(|t|{assert!(t.borrow().is_none());*t.borrow_mut()=Some(PoreTape{change,owners:BTreeMap::new(),pending:None});});}
fn end_tape()->PoreTape{PORE.with(|t|t.borrow_mut().take().unwrap())}
fn outlet_past_one_real_vapor(u:&Universe,i:usize,y:usize)->Option<(usize,usize)>{
    use Species::*;
    let mut porous=false;
    for j in (i-y..i).rev(){
        let c=u.cells[j];
        if crate::porosity::porous(c.species){porous=true;continue;}
        if porous&&j>i-y&&c.species==Steam&&c.rb==crate::climate::HUMID_VAPOR
           &&(1..=botany::TEMP_MAX).contains(&u.temperatures[j])&&u.cells[j-1].species==Empty {
            return Some((j,j-1));
        }
        return None;
    }
    None
}
pub(crate) fn r176_choose(u:&Universe,i:usize,y:usize,_temp:i16,w:u8,e:u8)->Option<usize>{
    PORE.with(|trace|{
       let mut trace=trace.borrow_mut();let t=trace.as_mut()?;
       let (old_vapor,dest)=outlet_past_one_real_vapor(u,i,y)?;
       assert!(t.pending.is_none()&&w>=2&&e<=76&&u.cells[i].species==Species::Plant);
       assert!(crate::climate::outlet(u,i,y).is_none());
       let owner=u.life_trial.as_ref().unwrap().positions[i].expect("actual distinct living root owner");
       let tick=u.simulation_ticks;
       let a=t.owners.entry(owner).or_default();a.possible+=1;a.days.insert(tick/DAY);
       if a.first.is_none(){
           a.first=Some(json!([tick,i,old_vapor,dest,w,e,u.cells[old_vapor].ra,u.temperatures[old_vapor]]));
       }
       if !t.change{return None;}
       t.pending=Some(PoreReceipt{source:i,old_vapor,dest,owner,tick,old_air:u.cells[old_vapor],
                 old_heat:u.temperatures[old_vapor],w,e});
       Some(dest)
    })
}
pub(crate) fn r176_paid(u:&Universe,i:usize,j:usize,w:u8,e:u8){
    PORE.with(|trace|{
       let mut m=trace.borrow_mut();let t=m.as_mut().unwrap();
       let p=t.pending.take().unwrap();
       assert_eq!((p.source,p.dest,p.tick),(i,j,u.simulation_ticks));
       assert_eq!(u.cells[p.old_vapor],p.old_air);assert_eq!(u.temperatures[p.old_vapor],p.old_heat);
       assert_eq!((w+1,e),(p.w,(p.e+24).min(100)));
       assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb,u.temperatures[j]),
           (Species::Steam,110,crate::climate::HUMID_VAPOR,u.temperatures[i]));
       let q=t.owners.get_mut(&p.owner).unwrap();q.paid+=1;
       if q.first_paid.is_none(){
           q.first_paid=Some(json!([p.tick,i,p.old_vapor,j,p.w,w,p.e,e,u.temperatures[p.old_vapor],u.temperatures[j]]));
       }
    });
}
#[test]
#[ignore]
fn r176_real_humid_pore_guard(){
    use Species::*;
    let mut all=Vec::new();
    for mode in ["exact-pore","solid-cap","no-upper-cell","original-local","ordinary-cloud","hot-steam",
                  "unmarked-steam","last-unit","no-porous-layer","world-edge"]{
        let mut pair=Vec::new();
        for change in [false,true]{
           let mut s=Scenario::new(5,11);let (x,y)=(2,if mode=="world-edge"{2}else{6});
           let i=s.idx(x,y);let gas=i-2;let new=(y>=3).then(||i-3);
           s.u.temperatures.fill(18);s.u.seed_initial_simulation(293653254);
           for xx in x-1..=x+1{for yy in y-1..=y+1{s.set(xx,yy,Wall);}}
           s.set_with(x,y,Plant,40,botany::pack(if mode=="last-unit"{1}else{2},0));
           s.set_with(x,y+1,Soil,4,1);s.set_with(x,y-1,Plant,40,botany::pack(1,0));
           let vap=if mode=="no-porous-layer"{gas+1}else{gas};
           let sy=vap%11;let hy=sy.saturating_sub(1);
           s.set_with(x,sy,if mode=="ordinary-cloud"{Cloud}else{Steam},110,
               if mode=="unmarked-steam"{0}else{crate::climate::HUMID_VAPOR});
           match mode{
             "solid-cap"=>s.set(x,hy,Wall),
             "no-upper-cell"=>s.set_with(x,hy,Steam,110,crate::climate::HUMID_VAPOR),
             "original-local"=>s.set(x-1,y,Empty),
             "hot-steam"=>{},
             _=>{}
           }
           s.u.temperatures.fill(18);if mode=="hot-steam"{s.u.temperatures[vap]=60;}
           Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
           let before=s.u.cells[vap];let temp=s.u.temperatures[vap];
           let take=|u:&Universe|u.ecology_stats()[25..=26].to_vec();
           let budget=take(&s.u);
           let tick=(2*DAY..3*DAY).step_by(8).find(|&t|botany::transpiration_window(i,(t/8) as usize)).unwrap();
           s.u.restore_simulation_ticks(tick);s.u.marks.clear();
           start_tape(change);
           botany::step_cell(&mut s.u,x,y,100);
           let t=end_tape();assert!(t.pending.is_none());
           let u=&s.u;u.life_trial.as_ref().unwrap().audit(u);
           assert_eq!(take(u),budget);
           assert_eq!((u.cells[vap],u.temperatures[vap]),(before,temp));
           let paid=t.owners.values().map(|o|o.paid).sum::<u32>();
           assert_eq!(paid,u32::from(change&&mode=="exact-pore"));
           if let Some(new)=new{assert_eq!(u.cells[new].species==Steam,mode=="no-upper-cell"||paid>0);}
           let f=u.cells[i];
           pair.push(json!({"change":change,"physical":full_field_state(u),"foliage":[botany::water(f.rb),f.ra],
                "budget":budget,"paid":paid,"existingVapor":[vap,u.cells[vap].ra as usize,u.cells[vap].rb as usize],
                "evidence":t.owners.values().map(|o|[o.first.clone(),o.first_paid.clone()]).collect::<Vec<_>>()}));
        }
        assert_eq!(pair[0]["budget"],pair[1]["budget"]);
        assert_eq!(pair[0]["physical"]!=pair[1]["physical"],mode=="exact-pore");
        all.push(json!({"fixture":mode,"pair":pair}));
    }
    fs::write(env::var("R176_RESULT").unwrap(),serde_json::to_vec(&json!({"guard":all,"fieldOnly":true})).unwrap()).unwrap();
}
