//! Exact finite material/energy allocation for the previously tested four subcell grass grain packet.
//!
//! This is an allocation only, not a birth or a physical placement. A future caller
//! must still verify an actual living same-parent terminal head, real structural mineral,
//! four legal unoccupied subslots, capacity and lifetime ownership, and commit every transfer.
//! Retained from actual R243 partial hydration and R261 single-water native packet tests.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct PacketFunding {
    pub water:[u8;4],
    pub energy:[u8;4],
    pub residual_water:u8,
    pub unused_energy:u8,
}

pub(super) fn funded_quarter_packet(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding> {
    funded_quarter_packet_policy(w,n,e,tick,index,false)
}
// Same single native allocation and exact original admission thresholds.
// Conserving already paid unused energy only changes grain E, never its W/N,
// position, eligibility, or number. Default remains the original E19 rule.
pub(super) fn funded_quarter_packet_policy(w:u8,n:u8,e:u8,tick:u32,index:usize,conserve_paid_energy:bool)->Option<PacketFunding> {
    funded_quarter_packet_allocation(w,n,e,tick,index,if conserve_paid_energy{PaidEnergy::Even}else{PaidEnergy::Legacy},false)
}
#[derive(Clone,Copy)]
enum PaidEnergy { Legacy, Even, Upper }
pub(super) fn funded_quarter_packet_upper_surplus(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding>{
    funded_quarter_packet_allocation(w,n,e,tick,index,PaidEnergy::Upper,false)
}
// Narrow paid-energy policy: only a genuinely wet upper slot in the same
// already-paid mixed upper pair gets one E from its dry upper sibling,
// and the dry share never drops below original E19. W1 allocation, dry/dry,
// wet/wet and all denied packets remain exactly the previous upper policy.
pub(super) fn funded_quarter_packet_upper_wet_one(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding>{
    let mut f=funded_quarter_packet_upper_surplus(w,n,e,tick,index)?;
    if w>=2&&f.water[0]!=f.water[1] {
        let wet=if f.water[0]==1{0}else{1};let dry=1-wet;
        if f.energy[dry]>19 {f.energy[dry]-=1;f.energy[wet]+=1;}
    }
    Some(f)
}
// Only when separately selected: a W2+ head that already has sufficient
// actual energy for the proven E12 minimum shares can pay four real grains.
// Prior accepted W1 and W2+ E19-plus allocations remain bit-for-bit unchanged.
#[cfg(feature="physical-quarter-paid-wet-min-share")]
pub(super) fn funded_quarter_packet_upper_wet_one_finite_share(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding>{
    funded_quarter_packet_upper_wet_one(w,n,e,tick,index).or_else(||
        funded_quarter_packet_allocation(w,n,e,tick,index,PaidEnergy::Even,true))
}
// A narrower real-material alternative: all four newly lower-energy
// children have one water, so none is a newly admitted weak dry grain.
// Already accepted W1 and original W2+ E19 starts remain unchanged.
#[cfg(feature="physical-quarter-paid-saturated-min-share")]
pub(super) fn funded_quarter_packet_upper_wet_one_saturated_share(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding>{
    funded_quarter_packet_upper_wet_one(w,n,e,tick,index).or_else(||{
        if w<4{return None;}
        funded_quarter_packet_allocation(w,n,e,tick,index,PaidEnergy::Even,true)
    })
}
// A dry dormant coarse head already has a normal reproductive path.
// Give it four physically smaller dry bodies ONLY where their full real
// E48 minimum/whole structural N is present. No water is supplied, no
// normal wet policy altered; existing individual-grain germination
// independently pays real soil water/mineral when conditions arrive.
#[cfg(feature="physical-quarter-paid-dormant-dry-head")]
pub(super) fn funded_quarter_packet_dormant_dry_head(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<PacketFunding>{
    if w!=0||n!=0||e<4*12||e>100{return None;}
    let turn=(tick/8)as usize%4+index%4;
    let energy=std::array::from_fn(|j|e/4+u8::from((j+4-turn%4)%4<usize::from(e%4)));
    Some(PacketFunding{water:[0;4],energy,residual_water:0,unused_energy:0})
}
fn funded_quarter_packet_allocation(w:u8,n:u8,e:u8,tick:u32,index:usize,policy:PaidEnergy,wet_min_share:bool)->Option<PacketFunding>{
    // R243's normal partially hydrated head keeps four real E19 starts;
    // R261's W1 head instead divides its actual energy into minimum E12 shares.
    let one_share=w==1&&e>=4*12;
    let wet_share=wet_min_share&&w>=2&&(4*12..4*19).contains(&e);
    let actual_min_share=one_share||wet_share;
    if n!=0||(!actual_min_share&&(w<2||e<4*19)){return None;}
    let turn=(tick/8) as usize%4+index%4;
    let in_turn=|j:usize|(j+4-turn%4)%4;
    let water=std::array::from_fn(|j|u8::from(in_turn(j)<usize::from(w.min(4))));
    let share_energy=actual_min_share||matches!(policy,PaidEnergy::Even);
    let upper= !actual_min_share&&matches!(policy,PaidEnergy::Upper);
    let energy=std::array::from_fn(|j|{
        if share_energy{e/4+u8::from(in_turn(j)<usize::from(e%4))}
        else if upper&&j<2{let extra=e-4*19;19+extra/2+u8::from(extra%2!=0&&in_turn(j)<in_turn(1-j))}
        else{19}
    });
    Some(PacketFunding{water,energy,residual_water:w-w.min(4),unused_energy:if share_energy||upper{0}else{e-4*19}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    #[derive(Deserialize)]
    struct ActualPaidGroup{tick:u32,slot:usize,parent:usize,children:[usize;4],water:u8,energy:u8,child_water:[u8;4],child_energy:Option<[u8;4]>}
    #[derive(Deserialize)]
    struct ActualArchive{r243:Vec<ActualPaidGroup>,r261:Vec<ActualPaidGroup>}
    fn conserve(w:u8,e:u8,f:PacketFunding){assert_eq!(f.water.iter().map(|x|u16::from(*x)).sum::<u16>()+u16::from(f.residual_water),u16::from(w));assert_eq!(f.energy.iter().map(|x|u16::from(*x)).sum::<u16>()+u16::from(f.unused_energy),u16::from(e));assert!(f.water.iter().all(|&x|x<=1));assert!(f.energy.iter().all(|&x|x>=12));}
    #[test]
    fn actual_archived_partial_hydration_and_one_water_payments(){
        let a:ActualArchive=serde_json::from_str(include_str!("seed_packet_receipts.json")).unwrap();assert_eq!((a.r243.len(),a.r261.len()),(271,65));
        for q in a.r243.into_iter().chain(a.r261){
            assert!(q.children.iter().all(|&i|i>q.parent));assert!(q.children.windows(2).all(|i|i[0]+1==i[1]));
            let f=funded_quarter_packet(q.water,0,q.energy,q.tick,q.slot).unwrap();assert_eq!(f.water,q.child_water);conserve(q.water,q.energy,f);
            if let Some(energy)=q.child_energy{assert_eq!(q.water,1);assert_eq!(f.energy,energy);assert_eq!(f.unused_energy,0);}else{assert!((2..=3).contains(&q.water));assert_eq!(f.energy,[19;4]);}
            // Only the R261 rows directly recorded each actual child's energy.
            // R243's fixed E19 comes from its actual native policy and separate native guards.
        }
    }
    #[cfg(feature="physical-quarter-paid-wet-min-share")]
    #[test]
    fn actual_wet_minimum_share_finite_original_policy_boundaries(){
        let (mut neutral,mut new,mut refuse)=(0u32,0u32,0u32);
        for w in 0u8..=6{for n in 0u8..=1{for e in 0u8..=100{for turn in 0..4{
            let old=funded_quarter_packet_upper_wet_one(w,n,e,0,turn);
            let candidate=funded_quarter_packet_upper_wet_one_finite_share(w,n,e,0,turn);
            match(old,candidate){
                (Some(a),Some(b))=>{assert_eq!(a,b);neutral+=1;}
                (None,Some(f))=>{assert!(w>=2&&n==0&&(48..76).contains(&e));conserve(w,e,f);
                    assert_eq!(f.unused_energy,0);assert!(f.energy.iter().all(|&e|(12..=19).contains(&e)));
                    assert_eq!(f.energy.iter().max().unwrap()-f.energy.iter().min().unwrap(),u8::from(e%4!=0));new+=1;}
                (None,None)=>{assert!(!(w>=2&&n==0&&(48..76).contains(&e)));refuse+=1;}
                _=>panic!("previous actual paid admission lost")
            }
        }}}}
        assert_eq!((neutral,new,refuse),(712,560,4384));
        println!("ACTUAL_WET_MIN_FINITE_ALLOCATION old_exact={} newly_fundamental_paid={} refused={} no_added_material=true",neutral,new,refuse);
    }
    #[cfg(feature="physical-quarter-paid-saturated-min-share")]
    #[test]
    fn actual_saturated_minimum_share_finite_original_policy_boundaries(){
        let (mut neutral,mut new,mut refuse)=(0u32,0u32,0u32);
        for w in 0u8..=6{for n in 0u8..=1{for e in 0u8..=100{for turn in 0..4{
            let old=funded_quarter_packet_upper_wet_one(w,n,e,0,turn);
            let candidate=funded_quarter_packet_upper_wet_one_saturated_share(w,n,e,0,turn);
            match(old,candidate){
                (Some(a),Some(b))=>{assert_eq!(a,b);neutral+=1;}
                (None,Some(f))=>{assert!(w>=4&&n==0&&(48..76).contains(&e));conserve(w,e,f);
                    assert_eq!(f.unused_energy,0);assert_eq!(f.water,[1;4]);assert!(f.energy.iter().all(|&e|(12..=19).contains(&e)));
                    assert_eq!(f.energy.iter().max().unwrap()-f.energy.iter().min().unwrap(),u8::from(e%4!=0));new+=1;}
                (None,None)=>{assert!(!(w>=4&&n==0&&(48..76).contains(&e)));refuse+=1;}
                _=>panic!("previous actual paid admission lost")
            }
        }}}}
        assert_eq!((neutral,new,refuse),(712,336,4608));
        println!("ACTUAL_SAT_MIN_FINITE_ALLOCATION old_exact={} newly_fundamental_paid={} refused={} no_added_material=true",neutral,new,refuse);
    }
    #[test]
    fn r370_same_admission_exact_paid_energy_surplus(){
        let(mut same,mut conserved,mut denied)=(0usize,0usize,0usize);
        for w in 0u8..=6{for e in 0u8..=100{for n in 0..=1{for turn in 0..4{
            let old=funded_quarter_packet(w,n,e,0,turn);
            let new=funded_quarter_packet_policy(w,n,e,0,turn,true);
            assert_eq!(old.is_some(),new.is_some());
            if let(Some(a),Some(b))=(old,new){
                conserve(w,e,a);conserve(w,e,b);
                assert_eq!((a.water,a.residual_water),(b.water,b.residual_water));
                assert_eq!(b.unused_energy,0);assert_eq!(b.energy.iter().sum::<u8>(),e);
                assert!(a.energy.iter().zip(&b.energy).all(|(x,y)|y>=x));
                assert_eq!(b.energy.iter().max().unwrap()-b.energy.iter().min().unwrap(),u8::from(e%4!=0));
                if a.unused_energy==0{assert_eq!(a,b);same+=1;}else{conserved+=1;}
            }else{denied+=1;}
        }}}}
        assert_eq!((same,conserved,denied),(232,480,4944));
        println!("R370_EXACT_ENERGY_ALLOCATION neutral={same} paidSurplus={conserved} denied={denied} total={}",same+conserved+denied);
    }
    #[test]
    fn r372_same_paid_upper_slot_surplus_without_lower_below_legacy(){
        let(mut neutral,mut upper,mut denied)=(0usize,0usize,0usize);
        for w in 0u8..=6{for e in 0u8..=100{for n in 0..=1{for turn in 0..4{
            let old=funded_quarter_packet(w,n,e,0,turn);
            let equal=funded_quarter_packet_policy(w,n,e,0,turn,true);
            let new=funded_quarter_packet_upper_surplus(w,n,e,0,turn);
            assert_eq!(old.is_some(),new.is_some());assert_eq!(equal.is_some(),new.is_some());
            if let(Some(a),Some(b),Some(c))=(old,equal,new){
                conserve(w,e,a);conserve(w,e,b);conserve(w,e,c);
                assert_eq!((a.water,a.residual_water),(c.water,c.residual_water));assert_eq!(b.water,c.water);
                assert_eq!(c.unused_energy,0);assert_eq!(c.energy.iter().sum::<u8>(),e);
                assert!(a.energy.iter().zip(&c.energy).all(|(x,y)|y>=x));
                if a.unused_energy==0{assert_eq!(a,b);assert_eq!(a,c);neutral+=1;}
                else{assert_eq!((c.energy[2],c.energy[3]),(19,19));assert!((c.energy[0]).abs_diff(c.energy[1])<=1);upper+=1;}
            }else{denied+=1;}
        }}}}
        assert_eq!((neutral,upper,denied),(232,480,4944));
        println!("R372_REAL_UPPER_PAID_ALLOCATION neutral={neutral} paidUpper={upper} denied={denied} total={}",neutral+upper+denied);
    }
    #[test]
    fn r374_real_paid_upper_wet_one_allocation(){
        let(mut same,mut altered,mut denied)=(0usize,0usize,0usize);
        for w in 0u8..=6{for e in 0u8..=100{for n in 0..=1{for turn in 0..4{
            let a=funded_quarter_packet_upper_surplus(w,n,e,0,turn);
            let b=funded_quarter_packet_upper_wet_one(w,n,e,0,turn);assert_eq!(a.is_some(),b.is_some());
            if let(Some(a),Some(b))=(a,b){
                conserve(w,e,a);conserve(w,e,b);assert_eq!((a.water,a.residual_water,a.unused_energy),(b.water,b.residual_water,b.unused_energy));
                if w>=2&&a.water[0]!=a.water[1]{
                    let wet=if a.water[0]==1{0}else{1};let dry=1-wet;
                    if a.energy[dry]>19 {
                        assert_eq!(b.energy[wet],a.energy[wet]+1);assert_eq!(b.energy[dry],a.energy[dry]-1);assert!(b.energy[dry]>=19);
                        assert_eq!(&b.energy[2..],&a.energy[2..]);altered+=1;continue;
                    }
                }
                assert_eq!(a,b);same+=1;
            }else{denied+=1;}
        }}}}
        assert_eq!((same,altered,denied),(620,92,4944));
        println!("R374_WET_ONE neutral={same} paidMixedOne={altered} denied={denied} total={}",same+altered+denied);
    }
    #[test]
    fn paid_bounds_and_remainders_are_exact(){
        for w in 0u8..=6{for e in 0u8..=100{for n in 0..=1{for turn in 0..4{
            let f=funded_quarter_packet(w,n,e,0,turn);let expected=n==0&&((w==1&&e>=48)||(w>=2&&e>=76));assert_eq!(f.is_some(),expected);
            if let Some(v)=f{conserve(w,e,v);if w==1{assert_eq!(v.water.iter().filter(|&&x|x==1).count(),1);assert_eq!(v.unused_energy,0);}else{assert_eq!(v.energy,[19;4]);assert_eq!(v.unused_energy,e-76);}}
        }}}}
    }
}
