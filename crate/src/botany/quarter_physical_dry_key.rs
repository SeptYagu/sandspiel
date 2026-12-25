//! Portable helper verified in native research; not wired to production. Current dry-bed
//! local random stream remains private to the actual physical grain; no new
//! global RNG advance or test lineage ID is needed. A position is the actual
//! existing quarter slot, not an observer-assigned identity.
use std::convert::TryFrom;

pub(super) fn physical_local_key(before:u64,born:u32,x:usize,y:usize,width:usize,height:usize,i:usize,tick:u32)->Option<u64>{
    let w=width.checked_mul(2)?;let h=height.checked_mul(2)?;
    if x>=w||y>=h||height==0||i!=((x/2).checked_mul(height)?).checked_add(y/2)?{return None;}
    let ordinal=u32::try_from(x.checked_mul(h)?.checked_add(y)?).ok()?;
    let physical=(u64::from(born)<<32)|u64::from(ordinal);
    Some(before^physical.rotate_left(17)^(i as u64).rotate_left(37)^u64::from(tick).rotate_left(53))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn physical_key_is_slot_birth_tick_and_existing_state_only(){
        let k=|x,y,b,t|physical_local_key(173,b,x,y,450,450,(x/2)*450+y/2,t).unwrap();
        let a=k(20,21,96000,96120);
        assert_eq!(a,k(20,21,96000,96120));
        assert_ne!(a,k(21,21,96000,96120));
        assert_ne!(a,k(20,20,96000,96120));
        assert_ne!(a,k(20,21,96008,96120));
        assert_ne!(a,k(20,21,96000,96128));
        assert!(physical_local_key(173,96000,900,2,450,450,0,96120).is_none());
        assert!(physical_local_key(173,96000,20,21,450,450,1,96120).is_none());
    }
}
