//! Physical side release of an already born stock seed; test-only variant.
use super::{botany,lifecycle,Outcome,Scenario,Trial};
use super::super::{Cell,SandApi,Species,Universe,shared_bed,species};
use self::Species::{Empty,Fungus,Organic,Plant,Seed,Soil,TreeLeaf,TreeSeed,Wall};
use serde::Serialize;
use serde_json::json;
use std::cell::RefCell;
#[derive(Default)]
struct Audit {active:bool,relocate:bool,rows:Vec<Committed>,pending:Vec<(Probe,usize)>,instant:bool,stale:u32,blocked:u32,flushed:u32,anonymous:u32,meals:[u64;6]}
#[derive(Serialize)]
pub(crate) struct Probe{
    parent:usize,origin:usize,temp:i16,tick:u32,side:Option<usize>,below:Option<usize>,
    expect:[u8;4],source_banked:bool,last_parent_part:bool,
}
#[derive(Serialize)]
struct Committed {probe:Probe,seed:usize,loc:usize,moved:bool}
thread_local! {static AUDIT:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(relocate:bool){AUDIT.with(|q|*q.borrow_mut()=Audit{active:true,relocate,..Audit::default()});}
pub(super) fn moved()->usize{AUDIT.with(|q|q.borrow().rows.iter().filter(|v|v.moved).count())}
pub(super) fn meal_types()->[u64;6]{AUDIT.with(|q|q.borrow().meals)}
pub(crate) fn bite(prey:Species){
    let k=match prey{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    AUDIT.with(|q|q.borrow_mut().meals[k]+=1);
}
fn image(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
fn valid(u:&Universe,origin:usize,dst:usize)->bool{
    let h=u.height as usize;
    origin%h==dst%h && (origin/h).abs_diff(dst/h)==1 && dst%h+1<h &&
    !u.shared_bed.terminal_side_claim(origin)&&!u.shared_bed.terminal_side_claim(dst)&&!u.shared_bed.terminal_side_claim(dst+1)&&
    u.cells[dst].species==Empty&&u.cells[dst+1].species==Empty
}
fn place(u:&Universe,origin:usize)->Option<usize>{
    let (h,w)=(u.height as usize,u.width as usize);let x=origin/h;
    let left=x.checked_sub(1).map(|_|origin-h);
    let right=(x+1<w).then(||origin+h);
    let reversed=(x+(u.simulation_ticks/8) as usize)&1!=0;
    let ordered=if reversed{[right,left]}else{[left,right]};
    ordered.iter().flatten().copied().find(|&dst|valid(u,origin,dst))
}
pub(crate) fn before(u:&Universe,i:usize,e:u8,a:u8,n:u8)->Option<Probe>{
    if !AUDIT.with(|q|q.borrow().active){return None;}
    let t=u.life_trial.as_ref()?;
    let Some(parent)=t.positions[i]else{AUDIT.with(|q|q.borrow_mut().anonymous+=1);return None;};
    assert_eq!(t.records[parent].species,Plant);
    let side=place(u,i);
    Some(Probe{parent,origin:i,temp:u.temperatures[i],tick:u.simulation_ticks,side,below:side.map(|p|p+1),
        expect:[Seed as u8,e.min(30),botany::pack(a,n),u.generation.wrapping_add(1)],
        source_banked:u.shared_bed.terminal_side_claim(i),last_parent_part:t.records[parent].parts[0]==1})
}
fn current(u:&Universe,p:&Probe,who:usize)->bool{
    let i=p.origin;
    image(u.cells[i])==p.expect && u.temperatures[i]==p.temp && u.birth[i]==lifecycle::stamp(p.tick)
        && u.life_trial.as_ref().and_then(|t|t.positions[i])==Some(who)
}
fn commit_move(u:&mut Universe,p:Probe,who:usize,from_queue:bool) {
    let i=p.origin;let mut loc=i;
    let stale=!current(u,&p,who);
    let mut blocked=false;
    if !stale {
        if let Some(dst)=p.side {
            if valid(u,i,dst) {
                let h=u.height as usize;let y=(i%h) as i32;let x=(i/h) as i32;
                let dx=(dst/h) as i32-x;
                let seed=u.cells[i];let dest_air_heat=u.temperatures[dst];
                SandApi{universe:u,x,y}.move_to(dx,0,seed,false);
                assert_eq!((u.cells[i].species,u.temperatures[i],u.birth[i]),(Empty,dest_air_heat,0));
                loc=dst;
                assert_eq!((image(u.cells[loc]),u.temperatures[loc],u.birth[loc]),(p.expect,p.temp,lifecycle::stamp(p.tick)));
                assert_eq!(u.life_trial.as_ref().unwrap().positions[loc],Some(who));
            }else{blocked=true;}
        }
    }
    AUDIT.with(|q|{
        let mut q=q.borrow_mut();
        q.flushed+=u32::from(from_queue);q.blocked+=u32::from(blocked);q.stale+=u32::from(stale);
        q.rows.push(Committed{probe:p,seed:who,loc,moved:loc!=i});
    });
}
pub(crate) fn after(u:&mut Universe,r:Option<Probe>){
    let Some(p)=r else{return;};
    let i=p.origin;assert_eq!(image(u.cells[i]),p.expect);
    let t=u.life_trial.as_ref().unwrap();
    let who=t.positions[i].expect("stock mature head must already have produced its seed");
    assert_eq!((t.records[who].species,t.records[who].parent,t.records[who].birth),(Seed,Some(p.parent),p.tick));
    assert_eq!(t.records[p.parent].finish==Some((p.tick,Outcome::SeedSet)),p.last_parent_part);
    assert!(current(u,&p,who));
    let (on,instant)=AUDIT.with(|q|{let q=q.borrow();(q.relocate,q.instant)});
    if !on||p.side.is_none(){
        AUDIT.with(|q|q.borrow_mut().rows.push(Committed{probe:p,seed:who,loc:i,moved:false}));
    }else if instant{
        commit_move(u,p,who,false);
    }else{
        AUDIT.with(|q|q.borrow_mut().pending.push((p,who)));
    }
}
pub(crate) fn flush_after_growth(u:&mut Universe){
    // Individual seeds physically occupied their original positions throughout
    // the exact column scan. Recheck every proposal using its live position.
    let batch=AUDIT.with(|q|std::mem::take(&mut q.borrow_mut().pending));
    for (p,who) in batch{
        assert_eq!(p.tick,u.simulation_ticks);
        commit_move(u,p,who,true);
    }
}
fn configure_instant_fixture(){
    configure(true);AUDIT.with(|q|q.borrow_mut().instant=true);
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    AUDIT.with(|q|{
        let q=q.borrow();
        assert!(q.pending.is_empty());
        for r in &q.rows {
            let s=&t.records[r.seed];
            assert_eq!((s.species,s.birth,s.parent),(Seed,r.probe.tick,Some(r.probe.parent)));
            println!("SIDE_HEAD {}",json!({"output":r,"fate":s.finish}));
        }
        println!("SIDE_TOTAL {}",json!({"all_primary":q.rows.len(),"moves":q.rows.iter().filter(|r|r.moved).count(),
           "possible":q.rows.iter().filter(|r|r.probe.side.is_some()).count(),"anonymous":q.anonymous,"relocate":q.relocate,"flushed":q.flushed,"blocked":q.blocked,"stale":q.stale}));
    });
}
fn fixture(dir:i32,blocked:bool)->Scenario{
    let mut s=Scenario::new(9,9);
    s.u.seed_initial_simulation(4909);
    s.set_with(4,2,Plant,90,botany::pack(2,1));
    s.set_with(4,3,Plant,40,botany::pack(1,0));
    s.set_with(4,4,Soil,6,4);
    let other=(4-dir) as usize;s.set(other,2,Wall);
    if blocked{s.set((4+dir) as usize,3,Fungus);}
    let at=s.idx(4,2);let sid=s.idx((4+dir) as usize,2);
    s.u.temperatures[at]=20;s.u.temperatures[sid]=14;
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,at);
    let j=s.idx(4,3);lifecycle::born(&mut s.u,j);
    let start=4*super::DAY_TICKS;
    let tick=(start..start+super::DAY_TICKS).step_by(8).find(|q|(q/8+52)%192==0).unwrap();
    s.u.restore_simulation_ticks(tick);
    s
}
#[test]
fn grass_terminal_queued_2143_guard(){
    for dir in [-1,1]{
        for blocked in [false,true]{
            let mut stock=fixture(dir,blocked);let mut alt=fixture(dir,blocked);
            let i=alt.idx(4,2);let x=(4+dir) as usize;let dest=alt.idx(x,2);
            let z=alt.u.ecology_stats();let this_rng=alt.u.simulation_random_state();
            let prev=alt.u.life_trial.as_ref().unwrap().records.len();
            configure(false);botany::step_cell(&mut stock.u,4,2,100);
            assert_eq!(stock.u.cells[i].species,Seed);assert_eq!(moved(),0);
            configure_instant_fixture();botany::step_cell(&mut alt.u,4,2,100);
            assert_eq!(moved(),usize::from(!blocked));
            assert_eq!(alt.u.life_trial.as_ref().unwrap().records.len(),prev+1);
            assert_eq!(stock.u.life_trial.as_ref().unwrap().records.len(),prev+1);
            assert_eq!(&stock.u.ecology_stats()[25..=26],&z[25..=26]);
            assert_eq!(&alt.u.ecology_stats()[25..=26],&z[25..=26]);
            assert_eq!(alt.u.simulation_random_state(),this_rng);
            assert_eq!(stock.u.simulation_random_state(),this_rng);
            if blocked{
                assert_eq!(stock.u.cells,alt.u.cells);assert_eq!(stock.u.birth,alt.u.birth);
                assert_eq!(stock.u.temperatures,alt.u.temperatures);assert_eq!(stock.u.life_trial,alt.u.life_trial);
            }else{
                assert_eq!((alt.u.cells[i].species,alt.u.temperatures[i]),(Empty,14));
                assert_eq!(alt.u.cells[dest],stock.u.cells[i]);
                assert_eq!((alt.u.birth[dest],alt.u.temperatures[dest]),(stock.u.birth[i],stock.u.temperatures[i]));
                let owner=alt.u.life_trial.as_ref().unwrap().positions[dest].unwrap();
                assert_eq!(stock.u.life_trial.as_ref().unwrap().positions[i],Some(owner));
                let (stamp,heat)=(alt.u.birth[dest],alt.u.temperatures[dest]);
                let plant=alt.u.cells[i+1];assert_eq!(plant,stock.u.cells[i+1]);
                let seed=alt.u.cells[dest];
                let next=alt.u.simulation_ticks+8;
                alt.u.marks.clear();alt.u.restore_simulation_ticks(next);
                species::update_seed(seed,SandApi{universe:&mut alt.u,x:x as i32,y:2});
                assert_eq!((alt.u.cells[dest].species,alt.u.cells[dest+1].species),(Empty,Seed));
                assert_eq!((alt.u.birth[dest+1],alt.u.temperatures[dest+1]),(stamp,heat));
                assert_eq!(alt.u.life_trial.as_ref().unwrap().positions[dest+1],Some(owner));
                assert_eq!(alt.u.life_trial.as_ref().unwrap().records.len(),prev+1);
                assert_eq!(&alt.u.ecology_stats()[25..=26],&z[25..=26]);
                alt.u.life_trial.as_ref().unwrap().audit(&alt.u);
            }
        }
    }
    let mut bank=Scenario::new(9,9);
    bank.set(4,1,Seed);bank.set(4,2,Plant);bank.set_with(4,3,Soil,5,4);
    Trial::start(&mut bank.u,false);
    let top=bank.idx(4,1);let host=bank.idx(4,2);
    assert!(place(&bank.u,host).is_some());
    assert!(shared_bed::try_park(&mut bank.u,top));
    assert!(bank.u.shared_bed.terminal_side_claim(host));
    let checkpoint=bank.u.shared_bed_checkpoint();
    assert!(place(&bank.u,host).is_none());
    assert_eq!(checkpoint,bank.u.shared_bed_checkpoint());
    // One real clonal mother occupying three consecutive tiles. All modes
    // run the exact same native column scan, at the same ordinary daylight.
    fn crown()->Scenario{
        let mut s=Scenario::new(9,9);
        s.u.seed_initial_simulation(1903);
        s.set_with(4,2,Plant,90,botany::pack(2,0));
        s.set_with(4,5,Soil,4,0);
        for y in 2..=5 {let i=s.idx(4,y);s.u.temperatures[i]=20;}
        Trial::start(&mut s.u,false);
        let x=s.idx(4,2);lifecycle::born(&mut s.u,x);
        for y in (3..=4).rev(){
            let j=s.idx(4,y);
            super::grow(&mut s.u,x,j,Plant,false);
            s.set_with(4,y,Plant,90,botany::pack(2,0));
            s.u.birth[j]=s.u.birth[x];
            s.u.temperatures[j]=20;
        }
        let start=4*super::DAY_TICKS;
        let tick=(start..start+super::DAY_TICKS).step_by(8)
            .find(|q|(q/8+52)%192==0 && super::super::climate::daylight(*q)>=75).unwrap();
        s.u.restore_simulation_ticks(tick);
        s
    }
    let mut a=crown();let mut b=crown();let mut q=crown();
    let locus=a.idx(4,2);let underneath=a.idx(4,3);let led0=a.u.ecology_stats();
    let h=a.u.simulation_random_state();
    configure(false);super::super::climate::step(&mut a.u);
    let stock=AUDIT.with(|s|s.borrow().rows.len());
    assert_eq!((stock,moved()),(1,0));
    configure_instant_fixture();super::super::climate::step(&mut b.u);
    let instant=AUDIT.with(|s|s.borrow().rows.len());
    assert_eq!((instant,moved()),(2,2));
    configure(true);super::super::climate::step(&mut q.u);
    let queued=AUDIT.with(|s|s.borrow().rows.len());
    assert_eq!((queued,moved()),(1,1));
    assert_eq!(a.u.cells[locus].species,Seed);assert_eq!(q.u.cells[locus].species,Empty);
    assert_eq!(a.u.cells[underneath],q.u.cells[underneath]);
    assert_eq!(a.u.simulation_random_state(),h);assert_eq!(q.u.simulation_random_state(),h);
    for s in [&a,&b,&q]{assert_eq!(&s.u.ecology_stats()[25..=26],&led0[25..=26]);s.u.life_trial.as_ref().unwrap().audit(&s.u);}
    // A legal proposal can become occupied, or the original grain can
    // leave through an ordinary action earlier. Neither may be overwritten.
    for stale in [false,true]{
        let mut v=fixture(1,false);let o=v.idx(4,2);let to=v.idx(5,2);
        configure(true);botany::step_cell(&mut v.u,4,2,100);
        assert_eq!(AUDIT.with(|z|z.borrow().pending.len()),1);
        assert_eq!(v.u.cells[o].species,Seed);
        if stale {
            let moved=v.u.cells[o];
            SandApi{universe:&mut v.u,x:4,y:2}.move_to(0,-1,moved,false);
        }else{v.set(5,2,Wall);}
        flush_after_growth(&mut v.u);
        assert_eq!(moved(),0);
        let (n,o0,b0,s0)=AUDIT.with(|z|{let z=z.borrow();(z.pending.len(),z.flushed,z.blocked,z.stale)});
        assert_eq!((n,o0,b0,s0),(0,1,u32::from(!stale),u32::from(stale)));
        assert_eq!(v.u.cells[to].species,if stale{Empty}else{Wall});
        assert_eq!(v.u.cells[if stale{o-1}else{o}].species,Seed);
        v.u.life_trial.as_ref().unwrap().audit(&v.u);
    }
    println!("QUEUE_MICRO {}",json!({"same_scan_births_stock_instant_queued":[stock,instant,queued],
       "same_seed_flushed":true,"competing_destination_and_stale_source":true,"original_stem_WN_RNG_parity":true}));
    println!("SIDE_MICRO {}",json!({"left_right":[-1,1],"blocked_below":2,"actual_origin_slot":true,
       "one_original_seed_id":true,"normal_downward_move_after":true,"unchanged_birth_image_heat_and_WN_RNG":true}));
}

