//! Test-only proof of a separate carbon propagule becoming one fully funded seed.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,climate,fauna,lifecycle,sprout,Cell,SandApi,Species,Universe,EMPTY_CELL};
use self::Species::{Empty,Fire,Fungus,Mite,Plant,Propagule,Seed,Soil,Wall};
use std::{cell::RefCell,collections::BTreeMap};

const ENERGY:u8=6;
#[derive(Clone)]
pub(crate) struct Ticket { source:usize, target:usize, parent:usize, tick:u32, heat:i16, primary:Cell, unused:u8 }
#[derive(serde::Serialize)]
struct Release { id:usize,parent:usize,primary:usize,origin:usize,position:usize,at:u32,unused:u8,kind:u8,paid:Option<Debit> }
#[derive(serde::Serialize)]
struct Debit { at:u32,seed_at:usize,donor_at:usize,n_before:u8,n_after:u8,w_before:u8,w_after:u8,stamp:u16,mother_alive_before:bool }
#[derive(Default)]
struct Queue{ active:bool,tickets:Vec<(Ticket,usize)>,births:Vec<usize>,releases:BTreeMap<usize,Release>,
    meals:[u64;6],offers:usize,failed_commit:usize }
pub(super) fn released()->usize{QUEUE.with(|q|q.borrow().births.len())}
pub(super) fn meal_types()->[u64;6]{QUEUE.with(|q|q.borrow().meals)}
pub(crate) fn bite(s:Species){
    let i=match s{Plant=>0,Seed=>1,Fungus=>2,Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    QUEUE.with(|q|q.borrow_mut().meals[i]+=1);
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    QUEUE.with(|q|{
        let q=q.borrow();
        assert!(q.tickets.is_empty());
        assert_eq!(q.releases.len(),q.births.len());
        assert_eq!(q.offers,q.failed_commit+q.births.len());
        for (&id,r) in &q.releases{
            let r0=&t.records[id];assert_eq!((r0.parent,r0.birth),(Some(r.parent),r.at));
            assert_eq!(r0.species,if r.paid.is_some(){Seed}else{Propagule});
            let pr=&t.records[r.primary];assert_eq!((pr.species,pr.parent,pr.birth),(Seed,Some(r.parent),r.at));
            println!("PROP_SCREEN_ROW {}",serde_json::json!({
                "row":r,"current_live":r0.living(),"end":r0.finish,"mother_end":t.records[r.parent].finish,
                "actual_parents_own_lower_stem":r.kind==1,
            }));
        }
        println!("PROP_SCREEN_COUNTS {}",serde_json::json!({
            "on":q.active,"offers":q.offers,"failed_commit":q.failed_commit,"released":q.births.len(),
            "paid":q.releases.values().filter(|r|r.paid.is_some()).count()
        }));
    });
}
thread_local!{static QUEUE:RefCell<Queue>=RefCell::new(Queue::default());}
pub(super) fn configure(active:bool){QUEUE.with(|q|*q.borrow_mut()=Queue{active,..Queue::default()});}
fn owner(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
fn available(u:&Universe,i:usize,h:usize)->bool{
    i%h+1<h && u.cells[i].species==Empty && u.cells[i+1].species==Empty &&
        !u.shared_bed.experimental_claim(i)&&!u.shared_bed.experimental_claim(i+1)
}
pub(crate) fn offer(u:&Universe,i:usize,e:u8,w:u8,n:u8)->Option<Ticket>{
    if !QUEUE.with(|q|q.borrow().active)||e.saturating_sub(30)<ENERGY{return None;}
    let (h,width)=(u.height as usize,u.width as usize);let x=i/h;
    if i%h+1>=h || u.cells[i+1].species!=Plant || u.birth[i]!=u.birth[i+1] ||
        u.shared_bed.experimental_claim(i) {return None;}
    let from=x.checked_sub(1).map(|_|i-h);
    let to=(x+1<width).then(||i+h);
    let sides=if (x+(u.simulation_ticks/8) as usize)%2==0{[from,to]}else{[to,from]};
    let target=sides.iter().copied().flatten().find(|&dst|available(u,dst,h))?;
    Some(Ticket{source:i,target,parent:owner(u,i)?,tick:u.simulation_ticks,heat:u.temperatures[i],
        primary:Cell{species:Seed,ra:e.min(30),rb:botany::pack(w,n),clock:u.generation.wrapping_add(1)},
        unused:e-e.min(30)})
}
pub(crate) fn acknowledge(u:&Universe,p:Option<Ticket>){
    let Some(p)=p else{return;};
    let who=owner(u,p.source).unwrap();let t=u.life_trial.as_ref().unwrap();
    assert_eq!((u.cells[p.source],t.records[who].parent),(p.primary,Some(p.parent)));
    QUEUE.with(|q|{let mut q=q.borrow_mut();q.offers+=1;q.tickets.push((p,who));});
}
pub(crate) fn finish_scan(u:&mut Universe){
    let batch=QUEUE.with(|q|std::mem::take(&mut q.borrow_mut().tickets));
    let h=u.height as usize;
    for (p,primary) in batch {
        let i=p.source;let j=p.target;
        assert_eq!(p.tick,u.simulation_ticks);
        if u.cells[i]!=p.primary || u.temperatures[i]!=p.heat || owner(u,i)!=Some(primary)
            || u.birth[i]!=lifecycle::stamp(p.tick) || u.cells[i+1].species!=Plant
            || u.shared_bed.experimental_claim(i) || !available(u,j,h) {
            QUEUE.with(|q|q.borrow_mut().failed_commit+=1);
            continue;
        }
        assert!(p.unused>=ENERGY);assert!(owner(u,j).is_none());
        let own=u.life_trial.as_ref().unwrap().positions[i+1]==Some(p.parent);
        let t=u.life_trial.as_mut().unwrap();
        t.register(j,Propagule,p.tick,Some(p.parent));
        let id=t.positions[j].unwrap();assert_ne!(id,primary);
        QUEUE.with(|q|{
            let mut q=q.borrow_mut();
            q.births.push(id);
            assert!(q.releases.insert(id,Release{id,parent:p.parent,primary,origin:i,
                position:j,at:p.tick,unused:p.unused,kind:u8::from(own),paid:None}).is_none());
        });
        u.cells[j]=Cell{species:Propagule,ra:ENERGY,rb:0,clock:u.generation.wrapping_add(1)};
        lifecycle::born(u,j);
        u.temperatures[j]=p.heat;u.marks.write(j);
    }
}
pub(crate) fn fall(c:Cell,mut api:SandApi){
    if api.get(0,1).species==Empty {api.move_to(0,1,c,false);}
}
fn erase(u:&mut Universe,i:usize,cause:Outcome){
    super::lost(u,i,cause);
    u.cells[i]=EMPTY_CELL;lifecycle::clear(u,i);
    u.temperatures[i]=super::super::thermal::AMBIENT;
}
pub(crate) fn bed(u:&mut Universe,x:usize,y:usize){
    let h=u.height as usize;let i=x*h+y;let c=u.cells[i];
    if u.marks.skip(i,c.clock,u.generation){return;}
    assert_eq!((c.species,c.ra,c.rb),(Propagule,ENERGY,0));
    let t=u.temperatures[i];
    let adjacent_hazard=(y>0&&matches!(u.cells[i-1].species,Fire|Species::Lava))||
      (y+1<h&&matches!(u.cells[i+1].species,Fire|Species::Lava))||
      (x>0&&matches!(u.cells[i-h].species,Fire|Species::Lava))||
      (x+1<u.width as usize&&matches!(u.cells[i+h].species,Fire|Species::Lava));
    if t< -12 || t>55 || adjacent_hazard{
        erase(u,i,if adjacent_hazard{Outcome::Hazard}else{Outcome::Temperature});
        return;
    }
    if matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Expired){erase(u,i,Outcome::Expired);return;}
    if !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t) || y+1>=h ||
      sprout::cover_blocker(u,i,y)!=0 || u.shared_bed.experimental_claim(i) ||
      u.shared_bed.experimental_claim(i+1){return;}
    let j=i+1;let soil=u.cells[j];
    if soil.species!=Soil||soil.ra<2||soil.rb==0||u.temperatures[j]<=0{return;}
    u.cells[j].ra-=1;
    // The ontology changes once; the physical life and birth time do not.
    if let Some(t)=&mut u.life_trial {
        let who=t.positions[i].unwrap();
        assert_eq!(t.records[who].species,Propagule);
        let mother_alive_before=t.records[t.records[who].parent.unwrap()].living();
        t.records[who].species=Seed;
        QUEUE.with(|q|{
            if let Some(r)=q.borrow_mut().releases.get_mut(&who){
                // Guard exercises in-memory resume of the same ID on the same test thread;
                // world lanes are not checkpointed and see exactly one physical debit per ID.
                if r.paid.is_none(){r.paid=Some(Debit{at:u.simulation_ticks,seed_at:i,donor_at:j,
                    n_before:soil.ra,n_after:u.cells[j].ra,w_before:soil.rb,w_after:u.cells[j].rb,stamp:u.birth[i],mother_alive_before});}
                else {assert_eq!(r.paid.as_ref().unwrap().at,u.simulation_ticks);}
            }
        });
    }
    u.cells[i].species=Seed;u.cells[i].clock=u.generation.wrapping_add(1);
    u.marks.write(i);
}

#[derive(serde::Serialize,serde::Deserialize)]
struct NativeReceipt{
    cells:Vec<Cell>,birth:Vec<u16>,heat:Vec<i16>,ticks:u32,rng:Vec<u32>,weather:Vec<i32>,trial:Trial
}
fn checkpoint(s:&Scenario)->NativeReceipt {
    let u=&s.u;
    NativeReceipt{cells:u.cells.clone(),birth:u.birth.clone(),heat:u.temperatures.clone(),
        ticks:u.simulation_ticks,rng:u.simulation_random_state(),weather:u.weather_checkpoint(),
        trial:u.life_trial.as_ref().unwrap().clone()}
}
fn resume(bytes:&[u8])->Scenario{
    let q:NativeReceipt=serde_json::from_slice(bytes).unwrap();
    let mut s=Scenario::new(9,9);
    s.u.restore_simulation_ticks(q.ticks);
    s.u.restore_simulation_random_state(q.rng[0],q.rng[1],q.rng[2] as u8);
    assert!(s.u.restore_weather_checkpoint(q.weather));
    s.u.cells=q.cells;s.u.temperatures=q.heat;s.u.birth=q.birth;s.u.life_trial=Some(q.trial);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    s
}
fn pair(dir:i32,blocked:bool)->Scenario{
    let mut s=Scenario::new(9,9);
    s.u.seed_initial_simulation(5137);
    s.set_with(4,2,Plant,90,botany::pack(2,0));
    s.set_with(4,4,Soil,5,3);
    s.set((4-dir) as usize,2,Wall);
    if blocked{s.set((4+dir) as usize,3,Fungus);}
    for y in [2,3,4] {let k=s.idx(4,y);s.u.temperatures[k]=20;}
    Trial::start(&mut s.u,false);
    let i=s.idx(4,2);let j=s.idx(4,3);
    lifecycle::born(&mut s.u,i);super::grow(&mut s.u,i,j,Plant,false);
    s.set_with(4,3,Plant,50,botany::pack(1,0));
    s.u.birth[j]=s.u.birth[i];s.u.temperatures[j]=20;
    let start=4*super::DAY_TICKS;
    let tick=(start..start+super::DAY_TICKS).step_by(8)
      .find(|q|(q/8+52)%192==0 && climate::daylight(*q)>=75).unwrap();
    s.u.restore_simulation_ticks(tick);
    s
}
fn clear_pass(u:&mut Universe){
    u.marks.clear();u.generation=u.generation.wrapping_add(2);
}
fn budget(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
#[test]
fn grass_propagule_2211_guard(){
    let mut viable=0;
    for dir in [-1,1]{for blocked in [false,true]{
        let mut a=pair(dir,blocked);let mut b=pair(dir,blocked);
        let i=a.idx(4,2);let x=(4+dir) as usize;let j=a.idx(x,2);
        let before=budget(&a.u);
        let mother=owner(&a.u,i).unwrap();
        configure(false);climate::step(&mut a.u);
        configure(true);climate::step(&mut b.u);
        assert_eq!(a.u.cells[i].species,Seed);
        assert_eq!((a.u.cells[i],a.u.birth[i],a.u.temperatures[i]),(b.u.cells[i],b.u.birth[i],b.u.temperatures[i]));
        assert_eq!((a.u.cells[i+1],a.u.birth[i+1],owner(&a.u,i+1)),(b.u.cells[i+1],b.u.birth[i+1],owner(&b.u,i+1)));
        assert_eq!(owner(&b.u,i+1),Some(mother));
        assert_eq!(budget(&a.u),before);assert_eq!(budget(&b.u),before);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        if blocked{
            assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.life_trial,b.u.life_trial);
            continue;
        }
        let ticket=QUEUE.with(|q|{let q=q.borrow();assert_eq!(q.births.len(),1);assert!(q.tickets.is_empty());q.births[0]});
        assert_eq!(owner(&b.u,j),Some(ticket));assert_ne!(owner(&b.u,i),Some(ticket));
        assert_eq!(b.u.life_trial.as_ref().unwrap().records[ticket].parent,Some(mother));
        assert_eq!(b.u.life_trial.as_ref().unwrap().records[ticket].species,Propagule);
        assert_eq!((b.u.cells[j].species,b.u.cells[j].ra,b.u.cells[j].rb),(Propagule,ENERGY,0));
        for k in 0..a.u.cells.len(){if k!=j{assert_eq!(a.u.cells[k],b.u.cells[k]);}}
        let stamp=b.u.birth[j];let heat=b.u.temperatures[j];let c=b.u.cells[j];
        clear_pass(&mut b.u);
        c.species.update(c,SandApi{universe:&mut b.u,x:x as i32,y:2});
        let at=j+1;
        assert_eq!((b.u.cells[j].species,b.u.cells[at].species),(Empty,Propagule));
        assert_eq!((b.u.birth[at],b.u.temperatures[at],owner(&b.u,at)),(stamp,heat,Some(ticket)));
        b.set_with(x,4,Soil,1,3);b.u.temperatures[at+1]=20;
        clear_pass(&mut b.u);bed(&mut b.u,x,3);
        assert_eq!((b.u.cells[at].species,b.u.cells[at+1].ra),(Propagule,1));
        b.u.cells[at+1].ra=4;b.u.cells[at+1].rb=0;
        clear_pass(&mut b.u);bed(&mut b.u,x,3);
        assert_eq!(b.u.cells[at].species,Propagule);
        b.u.cells[at+1].rb=3;b.u.temperatures[at+1]=-1;
        clear_pass(&mut b.u);bed(&mut b.u,x,3);
        assert_eq!(b.u.cells[at].species,Propagule);
        b.u.temperatures[at+1]=20;
        let copy=serde_json::to_vec(&checkpoint(&b)).unwrap();
        let mut saved=resume(&copy);let ledger=budget(&b.u);
        for s in [&mut b,&mut saved]{
            clear_pass(&mut s.u);let rng=s.u.simulation_random_state();bed(&mut s.u,x,3);
            assert_eq!(s.u.simulation_random_state(),rng);
            assert_eq!((s.u.cells[at].species,s.u.cells[at+1].ra,s.u.cells[at+1].rb),(Seed,3,3));
            assert_eq!((owner(&s.u,at),s.u.birth[at]),(Some(ticket),stamp));
            assert_eq!(budget(&s.u),ledger);
            for _ in 0..64 {
                clear_pass(&mut s.u);
                s.u.simulation_ticks+=8;
                botany::step_cell(&mut s.u,x,3,100);
                if s.u.cells[at].species==Plant{break;}
            }
            let t=s.u.life_trial.as_ref().unwrap();
            let child=owner(&s.u,at).unwrap();
            assert_eq!(s.u.cells[at].species,Plant);
            assert!(child!=ticket&&t.records[child].parent==Some(ticket)&&
                t.records[ticket].finish.map(|p|p.1)==Some(Outcome::Germinated));
            assert_eq!(budget(&s.u),ledger);t.audit(&s.u);
        }
        assert_eq!(b.u.cells,saved.u.cells);assert_eq!(b.u.birth,saved.u.birth);
        assert_eq!(b.u.simulation_random_state(),saved.u.simulation_random_state());
        viable+=1;
    }}
    // Occupancy can change between selecting and final commit.
    let mut q=pair(1,false);configure(true);
    botany::step_cell(&mut q.u,4,2,100);
    assert_eq!(QUEUE.with(|v|v.borrow().tickets.len()),1);
    let occupied=q.idx(5,2);q.set(5,2,Wall);
    let before=budget(&q.u);
    finish_scan(&mut q.u);
    assert_eq!(q.u.cells[occupied].species,Wall);
    assert_eq!(QUEUE.with(|v|v.borrow().births.len()),0);
    assert_eq!(budget(&q.u),before);
    q.u.life_trial.as_ref().unwrap().audit(&q.u);
    // Closed disappearance with no particle or structural mineral minted.
    for mode in ["cold","fire","age"]{
        let mut p=pair(1,false);configure(true);climate::step(&mut p.u);
        let j=p.idx(5,2);let who=owner(&p.u,j).unwrap();
        let expected=if mode=="cold"{p.u.temperatures[j]=-13;Outcome::Temperature}
          else if mode=="fire"{p.set(5,1,Fire);Outcome::Hazard}
          else {p.u.simulation_ticks+=120*super::DAY_TICKS;Outcome::Expired};
        let known=budget(&p.u);
        clear_pass(&mut p.u);bed(&mut p.u,5,2);
        assert_eq!(p.u.cells[j].species,Empty);
        assert_eq!(p.u.life_trial.as_ref().unwrap().records[who].finish.unwrap().1,expected);
        assert_eq!(budget(&p.u),known);
        p.u.life_trial.as_ref().unwrap().audit(&p.u);
    }
    let mut p=pair(1,false);
    let site=p.idx(5,0);
    super::arrive(&mut p.u,site,Mite);p.set_with(5,0,Mite,76,0);lifecycle::born(&mut p.u,site);
    configure(true);climate::step(&mut p.u);
    let ix=p.idx(5,0);let i=p.idx(5,2);let s0=p.idx(5,3);
    let diet=serde_json::to_vec(&checkpoint(&p)).unwrap();
    let mut d=resume(&diet);
    // Put the existing mite into a sealed adjacent pocket without editing diet.
    let mite=d.u.cells[ix];clear_pass(&mut d.u);
    SandApi{universe:&mut d.u,x:5,y:0}.move_to(0,1,mite,false);
    for (x,y) in [(4,0),(5,0),(6,0),(4,1),(6,1),(6,2)]{d.set(x,y,Wall);}
    // The native target finder sees both the ordinary primary AND its
    // remaining mother stem without resolving wall reachability. Exclude
    // both only in this sterile diet negative, not in the paired source.
    for (y,species) in [(2,Seed),(3,Plant)]{
        let other=d.idx(4,y);
        assert_eq!(d.u.cells[other].species,species);
        super::lost(&mut d.u,other,Outcome::Overwritten);
        d.set(4,y,Wall);lifecycle::clear(&mut d.u,other);
    }
    assert!(!d.u.cells.iter().any(|q|matches!(q.species,
        Seed|Plant|Fungus|Species::TreeSeed|Species::TreeLeaf)));
    assert_eq!(d.u.cells[i].species,Propagule);
    let tally=d.u.test_fauna_tally;
    clear_pass(&mut d.u);fauna::step(&mut d.u);
    assert_eq!(d.u.test_fauna_tally,tally);
    assert_eq!(d.u.cells[i].species,Propagule);
    p.set_with(5,3,Soil,4,3);p.u.temperatures[s0]=20;
    clear_pass(&mut p.u);bed(&mut p.u,5,2);
    assert_eq!(p.u.cells[i].species,Seed);
    let before=budget(&p.u);
    fauna::eat(&mut p.u,ix,i);
    assert_eq!(p.u.cells[i].species,Empty);
    assert_eq!(botany::nutrient(p.u.cells[ix].rb),1);
    assert_eq!(budget(&p.u),before);
    println!("PROPAGULE_MICRO {}",serde_json::json!({"actual_ordinary_germination":viable,
        "primary_remains_same":true,"debit_one_structural_mineral":true,"native_replay_same_birth_identity":true,
         "no_food_reward_before_funding":true,"stock_mite_meal_after_funding":true,
        "late_occupancy_guard":true,"zero_mineral_disappearance_modes":3,"not_a_population_result":true}));
}
