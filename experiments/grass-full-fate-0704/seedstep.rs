//! Test-only native proofs that a true existing Seed moved, not germinated.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,species,Cell,SandApi,Species,Universe};
use self::Species::{Empty,Fire,Fungus,Organic,Plant,Seed,Soil,Stone,TreeSeed,Wall,Water};
use serde::Serialize;
use std::cell::RefCell;
#[derive(Default)]
struct Observe {enabled:bool,events:Vec<Proof>}
thread_local! { static STATE:RefCell<Observe>=RefCell::new(Observe::default()); }
#[derive(Serialize)]
pub(crate) struct Proof{
    id:Option<usize>,parent:Option<usize>,emitted:Option<u32>,immigrant:Option<bool>,
    tick:u32,src:usize,dst:usize,below:usize,base:usize,world_h:usize,
    stall:Species,footing:Species,stamp:u16,seed_energy:u8,seed_pack:u8,
    seed_temp:i16,bed_water:u8,bed_mineral:u8,
    #[serde(skip)] bed_before:Option<(Cell,i16)>,
    #[serde(skip)] records:usize,
}
pub(crate) fn configure(enabled:bool){STATE.with(|a|*a.borrow_mut()=Observe{enabled,..Observe::default()});}
pub(crate) fn enabled()->bool {STATE.with(|a|a.borrow().enabled)}
pub(crate) fn before(u:&Universe,src:usize,dst:usize,bed:usize,base:usize)->Proof{
    let s=u.cells[src];let b=u.cells[bed];let h=u.height as usize;
    let stall=u.cells[src+1].species;
    assert_eq!((s.species,u.cells[dst].species,b.species),(Seed,Empty,Soil));
    assert!(matches!(stall,Plant|Seed)&&src.abs_diff(dst)==h&&bed==dst+1&&base==dst+2);
    assert!(matches!(u.cells[base].species,Soil|Stone|Wall)&&b.ra>0&&b.rb>0);
    let t=u.life_trial.as_ref();
    let id=t.and_then(|q|q.positions[src]);
    let parent=id.and_then(|i|t.unwrap().records[i].parent);
    let emitted=id.map(|i|t.unwrap().records[i].birth);
    let immigrant=id.map(|i|t.unwrap().records[i].arrival);
    Proof{id,parent,emitted,immigrant,tick:u.simulation_ticks,src,dst,below:bed,base,world_h:h,
          stall,footing:u.cells[base].species,stamp:u.birth[src],
          seed_energy:s.ra,seed_pack:s.rb,seed_temp:u.temperatures[src],
          bed_water:b.rb,bed_mineral:b.ra,bed_before:Some((b,u.temperatures[bed])),records:t.map_or(0,|q|q.records.len())}
}
pub(crate) fn after(u:&Universe,p:Proof){
    let (a,b)= (u.cells[p.src],u.cells[p.dst]);
    assert_eq!((a.species,b.species),(Empty,Seed));
    assert_eq!((b.ra,b.rb,u.birth[p.dst],u.temperatures[p.dst]),(p.seed_energy,p.seed_pack,p.stamp,p.seed_temp));
    let stock=u.cells[p.below];let (old,temp)=p.bed_before.unwrap();
    assert_eq!((stock.species,stock.ra,stock.rb,stock.clock,u.temperatures[p.below]),(old.species,old.ra,old.rb,old.clock,temp));
    assert_eq!(u.cells[p.base].species,p.footing);
    assert!(u.marks.skip(p.dst,b.clock,u.generation));
    if let Some(t)=&u.life_trial {
        assert_eq!((t.records.len(),t.positions[p.src],t.positions[p.dst]),(p.records,None,p.id));
        if let Some(i)=p.id {
            assert_eq!(t.records[i].species,Seed);
            assert!(t.records[i].living()&&t.records[i].finish.is_none());
        }
    }
    STATE.with(|a|{let mut s=a.borrow_mut();assert!(s.enabled);s.events.push(p);});
}
pub(super) fn print_receipt(_u:&Universe){
    STATE.with(|r|{
        let s=r.borrow();
        println!("GSD_MOVES {}",s.events.len());
        for e in &s.events{println!("GSD_MOVE {}",serde_json::to_string(e).unwrap());}
    });
}
#[test]
fn grass_seed_step_0819_micro(){
    let snapshot=|u:&Universe| {
        let cells:Vec<_>=u.cells.iter().map(|c|(c.species,c.ra,c.rb,c.clock)).collect();
        (cells,u.temperatures.clone(),u.birth.clone(),u.shared_bed_checkpoint(),u.simulation_random_state())
    };
    fn run(case:usize,enabled:bool)->Scenario{
        let mut s=Scenario::new(10,10);
        s.u.test_shared_bed=true;
        s.set_with(4,3,Seed,31,botany::pack(2,3));s.set(4,4,Plant);s.set(4,5,Stone);
        s.set_with(5,4,Soil,4,3);s.set(5,5,Stone);
        s.u.temperatures.fill(18);
        match case{
            0=>(),
            1=>s.set(4,4,Seed),  // real seed stack
            2=>s.set(5,3,Wall),  // not through an occupied cell
            3=>s.set_with(5,4,Soil,4,0), // dry
            4=>s.set_with(5,4,Soil,0,3), // infertile
            5=>s.set(5,5,Empty), // a floating soil grain
            6=>s.set(4,3,TreeSeed),
            7=>s.set_with(4,5,Soil,4,3), // valid original shared bed first
            8=>s.set(4,4,Empty), // normal falling seed first
            9=>{s.set(4,4,Water);s.set(4,2,Water);}, // normal flotation
            10=>s.set(6,3,Fire), // destination hazard
            11=>s.set(5,2,Organic), // existing covered roof, not a safe exposed seed site
            12=>s.set_with(5,4,Soil,4,1), // do not offer last water of soil to normal germination
            13=>s.set(4,4,Fungus), // ordinary fungus swap preserved
            14=>(),
            _=>unreachable!(),
        }
        Trial::start(&mut s.u,false);
        let (src,dst,bed)=(s.idx(4,3),s.idx(5,3),s.idx(5,4));
        s.u.birth[src]=lifecycle::stamp(0);
        s.u.temperatures[src]=23;
        if case==14{s.u.temperatures[bed]=0;}
        let orig=s.u.life_trial.as_ref().unwrap().positions[src];
        let before=s.u.ecology_stats();let rng=s.u.simulation_random_state();
        configure(enabled);
        let c=s.u.cells[src];
        species::update_seed(c,SandApi{x:4,y:3,universe:&mut s.u});
        if case==7 {
            let exact=s.u.shared_bed_checkpoint();
            assert_eq!(exact.len(),3,"ordinary eligible parking must actually win");
            assert_eq!(exact[0],(src+1) as u32);
            assert_eq!(s.u.cells[src].species,Empty);
        }
        let ex=usize::from(case<=1&&enabled);
        STATE.with(|o|assert_eq!(o.borrow().events.len(),ex));
        assert_eq!(s.u.simulation_random_state(),rng);
        let after=s.u.ecology_stats();assert_eq!(&before[25..=26],&after[25..=26]);
        if ex==1 {
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!((t.positions[src],t.positions[dst]),(None,orig));
            assert_eq!((s.u.cells[dst].species,s.u.cells[bed].species),(Seed,Soil));
            assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(4,3));
            assert!(s.u.marks.skip(dst,s.u.cells[dst].clock,s.u.generation));
            // Stock RNG and full material charge apply only in normal botany,
            // not at the one-step relocation. Existing Seed later germinates.
            for _ in 0..80 {
                s.u.simulation_ticks+=8;s.u.marks.clear();
                botany::step_cell(&mut s.u,5,3,0);
                if s.u.cells[dst].species==Plant{break;}
            }
            assert_eq!(s.u.cells[dst].species,Plant);
            assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(3,2));
            assert_eq!(&before[25..=26],&s.u.ecology_stats()[25..=26]);
            let t=s.u.life_trial.as_ref().unwrap();let plant=t.positions[dst].unwrap();
            assert_eq!(t.records[plant].parent,orig);
            assert_eq!(t.records[orig.unwrap()].finish.map(|v|v.1),Some(lifecycle::Outcome::Germinated));
            botany::transport(&mut s.u);
            assert!(s.u.rooted_plants[dst]&&s.u.life_trial.as_ref().unwrap().records[plant].living());
        }
        s
    }
    for case in 0..=14 {
        let a=run(case,false);let b=run(case,true);
        if case>1 {assert_eq!(snapshot(&a.u),snapshot(&b.u),"guard {case} affected stock");}
        else {
            // This control stayed a Seed on the blocked surface; R10's
            // diagonal move would have been illegal into actual Soil.
            assert_eq!(a.u.cells[a.idx(4,3)].species,Seed);
            assert_eq!(a.u.cells[a.idx(5,4)].species,Soil);
            assert_eq!(b.u.cells[b.idx(5,3)].species,Plant);
        }
    }
}
