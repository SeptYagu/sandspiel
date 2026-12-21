// Evidence for moving an actual existing seed into the unchanged stock bed bank.
use super::{botany,lifecycle,Outcome,Scenario,Trial,DAY_TICKS};
use super::super::{Cell,SandApi,Species,Universe,fauna,shared_bed,species};
use self::Species::{Empty,Fire,Mite,Plant,Seed,Soil,TreeSeed,Wall};
use serde_json::json;
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Audit {
    active:bool,on:bool,start:u32,meals:[u64;6],opportunities:BTreeSet<usize>,
    opportunities_all:u64,first:Option<u32>,commits:u64,untracked:u64,
    seed_first:BTreeMap<usize,(u32,usize,usize)>,
}
pub(crate) struct Attempt{
    src:usize,k:usize,tick:u32,id:Option<usize>,c:Cell,temp:i16,birth:u16,
    intact:Vec<(Cell,i16,u16,Option<usize>)>,
}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32){A.with(|a|*a.borrow_mut()=Audit{active:true,on,start,..Audit::default()});}
pub(crate) fn active()->bool{A.with(|a|a.borrow().active)}
pub(crate) fn enabled()->bool{A.with(|a|a.borrow().on)}
fn owner(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
pub(crate) fn opportunity(u:&Universe,src:usize,k:usize)->Attempt {
    let id=owner(u,src);
    if let Some(id)=id {assert_eq!(u.life_trial.as_ref().unwrap().records[id].species,Seed);}
    assert!(k>src&&(2..=4).contains(&(k-src))&&(src/(u.height as usize)==k/(u.height as usize)));
    assert!(u.cells[src].species==Seed&&u.cells[src+1..=k].iter().all(|p|p.species==Plant&&p.ra>0));
    assert!(u.cells[k+1].species==Soil&&u.cells[k+1].ra>0&&u.cells[k+1].rb>0);
    let intact=(src+1..=k+2).map(|i|(u.cells[i],u.temperatures[i],u.birth[i],owner(u,i))).collect();
    A.with(|r|{
        let mut a=r.borrow_mut();assert!(a.active&&u.simulation_ticks>=a.start);
        a.first.get_or_insert(u.simulation_ticks);a.opportunities_all+=1;
        if let Some(i)=id {a.opportunities.insert(i);}
    });
    Attempt{src,k,tick:u.simulation_ticks,id,c:u.cells[src],temp:u.temperatures[src],birth:u.birth[src],intact}
}
pub(crate) fn committed(u:&Universe,r:Attempt,c:Cell,temp:i16,birth:u16,id:Option<usize>){
    assert_eq!((c,temp,birth,id),(r.c,r.temp,r.birth,r.id));
    assert_eq!(u.simulation_ticks,r.tick);assert_eq!(u.cells[r.src].species,Empty);
    assert_eq!(u.birth[r.src],0);assert!(owner(u,r.src).is_none());
    for (i,x) in (r.src+1..=r.k+2).zip(r.intact.iter().copied()){
        assert_eq!(x,(u.cells[i],u.temperatures[i],u.birth[i],owner(u,i)));
    }
    A.with(|q|{
        let mut a=q.borrow_mut();assert!(a.active&&a.on);a.commits+=1;
        if let Some(id)=r.id{
            assert!(a.opportunities.contains(&id));
            a.seed_first.entry(id).or_insert((r.tick,r.src,r.k));
        }else{a.untracked+=1;}
    });
}
pub(crate) fn bite(s:Species){
    use self::Species::{Fungus,TreeLeaf};
    let k=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    A.with(|a|{let mut a=a.borrow_mut();if a.active{a.meals[k]+=1;}});
}
pub(super) fn meal_types()->[u64;6]{A.with(|r|r.borrow().meals)}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    A.with(|r|{
        let a=r.borrow();
        assert!(a.seed_first.keys().all(|id|a.opportunities.contains(id)));
        println!("CANOPY_BANK_TOTAL {}",json!({"on":a.on,"start":a.start,"end":u.simulation_ticks,
            "count":a.seed_first.len(),"commits":a.commits,"untracked":a.untracked,
            "tracked_credits":a.opportunities.len(),"opportunities":a.opportunities_all,"first":a.first}));
        for (&id,&(tick,src,k)) in &a.seed_first {
            let q=&t.records[id];assert_eq!(q.species,Seed);
            assert!(q.birth<=tick&&q.finish.is_none_or(|v|v.0>=tick));
            println!("CANOPY_BANK_MOVE {}",json!({"seed":id,"birth":q.birth,"mother":q.parent,"arrival":q.arrival,
                "entered":tick,"src":src,"host":k,"seed_end":q.finish}));
        }
    });
}

const X:usize=4;
const Y:usize=4;
fn fixture(on:bool,kind:usize,depth:usize)->Scenario {
    let mut s=Scenario::new(9,14);
    s.u.seed_initial_simulation(31173);
    s.u.test_shared_bed=true; // Use the same original entry as the shipping engine and whole-world runs.
    s.u.test_generous_ecology=kind!=11;
    let kickoff=DAY_TICKS*2;
    let k=Y+depth;
    s.set_with(X,Y,if kind==1{TreeSeed}else{Seed},30,botany::pack(1,0));
    for y in Y+1..=k {
        // A real native bite can clear the canopy above after admission.
        s.set_with(X,y,Plant,if y==k-1{22}else{55},0);
    }
    s.set_with(X,k+1,Soil,if kind==3{0}else{5},if kind==2{0}else{4});
    if kind!=7{s.set(X,k+2,Wall);}
    s.set_with(X+1,k-1,Mite,45,0);
    if kind==5{s.set(X-1,Y,Wall);s.set(X+1,Y,Wall);}
    if kind==6{s.set(X-1,k,Fire);}
    if kind==8{s.set(X,Y+1,Wall);}
    if kind==9{
        let block=s.idx(X,k);
        let packed=u32::from_le_bytes([Seed as u8,30,0,0]);
        assert!(s.u.restore_shared_bed_checkpoint(vec![block as u32,packed,u32::from(20u16)|(u32::from(lifecycle::stamp(kickoff-lifecycle::TICKS_PER_PHASE))<<16)]));
    }
    if kind==10{s.set_with(X,Y+1,Plant,0,0);}
    s.u.temperatures.fill(20);
    if kind==4{let bed=s.idx(X,k+1);s.u.temperatures[bed]=0;}
    s.u.restore_simulation_ticks(if kind==12{kickoff}else{kickoff-lifecycle::TICKS_PER_PHASE});
    Trial::start(&mut s.u,false);
    let i=s.idx(X,Y);
    lifecycle::born(&mut s.u,i);
    s.u.restore_simulation_ticks(kickoff);
    configure(on,kickoff);
    s
}
fn presented(s:&mut Scenario){
    let i=s.idx(X,Y);let q=s.u.cells[i];
    species::update_seed(q,SandApi{x:X as i32,y:Y as i32,universe:&mut s.u});
}
fn ledger(u:&Universe)->(u32,u32){let m=u.ecology_stats();(m[25],m[26])}
#[test]
fn grass_canopy_bank_r56_guard(){
    for depth in [2,4]{
        let mut s=fixture(true,0,depth);let i=s.idx(X,Y);let host=s.idx(X,Y+depth);
        let original=s.u.cells[i];let touched=(s.u.cells[host],s.u.cells[host+1]);
        let mark=s.u.birth[i];let temp=s.u.temperatures[i];let rng=s.u.simulation_random_state();
        let births=s.u.grass_seed_birth_observation();
        let original_id=owner(&s.u,i).unwrap();let host_id=owner(&s.u,host).unwrap();
        let material=ledger(&s.u);
        presented(&mut s);
        let words=s.u.shared_bed_checkpoint();
        assert_eq!(words,vec![host as u32,u32::from_le_bytes([Seed as u8,original.ra,original.rb,original.clock]),
                u32::from(temp as u16)|(u32::from(mark)<<16)]);
        assert_eq!(s.u.cells[i].species,Empty);assert_eq!(ledger(&s.u),material);
        assert_eq!((s.u.cells[host],s.u.cells[host+1]),touched);
        assert_eq!(s.u.simulation_random_state(),rng);assert_eq!(s.u.grass_seed_birth_observation(),births);
        let mut replay=Scenario::new(9,14);
        assert!(replay.u.restore_shared_bed_checkpoint(words.clone()));
        assert_eq!(replay.u.shared_bed_checkpoint(),words);
        // Sealed above: remain dormant without spending N or water.
        shared_bed::step(&mut s.u);
        assert_eq!(s.u.shared_bed_checkpoint(),words);
        assert_eq!(s.u.cells[host+1],touched.1);
        assert_eq!(s.u.simulation_random_state(),rng);
        // The unchanged fauna consumes the actual weakened upper tissue,
        // leaving a real Empty exit and conserving the whole material ledger.
        let eater=s.idx(X+1,Y+depth-1);
        fauna::eat(&mut s.u,eater,host-1);
        assert_eq!(s.u.cells[host-1].species,Empty);assert_eq!(ledger(&s.u),material);
        for _ in 0..96{
            s.u.simulation_ticks+=8;s.u.marks.clear();
            shared_bed::step(&mut s.u);
            if s.u.cells[host-1].species==Plant {break;}
        }
        assert_eq!(s.u.cells[host-1].species,Plant);
        let ch=owner(&s.u,host-1).unwrap();
        let t=s.u.life_trial.as_ref().unwrap();
        assert_ne!(ch,original_id);
        assert_eq!(t.records[ch].parent,Some(original_id));
        assert_eq!(t.records[original_id].finish,Some((t.records[ch].birth,Outcome::Germinated)));
        assert_eq!(owner(&s.u,host),Some(host_id));assert_eq!(s.u.cells[host],touched.0);
        assert_eq!(s.u.cells[host+1].ra+1,touched.1.ra);assert_eq!(s.u.cells[host+1].rb+1,touched.1.rb);
        assert_eq!(ledger(&s.u),material);assert!(s.u.shared_bed_checkpoint().is_empty());
        assert_eq!(s.u.grass_seed_birth_observation(),births);
        t.audit(&s.u);
    }
    for kind in 1..=12{
        let mut s=fixture(true,kind,2);
        let bank=s.u.shared_bed_checkpoint();let cells=s.u.cells.clone();let rng=s.u.simulation_random_state();
        presented(&mut s);
        assert_eq!((s.u.shared_bed_checkpoint(),s.u.cells.as_slice(),s.u.simulation_random_state()),(bank,cells.as_slice(),rng),"bad landing case {kind}");
    }
    let mut off=fixture(false,0,2);presented(&mut off);
    assert_eq!(off.u.cells[off.idx(X,Y)].species,Seed);assert!(off.u.shared_bed_checkpoint().is_empty());
    for on in [false,true]{
        let mut stock=fixture(on,0,1);let k=stock.idx(X,Y+1);presented(&mut stock);
        assert_eq!(stock.u.shared_bed_checkpoint()[0],k as u32);
        assert_eq!(stock.u.shared_bed_checkpoint().len(),3);
        assert_eq!(A.with(|a|a.borrow().commits),0);
    }
    let mut beyond=fixture(true,0,5);presented(&mut beyond);
    assert!(beyond.u.shared_bed_checkpoint().is_empty());
    println!("CANOPY_BANK_GUARD {}",json!({"positives":2,"negative_sites":13,"ordinary_first":true,"old_three_words":true,
         "same_physical_seed":true,"material_rng_unchanged":true,"actual_graze_opening":true,
         "same_seed_ordinary_paid_sprout":true,"park_not_seed_birth":true}));
}
