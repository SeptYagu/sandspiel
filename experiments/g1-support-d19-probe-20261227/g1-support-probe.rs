// Passive actual G1 germination/support/movement diagnostic. Test-only,
// no physics mutation, no RNG, no synthesized movement or assumed parcel ID.
use crate::{Universe,Cell,Species,botany,lifecycle::Outcome};
use serde_json::{json,Value};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};
#[derive(Clone,Copy)]
struct G1{birth:u32,bed:usize}
struct Active {g1:BTreeMap<usize,G1>,events:Vec<Value>,visits:BTreeMap<usize,[u32;2]>, signatures:BTreeMap<(usize,usize),Value>}
thread_local!{static ACTIVE:RefCell<Option<Active>>=RefCell::new(None);}
pub(crate) fn begin(){ACTIVE.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some(Active{g1:BTreeMap::new(),events:Vec::new(),visits:BTreeMap::new(),signatures:BTreeMap::new()});});}
pub(crate) fn drain()->Value{
    ACTIVE.with(|v|{let mut v=v.borrow_mut();let s=v.as_mut().unwrap();let visit=std::mem::take(&mut s.visits);let ev=std::mem::take(&mut s.events);
        json!({"events":ev,"actualRootPassTissueVisits":visit})})
}
pub(crate) fn finish()->Vec<usize>{ACTIVE.with(|v|{let s=v.borrow_mut().take().unwrap();assert!(s.events.is_empty()&&s.visits.is_empty());s.g1.keys().copied().collect()})}
fn owner(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
fn physical(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
fn at(u:&Universe,i:usize)->Value{json!({"site":i,"cell":physical(u.cells[i]),"temperature":u.temperatures[i],"birthStamp":u.birth[i],"owner":owner(u,i)})}
fn below(u:&Universe,i:usize)->Option<usize>{(i%u.height as usize+1 < u.height as usize).then(||i+1)}
fn edges(u:&Universe,i:usize)->[Option<usize>;4]{
    let h=u.height as usize;[below(u,i),i.checked_sub(h),(i+h<u.cells.len()).then(||i+h),(i%h>0).then(||i-1)]
}
fn context(u:&Universe,i:usize)->Value{
    let n=edges(u,i);let b2=n[0].and_then(|j|below(u,j));
    json!({"site":at(u,i),"below":n[0].map(|j|at(u,j)),"left":n[1].map(|j|at(u,j)),"right":n[2].map(|j|at(u,j)),
        "above":n[3].map(|j|at(u,j)),"belowTwo":b2.map(|j|at(u,j))})
}
fn tracked_g1(u:&Universe,i:usize)->Option<(usize,usize,usize)>{
    if u.cells[i].species!=Species::Plant{return None;}
    let t=u.life_trial.as_ref()?;let id=t.positions[i]?;let r=&t.records[id];let seed=r.parent?;let sr=&t.records[seed];
    if sr.species!=Species::Seed{return None;}let f0=sr.parent?;
    if f0>=100{return None;}assert_eq!(t.records[f0].species,Species::Plant);Some((id,seed,f0))
}
fn eligible(s:&Active,u:&Universe,id:usize)->bool{
    s.g1.get(&id).is_some_and(|g|u.simulation_ticks>=g.birth&&u.simulation_ticks-g.birth<=9600&&u.life_trial.as_ref().is_some_and(|t|t.records[id].finish.is_none()))
}
pub(crate) fn germinated(u:&Universe,i:usize,j:usize,bed_before:Cell,seed_before:Cell,visible:bool){
    ACTIVE.with(|v|{let mut v=v.borrow_mut();let Some(s)=v.as_mut()else{return;};
        let Some((id,seed,f0))=tracked_g1(u,i)else{return;};let t=u.life_trial.as_ref().unwrap();
        assert_eq!(t.records[seed].finish,Some((u.simulation_ticks,Outcome::Germinated)));
        let born=serde_json::to_value(&t.records[id]).unwrap()["birth"].as_u64().unwrap()as u32;
        assert_eq!(born,u.simulation_ticks);assert!(s.g1.insert(id,G1{birth:born,bed:j}).is_none());
        let after=u.cells[j];assert_eq!(bed_before.species,after.species);
        let wn=|c:Cell|if c.species==Species::Soil{(c.rb,c.ra)}else{assert_eq!(c.species,Species::Organic);(botany::water(c.ra),botany::nutrient(c.ra))};
        let (w,n)=wn(bed_before);let (aw,an)=wn(after);
        let plant=u.cells[i];assert_eq!(w-aw,botany::water(plant.rb)-botany::water(seed_before.rb));assert_eq!(n-an,botany::nutrient(plant.rb)-botany::nutrient(seed_before.rb));
        // Exact existing old optional firm visible root seat admission
        // context, read only. The old feature is OFF in this actual run.
        let adj=edges(u,j);
        let paid_litter=visible&&w-aw==1&&n-an==1&&bed_before.species==Species::Organic;
        let firm=below(u,j).is_some_and(|k|u.cells[k].species==Species::Soil);
        let lateral=adj[1..3].iter().flatten().any(|&k|u.cells[k].species==Species::Empty);
        let claims=u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j);
        let hazard=u.temperatures[i]< -12||u.temperatures[i]>55||adj.iter().flatten().any(|&k|matches!(u.cells[k].species,Species::Fire|Species::Lava));
        let old_seat=paid_litter&&after.ra==0&&botany::water(plant.rb)>=botany::MAX_WATER/2&&firm&&lateral&&!claims&&!hazard;
        s.events.push(json!({"kind":"actual-germination","tick":born,"g1Id":id,"seedId":seed,"parentF0":f0,"visibleDirect":visible,
            "projectedOrVisibleSite":i,"paidBedSite":j,"actualSeedBefore":physical(seed_before),"actualBedBefore":physical(bed_before),
            "actualBedAfter":physical(after),"paidWater":w-aw,"paidMineral":n-an,"bedTemperature":u.temperatures[j],
            "immediateSiteContext":context(u,i),"actualPaidBedContext":context(u,j),
            "oldOptionalFirmSeatActualAdmissionContext":{"paidVisibleLitter":paid_litter,"spentLitter":after.ra==0,
              "hydratedPlant":botany::water(plant.rb)>=botany::MAX_WATER/2,"firmSoilBelow":firm,"openLateral":lateral,
              "noSharedClaims":!claims,"noHazard":!hazard,"allWouldAdmit":old_seat}}));
    });
}
pub(crate) fn hidden_emerged(u:&Universe,host:usize,dst:usize){
    ACTIVE.with(|v|{let mut v=v.borrow_mut();let Some(s)=v.as_mut()else{return;};
        let Some((id,seed,f0))=tracked_g1(u,dst)else{return;};if !eligible(s,u,id){return;}
        assert_eq!(s.g1[&id].birth,u.simulation_ticks);assert_eq!(dst+1,host);
        s.events.push(json!({"kind":"actual-hidden-emergence","tick":u.simulation_ticks,"g1Id":id,"seedId":seed,"parentF0":f0,"restoredHostSite":host,
            "actualEmergenceSite":dst,"context":context(u,dst)}));
    });
}
// Original computed rooted graph only; record all visits and exact context
// whenever support role/owner/location/rooted flag changes (or not rooted).
pub(crate) fn root_pass(u:&Universe,plants:&[usize],rooted:&[bool]){
    ACTIVE.with(|v|{let mut v=v.borrow_mut();let Some(s)=v.as_mut()else{return;};
        if s.g1.is_empty(){return;}
        for &i in plants{
            let Some(id)=owner(u,i)else{continue;};if !eligible(s,u,id){continue;}
            assert_eq!(u.cells[i].species,Species::Plant);
            let status=rooted[i];let visits=s.visits.entry(id).or_default();visits[usize::from(!status)]+=1;
            let e=edges(u,i);let sig:Vec<_>=e.iter().flatten().map(|&j|(j,u.cells[j].species as u8,owner(u,j))).collect();
            let signature=json!({"rooted":status,"materialOwnerNeighborSite":sig});
            let change=s.signatures.get(&(id,i))!=Some(&signature);s.signatures.insert((id,i),signature);
            if change||!status{s.events.push(json!({"kind":"actual-root-pass-context","tick":u.simulation_ticks,"g1Id":id,"site":i,
                "rootedOriginalComputed":status,"directAnchor":e[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)),
                "context":context(u,i)}));}
        }
    });
}
pub(crate) fn before_detach(u:&Universe,i:usize)->Option<usize>{
    ACTIVE.with(|v|{let v=v.borrow();let s=v.as_ref()?;let id=owner(u,i)?;eligible(s,u,id).then_some(id)})
}
pub(crate) fn after_detach(u:&Universe,i:usize,id:Option<usize>){
    let Some(id)=id else{return;};let t=u.life_trial.as_ref().unwrap();assert!(t.positions[i].is_none()&&u.cells[i].species==Species::Organic);
    let f=t.records[id].finish;if let Some((tick,cause))=f{assert_eq!((tick,cause),(u.simulation_ticks,Outcome::Detached));}
    ACTIVE.with(|v|v.borrow_mut().as_mut().unwrap().events.push(json!({"kind":"actual-detached-tissue-commit","tick":u.simulation_ticks,"g1Id":id,
        "site":i,"actualSiteAfter":at(u,i),"actualWholeG1Finish":f})));
}

pub(crate) struct Move {src:usize,dst:usize,swap:bool,expected:Cell,replacement:Species,src_temp:i16,dst_temp:i16,row:Value}
pub(crate) fn before_move(u:&Universe,src:usize,dst:usize,c:Cell,old:Cell,swap:bool)->Option<Move>{
    if !matches!(c.species,Species::Soil|Species::Organic|Species::Plant)&&!matches!(old.species,Species::Soil|Species::Organic|Species::Plant){return None;}
    ACTIVE.with(|v|{let v=v.borrow();let s=v.as_ref()?;if s.g1.is_empty(){return None;}
        let mut nearby=BTreeSet::new();let mut nearby_sites=BTreeSet::new();let mut original_bed=BTreeSet::new();
        for i in [src,dst]{
            let local=edges(u,i);
            for j in std::iter::once(i).chain(local.iter().flatten().copied()){
                if let Some(id)=owner(u,j){if eligible(s,u,id){nearby.insert(id);nearby_sites.insert((id,j));}}
            }
        }
        for (&id,g) in &s.g1{if (g.bed==src||g.bed==dst)&&eligible(s,u,id){original_bed.insert(id);}}
        if nearby.is_empty()&&original_bed.is_empty(){return None;}
        Some(Move{src,dst,swap,expected:c,replacement:if swap{old.species}else{Species::Empty},src_temp:u.temperatures[src],dst_temp:u.temperatures[dst],
            row:json!({"kind":"actual-support-related-particle-move","nativeTickAtMove":u.simulation_ticks,"src":src,"dst":dst,"swap":swap,
                "actualNearbyG1Ids":nearby,"actualNearbyG1Sites":nearby_sites,"actualOriginalPaidBedCoordinateG1Ids":original_bed,"srcBefore":at(u,src),"dstBefore":at(u,dst),
                "originalMovePassedCell":physical(c),"originalSwapPassedCell":physical(old)})})
    })
}
pub(crate) fn after_move(u:&Universe,m:Option<Move>){
    let Some(mut m)=m else{return;};
    assert_eq!(u.cells[m.dst].species,m.expected.species);assert_eq!(u.cells[m.src].species,m.replacement);
    assert_eq!((u.temperatures[m.dst],u.temperatures[m.src]),(m.src_temp,m.dst_temp));
    m.row["srcAfter"]=at(u,m.src);m.row["dstAfter"]=at(u,m.dst);
    m.row["actualMoveCommitted"]=json!(true);
    assert_eq!(m.row["swap"].as_bool(),Some(m.swap));
    ACTIVE.with(|v|v.borrow_mut().as_mut().unwrap().events.push(m.row));
}
