// Exact terminal detachment evidence, compiled only within lifetime's test module.
use super::*;
use std::{collections::BTreeMap,sync::OnceLock};
use crate::Species::{Empty,Soil,Organic,Water,Steam,Cloud,Fire,Lava};

fn recording()->bool {
    static ENABLED:OnceLock<bool>=OnceLock::new();
    *ENABLED.get_or_init(||std::env::var("GRASS18_OBSERVE").as_deref()==Ok("1"))
}
fn settled_support(u:&Universe,i:usize)->bool {
    let h=u.height as usize;
    match u.cells[i].species {
        Soil=>i%h+1<h&&!matches!(u.cells[i+1].species,Empty|Water|Steam|Cloud|Fungus),
        Organic=>i%h+1<h&&!matches!(u.cells[i+1].species,Empty|Fungus),
        _=>false,
    }
}
fn physically_wet_fertile(u:&Universe,i:usize)->bool {
    let c=u.cells[i];
    match c.species {
        Soil=>c.ra>0&&c.rb>0,
        Organic=>botany::water(c.ra)>0&&botany::nutrient(c.ra)>0,
        _=>false,
    }
}
fn thermal_danger(u:&Universe,i:usize)->bool {
    let (w,h)=(u.width as usize,u.height as usize);
    let (x,y)=(i/h,i%h);
    [y.checked_sub(1).map(|_|i-1),(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
        (x+1<w).then(||i+h)].iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava))
}
fn local_floor(u:&Universe,i:usize,claims:&[u32])->&'static str {
    let h=u.height as usize;
    let y=i%h;
    if u.temperatures[i] < -12 || u.temperatures[i]>55 || thermal_danger(u,i) {return "hard_hazard";}
    if y+1>=h {return "boundary";}
    let dst=i+1;
    if matches!(u.cells[dst].species,Soil|Organic) {return "immediate_floor";}
    if u.cells[dst].species==Plant {return "over_unrooted_tissue";}
    if u.cells[dst].species!=Empty {return "sealed_lower_face";}
    if y+2>=h {return "boundary";}
    let first=(i+2..i+(h-y)).find(|&j|u.cells[j].species!=Empty);
    let Some(bed)=first else {return "no_floor";};
    if !matches!(u.cells[bed].species,Soil|Organic) {return "no_rootable_floor";}
    if bed!=i+2 {return "deep_rootable_floor";}
    if u.temperatures[bed]<=0 {return "frozen_floor";}
    if !physically_wet_fertile(u,bed) {return "dry_or_infertile_floor";}
    if !settled_support(u,bed) {return "unstable_floor";}
    if thermal_danger(u,dst)||!(-12..=55).contains(&u.temperatures[dst]) {return "unsafe_landing";}
    if claims.chunks_exact(3).any(|r|r[0] as usize==i||r[0] as usize==dst) {return "bank_claim";}
    "safe_single_vertical_step"
}

pub(crate) fn examine(u:&Universe,plants:&[usize],rooted:&[bool]) {
    if !recording(){return;}
    let Some(t)=u.life_trial.as_ref() else{return;};
    let mut losing=BTreeMap::new();
    for &i in plants {
        if rooted[i] {continue;}
        let Some(id)=t.positions[i] else {continue;};
        let child=&t.records[id];
        if child.species!=Plant||child.arrival {continue;}
        let Some(seed)=child.parent else{continue;};
        let s=&t.records[seed];
        if s.species!=Seed||s.arrival||s.finish!=Some((child.birth,Outcome::Germinated)){continue;}
        let Some(mother)=s.parent else {continue;};
        let parent=&t.records[mother];
        if parent.species!=Plant||parent.arrival||parent.parent.is_some(){continue;}
        let q=losing.entry(id).or_insert((0usize,i,mother,seed));
        q.0+=1;q.1=i;
    }
    if losing.is_empty(){return;}
    let claims=u.shared_bed_checkpoint();
    let h=u.height as usize;
    for (id,(total,last,mother,seed)) in losing {
        let child=&t.records[id];
        if total!=child.parts[0] {continue;}
        assert!(child.finish.is_none()&&child.living());
        let floor=local_floor(u,last,&claims);
        assert_ne!(floor,"immediate_floor","existing root in initial pre-detachment graph");
        let age=u.simulation_ticks-child.birth;
        let young=matches!(lifecycle::stage_at(u,last),lifecycle::Stage::Young);
        let eligible=young&&total==1&&floor=="safe_single_vertical_step";
        println!("GRASS18_DETACHED id={} mother={} seed={} route={} tick={} age={} organs={} x={} y={} young={} floor={} eligible={}",
            id,mother,seed,child.grass_parked_birth,u.simulation_ticks,age,total,last/h,last%h,
            u8::from(young),floor,u8::from(eligible));
    }
}

// Hash what ordinary simulation used; output does not save or change any state.
pub(super) fn state(u:&Universe)->u64 {
    fn mix(d:&mut u64,bytes:&[u8]) {
        for &b in bytes {*d=(*d^u64::from(b)).wrapping_mul(1099511628211);}
    }
    let mut d=14695981039346656037u64;
    for c in &u.cells {mix(&mut d,&[c.species as u8,c.ra,c.rb,c.clock]);}
    for value in &u.temperatures {mix(&mut d,&value.to_le_bytes());}
    for value in &u.birth {mix(&mut d,&value.to_le_bytes());}
    let rng=u.simulation_random_state();
    let weather=u.weather_checkpoint();
    let bank=u.shared_bed_checkpoint();
    for a in [&rng,&bank] {
        mix(&mut d,&(a.len() as u64).to_le_bytes()); for value in a {mix(&mut d,&value.to_le_bytes());}
    }
    mix(&mut d,&(weather.len() as u64).to_le_bytes());
    for value in weather {mix(&mut d,&value.to_le_bytes());}
    mix(&mut d,&u.simulation_ticks.to_le_bytes());
    d
}

#[test]
fn grass18_detach_audit_geometry_micro() {
    let (h,x,y)=(10,2,2);
    let mut s=Scenario::new(5,h);
    s.set_with(x,y,Plant,55,botany::pack(1,1));
    s.set_with(x,y+2,Soil,2,3);
    s.set(x,y+3,Species::Stone);
    let i=x*h+y;
    s.u.temperatures[i]=12;s.u.temperatures[i+1]=12;s.u.temperatures[i+2]=12;
    assert_eq!(local_floor(&s.u,i,&[]),"safe_single_vertical_step");
    assert_eq!(local_floor(&s.u,i,&[i as u32,0,0]),"bank_claim");
    assert_eq!(local_floor(&s.u,i,&[(i+1) as u32,0,0]),"bank_claim");
    s.u.temperatures[i+2]=0;
    assert_eq!(local_floor(&s.u,i,&[]),"frozen_floor");
    s.u.temperatures[i+2]=12;s.u.cells[i+2].rb=0;
    assert_eq!(local_floor(&s.u,i,&[]),"dry_or_infertile_floor");
    s.u.cells[i+2].rb=3;
    s.set(x,y+3,Empty);
    assert_eq!(local_floor(&s.u,i,&[]),"unstable_floor");
    s.set(x,y+2,Empty);s.set_with(x,y+3,Soil,2,3);
    assert_eq!(local_floor(&s.u,i,&[]),"deep_rootable_floor");
    s.set(x,y+1,Water);
    assert_eq!(local_floor(&s.u,i,&[]),"sealed_lower_face");
    s.set(x,y+1,Plant);
    assert_eq!(local_floor(&s.u,i,&[]),"over_unrooted_tissue");
    s.set_with(x,y+1,Soil,2,3);
    assert_eq!(local_floor(&s.u,i,&[]),"immediate_floor");
    s.set(x+1,y,Fire);
    assert_eq!(local_floor(&s.u,i,&[]),"hard_hazard");
}
