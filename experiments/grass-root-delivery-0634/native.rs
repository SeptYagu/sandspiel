//! Test-only event joins. This module cannot modify Universe or consume RNG.
use super::{Outcome, Trial};
use super::super::{botany, climate, Cell, Species, Universe};
use self::Species::{Empty,Fungus,Mite,Organic,Plant,Seed,Soil,Stone,Wall,Water};
use serde::Serialize;
use serde_json::{json, Value};
use std::{cell::RefCell, collections::{BTreeMap,HashSet},fs,path::PathBuf};
const DAY:u32=climate::DAY_TICKS;
const START:u32=15*DAY;
const LAST:u32=28*DAY;
const FOLLOW:u32=7*DAY;

#[derive(Clone,Copy,Serialize)]
struct Debit { owner:usize, at:usize, via:usize, before:u8, after:u8 }
#[derive(Clone,Copy,Serialize)]
struct Flow { mid:usize, donor:usize, donor_before:u8, donor_after:u8, take:Option<Debit> }
#[derive(Clone,Copy)]
struct Dry { owner:usize, iso:bool, only_mid:bool, no_source:bool }
#[derive(Serialize)]
struct Entry {
    owner:usize, germinated:u32, tick:u32, at:usize, due:u32,
    flow:Option<Flow>, isolated:bool, only_mid:bool, no_source:bool,
    light:u8, temperature:i16, pre_energy:u8, gain:u8, tissue_before_photo:u8,
    tissue_after_photo:u8, donor_remaining:Option<u8>, path_retained:bool,
    fed:bool, surplus_missed:bool, outcome:Option<Fate>,
}
#[derive(Serialize)]
struct Fate { tick:u32, alive:bool, rooted:bool, edible:bool, death:Option<(u32,Outcome)> }
#[derive(Default)]
struct Watch {
    enabled:bool, tick:Option<u32>, m:BTreeMap<usize,Flow>, dry:BTreeMap<usize,Dry>,
    rows:BTreeMap<usize,Entry>, due:BTreeMap<u32,Vec<usize>>, pending_miss:Vec<usize>,
}
thread_local! { static W:RefCell<Watch>=RefCell::new(Watch::default()); }
fn start(enabled:bool){W.with(|s|*s.borrow_mut()=Watch{enabled,..Watch::default()});}
fn in_window(t:u32)->bool{(START..=LAST).contains(&t)}
fn phase(u:&Universe,f:impl FnOnce(&mut Watch)){
    if !in_window(u.simulation_ticks) {return;}
    W.with(|a| {
        let mut w=a.borrow_mut(); if !w.enabled {return;}
        if w.tick!=Some(u.simulation_ticks){
            w.tick=Some(u.simulation_ticks);w.m.clear();w.dry.clear();
        }
        f(&mut w);
    });
}
fn owner(u:&Universe,i:usize)->Option<usize>{
    u.life_trial.as_ref().and_then(|t|t.positions[i])
}
fn g2(t:&Trial,id:usize)->bool{
    // Exactly start seed -> G1 Plant -> independent local seed -> G2 Plant.
    fn parents(t:&Trial,id:usize)->Option<usize>{
        let r=t.records.get(id)?;
        if r.species!=Plant || r.arrival {return None;}
        let seed=t.records.get(r.parent?)?;
        if seed.species!=Seed||seed.arrival||seed.finish!=Some((r.birth,Outcome::Germinated)){return None;}
        r.parent
    }
    let Some(a)=parents(t,id) else{return false;};
    let Some(g1)=t.records[a].parent else{return false;};
    let Some(s0)=parents(t,g1) else{return false;};
    let s=&t.records[s0];
    s.parent.is_none()&&s.birth==0
}
fn near(u:&Universe,i:usize)->[Option<usize>;4]{
    let h=u.height as usize;let (x,y)=(i/h,i%h);
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
     (x+1<u.width as usize).then(||i+h),y.checked_sub(1).map(|_|i-1)]
}
fn warm(u:&Universe,i:usize)->bool{
    u.cells[i].species==Soil&&u.temperatures[i]>0
}
fn isolated(u:&Universe,p:usize)->bool{
    near(u,p).iter().flatten().all(|&i|u.cells[i].species!=Plant)
}
// Match existing ordinary reachable wet faces, not just the tagged mid-layer.
fn supply(u:&Universe,p:usize,mid:usize)->(bool,bool){
    let mut any=false;let mut tagged=false;let mut extra=false;
    let mut note=|i:usize|{any=true;if i==mid{tagged=true;}else{extra=true;}};
    for &j in near(u,p).iter().flatten(){
        if !warm(u,j){continue;}
        if u.cells[j].rb>0 {note(j);}
        else {
            for &k in near(u,j)[..3].iter().flatten(){
                if warm(u,k)&&u.cells[k].rb>0{note(k);}
            }
        }
    }
    (tagged&&!extra,!any)
}
pub(crate) fn capillary(u:&Universe,mid:usize,donor:usize){
    // Called after stock debit/credit. Its sole new unit can be identified
    // only if the original receiver contained zero and no geometry is skipped.
    if !in_window(u.simulation_ticks){return;}
    let h=u.height as usize;
    if mid%h<2||u.cells[mid].rb!=1 {return;}
    let (p,top)=(mid-2,mid-1);
    if u.cells[p].species!=Plant||botany::water(u.cells[p].rb)!=0||
        !warm(u,top)||u.cells[top].rb!=0{return;}
    phase(u,|w|{
        let Some(t)=u.life_trial.as_ref() else{return;};
        if !t.positions[p].is_some_and(|id|!w.rows.contains_key(&id)&&g2(t,id)){return;}
        assert_eq!(donor,mid+1);
        assert!(warm(u,mid)&&warm(u,donor));
        let rem=u.cells[donor].rb;
        assert!((1..=5).contains(&rem));
        assert!(w.m.insert(mid,Flow{mid,donor,donor_before:rem+1,donor_after:rem,take:None}).is_none());
    });
}
pub(crate) fn before_transport(u:&Universe,p:usize){
    if !in_window(u.simulation_ticks)||botany::water(u.cells[p].rb)!=0 {return;}
    phase(u,|w|{
        let h=u.height as usize;
        if p%h+1>=h||!warm(u,p+1){return;}
        let Some(t)=u.life_trial.as_ref() else{return;};
        let Some(id)=t.positions[p] else{return;};
        if w.rows.contains_key(&id)||!g2(t,id){return;}
        let (only_mid,no_source)=supply(u,p,p+2);
        assert!(w.dry.insert(p,Dry{owner:id,iso:isolated(u,p),only_mid,no_source}).is_none());
    });
}
pub(crate) fn uptake(u:&Universe,p:usize,via:usize,src:usize,after:u8){
    // Both ordinary direct and ordinary connected Soil branches arrive here
    // after donor debit. 'after' is the stock next pack in that same iteration.
    phase(u,|w|{
        let Some(m)=w.m.get_mut(&src) else{return;};
        if u.cells[src].rb!=0||m.take.is_some(){return;}
        let Some(id)=owner(u,p)else{return;};
        let before=botany::water(u.cells[p].rb);
        assert_eq!(after,before+1);
        m.take=Some(Debit{owner:id,at:p,via,before,after});
    });
}
pub(crate) fn photo(u:&Universe,p:usize,lit_suitable:bool,light:u8,e0:u8,e1:u8,a0:u8,a1:u8){
    if !lit_suitable||!in_window(u.simulation_ticks){return;}
    phase(u,|w|{
        let Some(dry)=w.dry.get(&p).copied() else{return;};
        if owner(u,p)!=Some(dry.owner)||w.rows.contains_key(&dry.owner){return;}
        let h=u.height as usize;
        let flow=(p%h+3<h).then(||w.m.get(&(p+2)).copied()).flatten();
        let path_retained=p%h+3<h && (1..=3).all(|a|warm(u,p+a))&&u.cells[p+1].rb==0;
        let donor_remaining=path_retained.then(||u.cells[p+3].rb);
        let isolation=dry.iso&&isolated(u,p);
        let same=flow.and_then(|f|f.take).is_some_and(|t|
            t.owner==dry.owner&&t.at==p&&t.via==p+1&&t.before==0&&t.after==1);
        let gain=e1.saturating_sub(e0);
        let fed=isolation&&dry.only_mid&&path_retained&&same&&a0==1&&gain>0;
        if fed {
            assert!(if a1==0 {gain==24} else {a1==1&&(1..=8).contains(&gain)});
        }
        let surplus_missed=isolation&&dry.no_source&&path_retained&&a0==0&&
            flow.is_some_and(|f|f.donor_before>=3&&f.take.is_some_and(|t|t.owner!=dry.owner))&&
            donor_remaining.is_some_and(|v|v>=2);
        assert!(!fed||!surplus_missed);
        let tick=u.simulation_ticks;let due=tick+FOLLOW;
        let germinated=u.life_trial.as_ref().unwrap().records[dry.owner].birth;
        w.rows.insert(dry.owner,Entry{owner:dry.owner,germinated,tick,at:p,due,flow,
            isolated:isolation,only_mid:dry.only_mid,no_source:dry.no_source,light,temperature:u.temperatures[p],
            pre_energy:e0,gain,tissue_before_photo:a0,tissue_after_photo:a1,donor_remaining,path_retained,
            fed,surplus_missed,outcome:None});
        if surplus_missed {w.pending_miss.push(dry.owner);}
        w.due.entry(due).or_default().push(dry.owner);
    });
}
fn follow(u:&Universe){
    W.with(|x|{
        let mut w=x.borrow_mut();let now=u.simulation_ticks;
        for id in std::mem::take(&mut w.pending_miss){
            let row=w.rows.get_mut(&id).unwrap();assert_eq!(row.tick,now);
            let p=row.at;
            let retained=owner(u,p)==Some(id)&&u.cells[p].species==Plant&&
                botany::water(u.cells[p].rb)==0&&(1..=3).all(|a|warm(u,p+a))&&
                u.cells[p+1].rb==0&&u.cells[p+2].rb==0;
            row.donor_remaining=retained.then(||u.cells[p+3].rb);
            row.surplus_missed=retained&&row.donor_remaining.is_some_and(|v|v>=2);
        }
        let Some(ids)=w.due.remove(&now)else{return;};
        let t=u.life_trial.as_ref().unwrap();
        let mut rooted=BTreeMap::<usize,(bool,bool)>::new();
        let id_set=ids.iter().copied().collect::<HashSet<_>>();
        // Conservative edible-same-owner: one cell must itself contact solid
        // bed, avoiding an unrelated neighboring family's support graph.
        for (p,k) in t.positions.iter().enumerate(){
            let Some(k)=*k else{continue;};
            if !id_set.contains(&k)||u.cells[p].species!=Plant {continue;}
            let ns=near(u,p);
            if ns[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)) {
                let v=rooted.entry(k).or_default();
                v.0=true;
                v.1|=u.cells[p].ra>=46&&ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus));
            }
        }
        for id in ids{
            let original=&t.records[id];
            assert!(g2(t,id));let (r,e)=rooted.get(&id).copied().unwrap_or_default();
            let row=w.rows.get_mut(&id).unwrap();assert_eq!(now,row.due);assert!(row.outcome.is_none());
            assert!(!r||original.living());
            row.outcome=Some(Fate{tick:now,alive:original.living(),rooted:r,edible:e,death:original.finish});
        }
    });
}
fn results()->Value{
    W.with(|x|{let w=x.borrow();assert!(w.due.is_empty());
        assert!(w.rows.values().all(|r|r.outcome.is_some()));
        json!(w.rows.values().collect::<Vec<_>>())})
}


use super::super::scenarios::Scenario;
fn number(v:&Value,k:&str)->usize {v[k].as_u64().unwrap() as usize}
#[test]
#[ignore]
fn root_delivery_0634_native() {
    let dir=PathBuf::from(std::env::var("RD_FIXTURE").unwrap());
    let mode=std::env::var("RD_OBSERVE").unwrap();
    assert!(matches!(mode.as_str(),"on"|"off"));
    start(mode=="on");
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let bytes=fs::read(dir.join("cells.bin")).unwrap();
    let heat=fs::read(dir.join("heat.bin")).unwrap();
    let n=number(&m,"size");assert!(n==300||n==450);
    assert_eq!((bytes.len(),heat.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected stock map material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    assert!(s.u.test_partial_leaf_grazing&&s.u.test_root_contiguous_reach&&s.u.test_generous_ecology);
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(number(&m,"rngSeed") as u32);
    let initial=s.u.ecology_stats();
    assert_eq!((initial[Plant as usize],initial[Mite as usize],initial[Fungus as usize]),(0,0,0));
    assert_eq!((initial[25] as usize,initial[26] as usize,initial[Seed as usize] as usize),
        (number(&m,"water"),number(&m,"mineral"),number(&m,"seeds")));
    Trial::start(&mut s.u,false);
    let initial_seed_ids:HashSet<_>=s.u.life_trial.as_ref().unwrap().records.iter().enumerate()
        .filter(|(_,r)|r.species==Seed).map(|(i,_)|i).collect();
    assert_eq!(initial_seed_ids.len(),number(&m,"seeds"));
    let mut start_rooted=HashSet::new();
    let mut successor_rooted=HashSet::new();
    let mut prior_rooted_gen2=HashSet::new();
    let mut previous_meals=0u32;
    for day in 0..=35u32 {
        if day>0 {
            for _ in 0..DAY {
                s.u.tick();
                if mode=="on"&&s.u.simulation_ticks%8==0 {follow(&s.u);}
            }
        }
        let t=s.u.life_trial.as_ref().unwrap();
        t.audit(&s.u);
        let now=s.u.simulation_ticks;
        assert_eq!(now,day*DAY);
        let e=s.u.ecology_stats();
        let water_compartments=s.u.ecology_water_ledger();
        assert_eq!(water_compartments.iter().sum::<u32>(),e[25]);
        assert_eq!(&e[25..=26],&initial[25..=26]);
        let mut generation=vec![0u16;t.records.len()];
        for (i,r) in t.records.iter().enumerate() {
            if r.species!=Plant||r.arrival {continue;}
            let Some(seed)=r.parent else {continue;};
            let q=&t.records[seed];
            if q.species!=Seed||q.arrival||q.finish!=Some((r.birth,Outcome::Germinated)) {continue;}
            if initial_seed_ids.contains(&seed) {generation[i]=1;continue;}
            let Some(parent)=q.parent else {continue;};
            if generation[parent]!=0 {generation[i]=generation[parent]+1;}
        }
        let bed=|i:usize|matches!(s.u.cells[i].species,Soil|Species::Organic);
        let offsets=|i:usize| {
            let (x,y)=(i/n,i%n);
            [(y+1<n).then(||i+1),x.checked_sub(1).map(|_|i-n),
             (x+1<n).then(||i+n),y.checked_sub(1).map(|_|i-1)]
        };
        let rooted:HashSet<_>=t.positions.iter().enumerate().filter_map(|(i,&id)|{
            (s.u.cells[i].species==Plant &&
                offsets(i)[..3].iter().flatten().any(|&k|bed(k))).then_some(id).flatten()
        }).collect();
        let rooted_edible=t.positions.iter().enumerate().filter(|&(i,&id)|{
            let c=s.u.cells[i];
            c.species==Plant && c.ra>=46 && id.is_some_and(|k|rooted.contains(&k)) &&
            offsets(i).iter().flatten().any(|&k|matches!(s.u.cells[k].species,Species::Empty|Mite|Fungus))
        }).count();
        for &id in &rooted {
            if generation[id]==1 {start_rooted.insert(id);}
            if generation[id]>=2 {successor_rooted.insert(id);}
        }
        let alive_gen1=t.records.iter().enumerate().filter(|(i,r)|generation[*i]==1&&r.living()).count();
        let alive_gen2=t.records.iter().enumerate().filter(|(i,r)|generation[*i]>=2&&r.living()).count();
        let today_rooted_gen2:HashSet<_>=rooted.iter().copied().filter(|&id|generation[id]>=2).collect();
        let rooted_gen2=today_rooted_gen2.len();
        let rooted_gen2_consecutive=prior_rooted_gen2.intersection(&today_rooted_gen2).count();
        prior_rooted_gen2=today_rooted_gen2;
        let initial_seed_germinations=generation.iter().filter(|&&g|g==1).count();
        let natural_seeds=t.records.iter().filter(|a|a.species==Seed&&!a.arrival&&
            a.parent.is_some_and(|k|generation[k]>0)).count();
        let (mut f1,mut f1_day,mut mites,mut fungi,mut fungal_births)=(0usize,0usize,0usize,0usize,0usize);
        for a in &t.records {
            if a.species==Mite {
                mites+=usize::from(a.living());
                if !a.arrival && a.parent.is_some_and(|k|t.records[k].species==Mite&&t.records[k].arrival) {
                    f1+=1;
                    f1_day+=usize::from(a.finish.map_or(now,|v|v.0)-a.birth>=DAY);
                }
            }
            if a.species==Fungus {
                fungi+=usize::from(a.living());
                fungal_births+=usize::from(!a.arrival&&a.parent.is_some());
            }
        }
        let cum_meals=s.u.test_fauna_tally[0];
        let meals=cum_meals.checked_sub(previous_meals).unwrap();
        previous_meals=cum_meals;
        println!("ROOTDEL_DAY {}",json!({"day":day,"tick":now,
            "water":e[25],"mineral":e[26],"rooted_edible":rooted_edible,"alive_gen1":alive_gen1,
            "alive_gen2":alive_gen2,"rooted_gen2":rooted_gen2,"rooted_gen2_consecutive":rooted_gen2_consecutive,
            "initial_seed_germinations":initial_seed_germinations,"established_gen1_ids":start_rooted.len(),
            "established_gen2_ids":successor_rooted.len(),"true_new_family_seeds":natural_seeds,
            "mite_meals":meals,"mites_alive":mites,"active_mite_f1":f1,"mite_f1_one_day":f1_day,
            "fungi_alive":fungi,"fungal_births":fungal_births}));
    }
    println!("ROOTDEL_OUTCOMES {}",results());
    let mut state=Vec::with_capacity(8*n*n);
    for c in &s.u.cells {state.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);}
    for &v in &s.u.temperatures {state.extend_from_slice(&v.to_le_bytes());}
    for &v in &s.u.birth {state.extend_from_slice(&v.to_le_bytes());}
    state.extend(serde_json::to_vec(&json!({
        "tick":s.u.simulation_ticks(),"rng":s.u.simulation_random_state(),
        "weather":s.u.weather_checkpoint(),"bank":s.u.shared_bed_checkpoint(),
        "grass":s.u.grass_germination_observation(),"births":s.u.animal_birth_observation(),
        "deaths":s.u.animal_death_observation(),"ecology":s.u.ecology_stats(),
        "parts":s.u.ecology_water_ledger(),"lineages":s.u.life_trial.as_ref().unwrap(),
    })).unwrap());
    fs::write(std::env::var("RD_OUT_STATE").unwrap(),state).unwrap();
}

fn micro(d:u8,freeze:bool,blocked:bool,rival:bool,light:u8)->(Scenario,usize){
    let mut s=Scenario::new(7,7);
    let (p,a,r)=(s.idx(3,1),s.idx(1,1),s.idx(2,3));
    s.set(1,1,Seed);
    Trial::start(&mut s.u,false);
    super::germinate(&mut s.u,a,None);
    s.set(1,1,Plant);
    super::grow(&mut s.u,a,p,Seed,true);
    s.set(3,1,Seed);
    super::germinate(&mut s.u,p,None);
    s.set_with(3,1,Plant,42,0);
    s.u.birth[p]=super::lifecycle::stamp(0);
    s.soil(3,2,4,4,0,4);
    s.soil(3,4,4,5,d,4);
    s.set(3,5,Wall);
    if freeze{s.u.temperatures[p+2]=-1;}
    if blocked{s.set(3,2,Stone);}
    if rival {
        s.set_with(2,3,Plant,42,0);
        s.u.life_trial.as_mut().unwrap().register(r,Plant,0,None);
    }
    s.u.simulation_ticks=START;s.u.thermal_tick=START as u8;
    s.u.temperatures[p]=18;
    let before=s.u.ecology_stats();
    start(true);
    super::super::soil::step(&mut s.u);
    botany::transport(&mut s.u);
    botany::step_cell(&mut s.u,3,1,light);
    follow(&s.u);
    assert_eq!(before[25..=26],s.u.ecology_stats()[25..=26]);
    (s,p)
}
#[test]
fn root_delivery_0634_micro_positive_and_identity(){
    let (mut s,p)=micro(2,false,false,false,100);
    let who=owner(&s.u,p).unwrap();
    W.with(|w|{let w=w.borrow();let e=&w.rows[&who];assert!(e.fed);
        assert_eq!(e.flow.unwrap().take.unwrap().owner,who);
        assert_eq!(e.flow.unwrap().donor_before,2);});
    super::lost(&mut s.u,p,Outcome::Eaten);
    s.set(3,1,Empty);
    super::arrive(&mut s.u,p,Plant);
    s.set_with(3,1,Plant,90,0);
    assert_ne!(owner(&s.u,p),Some(who));
    s.u.simulation_ticks=START+FOLLOW;
    follow(&s.u);
    W.with(|w|{let w=w.borrow();let f=w.rows[&who].outcome.as_ref().unwrap();
        assert!(!f.edible&&!f.alive);assert_eq!(f.death,Some((START,Outcome::Eaten)));});
}
#[test]
fn root_delivery_0634_micro_negatives(){
    for (d,freeze,blocked,light) in [(1,false,false,100),(3,true,false,100),(3,false,true,100),(3,false,false,0)] {
        let _=micro(d,freeze,blocked,false,light);
        W.with(|w|assert!(w.borrow().rows.values().all(|e|!e.fed&&!e.surplus_missed)));
    }
    let (s,p)=micro(3,false,false,true,100);
    let who=owner(&s.u,p).unwrap();
    W.with(|w|{let w=w.borrow();let e=&w.rows[&who];assert!(!e.fed&&e.surplus_missed);
        assert_ne!(e.flow.unwrap().take.unwrap().owner,who);});
}
