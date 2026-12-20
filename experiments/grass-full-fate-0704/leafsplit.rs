//! Certified paid leaf retained in place plus distinct, fully budgeted seed.
use super::{Scenario,Trial};
use super::super::{botany,lifecycle,Species,Universe};
use self::Species::{Empty,Fire,Plant,Seed,Soil,Stone,Wall};
use serde::Serialize;
use std::cell::RefCell;
#[derive(Default)]
struct Observe{enabled:bool,listed:bool,events:Vec<Proof>}
thread_local!{static STATE:RefCell<Observe>=RefCell::new(Observe::default());}
pub(crate) fn configure(enabled:bool){STATE.with(|a|*a.borrow_mut()=Observe{enabled,listed:true,events:Vec::new()});}
pub(crate) fn enabled()->bool{STATE.with(|a|a.borrow().enabled)}
#[derive(Serialize)]
pub(crate) struct Proof{
    at:u32,src:usize,leaf:usize,height:usize,from:usize,legacy_seed:Option<usize>,
    stock:Species,eligible:Option<usize>,quarter_due:bool,bonus_slot:Option<usize>,bonus_seed:Option<usize>,young:bool,
    source_birth:u32,source_founder:bool,source_from_opening_seed:bool,
    first_basally_up:bool,same_live_neighbor:bool,
    seed_energy:u8,leaf_energy:u8,leaf_pack:u8,age_stamp:u16,
    e:u8,w:u8,n:u8,remaining_e:u8,remaining_w:u8,remaining_n:u8,
}
pub(crate) fn before(u:&Universe,i:usize,j:usize,stock:Species,eligible:Option<usize>,due:bool,bonus:Option<usize>,e:u8,w:u8,n:u8,young:bool)->Option<Proof>{
    if !STATE.with(|a|a.borrow().listed){return None;}
    let t=u.life_trial.as_ref()?;
    let owner=t.positions[i]?;let mother=&t.records[owner];
    let from_opening=mother.parent.is_some_and(|id|{
        let old=&t.records[id];
        old.species==Seed&&!old.arrival&&old.parent.is_none()&&old.birth==0&&
        old.finish==Some((mother.birth,lifecycle::Outcome::Germinated))
    });
    let h=u.height as usize;let y=i%h;let x=i/h;
    let positions=[(y>0).then(||i-1),(x>0).then(||i-h),
                   (x+1<u.width as usize).then(||i+h),(y+1<h).then(||i+1)];
    let first_basally_up=y>0&&j==i-1&&y+1<h&&matches!(u.cells[i+1].species,Species::Soil|Species::Organic);
    let same_live_neighbor=positions.iter().flatten().any(|&k|k!=j&&u.cells[k].species==Plant&&t.positions[k]==Some(owner));
    assert!(u.cells[i].species==Plant&&u.cells[j].species==Empty&&n>=1&&e>=65);
    if let Some(k)=eligible{
        assert!(young&&stock==Plant&&w>0&&n>=2&&!first_basally_up);
        assert_ne!(j,k);assert_eq!(u.cells[k].species,Empty);
        assert!(positions[..3].contains(&Some(k))&&!u.shared_bed.claim_at(k));
    }
    let phase=(u.simulation_ticks/8) as usize;
    assert_eq!(due,eligible.is_some()&&botany::split_leaf_quarter_due(x,y,phase));
    assert_eq!(bonus,if due&&enabled(){eligible}else{None});
    Some(Proof{at:u.simulation_ticks,src:i,leaf:j,height:h,from:owner,legacy_seed:None,stock,
        eligible,quarter_due:due,bonus_slot:bonus,bonus_seed:None,young,
        source_birth:mother.birth,source_founder:mother.parent.is_none()&&!mother.arrival,source_from_opening_seed:from_opening,
        first_basally_up,same_live_neighbor,seed_energy:0,leaf_energy:0,leaf_pack:0,
        age_stamp:u.birth[i],e,w,n,remaining_e:0,remaining_w:0,remaining_n:0})
}
pub(crate) fn after(u:&Universe,p:Option<Proof>,e:u8,w:u8,n:u8){
    let Some(mut p)=p else{return;};
    let t=u.life_trial.as_ref().unwrap();
    let leaf=u.cells[p.leaf];
    assert_eq!((u.cells[p.src].species,u.birth[p.src],t.positions[p.src]),(Plant,p.age_stamp,Some(p.from)));
    assert_eq!((leaf.species,e+30,w+botany::water(leaf.rb),botany::nutrient(leaf.rb)),(p.stock,p.e,p.w,0));
    assert_eq!(leaf.rb,botany::pack(u8::from(p.w>0),0));
    let leaf_owner=t.positions[p.leaf].unwrap();
    if p.stock==Seed{
        assert_ne!(leaf_owner,p.from);assert_eq!(t.records[leaf_owner].parent,Some(p.from));
        assert_eq!(t.records[leaf_owner].birth,u.simulation_ticks);
        assert_eq!(u.birth[p.leaf],lifecycle::stamp(u.simulation_ticks));
        p.legacy_seed=Some(leaf_owner);
    }else{
        assert_eq!(leaf_owner,p.from);assert_eq!(u.birth[p.leaf],p.age_stamp);
    }
    if let Some(k)=p.bonus_slot{
        let c=u.cells[k];let id=t.positions[k].unwrap();
        assert_ne!(id,leaf_owner);assert_ne!(id,p.from);
        assert_eq!((c.species,c.ra,c.rb,leaf.ra+c.ra,n+2),(Seed,6,0,30,p.n));
        assert_eq!(t.records[id].parent,Some(p.from));assert_eq!(t.records[id].birth,u.simulation_ticks);
        assert_eq!(u.birth[k],lifecycle::stamp(u.simulation_ticks));
        assert!(u.marks.skip(k,c.clock,u.generation));
        p.seed_energy=c.ra;p.bonus_seed=Some(id);
    }else{
        assert_eq!(n+1,p.n);assert_eq!(leaf.ra,30);
    }
    p.leaf_energy=leaf.ra;p.leaf_pack=leaf.rb;p.remaining_e=e;p.remaining_w=w;p.remaining_n=n;
    STATE.with(|o|o.borrow_mut().events.push(p));
}
pub(super) fn print_receipt(_u:&Universe){
    STATE.with(|o|{
        let s=o.borrow();
        println!("GSS_SPLIT_COUNT {}",s.events.len());
        for p in &s.events{println!("GSS_SPLIT {}",serde_json::to_string(p).unwrap());}
    });
}
#[test]
fn grass_paid_leaf_quarter_1034_micro(){
    fn run(case:usize,rng:u32,enabled:bool,phase:u32)->(Scenario,Option<(usize,usize)>){
        let mut s=Scenario::new(10,10);
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(rng);
        s.u.restore_simulation_ticks(phase*8);
        let (src,base)=(s.idx(4,4),s.idx(4,5));
        s.set_with(4,5,Plant,78,botany::pack(2,2));
        for x in 2..8{s.set_with(x,6,Soil,4,5);s.set(x,7,Wall);}
        s.set_with(3,5,Soil,4,4);s.set_with(5,5,Soil,4,4);
        if matches!(case,1|7){
            s.set_with(4,5,Soil,4,4);
            s.set_with(4,4,Plant,90,botany::pack(3,2));
            if case==7{s.set(4,3,Stone);} // existing source, side budget, no attached Plant
        }else if case==4 {s.set(3,4,Stone);s.set(5,4,Stone);}
        else if case==6 {s.set(5,4,Stone);s.set(2,4,Fire);}
        Trial::start(&mut s.u,false);
        if !matches!(case,1|7){
            super::grow(&mut s.u,base,src,Plant,false);
            s.set_with(4,4,Plant,90,botany::pack(3,2));
            lifecycle::born(&mut s.u,base);
        }
        lifecycle::born(&mut s.u,src);
        if case==1 {
            let fellow=s.idx(5,4);super::grow(&mut s.u,src,fellow,Plant,false);
            s.set_with(5,4,Plant,70,botany::pack(1,1));lifecycle::born(&mut s.u,fellow);
        }
        if case==5{s.u.restore_simulation_ticks(super::DAY_TICKS);}
        s.u.temperatures.fill(20);
        botany::transport(&mut s.u);assert!(s.u.rooted_plants[src]);
        s.u.cells[src].ra=90;
        s.u.cells[src].rb=botany::pack(if case==3{0}else{3},if case==2{1}else{2});
        let t=s.u.life_trial.as_ref().unwrap();let mother=t.positions[src].unwrap();
        let before=s.u.ecology_stats();
        configure(enabled);
        botany::step_cell(&mut s.u,4,4,80);
        let pair=STATE.with(|o|o.borrow().events.iter().find_map(|e|e.bonus_slot.map(|b|(e.leaf,b))));
        let t=s.u.life_trial.as_ref().unwrap();assert_eq!(t.positions[src],Some(mother));
        assert_eq!(&s.u.ecology_stats()[25..=26],&before[25..=26]);
        if let Some((leaf,seed))=pair{
            assert_eq!((case,phase),(0,0));assert_eq!(t.positions[leaf],Some(mother));
            assert_eq!((s.u.cells[leaf].species,s.u.cells[leaf].ra,s.u.cells[leaf].rb),(Plant,24,1));
            assert_eq!((s.u.cells[seed].species,s.u.cells[seed].ra,s.u.cells[seed].rb),(Seed,6,0));
            assert_eq!(t.records[t.positions[seed].unwrap()].parent,Some(mother));
        }
        t.audit(&s.u);
        (s,pair)
    }
    fn state(u:&Universe)->Vec<(Species,u8,u8,u8,i16,u16)>{
        u.cells.iter().enumerate().map(|(i,c)|(c.species,c.ra,c.rb,c.clock,u.temperatures[i],u.birth[i])).collect()
    }
    // All parity offsets, both axes and phases across several periods.
    // The ecology clock uses simulation_ticks / 8, including after save restore.
    for bx in 0..8 {for by in 0..8 {
        let mut picks=[0usize;4];
        for step in 1..=16 {
            let selected:Vec<usize>=(0usize..4).filter(|&corner|
                botany::split_leaf_quarter_due(2*bx+(corner&1),2*by+(corner>>1),step)).collect();
            assert_eq!(selected.len(),1);picks[selected[0]]+=1;
        }
        assert_eq!(picks,[4;4]);
    }}
    // Use the original viable geometry and only change the advancing clock.
    // Require an actual physically eligible stock event at every suppressed
    // phase, not just an empty trace passing accidentally.
    for phase in 1..=3 {
        let mut eligible_count=0;
        for rng in 1..=32 {
            let (a,old)=run(0,rng,false,phase);assert!(old.is_none());
            let (b,bonus)=run(0,rng,true,phase);assert!(bonus.is_none());
            eligible_count+=STATE.with(|o|o.borrow().events.iter().filter(|e|e.eligible.is_some()).count());
            assert_eq!(state(&a.u),state(&b.u));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        }
        assert!(eligible_count>0,"dose test must suppress a real eligible paid slot");
    }
    let mut split_count=0;
    let mut viability_count=0;
    for n in 1..=32u32 {
        let(a,old)=run(0,n,false,0);let(b,bonus)=run(0,n,true,0);assert!(old.is_none());
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        if let Some((leaf,seed))=bonus {
            split_count+=1;
            assert_eq!((a.u.cells[leaf].species,a.u.cells[leaf].ra,a.u.cells[leaf].rb),(Plant,30,1));
            if viability_count>=2 {continue;}
            let (mut a,mut b)=(a,b);
            let sa=b.u.life_trial.as_ref().unwrap().positions[seed].unwrap();
            let ca=b.u.life_trial.as_ref().unwrap().positions[leaf];
            let old_owner=a.u.life_trial.as_ref().unwrap().positions[leaf];
            let ledger=[b.u.ecology_stats()[25],b.u.ecology_stats()[26]];
            // Whole native ticks at ordinary noon, no germination roll
            // forcing, stage edits, light injection or extra resources.
            for _ in 0..320{
                configure(false);a.u.tick();b.u.tick();
                assert_eq!(a.u.cells[leaf].species,Plant);assert_eq!(b.u.cells[leaf].species,Plant);
                assert_eq!(a.u.life_trial.as_ref().unwrap().positions[leaf],old_owner);
                assert_eq!(b.u.life_trial.as_ref().unwrap().positions[leaf],ca);
                assert_eq!(&a.u.ecology_stats()[25..=26],&ledger);
                assert_eq!(&b.u.ecology_stats()[25..=26],&ledger);
            }
            let t=b.u.life_trial.as_ref().unwrap();
            assert_eq!(t.records[sa].finish.map(|v|v.1),Some(lifecycle::Outcome::Germinated));
            assert!(t.records.iter().any(|r|r.parent==Some(sa)&&r.species==Plant&&r.living()));
            assert!(b.u.cells[leaf].ra>0&&a.u.cells[leaf].ra>0);
            a.u.life_trial.as_ref().unwrap().audit(&a.u);t.audit(&b.u);
            viability_count+=1;
        }else{assert_eq!(state(&a.u),state(&b.u));}
    }
    assert!(split_count>=2&&viability_count>=2,"the paid energy split must grow a stock-germinated seed and retain its original young leaf");
    for case in 1..=7 {
        for seed in [9,19,29,39,49,59,69,79] {
            let(a,_)=run(case,seed,false,0);let(b,split)=run(case,seed,true,0);
            assert!(split.is_none());assert_eq!(state(&a.u),state(&b.u));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        }
    }
}
