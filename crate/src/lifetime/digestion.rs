//! Native litter/wood feeding diagnostic. No mutation of an active world or its RNG.
use super::{checkpoint::{advance,bytes,digest,ledger,State},*};
use std::{cell::RefCell,collections::BTreeMap};

#[derive(Default, serde::Serialize, Debug)]
struct Bite {
    count:u32,
    gained:u32,
    lost:u32,
    full_waste:u32,
    // Wood: water moved into the newly made litter. Litter: decay units spent.
    substrate_cost:u32,
}

impl Bite {
    fn record(&mut self,energy:u8,offer:u8,cost:u8) {
        assert!(energy<=100);
        let gained=offer.min(100-energy);
        self.count+=1;
        self.gained+=gained as u32;
        self.lost+=(offer-gained) as u32;
        self.full_waste+=u32::from(gained==0);
        self.substrate_cost+=cost as u32;
    }
}

#[derive(Default)]
struct Observer {
    counts:BTreeMap<(usize,u32),[Bite;2]>,
    sites:BTreeMap<usize,BTreeMap<usize,u32>>,
    direct_wood:BTreeMap<(usize,usize),(u32,u8)>,
    last:BTreeMap<usize,u32>,
}

thread_local! {
    static OBS:RefCell<Option<Observer>> = const {RefCell::new(None)};
    static TRIAL_WOOD_RELEASE:RefCell<Option<(u32,Vec<usize>)>> = const {RefCell::new(None)};
}

pub(crate) fn observe(u:&Universe,position:usize,substrate:usize,energy:u8,kind:usize,offer:u8,cost:u8) {
    OBS.with(|store| {
        let mut store=store.borrow_mut();
        let Some(obs)=store.as_mut() else {return;};
        let Some(t)=u.life_trial.as_ref() else {return;};
        let id=t.positions[position].expect("fungal tissue should have an identity");
        let founder=&t.records[id];
        assert_eq!(founder.species,Fungus);
        if founder.parent.is_some() || founder.arrival {return;}
        assert!(founder.finish.is_none());
        let day=(u.simulation_ticks-founder.birth)/DAY_TICKS;
        obs.counts.entry((id,day)).or_default()[kind].record(energy,offer,cost);
        obs.sites.entry(id).or_default().insert(substrate,u.simulation_ticks);
        if kind==0 {
            obs.direct_wood.entry((id,substrate)).or_insert((u.simulation_ticks,offer.min(100-energy)));
        }
        obs.last.insert(id,u.simulation_ticks);
    });
}

fn fixture(seed:u32,off:bool,start:u32)->Scenario {
    // Same matched food + water layout as prior founder contact diagnostics.
    use super::super::Species::{Empty,Plant,Soil,Wood};
    let mut s=seasonal_basin(seed,off,start);
    s.u.life_trial=None;
    let locations=[(6,7),(14,15),(22,23),(30,29)];
    for (x,_) in locations {
        assert_eq!(s.u.cells[s.idx(x,17)].species,Empty);
        s.set(x,17,Fungus);
    }
    let before=ledger(&s.u);
    let rng=s.u.simulation_random_state();
    let weather=s.u.weather_checkpoint();
    for (x,near_water) in locations {
        for ((x0,y0),(x1,y1),a,b) in [
            ((x-2,18),(x,18),Wood,Plant),
            ((x+2,19),(near_water,17),Soil,Empty)
        ] {
            let (i,j)=(s.idx(x0,y0),s.idx(x1,y1));
            assert_eq!((s.u.cells[i].species,s.u.cells[j].species),(a,b));
            s.u.cells.swap(i,j);
            s.u.temperatures.swap(i,j);
        }
    }
    assert_eq!(ledger(&s.u),before,"relocation must keep the initial budget");
    assert_eq!(s.u.simulation_random_state(),rng);
    assert_eq!(s.u.weather_checkpoint(),weather);
    Trial::start(&mut s.u,off);
    s
}

#[test]
fn fungal_digestion_counts_only_applied_energy_and_resource_spent() {
    let mut b=Bite::default();
    b.record(30,26,1);
    b.record(95,26,1);
    b.record(100,26,0);
    assert_eq!([b.count,b.gained,b.lost,b.full_waste,b.substrate_cost],[3,31,47,1,2]);
}

#[test]
#[ignore]
fn fungal_founder_digestion_ledger_matched() {
    let season:usize=std::env::var("LIFE_FLUX_SEASON").unwrap().parse().unwrap();
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut measured=fixture(seed,off,start);
            let mut control=fixture(seed,off,start);
            let budget=ledger(&control.u);
            assert_eq!(digest(&bytes(&State::capture(&measured.u))),digest(&bytes(&State::capture(&control.u))));
            OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
            advance(&mut measured,start+8*DAY_TICKS,&budget);
            let mut observed=OBS.with(|o|o.take().unwrap());
            advance(&mut control,start+8*DAY_TICKS,&budget);
            let exact=digest(&bytes(&State::capture(&measured.u)));
            assert_eq!(exact,digest(&bytes(&State::capture(&control.u))),"observer changed state");
            let trial=measured.u.life_trial.as_ref().unwrap();
            let founders:Vec<_>=trial.records.iter().enumerate().filter_map(|(id,f)| {
                if f.species!=Fungus || f.parent.is_some() || f.arrival {return None;}
                let (end,cause)=f.finish.map_or((measured.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                let days:Vec<_>=(0..=8).filter_map(|d|observed.counts.remove(&(id,d))
                    .map(|day|serde_json::json!({"day":d,"wood":day[0],"litter":day[1]}))).collect();
                Some(serde_json::json!({"id":id,"ticks":end-f.birth,"cause":cause,"days":days}))
            }).collect();
            assert_eq!(founders.len(),4);
            assert!(observed.counts.is_empty(),"descendant or out-of-window tally");
            println!("FOUNDER_DIGESTION {}",serde_json::json!({"seed":seed,"season":season,
                "noExpiry":off,"state":exact,"fungi":founders}));
        }
    }
}

const STRIDE:u32=1200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
enum Site {
    Ready,
    Frozen,
    Spent,
    Soil,
    Fungal,
    Other,
}

fn current_site(cell:Cell,temp:i16)->Site {
    use super::super::Species::{Wood,Organic,Soil};
    if cell.species==Wood {return Site::Ready;}
    match cell.species {
        Organic if cell.rb>=super::super::soil::DECAY_DONE=>Site::Spent,
        Organic if temp<=0=>Site::Frozen,
        Organic=>Site::Ready,
        Soil=>Site::Soil,
        Fungus=>Site::Fungal,
        _=>Site::Other,
    }
}

fn adjacent(i:usize,j:usize,h:usize)->bool {
    i!=j&&(i/h).abs_diff(j/h)<=1&&(i%h).abs_diff(j%h)<=1
}

#[derive(serde::Serialize)]
struct Contact {
    tick:u32,
    last:u32,
    parts:usize,
    hydrated:usize,
    above_ice:usize,
    adj_ready:usize,
    adj_frozen:usize,
    used_near:[usize;6],
    used_far:[usize;6],
    used_total:usize,
}

fn snapshots(u:&Universe,trial:&Trial,start:u32)->Vec<(usize,Contact)>{
    OBS.with(|observer|{
        let guard=observer.borrow();
        let obs=guard.as_ref().expect("active observer");
        obs.sites.iter().filter_map(|(&id,sites)|{
            if trial.records[id].finish.is_some() {return None;}
            let parts:Vec<_>=trial.positions.iter().enumerate().filter_map(|(i,p)|
                (*p==Some(id)&&u.cells[i].species==Fungus).then_some(i)).collect();
            assert!(!parts.is_empty());
            let near=|x|parts.iter().any(|&i|adjacent(i,x,u.height as usize));
            let mut used_near=[0;6];
            let mut used_far=[0;6];
            for &x in sites.keys(){
                let kind=current_site(u.cells[x],u.temperatures[x]) as usize;
                if near(x){used_near[kind]+=1;}else{used_far[kind]+=1;}
            }
            let (mut adj_ready,mut adj_frozen)=(0,0);
            for x in 0..u.cells.len(){
                match current_site(u.cells[x],u.temperatures[x]){
                    Site::Ready if near(x)=>adj_ready+=1,
                    Site::Frozen if near(x)=>adj_frozen+=1,
                    _=>{}
                }
            }
            Some((id,Contact{tick:u.simulation_ticks-start,last:obs.last[&id]-start,parts:parts.len(),
                hydrated:parts.iter().filter(|&&i|botany::water(u.cells[i].rb)>0).count(),
                above_ice:parts.iter().filter(|&&i|u.temperatures[i]>0).count(),
                adj_ready,adj_frozen,used_near,used_far,used_total:sites.len()}))
        }).collect()
    })
}

#[test]
fn fungal_contact_distinguishes_ice_litter_and_grid_edge(){
    use super::super::Species::{Wood,Organic,Soil};
    let s=fixture(257,true,0);
    let t=super::super::soil::DECAY_DONE;
    let cell=|species,rb|Cell{species,rb,..s.u.cells[0]};
    assert_eq!(current_site(cell(Wood,0),-1),Site::Ready);
    assert_eq!(current_site(cell(Organic,0),0),Site::Frozen);
    assert_eq!(current_site(cell(Organic,t),-1),Site::Spent);
    assert_eq!(current_site(cell(Soil,0),9),Site::Soil);
    assert!(!adjacent(25,26,26));
    assert!(adjacent(26,53,26));
    assert!(!adjacent(27,27,26));
}

#[test]
#[ignore]
fn fungal_founder_contact_after_feeding(){
    let season:usize=std::env::var("LIFE_FLUX_SEASON").unwrap().parse().unwrap();
    assert!(season<4);
    let start=season as u32*10*DAY_TICKS;
    for off in [false,true]{
        for seed in [257,263,269,271,277,281]{
            let mut seen=fixture(seed,off,start);
            let mut base=fixture(seed,off,start);
            let budget=ledger(&base.u);
            let initial=digest(&bytes(&State::capture(&base.u)));
            assert_eq!(initial,digest(&bytes(&State::capture(&seen.u))));
            OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
            let mut samples:BTreeMap<usize,Vec<Contact>>=BTreeMap::new();
            for tick in (STRIDE..=8*DAY_TICKS).step_by(STRIDE as usize){
                advance(&mut seen,start+tick,&budget);
                let tr=seen.u.life_trial.as_ref().unwrap();
                for (id,row) in snapshots(&seen.u,tr,start){samples.entry(id).or_default().push(row);}
            }
            let obs=OBS.with(|o|o.take().unwrap());
            advance(&mut base,start+8*DAY_TICKS,&budget);
            let state=digest(&bytes(&State::capture(&seen.u)));
            assert_eq!(state,digest(&bytes(&State::capture(&base.u))));
            let tr=seen.u.life_trial.as_ref().unwrap();
            let founders:Vec<_>=tr.records.iter().enumerate().filter_map(|(id,f)|{
                if f.species!=Fungus||f.parent.is_some()||f.arrival{return None;}
                let (end,cause)=f.finish.map_or((seen.u.simulation_ticks,"censored".into()),|(x,c)|(x,format!("{c:?}")));
                let last=obs.last.get(&id).map(|x|x-start);
                let all=samples.remove(&id).unwrap_or_default();
                let tail:Vec<_>=all.into_iter().filter(|s|Some(s.last)==last&&last.is_some_and(|t|s.tick>t)).take(3).collect();
                Some(serde_json::json!({"id":id,"last":last,"end":end-start,"cause":cause,"tail":tail}))
            }).collect();
            assert_eq!(founders.len(),4);
            assert!(samples.is_empty());
            println!("FOUNDER_CONTACT {}",serde_json::json!({"season":season,"seed":seed,"noExpiry":off,
                "initial":initial,"state":state,"fungi":founders}));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
struct FoodMove { founder:usize, donor:usize, near:usize, sham:usize }

fn orth(i:usize,j:usize,h:usize)->bool {
    (i/h).abs_diff(j/h)+(i%h).abs_diff(j%h)==1
}

// Feasibility is determined on the shared untreated snapshot, before
// following any trajectory. Only the same existing grid cell is moved.
fn rescue_plan(u:&Universe, obs:&Observer)->Option<FoodMove> {
    use super::super::Species::{Empty,Wood};
    let h=u.height as usize;
    let tr=u.life_trial.as_ref().unwrap();
    let all:Vec<_>=u.cells.iter().enumerate().filter_map(|(i,c)|(c.species==Fungus).then_some(i)).collect();
    let far=|j|!all.iter().any(|&i|orth(i,j,h));
    // Wood is stationary under species::update_wood; no floor is needed.
    let vacant=|j:usize|u.cells[j].species==Empty;
    let donors:Vec<_>=u.cells.iter().enumerate().filter_map(|(i,c)|(c.species==Wood&&far(i)).then_some(i)).collect();
    for (&founder,&last) in &obs.last {
        if tr.records[founder].finish.is_some() || u.simulation_ticks-last<600 {continue;}
        let parts:Vec<_>=all.iter().copied().filter(|&j|tr.positions[j]==Some(founder)).collect();
        if parts.is_empty() || u.cells.iter().enumerate().any(|(j,c)|current_site(*c,u.temperatures[j])==Site::Ready&&parts.iter().any(|&i|orth(i,j,h))) {continue;}
        for near in 0..u.cells.len() {
            if !vacant(near) || !parts.iter().any(|&i|orth(i,near,h)&&u.temperatures[i]>0&&botany::water(u.cells[i].rb)>0) {continue;}
            // Both placements have the same depth and unchanged inventory; the
            // sham is not adjacent to any current fungal tissue.
            let sham=(near%h..u.cells.len()).step_by(h).filter(|&j|vacant(j)&&far(j))
                .min_by_key(|&j|(j/h).abs_diff(near/h));
            if let (Some(sham),Some(&donor))=(sham,donors.iter().min_by_key(|&&j|(j/h).abs_diff(near/h))) {
                return Some(FoodMove{founder,donor,near,sham});
            }
        }
    }
    None
}

#[test]
fn rescue_orthogonal_topology() {
    assert!(orth(27,28,26));
    assert!(orth(27,53,26));
    assert!(!orth(27,54,26));
    assert!(!orth(25,26,26));
}

#[test]
#[ignore]
fn matched_winter_existing_wood_rescue() {
    use super::super::Species::{Empty,Wood};
    let start=30*DAY_TICKS;
    let contact=start+3*DAY_TICKS/8;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut shared=None;
            let mut delivered_plan:Option<Option<FoodMove>>=None;
            let mut results=Vec::new();
            for arm in ["baseline","near","sham"] {
                let mut s=fixture(seed,off,start);
                let budget=ledger(&s.u);
                OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
                advance(&mut s,contact,&budget);
                let control=digest(&bytes(&State::capture(&s.u)));
                let plan=OBS.with(|o|rescue_plan(&s.u,o.borrow().as_ref().unwrap()));
                if let Some(ref old)=shared {assert_eq!(&control,old);} else {shared=Some(control);}
                if let Some(old)=delivered_plan {assert_eq!(plan,old);} else {delivered_plan=Some(plan);}
                if let Some(p)=plan {
                    if arm!="baseline" {
                        let target=if arm=="near"{p.near}else{p.sham};
                        assert_eq!(s.u.cells[p.donor].species,Wood);
                        assert_eq!(s.u.cells[target].species,Empty);
                        let tr=s.u.life_trial.as_ref().unwrap();
                        assert!(tr.positions[p.donor].is_none()&&tr.positions[target].is_none());
                        let rnd=s.u.simulation_random_state();
                        s.u.cells.swap(p.donor,target);
                        s.u.temperatures.swap(p.donor,target);
                        assert_eq!(s.u.simulation_random_state(),rnd);
                        assert_eq!(ledger(&s.u),budget);
                        tr.audit(&s.u);
                    }
                }
                advance(&mut s,start+8*DAY_TICKS,&budget);
                let obs=OBS.with(|o|o.take().unwrap());
                let tr=s.u.life_trial.as_ref().unwrap();
                let pair=plan.and_then(|p|obs.sites.get(&p.founder).and_then(|sites|sites.get(&if arm=="sham"{p.sham}else{p.near})))
                    .copied().filter(|&tick|tick>=contact).map(|t|t-start);
                let founders:Vec<_>=tr.records.iter().enumerate().filter_map(|(id,f)|{
                    if f.parent.is_some()||f.arrival{return None;}
                    let (end,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    Some(serde_json::json!({"id":id,"species":format!("{:?}",f.species),
                        "end":end-f.birth,"cause":cause,"last":obs.last.get(&id).map(|&t|t-start)}))
                }).collect();
                assert_eq!(founders.iter().filter(|x|x["species"]=="Fungus").count(),4);
                results.push(serde_json::json!({"arm":arm,"biteAtTarget":pair,"founders":founders,
                    "state":digest(&bytes(&State::capture(&s.u)))}));
            }
            println!("FOUNDER_RESCUE {}",serde_json::json!({"seed":seed,"noExpiry":off,
                "plan":delivered_plan.unwrap(),"at":contact-start,"stateBefore":shared.unwrap(),"arms":results}));
        }
    }
}

#[test]
#[ignore]
fn full_basin_extra_wood_contact_matched() {
    use super::super::Species::{Empty,Wood};
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<u32>().unwrap();
    assert!(season<4);
    let start=season*10*DAY_TICKS;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut initial_budget=None;
            let mut arms=Vec::new();
            for near in [false,true] {
                let mut s=fixture(seed,off,start);
                let base=ledger(&s.u);
                let mut target=Vec::new();
                let mut founders=Vec::new();
                for x in [6,14,22,30] {
                    let i=s.idx(x,17);
                    let supply_x=if near{x}else{x+3};
                    let j=s.idx(supply_x,16);
                    let trial=s.u.life_trial.as_ref().unwrap();
                    let id=trial.positions[i].expect("initial founder");
                    assert_eq!(s.u.cells[j].species,Empty);
                    assert!(trial.positions[j].is_none());
                    s.set(supply_x,16,Wood);
                    target.push(j);
                    founders.push(id);
                }
                let budget=ledger(&s.u);
                assert_eq!(budget[0],base[0]);
                assert_eq!(budget[1],base[1]+16);
                if let Some(ref b)=initial_budget {assert_eq!(b,&budget);} else {initial_budget=Some(budget.clone());}
                OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
                advance(&mut s,start+8*DAY_TICKS,&budget);
                let obs=OBS.with(|o|o.take().unwrap());
                let trial=s.u.life_trial.as_ref().unwrap();
                let cohort:Vec<_>=founders.iter().zip(target.iter()).map(|(&id,&j)|{
                    let f=&trial.records[id];
                    assert!(f.species==Fungus&&!f.arrival&&f.parent.is_none());
                    let (end,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    let intended=obs.direct_wood.get(&(id,j)).map(|&(t,e)|(t-start,e));
                    let any_added=target.iter().filter_map(|&jj|obs.direct_wood.get(&(id,jj)))
                        .map(|&(t,e)|(t-start,e)).collect::<Vec<_>>();
                    serde_json::json!({"id":id,"intended":intended,"anyAdded":any_added,"ticks":end-f.birth,"cause":cause})
                }).collect();
                let consumers:Vec<_>=trial.records.iter().filter(|f|!f.arrival&&f.parent.is_none()&&matches!(f.species,Mite|Predator)).map(|f|{
                    let (end,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    serde_json::json!({"species":format!("{:?}",f.species),"ticks":end-f.birth,"cause":cause})
                }).collect();
                assert_eq!(cohort.len(),4);
                assert_eq!(consumers.len(),5);
                arms.push(serde_json::json!({"near":near,"cohort":cohort,"consumers":consumers,
                    "state":digest(&bytes(&State::capture(&s.u)))}));
            }
            println!("BASIN_WOOD_CONTACT {}",serde_json::json!({"season":season,"seed":seed,
                "noExpiry":off,"budget":initial_budget.unwrap(),"arms":arms}));
        }
    }
}

// Test-only eligibility intervention: target Wood stays exactly in the same
// cells from tick zero and participates in ordinary physics in either arm.
pub(crate) fn wood_available_in_trial(j:usize,tick:u32)->bool {
    TRIAL_WOOD_RELEASE.with(|r|r.borrow().as_ref()
        .map_or(true,|(at,tiles)|tick>=*at||!tiles.contains(&j)))
}

#[test]
#[ignore]
fn food_timing_full_basin_matched() {
    use super::super::Species::{Empty,Wood};
    let season=std::env::var("LIFE_FLUX_SEASON").unwrap().parse::<u32>().unwrap();
    assert!(season<4);
    let start=season*10*DAY_TICKS;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut exact_initial=None;
            let mut arms=Vec::new();
            for days in [0,1,2] {
                let mut s=fixture(seed,off,start);
                let base=ledger(&s.u);
                let mut target=Vec::new();
                let mut founders=Vec::new();
                for x in [6,14,22,30] {
                    let i=s.idx(x,17);
                    let j=s.idx(x,16);
                    let trial=s.u.life_trial.as_ref().unwrap();
                    founders.push(trial.positions[i].unwrap());
                    assert!(trial.positions[j].is_none());
                    assert_eq!(s.u.cells[j].species,Empty);
                    s.set(x,16,Wood);target.push(j);
                }
                let snapshot=digest(&bytes(&State::capture(&s.u)));
                if let Some(ref old)=exact_initial {assert_eq!(old,&snapshot);} else {exact_initial=Some(snapshot);}
                let budget=ledger(&s.u);
                assert_eq!(budget[0],base[0]);assert_eq!(budget[1],base[1]+16);
                let release=start+days*DAY_TICKS;
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,target.clone()))).is_none()));
                OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
                advance(&mut s,release,&budget);
                let at_release:Vec<_>=founders.iter().map(|&i|s.u.life_trial.as_ref().unwrap().records[i].finish.is_none()).collect();
                advance(&mut s,start+8*DAY_TICKS,&budget);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                let obs=OBS.with(|o|o.take().unwrap());
                let trial=s.u.life_trial.as_ref().unwrap();
                for (&(_,j),&(t,_)) in &obs.direct_wood {if target.contains(&j) {assert!(t>=release);}}
                let rows:Vec<_>=founders.iter().zip(target.iter()).zip(at_release.iter()).map(|((&id,&tile),&alive)|{
                    let f=&trial.records[id];
                    assert!(f.species==Fungus&&!f.arrival&&f.parent.is_none());
                    let (end,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    let intended=obs.direct_wood.get(&(id,tile)).map(|&(t,e)|(t-start,e));
                    let added=target.iter().filter_map(|&j|obs.direct_wood.get(&(id,j))).map(|&(t,e)|(t-start,e)).collect::<Vec<_>>();
                    serde_json::json!({"id":id,"aliveAtOpen":alive,"ownDose":intended,"addedDoses":added,"ticks":end-f.birth,"cause":cause})
                }).collect();
                let consumers:Vec<_>=trial.records.iter().filter(|f|!f.arrival&&f.parent.is_none()&&matches!(f.species,Mite|Predator)).map(|f|{
                    let (end,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    serde_json::json!({"species":format!("{:?}",f.species),"ticks":end-f.birth,"cause":cause})
                }).collect();
                assert_eq!(consumers.len(),5);
                arms.push(serde_json::json!({"releaseDay":days,"founders":rows,"consumers":consumers}));
            }
            println!("BASIN_WOOD_TIMING {}",serde_json::json!({"season":season,"seed":seed,"noExpiry":off,
                "initialSha":exact_initial.unwrap(),"arms":arms}));
        }
    }
}

#[derive(Default,serde::Serialize)]
struct GateCounts {
    visits:u32, with_wood:u32, with_added:u32, thermal_blocked:u32,
    dry:u32, active:u32, active_first_added:u32, active_other_wood_first:u32,
    // 0: <=0, 1: 1--2, 2: 3--42, 3: >42. Water: neither,
    // tissue only, extractable neighbor only, or both.
    temp_by_water:[[u32;4];4],
    rejected_temp_by_water:[[u32;4];4],
    last_temp_by_water:[Option<(i16,u8)>;4],
    degrees_by_water:BTreeMap<i16,[u32;4]>,
    warm_adjacent_by_water:[u32;4],
}

struct WinterGate {
    tiles:Vec<usize>,
    counts:BTreeMap<usize,GateCounts>,
}
thread_local! {
    static WINTER_GATE:RefCell<Option<WinterGate>>=const {RefCell::new(None)};
}

pub(crate) fn observe_winter_gate(u:&Universe,pos:usize,neighbors:&[Option<usize>;4],suitable:bool,water:u8,stored_before:u8) {
    WINTER_GATE.with(|ctx| {
        let mut ctx=ctx.borrow_mut();
        let Some(g)=ctx.as_mut() else {return;};
        let Some(t)=u.life_trial.as_ref() else {return;};
        let id=t.positions[pos].expect("observed fungus identity");
        let f=&t.records[id];
        if f.parent.is_some()||f.arrival||f.finish.is_some(){return;}
        let tiles=&g.tiles;
        let c=g.counts.entry(id).or_default();c.visits+=1;
        let wood=||neighbors.iter().flatten().copied().filter(|&j|
            u.cells[j].species==Species::Wood&&wood_available_in_trial(j,u.simulation_ticks));
        let Some(first)=wood().next() else {return;};
        c.with_wood+=1;
        if !wood().any(|j|tiles.contains(&j)) {return;}
        c.with_added+=1;
        let temp=u.temperatures[pos];
        let band=match temp {i16::MIN..=0=>0,1..=2=>1,3..=42=>2,_=>3};
        let neighbor_water=neighbors.iter().flatten().copied().any(|j|super::super::botany::fungus_water_source(u,j));
        // Eligibility is evaluated before uptake. If a water unit was
        // acquired and removed the last source, it was still present then.
        let source=neighbor_water||water>stored_before;
        let bucket=usize::from(stored_before>0)+2*usize::from(source);
        c.temp_by_water[band][bucket]+=1;
        c.degrees_by_water.entry(temp).or_default()[bucket]+=1;
        if neighbors.iter().flatten().any(|&j|u.temperatures[j]>0){
            c.warm_adjacent_by_water[bucket]+=1;
        }
        c.last_temp_by_water[band]=Some((temp,bucket as u8));
        if !suitable {c.rejected_temp_by_water[band][bucket]+=1;c.thermal_blocked+=1;return;}
        if water==0 {c.dry+=1;return;}
        c.active+=1;
        if tiles.contains(&first) {c.active_first_added+=1;}
        else {c.active_other_wood_first+=1;}
    });
}

#[test]
#[ignore]
fn winter_gate_at_day_one_same_state() {
    use super::super::Species::{Empty,Wood};
    let start=30*DAY_TICKS;
    let release=start+DAY_TICKS;
    let end=release+DAY_TICKS;
    for off in [false,true] {
        for seed in [257,263,269,271,277,281] {
            let mut exact=None;
            let mut report=None;
            for observed in [false,true] {
                let mut s=fixture(seed,off,start);
                let mut added=Vec::new();let mut ids=Vec::new();
                for x in [6,14,22,30] {
                    let i=s.idx(x,17);let j=s.idx(x,16);
                    let t=s.u.life_trial.as_ref().unwrap();
                    ids.push(t.positions[i].unwrap());
                    assert!(t.positions[j].is_none());
                    assert_eq!(s.u.cells[j].species,Empty);
                    s.set(x,16,Wood);added.push(j);
                }
                let budget=ledger(&s.u);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,added.clone()))).is_none()));
                advance(&mut s,release,&budget);
                let t=s.u.life_trial.as_ref().unwrap();
                let alive=ids.iter().filter(|&&id|t.records[id].finish.is_none()).count();
                if observed {
                    WINTER_GATE.with(|r|assert!(r.replace(Some(WinterGate{tiles:added.clone(),counts:BTreeMap::new()})).is_none()));
                    OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
                }
                advance(&mut s,end,&budget);
                if observed {
                    let g=WINTER_GATE.with(|r|r.take().unwrap());
                    let obs=OBS.with(|o|o.take().unwrap());
                    let dose=obs.direct_wood.iter().filter(|&(&(_,j),_)|added.contains(&j)).count();
                    let rows:Vec<_>=ids.iter().map(|id|{
                        let counts=g.counts.get(id);
                        if let Some(c)=counts {
                            assert_eq!(c.with_added,c.thermal_blocked+c.dry+c.active);
                            assert_eq!(c.active,c.active_first_added+c.active_other_wood_first);
                            assert_eq!(c.with_added,c.temp_by_water.iter().flatten().sum::<u32>());
                            assert_eq!(c.with_added,c.degrees_by_water.values().flatten().sum::<u32>());
                            assert_eq!(c.thermal_blocked,c.rejected_temp_by_water.iter().flatten().sum::<u32>());
                        }
                        serde_json::json!({"id":id,"counts":counts})
                    }).collect();
                    report=Some(serde_json::json!({"seed":seed,"noExpiry":off,"aliveAtRelease":alive,"actualAddedWoodBites":dose,"founders":rows}));
                }
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                let sha=digest(&bytes(&State::capture(&s.u)));
                if let Some(ref a)=exact {assert_eq!(a,&sha,"gate observation changed world or RNG");}else{exact=Some(sha);}
            }
            println!("WINTER_GATE {}",report.unwrap());
        }
    }
}

// Only the explicit assay enables this alternate low-rate cold Wood bite.
// No RNG call, moisture source, background growth, or lifecycle change.
#[derive(Default)]
struct FrostTrial { bites:Vec<(usize,usize,u32,i16)> }
thread_local! {
    static FROST_TRIAL:RefCell<Option<FrostTrial>>=const {RefCell::new(None)};
}
fn mild_frost_window(t:i16,stored:u8,slot:usize)->bool {
    (-3..=-1).contains(&t)&&stored>0&&slot%64==0
}
pub(crate) fn trial_frost_wood(u:&Universe,i:usize,neighbors:&[Option<usize>;4],t:i16,stored:u8,phase:usize)->Option<usize> {
    FROST_TRIAL.with(|raw| {
        let mut raw=raw.borrow_mut();
        let g=raw.as_mut()?;
        if !mild_frost_window(t,stored,phase+i){return None;}
        let j=neighbors.iter().flatten().copied().find(|&j|
            u.cells[j].species==super::super::Species::Wood&&wood_available_in_trial(j,u.simulation_ticks))?;
        let tr=u.life_trial.as_ref()?;
        let id=tr.positions[i]?;
        let f=&tr.records[id];
        if f.parent.is_some()||f.arrival||f.finish.is_some(){return None;}
        g.bites.push((id,j,u.simulation_ticks,t));Some(j)
    })
}

#[test]
#[ignore]
fn winter_frost_holdout_factorial_assay() {
    use super::super::Species::{Empty,Wood,Fungus,Mite,Predator};
    for t in [-8,-4,-3,-2,-1,0,1,3,43] {
        assert_eq!(mild_frost_window(t,1,64),(-3..=-1).contains(&t));
        assert!(!mild_frost_window(t,0,64));
        assert!(!mild_frost_window(t,1,63));
    }
    let shard=std::env::var("FROST_SHARD").unwrap().parse::<usize>().unwrap();
    assert!(shard<2);
    let start=30*DAY_TICKS;
    let end=start+15*DAY_TICKS;
    for off in [false,true] {
        // Pre-registered held-out winter seeds, not the six tuning seeds.
        for seed in [401,409,419,421,431,433,439,443,449,457,461,463,467,479,487,491,499,503,509,521].iter().copied().skip(shard*10).take(10) {
            let mut initial=None;
            let mut arms=Vec::new();
            for release_day in [1,2] {
              let release=start+release_day*DAY_TICKS;
              let mut at_release=None;
              for enabled in [false,true] {
                let mut s=fixture(seed,off,start);
                let mut added=Vec::new();let mut ids=Vec::new();
                for x in [6,14,22,30] {
                    let i=s.idx(x,17);let j=s.idx(x,16);
                    let tr=s.u.life_trial.as_ref().unwrap();
                    ids.push(tr.positions[i].unwrap());
                    assert!(tr.positions[j].is_none());
                    assert_eq!(s.u.cells[j].species,Empty);
                    s.set(x,16,Wood);added.push(j);
                }
                let budget=ledger(&s.u);
                let first=digest(&bytes(&State::capture(&s.u)));
                if let Some(ref prior)=initial {assert_eq!(prior,&first);}else{initial=Some(first); }
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,added.clone()))).is_none()));
                advance(&mut s,release,&budget);
                let mark=digest(&bytes(&State::capture(&s.u)));
                if let Some(ref old)=at_release {assert_eq!(old,&mark);} else {at_release=Some(mark);}
                let tr=s.u.life_trial.as_ref().unwrap();
                let alive=ids.iter().filter(|&&id|tr.records[id].finish.is_none()).count();
                OBS.with(|o|assert!(o.replace(Some(Observer::default())).is_none()));
                if enabled{FROST_TRIAL.with(|x|assert!(x.replace(Some(FrostTrial::default())).is_none()));}
                advance(&mut s,end,&budget);
                let bites=FROST_TRIAL.with(|x|x.take()).map_or_else(Vec::new,|g|g.bites);
                let obs=OBS.with(|x|x.take().unwrap());
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                let tr=s.u.life_trial.as_ref().unwrap();
                for &(id,j,t,temp) in &bites {
                    assert!(t>=release&&t<=end&&(-3..=-1).contains(&temp));
                    assert_eq!(obs.direct_wood.get(&(id,j)).map(|v|v.0),Some(t));
                }
                let report=|id:usize| {
                    let f=&tr.records[id];
                    let (finish,cause)=f.finish.map_or((s.u.simulation_ticks,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                    serde_json::json!({"id":id,"species":format!("{:?}",f.species),"ticks":finish-f.birth,"cause":cause})
                };
                let founders=ids.iter().map(|&id|{assert_eq!(tr.records[id].species,Fungus);report(id)}).collect::<Vec<_>>();
                let consumers=tr.records.iter().enumerate().filter(|(_,f)|!f.arrival&&f.parent.is_none()&&matches!(f.species,Mite|Predator)).map(|(id,_)|report(id)).collect::<Vec<_>>();
                assert_eq!((founders.len(),consumers.len()),(4,5));
                let fungus_children=tr.records.iter().filter(|f|f.species==Fungus&&f.parent.is_some()).count();
                arms.push(serde_json::json!({"enabled":enabled,"releaseDay":release_day,"aliveAtRelease":alive,"founders":founders,
                    "consumers":consumers,"fungusChildren":fungus_children,"coldBites":bites,
                    "coldBitesFromInitial":bites.iter().filter(|(id,_,_,_)|ids.contains(id)).count(),
                    "coldBitesIntoAdded":bites.iter().filter(|(_,j,_,_)|added.contains(j)).count()}));
            }
            }
            assert_eq!(arms.len(),4);
            println!("FROST_HOLDOUT {}",serde_json::json!({"seed":seed,"noExpiry":off,"initialState":initial.unwrap(),"arms":arms}));
        }
    }
}

#[test]
#[ignore]
fn winter_frost_predator_observer_parity() {
    use super::super::Species::{Empty,Wood,Fungus,Mite,Predator};
    // Four lost horizon survivors, a positive contrast, a no-bite control,
    // and two contrasting non-censored pairs. No new gameplay parameters.
    let shard:usize=std::env::var("FROST_SHARD").unwrap().parse().unwrap();
    assert!(shard<2);
    let start=30*DAY_TICKS;
    let release=start+DAY_TICKS;
    let end=start+15*DAY_TICKS;
    let schedule=(5..=12).map(|i|i*DAY_TICKS/4)
        .chain((4..=15).map(|i|i*DAY_TICKS)).collect::<Vec<_>>();
    let state=|u:&mut Universe| {
        let enabled=std::mem::replace(&mut u.habitat.measure_hunger,false);
        let hash=digest(&bytes(&State::capture(u)));
        u.habitat.measure_hunger=enabled;
        hash
    };
    for seed in [421,433,439,491,463,461,499,419].iter().copied().skip(shard*4).take(4) {
        let mut base_at_release=None;
        for enabled in [false,true] {
            let mut expected=Vec::new();
            for measured in [false,true] {
                let mut s=fixture(seed,true,start);
                let mut added=Vec::new();
                for x in [6,14,22,30] {
                    let j=s.idx(x,16);
                    assert_eq!(s.u.cells[j].species,Empty);
                    s.set(x,16,Wood);added.push(j);
                }
                let budget=ledger(&s.u);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,added))).is_none()));
                advance(&mut s,release,&budget);
                let hash=state(&mut s.u);
                if let Some(ref prior)=base_at_release {assert_eq!(prior,&hash);}
                else {base_at_release=Some(hash);}
                s.u.habitat.measure_hunger=measured;
                if enabled { FROST_TRIAL.with(|x|assert!(x.replace(Some(FrostTrial::default())).is_none())); }
                if measured { OBS.with(|x|assert!(x.replace(Some(Observer::default())).is_none())); }
                let mut marks=Vec::new();
                for (n,&relative) in schedule.iter().enumerate() {
                    advance(&mut s,start+relative,&budget);
                    let hash=state(&mut s.u);
                    if !measured {expected.push(hash);continue;}
                    assert_eq!(hash,expected[n],"diagnostics changed state/RNG");
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let count=|species|tr.records.iter().filter(|r|r.species==species&&r.finish.is_none()).count();
                    let p=tr.records.iter().find(|r|r.species==Predator&&r.parent.is_none()&&!r.arrival).unwrap();
                    let pcell=tr.positions.iter().enumerate().find(|(_,id)|id.map_or(false,|id|std::ptr::eq(p,&tr.records[id])))
                        .map(|(i,_)|(i,s.u.cells[i].ra,botany::water(s.u.cells[i].rb)));
                    marks.push(serde_json::json!({"tick":relative,"mite":count(Mite),"fungus":count(Fungus),"predator":count(Predator),
                        "founderCell":pcell,"steps":s.u.habitat.hunger_steps,"meals":s.u.habitat.meals.len(),"flux":s.u.habitat.water_flux[1]}));
                }
                assert_eq!(s.u.simulation_ticks,end);
                let frost=FROST_TRIAL.with(|x|x.take()).map_or_else(Vec::new,|g|g.bites);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                if !measured {continue;}
                let obs=OBS.with(|x|x.take().unwrap());
                for &(id,j,t,_) in &frost {assert_eq!(obs.direct_wood.get(&(id,j)).map(|v|v.0),Some(t));}
                let tr=s.u.life_trial.as_ref().unwrap();
                let p=tr.records.iter().find(|r|r.species==Predator&&r.parent.is_none()&&!r.arrival).unwrap();
                let pred_count=tr.records.iter().filter(|r|r.species==Predator).count();
                let mite=tr.records.iter().enumerate().filter(|(_,r)|r.species==Mite).map(|(id,r)|{
                    serde_json::json!([id,r.parent,r.birth-start,r.finish.map(|(t,c)|(t-start,format!("{c:?}")))])
                }).collect::<Vec<_>>();
                let fungi=obs.counts.iter().map(|(&(id,day),bite)| (id,day,[bite[0].count,bite[1].count])).collect::<Vec<_>>();
                println!("FROST_PREDATOR {}",serde_json::json!({"seed":seed,"enabled":enabled,"observedParity":true,
                    "predRecords":pred_count,"founderEnd":p.finish.map(|(t,c)|(t-start,format!("{c:?}"))),
                    "meals":s.u.habitat.meals,"terminalRoutes":s.u.habitat.last_routes,"marks":marks,"frostBites":frost,"fungalMeals":fungi,"miteRecords":mite}));
            }
        }
    }
}

#[derive(Default,serde::Serialize)]
struct ChaseCounts {
    updates:u32,
    rest:u32,
    adjacent_hungry:u32,
    adjacent_not_hungry:u32,
    dry_charges:u32,
    wet_charges:u32,
    dry_energy:u32,
    wet_energy:u32,
    searches:u32,
    no_route:u32,
    distance_change:[u32;3], // closer, equal, farther to the actual BFS prey
    planned_contact:u32,
    next_update_seen:u32,
    target_still_adjacent:u32,
    target_elsewhere:u32,
    target_gone:u32,
    thirsty_moves:u32,
    checked_steps:u32,
    performed_step:u32,
    realized_live:u32,
    realized_gone:u32,
    realized_closure:[u32;3],
    predator_gain:i32,
    prey_lead:i32,
    live_comparisons:u32,
    selection_switches:u32,
}

struct RouteTrail { from:usize, next:usize, prey:usize, prey_old:usize }

#[derive(Default)]
struct Chase {
    from:u32,
    founder:usize,
    windows:BTreeMap<u32,ChaseCounts>,
    probing:bool,
    selected:Option<usize>,
    last:Option<(u32,usize)>,
    planned:Option<RouteTrail>,
    previous_live:Option<usize>,
    meals:Vec<(u32,usize,u8,u8)>,
    fatal:Option<(u32,usize,u8,u8,u8,i16,bool,usize)>,
}
thread_local! {
    static CHASE:RefCell<Option<Chase>>=const {RefCell::new(None)};
}
fn chase_id(u:&Universe,i:usize)->Option<usize>{
    u.life_trial.as_ref()?.positions[i]
}
fn chase_distance(u:&Universe,i:usize,j:usize)->(usize,usize){
    let h=u.height as usize;
    ((i/h).abs_diff(j/h),(i%h).abs_diff(j%h))
}
fn chase_founder(c:&Chase,u:&Universe,i:usize)->bool{
    u.simulation_ticks>c.from&&chase_id(u,i)==Some(c.founder)
}
fn chase_interval<'a>(c:&'a mut Chase,u:&Universe)->&'a mut ChaseCounts {
    c.windows.entry((u.simulation_ticks-30*DAY_TICKS)/(DAY_TICKS/4)).or_default()
}
pub(crate) fn chase_update(u:&Universe,i:usize,prior:Cell,cost:u8,resting:bool){
    CHASE.with(|x|{
        let mut x=x.borrow_mut();
        let Some(c)=x.as_mut() else{return;};
        if !chase_founder(c,u,i){return;}
        let t=u.simulation_ticks;
        let moisture=botany::water(prior.rb);
        let e=prior.ra.min(100).saturating_sub(cost);
        let adjacent=u.cells.iter().enumerate().filter(|&(j,p)|{
            let (dx,dy)=chase_distance(u,i,j);
            p.species==Mite&&dx<=1&&dy<=1
        }).count();
        let last=c.last.take();
        let planned=c.planned.take();
        // Follow every selected target, not just if the route predicted contact.
        let current=planned.as_ref().and_then(|p|
            u.life_trial.as_ref().unwrap().positions.iter().position(|&id|id==Some(p.prey)));
        c.previous_live=if current.is_some(){planned.as_ref().map(|p|p.prey)}else{None};
        if e==0{c.fatal=Some((t,i,prior.ra,cost,moisture,u.temperatures[i],resting,adjacent));}
        let w=chase_interval(c,u);
        w.updates+=1;w.rest+=u32::from(resting);
        if let Some(p)=planned {
            w.checked_steps+=1;w.performed_step+=u32::from(i==p.next);
            if let Some(target)=current{
                let dist=|a,b|{let (x,y)=chase_distance(u,a,b);x.max(y) as i32};
                let pred=dist(p.from,p.prey_old)-dist(i,p.prey_old);
                let lead=dist(i,target)-dist(i,p.prey_old);
                let net=pred-lead;
                assert_eq!(net,dist(p.from,p.prey_old)-dist(i,target));
                w.realized_live+=1;w.predator_gain+=pred;w.prey_lead+=lead;
                w.realized_closure[if net>0{0}else if net==0{1}else{2}]+=1;
            }else{w.realized_gone+=1;}
        }
        if cost>0{
            if moisture==0{w.dry_charges+=1;w.dry_energy+=cost as u32;}
            else{w.wet_charges+=1;w.wet_energy+=cost as u32;}
        }
        if adjacent>0&&!resting&&e>0 {
            if e<=58{w.adjacent_hungry+=1;}else{w.adjacent_not_hungry+=1;}
        }
        if let Some((_,target))=last {
            w.next_update_seen+=1;
            let tr=u.life_trial.as_ref().unwrap();
            let site=tr.positions.iter().position(|&v|v==Some(target));
            match site.map(|p|chase_distance(u,i,p)){
                None=>w.target_gone+=1,
                Some((dx,dy)) if dx<=1&&dy<=1=>w.target_still_adjacent+=1,
                Some(_)=>w.target_elsewhere+=1,
            }
        }
    });
}
pub(crate) fn chase_meal(u:&Universe,i:usize,j:usize,e:u8){
    CHASE.with(|x|{
        let mut x=x.borrow_mut();
        let Some(c)=x.as_mut() else{return;};
        if chase_founder(c,u,i) {
            c.meals.push((u.simulation_ticks,chase_id(u,j).unwrap(),e,u.cells[i].ra));
        }
    });
}
pub(crate) fn chase_begin(u:&Universe,i:usize){
    CHASE.with(|x|{
        let mut x=x.borrow_mut();
        let Some(c)=x.as_mut() else{return;};
        assert!(!c.probing&&c.selected.is_none());
        c.probing=chase_founder(c,u,i);
    });
}
pub(crate) fn chase_targets_enabled()->bool {
    CHASE.with(|x|x.borrow().as_ref().map_or(false,|c|c.probing))
}
pub(crate) fn chase_target(i:usize){
    CHASE.with(|x|{
        let mut x=x.borrow_mut();
        if let Some(c)=x.as_mut(){if c.probing{assert!(c.selected.replace(i).is_none());}}
    });
}
pub(crate) fn chase_end(u:&Universe,i:usize,step:Option<usize>){
    CHASE.with(|x|{
        let mut x=x.borrow_mut();
        let Some(c)=x.as_mut() else{return;};
        let watch=std::mem::replace(&mut c.probing,false);
        let selected=c.selected.take();
        if !watch{return;}
        let previous=c.previous_live;
        let w=chase_interval(c,u);
        w.searches+=1;
        match (step,selected) {
            (Some(j),Some(p))=>{
                let target=chase_id(u,p).unwrap();
                if let Some(old)=previous{
                    w.live_comparisons+=1;w.selection_switches+=u32::from(old!=target);
                }
                let (x,y)=chase_distance(u,i,p);
                let (a,b)=chase_distance(u,j,p);
                w.distance_change[if a+b<x+y{0}else if a+b==x+y{1}else{2}]+=1;
                w.thirsty_moves+=u32::from(botany::water(u.cells[i].rb)==0);
                if a<=1&&b<=1{
                    w.planned_contact+=1;
                    c.last=Some((u.simulation_ticks,target));
                }
                c.planned=Some(RouteTrail{from:i,next:j,prey:target,prey_old:p});
            }
            (None,None)=>w.no_route+=1,
            _=>panic!("observer must only see route probes from the actual movement path"),
        }
    });
}

#[test]
#[ignore]
fn winter_frost_predator_chase_trace() {
    use super::super::Species::{Empty,Wood,Predator};
    let shard:usize=std::env::var("FROST_SHARD").unwrap().parse().unwrap();
    assert!(shard<2);
    let start=30*DAY_TICKS;
    let release=start+DAY_TICKS;
    let after=start+9*DAY_TICKS;
    for seed in [491,461,439,421].iter().copied().skip(shard*2).take(2){
        let mut before=None;
        for enabled in [false,true] {
            let mut expected=Vec::new();
            for measured in [false,true] {
                let mut s=fixture(seed,true,start);
                let mut tiles=Vec::new();
                for x in [6,14,22,30]{
                    let i=s.idx(x,16);
                    assert_eq!(s.u.cells[i].species,Empty);
                    s.set(x,16,Wood);tiles.push(i);
                }
                let budget=ledger(&s.u);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,tiles))).is_none()));
                advance(&mut s,release,&budget);
                let mark=digest(&bytes(&State::capture(&s.u)));
                if let Some(ref prev)=before{assert_eq!(prev,&mark);}else{before=Some(mark);}
                if enabled{FROST_TRIAL.with(|r|assert!(r.replace(Some(FrostTrial::default())).is_none()));}
                advance(&mut s,after,&budget);
                let tr=s.u.life_trial.as_ref().unwrap();
                let id=tr.records.iter().position(|r|r.species==Predator&&r.parent.is_none()&&!r.arrival).unwrap();
                if measured{CHASE.with(|c|assert!(c.replace(Some(Chase{from:after,founder:id,..Chase::default()})).is_none()));}
                for (i,q) in (36..=60).enumerate(){
                    advance(&mut s,start+q*DAY_TICKS/4,&budget);
                    let now=digest(&bytes(&State::capture(&s.u)));
                    if measured{assert_eq!(now,expected[i],"observation affected the world or RNG");}else{expected.push(now);}
                }
                let frost=FROST_TRIAL.with(|x|x.take()).map_or_else(Vec::new,|r|r.bites);
                TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                if !measured{continue;}
                let c=CHASE.with(|x|x.take().unwrap());
                assert!(!c.probing&&c.selected.is_none());
                let tr=s.u.life_trial.as_ref().unwrap();
                let end=tr.records[id].finish.map(|(t,c)|(t-start,format!("{c:?}")));
                let encounters:u32=c.windows.values().map(|w|w.adjacent_hungry).sum();
                assert_eq!(encounters as usize,c.meals.len());
                println!("FROST_CHASE {}",serde_json::json!({"seed":seed,"enabled":enabled,"end":end,
                    "parity":true,"frost":frost,"windows":c.windows,"meals":c.meals,"fatal":c.fatal}));
            }
        }
    }
}

#[derive(Default,serde::Serialize)]
struct FocusCount { retained:u32, switched:u32, dropped:u32, acquired:u32 }
struct Focus {
    founder:usize,
    previous:Option<(usize,u32)>,
    stats:FocusCount,
}
thread_local! {
    static FOCUS:RefCell<Option<Focus>>=const {RefCell::new(None)};
}
// Short commitment to a living mite ID, not a fixed position. If the
// current bounded search cannot reach it, immediately do the old search.
const FOCUS_TICKS:u32=192;
fn keep_focus(now:u32,until:u32,dist:usize)->bool {
    now<until&&dist<=fauna::SIGHT as usize
}
#[test]
fn chase_focus_is_strictly_bounded() {
    assert!(keep_focus(191,192,fauna::SIGHT as usize));
    assert!(!keep_focus(192,192,0));
    assert!(!keep_focus(191,192,fauna::SIGHT as usize+1));
}
pub(crate) fn focus_step(u:&Universe,i:usize,x:i32,y:i32,offset:usize)->Option<usize>{
    let normal=||fauna::hunt_route(u,x,y,offset,|_|true);
    FOCUS.with(|f|{
        let mut f=f.borrow_mut();
        let Some(f)=f.as_mut() else{return normal().map(|(step,_)|step);};
        if chase_id(u,i)!=Some(f.founder){return normal().map(|(step,_)|step);}
        let now=u.simulation_ticks;
        let tr=u.life_trial.as_ref().unwrap();
        let previous=f.previous.take();
        if let Some((id,until))=previous{
            if now<until{
                if let Some(prey)=tr.positions.iter().position(|&p|p==Some(id)){
                    let (a,b)=chase_distance(u,i,prey);
                    if keep_focus(now,until,a+b){
                        assert_eq!(u.cells[prey].species,Mite);
                        if let Some((step,selected))=fauna::hunt_route(u,x,y,offset,|target|prey==target){
                            assert_eq!(prey,selected);
                            f.previous=Some((id,until));f.stats.retained+=1;
                            return Some(step);
                        }
                    }
                }
                f.stats.dropped+=1;
            }
        }
        let (step,p)=normal()?;
        let id=chase_id(u,p).unwrap();
        if previous.map_or(false,|(old,_)|old!=id){f.stats.switched+=1;}
        f.stats.acquired+=1;f.previous=Some((id,now+FOCUS_TICKS));
        Some(step)
    })
}

#[test]
#[ignore]
fn winter_frost_focus_factorial() {
    use super::super::Species::{Empty,Wood,Fungus,Mite,Predator};
    let shard:usize=std::env::var("FROST_SHARD").unwrap().parse().unwrap();
    assert!(shard<2);
    let start=30*DAY_TICKS;
    let release=start+DAY_TICKS;
    let from=start+45*DAY_TICKS/4;
    let gate=start+46*DAY_TICKS/4;
    let end=start+15*DAY_TICKS;
    for seed in [491,461,439,421].iter().copied().skip(shard*2).take(2){
        let mut first=None;
        for frost_enabled in [false,true] {
            let mut gate_hash=None;
            for focused in [false,true] {
                let mut expected=None;
                for measured in [false,true] {
                    let mut s=fixture(seed,true,start);
                    let mut tiles=Vec::new();
                    for x in [6,14,22,30]{
                        let i=s.idx(x,16);assert_eq!(s.u.cells[i].species,Empty);
                        s.set(x,16,Wood);tiles.push(i);
                    }
                    let budget=ledger(&s.u);
                    TRIAL_WOOD_RELEASE.with(|r|assert!(r.replace(Some((release,tiles))).is_none()));
                    advance(&mut s,release,&budget);
                    let now=digest(&bytes(&State::capture(&s.u)));
                    if let Some(ref old)=first{assert_eq!(old,&now);}
                    else{first=Some(now);}
                    if frost_enabled{FROST_TRIAL.with(|r|assert!(r.replace(Some(FrostTrial::default())).is_none()));}
                    advance(&mut s,from,&budget);
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let id=tr.records.iter().position(|r|r.species==Predator&&!r.arrival&&r.parent.is_none()).unwrap();
                    if measured{CHASE.with(|c|assert!(c.replace(Some(Chase{from,founder:id,..Chase::default()})).is_none()));}
                    advance(&mut s,gate,&budget);
                    let now=digest(&bytes(&State::capture(&s.u)));
                    if let Some(ref old)=gate_hash{assert_eq!(old,&now);}
                    else{gate_hash=Some(now);}
                    if focused{FOCUS.with(|f|assert!(f.replace(Some(Focus{founder:id,previous:None,stats:FocusCount::default()})).is_none()));}
                    let mut states=Vec::new();
                    for q in 47..=60{
                        advance(&mut s,start+q*DAY_TICKS/4,&budget);
                        states.push(digest(&bytes(&State::capture(&s.u))));
                    }
                    let focus=FOCUS.with(|f|f.take()).map(|f|f.stats);
                    let frost=FROST_TRIAL.with(|r|r.take()).map_or_else(Vec::new,|r|r.bites);
                    TRIAL_WOOD_RELEASE.with(|r|assert!(r.take().is_some()));
                    if !measured{expected=Some(states);continue;}
                    assert_eq!(s.u.simulation_ticks,end);
                    assert_eq!(states,expected.take().unwrap(),"observer changed gated pursuit or RNG");
                    let c=CHASE.with(|x|x.take().unwrap());
                    let tr=s.u.life_trial.as_ref().unwrap();
                    let outcomes=tr.records.iter().enumerate().filter_map(|(id,r)|{
                        if r.parent.is_some()||r.arrival||!matches!(r.species,Mite|Fungus|Predator){return None;}
                        let (at,reason)=r.finish.map_or((end,"censored".into()),|(t,c)|(t,format!("{c:?}")));
                        Some((id,format!("{:?}",r.species),at-r.birth,reason))
                    }).collect::<Vec<_>>();
                    assert_eq!(outcomes.len(),9);
                    let brood=[Mite,Fungus,Predator].iter().map(|&spec|tr.records.iter().filter(|r|r.species==spec&&r.parent.is_some()).count()).collect::<Vec<_>>();
                    let checks:u32=c.windows.values().map(|w|w.adjacent_hungry).sum();
                    assert_eq!(checks as usize,c.meals.len());
                    println!("FROST_FOCUS {}",serde_json::json!({"seed":seed,"frostEnabled":frost_enabled,"focused":focused,
                        "parity":true,"focus":focus,"frost":frost,"window":c.windows,"meals":c.meals,"fatal":c.fatal,
                        "outcomes":outcomes,"brood":brood}));
                }
            }
        }
    }
}
