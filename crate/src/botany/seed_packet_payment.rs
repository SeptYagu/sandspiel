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
    // R243's normal partially hydrated head keeps four real E19 starts;
    // R261's W1 head instead divides its actual energy into minimum E12 shares.
    let one_share=w==1&&e>=4*12;
    if n!=0||(!one_share&&(w<2||e<4*19)){return None;}
    let turn=(tick/8) as usize%4+index%4;
    let in_turn=|j:usize|(j+4-turn%4)%4;
    let water=std::array::from_fn(|j|u8::from(in_turn(j)<usize::from(w.min(4))));
    let share_energy=one_share||conserve_paid_energy;
    let energy=std::array::from_fn(|j|if share_energy{e/4+u8::from(in_turn(j)<usize::from(e%4))}else{19});
    Some(PacketFunding{water,energy,residual_water:w-w.min(4),unused_energy:if share_energy{0}else{e-4*19}})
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
    fn paid_bounds_and_remainders_are_exact(){
        for w in 0u8..=6{for e in 0u8..=100{for n in 0..=1{for turn in 0..4{
            let f=funded_quarter_packet(w,n,e,0,turn);let expected=n==0&&((w==1&&e>=48)||(w>=2&&e>=76));assert_eq!(f.is_some(),expected);
            if let Some(v)=f{conserve(w,e,v);if w==1{assert_eq!(v.water.iter().filter(|&&x|x==1).count(),1);assert_eq!(v.unused_energy,0);}else{assert_eq!(v.energy,[19;4]);assert_eq!(v.unused_energy,e-76);}}
        }}}}
    }
}
