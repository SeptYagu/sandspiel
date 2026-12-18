//! Native-only parcel tracer. No field in a production world/save; no random draws.
//! A tag follows a real detritus cell, not individual dissolved molecules after it is soil.
use super::{botany::{water,nutrient},lifecycle::Outcome,Species,Universe};
use Species::*;
#[derive(Default)]
struct Parcel {
    group:String, end:usize, events:[u32;4], warm_bed:bool, donor:bool, wet_fertile:bool, near_fungus:bool,
}
pub(super) struct Tracker { at:Vec<Option<usize>>, lots:Vec<Parcel> }
pub(super) fn start(u:&mut Universe) {
    assert!(u.life_trial.is_some(),"tracker uses the same scalar movement path as LIFE identities");
    u.habitat.litter=Some(Tracker{at:vec![None;u.cells.len()],lots:vec![]});
    for i in 0..u.cells.len() {if u.cells[i].species==Organic {born(u,i,Organic,None,3);}}
}
pub(super) fn born(u:&mut Universe,i:usize,src:Species,cause:Option<Outcome>,class:usize) {
    let Some(t)=&mut u.habitat.litter else{return;};
    assert_eq!(u.cells[i].species,Organic);
    let group=match class {0=>format!("death/{src:?}/{:?}",cause.unwrap()),1=>format!("meal/{src:?}"),
        2=>"log".to_owned(),3=>"initial".to_owned(),_=>unreachable!()};
    let id=t.lots.len();
    assert!(t.at[i].replace(id).is_none(),"duplicate parcel deposit");
    t.lots.push(Parcel{group,..Default::default()});observe(u,i);
}
pub(super) fn observe(u:&mut Universe,i:usize) {
    if u.habitat.litter.is_none() {return;}
    let h=u.height as usize; let w=u.width as usize; let (x,y)=(i/h,i%h);
    let ns=[(y+1<h).then(||i+1),(x>0).then(||i-h),(x+1<w).then(||i+h),(y>0).then(||i-1)];
    let moist=|j:usize| u.temperatures[j]>0 && match u.cells[j].species {
        Soil=>u.cells[j].rb>0,Organic=>water(u.cells[j].ra)>0,_=>false
    };
    let warm=u.temperatures[i]>0;
    let near=warm && ns.iter().flatten().copied().any(moist);
    let below=warm && y+1<h && moist(i+1);
    let fertile=warm && water(u.cells[i].ra)>0 && nutrient(u.cells[i].ra)>0;
    let fungus=warm && ns.iter().flatten().any(|&j|u.cells[j].species==Fungus);
    let t=u.habitat.litter.as_mut().unwrap();let id=t.at[i].expect("untracked organic cell");
    let r=&mut t.lots[id]; r.warm_bed|=near;r.donor|=below;r.wet_fertile|=fertile;r.near_fungus|=fungus;
}
pub(super) fn used(u:&mut Universe,i:usize,route:usize) {
    if u.habitat.litter.is_none() {return;} observe(u,i);
    let t=u.habitat.litter.as_mut().unwrap();t.lots[t.at[i].unwrap()].events[route]+=1;
}
pub(super) fn finish(u:&mut Universe,i:usize,route:usize) {
    if u.habitat.litter.is_none(){return;} observe(u,i);
    let t=u.habitat.litter.as_mut().unwrap();let id=t.at[i].take().unwrap();assert_eq!(t.lots[id].end,0);t.lots[id].end=route;
}
pub(super) fn transfer(u:&mut Universe,i:usize,j:usize,swap:bool) {
    if u.habitat.litter.is_none(){return;}
    if !swap && u.cells[j].species==Organic {finish(u,j,4);}
    let t=u.habitat.litter.as_mut().unwrap();t.at.swap(i,j);
}
pub(super) fn audit(u:&Universe) {
    let t=u.habitat.litter.as_ref().unwrap();let mut seen=vec![false;t.lots.len()];
    for (&pos,c) in t.at.iter().zip(&u.cells) {
        assert_eq!(pos.is_some(),c.species==Organic,"parcel tag/real-world divergence");
        if let Some(id)=pos {assert!(!seen[id]);seen[id]=true;}
    }
    for (i,r) in t.lots.iter().enumerate(){assert_eq!(seen[i],r.end==0);}
}
pub(super) fn summary(u:&Universe)->std::collections::BTreeMap<String,[u64;17]> {
    // #0 deposits; 1..5 = standing/soil/mycelium/shoot/other;
    // 6..9 = adjacent moist ground/ground directly below/self wet+fertile/adjacent fungus (thawed);
    // 10..13 = digestion, germination withdrawal, funded immigrant, fungal water events;
    // 14 = parcels with any recorded biological use (incl water); 15 = mineralized before any such use;
    // 16 = mineralized before use DESPITE a thawed moist ground neighbor.
    let mut rows=std::collections::BTreeMap::new();
    for r in &u.habitat.litter.as_ref().unwrap().lots {
        let row=rows.entry(r.group.clone()).or_insert([0;17]); row[0]+=1;row[1+r.end]+=1;
        for (k,v) in [r.warm_bed,r.donor,r.wet_fertile,r.near_fungus].iter().enumerate(){row[6+k]+=u64::from(*v);}
        for (k,v) in r.events.iter().enumerate(){row[10+k]+=u64::from(*v);}
        let reuse=r.events.iter().any(|&x|x>0)||matches!(r.end,2|3);
        row[14]+=u64::from(reuse);row[15]+=u64::from(!reuse && r.end==1);
        row[16]+=u64::from(!reuse && r.end==1 && r.warm_bed);
    }rows
}
#[test]
fn dry_and_frozen_litter_do_not_become_soil_merely_by_being_old() {
    use super::{scenarios::Scenario,soil,botany, lifetime::Trial};
    for (temp,subwater,decays) in [(20,3,true),(20,0,false),(-5,3,false)] {
        let mut s=Scenario::new(1,3);
        s.set_with(0,1,Organic,botany::pack(0,4),0);s.set_with(0,2,Soil,4,subwater);
        s.u.temperatures.fill(temp);Trial::start(&mut s.u,false);start(&mut s.u);
        let original=s.u.ecology_stats()[25..=26].to_vec();
        for step in 0..=soil::DECAY_DONE as u32 {s.u.simulation_ticks=step*64;soil::step(&mut s.u);}
        audit(&s.u);let vals=summary(&s.u)["initial"];
        assert_eq!(vals[2],u64::from(decays));assert_eq!(vals[1],u64::from(!decays));
        assert_eq!(vals[15],u64::from(decays));assert_eq!(vals[6],u64::from(decays));assert_eq!(s.u.ecology_stats()[25..=26],original);
    }
}

/// Standing litter, parcels already reused, parcels not used, and retained minerals.
pub(super) fn stock(u:&Universe)->(usize,usize,usize,u64) {
    let t=u.habitat.litter.as_ref().unwrap();let mut standing=0;let mut used=0;let mut n=0;
    for (i,id) in t.at.iter().enumerate() {if let Some(id)=id {
        standing+=1;used+=usize::from(t.lots[*id].events.iter().any(|x|*x>0));
        n+=u64::from(nutrient(u.cells[i].ra));
    }}
    (standing,used,standing-used,n)
}

#[test]
fn retention_has_a_finite_clock_and_preserves_soil_return_in_wet_dry_and_ice() {
    use super::{scenarios::Scenario,soil,botany,lifetime::Trial};
    for (temp,wet) in [(18,3),(18,0),(-4,3)] {
        let mut turns=[None,None];
        for (arm,slow) in [false,true].iter().enumerate() {
            let mut s=Scenario::new(1,3);s.set_with(0,1,Organic,botany::pack(0,4),0);
            s.set_with(0,2,Soil,4,wet);s.u.temperatures.fill(temp);
            Trial::start(&mut s.u,false);start(&mut s.u);s.u.habitat.retain_litter=*slow;
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            for n in 1..=8*32*96+32 {
                s.u.simulation_ticks=n;
                if n%8==0 {soil::step(&mut s.u);}
                if s.u.cells[1].species==Soil {
                    assert_eq!(s.u.cells[1].ra,4); turns[arm]=Some(n);break;
                }
            }
            audit(&s.u);assert_eq!(s.u.ecology_stats()[25..=26],ledger);
        }
        if wet>0 && temp>0 {assert_eq!(turns,[Some(6144),Some(24576)]);}
        else {assert_eq!(turns,[None,None]);}
    }
}
