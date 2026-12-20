//! Test-only the same real litter fall, native plant owner and outcome receipts.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,species,Cell,SandApi,Species,Universe};
use self::Species::{Empty,Fungus,Organic,Plant,Seed,Soil,Stone,Fire};
use serde::Serialize;
use std::cell::RefCell;
#[derive(Default)]
struct Observe {enabled:bool,events:Vec<Proof>}
thread_local! { static STATE:RefCell<Observe>=RefCell::new(Observe::default()); }
#[derive(Serialize)]
pub(crate) struct Proof{
    owner:Option<usize>,parent:Option<usize>,owner_birth:Option<u32>,tick:u32,
    from:usize,dest:usize,bed_to:usize,stamp:u16,
    shoot_e:u8,shoot_pack:u8,shoot_temp:i16,bed_pack:u8,bed_decay:u8,
    #[serde(skip)] records:usize,
}
pub(crate) fn configure(enabled:bool){STATE.with(|a|*a.borrow_mut()=Observe{enabled,..Observe::default()});}
pub(crate) fn enabled()->bool {STATE.with(|a|a.borrow().enabled)}
pub(crate) fn before(u:&Universe,x:i32,y:i32,shoot:Cell,bed:Cell)->Proof{
    let from=u.get_index(x,y-1);let dest=u.get_index(x,y);let bed_to=u.get_index(x,y+1);
    assert_eq!((u.cells[from].species,u.cells[dest].species,u.cells[bed_to].species),(Plant,Empty,Organic));
    assert_eq!((u.cells[bed_to].ra,u.cells[bed_to].rb),(bed.ra,bed.rb));
    assert_eq!((u.cells[from].ra,u.cells[from].rb),(shoot.ra,shoot.rb));
    let t=u.life_trial.as_ref();
    let owner=t.and_then(|q|q.positions[from]);
    let parent=owner.and_then(|i|t.unwrap().records[i].parent);
    let owner_birth=owner.map(|i|t.unwrap().records[i].birth);
    Proof{owner,parent,owner_birth,tick:u.simulation_ticks,from,dest,bed_to,
          stamp:u.birth[from],shoot_e:shoot.ra,shoot_pack:shoot.rb,
          shoot_temp:u.temperatures[from],bed_pack:bed.ra,bed_decay:bed.rb,records:t.map_or(0,|q|q.records.len())}
}
pub(crate) fn after(u:&Universe,p:Proof){
    assert_eq!((u.cells[p.from].species,u.cells[p.dest].species,u.cells[p.bed_to].species),(Empty,Plant,Organic));
    assert_eq!((u.cells[p.dest].ra,u.cells[p.dest].rb,u.temperatures[p.dest],u.birth[p.dest]),
        (p.shoot_e,p.shoot_pack,p.shoot_temp,p.stamp));
    assert_eq!((u.cells[p.bed_to].ra,u.cells[p.bed_to].rb),(p.bed_pack,p.bed_decay));
    if let Some(t)=&u.life_trial{
        assert_eq!((t.records.len(),t.positions[p.from],t.positions[p.dest]),(p.records,None,p.owner));
        if let Some(k)=p.owner{
            assert!(t.records[k].living());
            assert_eq!((t.records[k].parent,Some(t.records[k].birth)),(p.parent,p.owner_birth));
        }
    }
    STATE.with(|a|{let mut s=a.borrow_mut();assert!(s.enabled);s.events.push(p);});
}
pub(super) fn print_receipt(_u:&Universe){
    STATE.with(|r|{
        let s=r.borrow();
        println!("GFC_MOVES {}",s.events.len());
        for e in &s.events{println!("GFC_MOVE {}",serde_json::to_string(e).unwrap());}
    });
}
#[test]
fn grass_organic_carry_0752_micro(){
    let snapshot=|u:&Universe| {
        let cells:Vec<_>=u.cells.iter().map(|c|(c.species,c.ra,c.rb,c.clock)).collect();
        (cells,u.temperatures.clone(),u.birth.clone(),u.shared_bed_checkpoint(),u.simulation_random_state())
    };
    fn run(case:usize,enabled:bool)->Scenario{
        let mut s=Scenario::new(9,10);
        s.set_with(4,3,Plant,61,botany::pack(2,3));s.set_with(4,4,Organic,botany::pack(3,2),17);
        s.set_with(4,6,Soil,4,4);
        s.u.temperatures.fill(18);
        if case==1{s.set(4,5,Stone);} // no normal fall
        if case==2{s.set(3,3,Plant);} // separate or connected owner, never detach
        if case==3{s.set(5,3,Soil);} // still has an authentic lateral root
        if case==4{s.set(4,2,Plant);} // carry no canopy
        if case==5{s.set_with(4,3,Plant,61,botany::pack(0,3));}
        if case==6{s.u.simulation_ticks=lifecycle::TICKS_PER_PHASE;}
        if case==8{s.set(5,4,Fire);}
        if case==9{s.set(4,2,Seed);} // live bank claim: attempt must not orphan it
        if case==10{s.set(4,5,Fungus);} // real stock swap, not Empty and never altered
        if case==11{s.set_with(4,4,Organic,botany::pack(0,2),17);}
        Trial::start(&mut s.u,false);
        let (root,bed,slot)=(s.idx(4,3),s.idx(4,4),s.idx(4,2));
        s.u.birth[root]=lifecycle::stamp(0);
        s.u.temperatures[root]=23;
        if case==7{s.u.temperatures[root]=1;}
        if case==9{assert!(super::super::shared_bed::try_park(&mut s.u,slot));}
        let orig=s.u.life_trial.as_ref().unwrap().positions[root];
        let before=s.u.ecology_stats();let rng=s.u.simulation_random_state();
        configure(enabled);
        let c=s.u.cells[bed];
        species::update_organic(c,SandApi{x:4,y:4,universe:&mut s.u});
        let ex=usize::from(case==0&&enabled);
        STATE.with(|o|assert_eq!(o.borrow().events.len(),ex));
        assert_eq!(s.u.simulation_random_state(),rng);
        let after=s.u.ecology_stats();assert_eq!(&before[25..=26],&after[25..=26]);
        if ex==1 {
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!((t.positions[root],t.positions[bed]),(None,orig));
            assert_eq!((s.u.cells[bed].species,s.u.cells[bed+1].species),(Plant,Organic));
            assert!(s.u.marks.skip(bed,s.u.cells[bed].clock,s.u.generation));
            assert!(s.u.marks.skip(bed+1,s.u.cells[bed+1].clock,s.u.generation));
            botany::transport(&mut s.u);
            assert!(s.u.rooted_plants[bed]&&s.u.life_trial.as_ref().unwrap().records[orig.unwrap()].living());
        }
        s
    }
    let positive=run(0,true);
    let mut control=run(0,false);
    let old=control.u.life_trial.as_ref().unwrap().positions[control.idx(4,3)].unwrap();
    botany::transport(&mut control.u);
    assert_eq!(control.u.life_trial.as_ref().unwrap().records[old].finish.map(|v|v.1),Some(lifecycle::Outcome::Detached));
    assert_ne!(snapshot(&positive.u),snapshot(&control.u));
    for case in 1..=11{
        let a=run(case,false);let b=run(case,true);
        assert_eq!(snapshot(&a.u),snapshot(&b.u),"guard {case} changed original particle motion");
    }
}
