// Test-only actual same-transport-tick observation. No new physics, ordering,
// stock, eligibility state, age, movement, random draw, or lineage gate.
#[cfg(all(test,feature="grass-root-organic-second-reserve"))]
mod competition {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use serde_json::{json,Value};
    struct Exhausted { payer_site:usize,payer_owner:usize,donor_after:[u8;4],tick:u32 }
    struct Probe { tick:Option<u32>,exhausted:BTreeMap<usize,Exhausted>,rows:Vec<Value> }
    thread_local!{static PROBE:RefCell<Option<Probe>>=RefCell::new(None);}
    pub(crate) fn begin(){PROBE.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some(Probe{tick:None,exhausted:BTreeMap::new(),rows:Vec::new()});});}
    pub(crate) fn drain()->Vec<Value>{PROBE.with(|v|std::mem::take(&mut v.borrow_mut().as_mut().expect("active actual observation").rows))}
    pub(crate) fn finish(){PROBE.with(|v|{assert!(v.borrow_mut().take().unwrap().rows.is_empty());});}
    fn raw(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
    fn next_tick(p:&mut Probe,t:u32){if p.tick!=Some(t){p.tick=Some(t);p.exhausted.clear();}}
    fn owner(u:&Universe,i:usize)->usize {
        let trial=u.life_trial.as_ref().expect("true tracked plant only");
        let o=trial.positions[i].expect("actual plant owner");
        assert_eq!(trial.records[o].species,Species::Plant);
        assert!(trial.records[o].finish.is_none());
        o
    }
    fn contact(u:&Universe,i:usize)->Value {
        let c=u.cells[i];
        let o=(c.species==Species::Plant).then(||owner(u,i));
        json!({"site":i,"cell":raw(c),"temperature":u.temperatures[i],
            "owner":o,"actualRootedThisPass":u.rooted_plants.get(i).copied().unwrap_or(false),"birthStamp":u.birth[i]})
    }
    fn protected_last(u:&Universe,j:usize,h:usize)->bool {
        j%h>0&&(u.shared_bed.has_claim(j-1)||u.cells[j-1].species==Species::Seed)
    }
    pub(super) fn payment(u:&Universe,i:usize,j:usize,root:Cell,before:Cell){
        if nutrient(root.rb)!=1{return;}
        PROBE.with(|v|{
            let mut v=v.borrow_mut();let Some(p)=v.as_mut()else{return;};
            next_tick(p,u.simulation_ticks);
            let after=u.cells[j];let (w,h)=(u.width as usize,u.height as usize);
            assert_eq!(u.cells[i].species,Species::Plant);assert_eq!(nutrient(u.cells[i].rb),2);
            assert_eq!(before.species,Species::Organic);assert_eq!(after.species,Species::Organic);
            assert_eq!(nutrient(before.ra),nutrient(after.ra)+1);
            assert_eq!(water(before.ra),water(after.ra));
            let payer=owner(u,i);let remaining=nutrient(after.ra);
            if remaining==0 {
                assert!(!protected_last(u,j,h));
                assert!(p.exhausted.insert(j,Exhausted{payer_site:i,payer_owner:payer,donor_after:raw(after),tick:u.simulation_ticks}).is_none());
            }
            // Inverse of the exact allowed root contacts below/left/right:
            // only roots left/right/above this real donor can use it.
            let potential:Vec<_>=near(j/h,j%h,w,h)[1..].iter().flatten().copied().filter(|&k|k!=i).map(|k|contact(u,k)).collect();
            let adjacent_fungus:Vec<_>=near(j/h,j%h,w,h).iter().flatten().copied().filter(|&k|u.cells[k].species==Species::Fungus).map(|k|contact(u,k)).collect();
            p.rows.push(json!({"kind":"actual-second-payment","tick":u.simulation_ticks,"payer":payer,"payerSite":i,"rootBefore":raw(root),"rootAfter":raw(u.cells[i]),
                "donorSite":j,"donorBefore":raw(before),"donorAfter":raw(after),"donorTemperature":u.temperatures[j],
                "exhaustedLastRealN":remaining==0,"protectedLastClaimNow":protected_last(u,j,h),
                "otherPhysicalContactsAtPayment":potential,"adjacentFungusAtPayment":adjacent_fungus}));
        });
    }
    pub(super) fn attempt(u:&Universe,i:usize,x:usize,y:usize,w:usize,h:usize,n:u8,actual_choice:Option<usize>){
        if n!=0{return;}
        PROBE.with(|v|{
            let mut v=v.borrow_mut();let Some(p)=v.as_mut()else{return;};
            next_tick(p,u.simulation_ticks);
            if p.exhausted.is_empty(){return;}
            let c=u.cells[i];assert_eq!(c.species,Species::Plant);assert!(water(c.rb)>0);assert_eq!(nutrient(c.rb),0);
            let mut sites=Vec::new();
            for j in near(x,y,w,h)[..3].iter().flatten().copied(){
                let Some(old)=p.exhausted.get(&j)else{continue;};
                let d=u.cells[j];
                assert_eq!(old.tick,u.simulation_ticks);
                // Verify the real prior depletion did not move/transform and
                // all original N0 eligibility conditions except absent stock
                // hold at this ACTUAL subsequent attempt, not merely earlier.
                let admissible=raw(d)==old.donor_after&&d.species==Species::Organic&&nutrient(d.ra)==0&&water(d.ra)>0
                    &&u.temperatures[j]>0&&!protected_last(u,j,h);
                sites.push(json!({"donorSite":j,"actualEarlierPayer":old.payer_owner,"actualEarlierPayerSite":old.payer_site,
                    "actualDonor":raw(d),"actualDonorTemperature":u.temperatures[j],"sameOneRealMineralDepleted":admissible,
                    "sameTrueOwner":old.payer_owner==owner(u,i)}));
            }
            if sites.is_empty(){return;}
            let actual_alternative=actual_choice.map(|j|json!({"site":j,"cell":raw(u.cells[j]),"temperature":u.temperatures[j]}));
            p.rows.push(json!({"kind":"actual-later-zero-reserve-attempt","tick":u.simulation_ticks,"owner":owner(u,i),
                "rootSite":i,"rootCell":raw(c),"actualRootedThisPass":u.rooted_plants.get(i).copied().unwrap_or(false),
                "rootBirthStamp":u.birth[i],"actualOrdinaryChoice":actual_alternative,
                "actualNoOtherEligibleDonor":actual_choice.is_none(),"previouslyExhaustedPhysicalContacts":sites}));
        });
    }
}
#[cfg(all(test,feature="grass-root-organic-second-reserve"))]
pub(crate) use self::competition::{begin as competition_begin,drain as competition_drain,finish as competition_finish};
