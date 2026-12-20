//! Test-only eligibility, unchanged physical passage, and source identity.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,species,Cell,SandApi,Species,Universe};
use self::Species::{Empty,Fungus,Mite,Plant,Seed,Soil,Stone,TreeLeaf,TreeSeed,Wall,Water};
use serde::Serialize;
use std::{cell::RefCell,collections::BTreeMap};
#[derive(Default)]
struct Observe {enabled:bool,checks:u64,unowned:u64,unique:BTreeMap<usize,Site>,moves:Vec<Site>}
thread_local! { static STATE:RefCell<Observe>=RefCell::new(Observe::default()); }
#[derive(Clone,Serialize)]
pub(crate) struct Site{
    id:Option<usize>,parent:Option<usize>,emitted:Option<u32>,immigrant:Option<bool>,
    tick:u32,src:usize,mid:usize,dst:usize,height:usize,barrier:Species,
    stamp:u16,seed_energy:u8,seed_pack:u8,seed_temp:i16,
    #[serde(skip)] middle:Option<(Cell,i16,u16,Option<usize>)>,
    #[serde(skip)] records:usize,
}
pub(crate) fn configure(enabled:bool){STATE.with(|a|*a.borrow_mut()=Observe{enabled,..Observe::default()});}
fn read(u:&Universe,src:usize)->Site{
    let mid=src+1;let dst=src+2;let height=u.height as usize;let seed=u.cells[src];let middle=u.cells[mid];
    assert_eq!((seed.species,u.cells[dst].species),(Seed,Empty));
    assert!(src/height==dst/height&&matches!(middle.species,Plant|Seed));
    assert!((src..=dst).all(|i|!u.shared_bed.claim_at(i)));
    let t=u.life_trial.as_ref();
    let id=t.and_then(|q|q.positions[src]);
    let parent=id.and_then(|i|t.unwrap().records[i].parent);
    let emitted=id.map(|i|t.unwrap().records[i].birth);
    let immigrant=id.map(|i|t.unwrap().records[i].arrival);
    Site{id,parent,emitted,immigrant,tick:u.simulation_ticks,src,mid,dst,height,barrier:middle.species,
        stamp:u.birth[src],seed_energy:seed.ra,seed_pack:seed.rb,seed_temp:u.temperatures[src],
        middle:Some((middle,u.temperatures[mid],u.birth[mid],t.and_then(|q|q.positions[mid]))),
        records:t.map_or(0,|t|t.records.len())}
}
pub(crate) fn opportunity(u:&Universe,src:usize)->bool {
    let id=u.life_trial.as_ref().and_then(|t|t.positions[src]);
    STATE.with(|a|{
        let mut s=a.borrow_mut();
        s.checks+=1;
        if let Some(id)=id{s.unique.entry(id).or_insert_with(||read(u,src));}
        else{s.unowned+=1;}
        s.enabled
    })
}
pub(crate) fn before(u:&Universe,src:usize)->Site {read(u,src)}
pub(crate) fn after(u:&Universe,p:Site){
    let (a,b)= (u.cells[p.src],u.cells[p.dst]);
    assert_eq!((a.species,b.species),(Empty,Seed));
    assert_eq!((b.ra,b.rb,u.birth[p.dst],u.temperatures[p.dst]),(p.seed_energy,p.seed_pack,p.stamp,p.seed_temp));
    let (m,h,t,id)=p.middle.unwrap();
    assert_eq!((u.cells[p.mid],u.temperatures[p.mid],u.birth[p.mid]),(m,h,t));
    assert!(u.marks.skip(p.dst,b.clock,u.generation));
    if let Some(tr)=&u.life_trial {
        assert_eq!((tr.records.len(),tr.positions[p.src],tr.positions[p.mid],tr.positions[p.dst]),(p.records,None,id,p.id));
        if let Some(i)=p.id {
            assert_eq!(tr.records[i].species,Seed);
            assert!(tr.records[i].living()&&tr.records[i].finish.is_none());
        }
    }
    STATE.with(|a|{let mut s=a.borrow_mut();assert!(s.enabled);s.moves.push(p);});
}
pub(super) fn print_receipt(_u:&Universe){
    STATE.with(|r|{
        let s=r.borrow();
        println!("GSP_OPPS_SUM [{},{},{}]",s.checks,s.unique.len(),s.unowned);
        for e in s.unique.values(){println!("GSP_OPP {}",serde_json::to_string(e).unwrap());}
        println!("GSP_MOVES {}",s.moves.len());
        for e in &s.moves{println!("GSP_MOVE {}",serde_json::to_string(e).unwrap());}
    });
}
#[test]
fn grass_seed_vertical_0849_micro(){
    let snapshot=|u:&Universe| {
        let cells:Vec<_>=u.cells.iter().map(|c|(c.species,c.ra,c.rb,c.clock)).collect();
        (cells,u.temperatures.clone(),u.birth.clone(),u.shared_bed_checkpoint(),u.simulation_random_state())
    };
    fn run(case:usize,enabled:bool)->Scenario{
        let mut s=Scenario::new(10,10);
        s.u.test_shared_bed=true;
        let y=if case==16{8}else{3};
        // For an archived stale-bank obstruction, make a genuine sparse claim
        // first, then model the one-pass window before normal bank settlement.
        if matches!(case,13..=15){
            let hy=y+case-13;
            s.set_with(4,hy-1,Seed,20,botany::pack(2,2));
            s.set(4,hy,Plant);s.set_with(4,hy+1,Soil,4,3);
            let old=s.idx(4,hy-1);
            assert!(super::super::shared_bed::try_park(&mut s.u,old));
            assert_eq!(s.u.shared_bed_checkpoint().len(),3);
            for dy in 0..3{s.set(4,y+dy,Empty);}
        }
        s.set_with(4,y,Seed,31,botany::pack(2,3));
        s.set_with(4,y+1,Plant,63,botany::pack(2,1));
        s.set(3,y,Wall);s.set(5,y,Wall); // no R10 diagonal aperture
        if y==3{s.set_with(4,y+3,Soil,4,3);}
        match case{
            0=>(),
            1=>s.set_with(4,y+1,Seed,47,botany::pack(2,1)),
            2=>s.set(4,y+2,Stone),
            3=>s.set(4,y+1,Stone),
            4=>s.set_with(4,y+1,Soil,4,3),
            5=>{
                s.set(4,y+1,Empty);
                s.set(5,y+1,TreeSeed);
                s.set_with(5,y+2,Soil,4,3);
            },
            6=>s.set(4,y+1,Mite),
            7=>s.set_with(4,y+2,Soil,4,3), // original parking first; above is actually Empty
            8=>s.set(4,y+1,Empty), // normal downward before new route
            9=>{s.set(4,y+1,Water);s.set(4,y-1,Water);}, // normal float
            10=>s.set(4,y+1,Fungus),
            11=>s.set(4,y,TreeSeed),
            12=>s.set(4,y+2,Plant),
            13..=16=>(),
            _=>unreachable!(),
        }
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);
        if case==5 {
            // Match the tracker contract: no already-grown woody body
            // may be handed to Trial::start. This complete, attached
            // fixture starts as a TreeSeed, then gains its blocking leaf.
            let (stem,root,leaf)=(s.idx(5,y+1),s.idx(5,y+2),s.idx(4,y+1));
            super::germinate(&mut s.u,stem,Some(root));
            s.set(5,y+1,Species::TreeStem);
            s.set_with(5,y+2,Species::TreeRoot,30,botany::pack(3,3));
            super::grow(&mut s.u,stem,leaf,TreeLeaf,false);
            s.set_with(4,y+1,TreeLeaf,50,botany::pack(1,1));
            for i in [stem,root,leaf]{lifecycle::born(&mut s.u,i);}
            let t=s.u.life_trial.as_ref().unwrap();
            assert!(t.positions[stem].is_some());
            assert_eq!((t.positions[root],t.positions[leaf]),(t.positions[stem],t.positions[stem]));
            t.audit(&s.u);
        }
        let (src,mid)=(s.idx(4,y),s.idx(4,y+1));
        s.u.birth[src]=lifecycle::stamp(0);
        s.u.temperatures[src]=23;s.u.temperatures[mid]=19;
        let sid=s.u.life_trial.as_ref().unwrap().positions[src];
        let original_mid=(s.u.cells[mid],s.u.life_trial.as_ref().unwrap().positions[mid],s.u.temperatures[mid]);
        let before=s.u.ecology_stats();let rng=s.u.simulation_random_state();
        configure(enabled);
        let c=s.u.cells[src];
        species::update_seed(c,SandApi{x:4,y:y as i32,universe:&mut s.u});
        let op=usize::from(case<=1);
        let ex=usize::from(case<=1&&enabled);
        STATE.with(|o|{let o=o.borrow();assert_eq!((o.checks,o.unique.len(),o.moves.len()),(op as u64,op,ex));});
        assert_eq!(s.u.simulation_random_state(),rng);
        let after=s.u.ecology_stats();assert_eq!(&before[25..=26],&after[25..=26]);
        if case==7 {
            let exact=s.u.shared_bed_checkpoint();
            assert_eq!(exact.len(),3);assert_eq!(exact[0],mid as u32);
            assert_eq!(s.u.cells[src].species,Empty);
        }
        if ex==1 {
            let dst=src+2;let bed=src+3;
            let t=s.u.life_trial.as_ref().unwrap();
            assert_eq!((s.u.cells[mid],t.positions[mid],s.u.temperatures[mid]),original_mid);
            assert_eq!((t.positions[src],t.positions[dst]),(None,sid));
            assert_eq!((s.u.cells[dst].species,s.u.cells[bed].species),(Seed,Soil));
            assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(4,3));
            assert!(s.u.marks.skip(dst,s.u.cells[dst].clock,s.u.generation),
                    "dispatcher must not revisit relocated seed during this pass");
            for _ in 0..80 {
                s.u.simulation_ticks+=8;s.u.marks.clear();
                botany::step_cell(&mut s.u,4,5,0);
                if s.u.cells[dst].species==Plant{break;}
            }
            assert_eq!(s.u.cells[dst].species,Plant);
            assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(3,2));
            assert_eq!(&before[25..=26],&s.u.ecology_stats()[25..=26]);
            let t=s.u.life_trial.as_ref().unwrap();let plant=t.positions[dst].unwrap();
            assert_eq!(t.records[plant].parent,sid);
            assert_eq!(t.records[sid.unwrap()].finish.map(|v|v.1),Some(lifecycle::Outcome::Germinated));
            botany::transport(&mut s.u);
            assert!(s.u.rooted_plants[dst]&&s.u.life_trial.as_ref().unwrap().records[plant].living());
        }
        s
    }
    for case in 0..=16 {
        let a=run(case,false);let b=run(case,true);
        if case>1 {assert_eq!(snapshot(&a.u),snapshot(&b.u),"guard {case} affected stock");}
        else {
            assert_eq!(a.u.cells[a.idx(4,3)].species,Seed);
            assert_eq!(a.u.cells[a.idx(4,5)].species,Empty);
            assert_eq!(b.u.cells[b.idx(4,5)].species,Plant);
        }
    }
}
