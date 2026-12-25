//! Observer-independent tie order for two already geometrically admissible
//! diagonal quarter-grain moves. No random draw, extra state, lineage ID,
//! material, collision footprint, or movement distance is introduced.

#[inline]
pub(super) fn diagonal_order(born:u32,tick:u32,x:usize,y:usize)->[usize;2] {
    // Both spatial parities alternate across adjacent quarter positions.
    // The existing eighth-tick physical clock alternates ties over time.
    // Grain birth is existing physical state, not an observation identity.
    if ((born/8) as usize^(tick/8) as usize^x^y)&1==0 {[0,1]} else {[1,0]}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detour_order_uses_only_physical_grain_state_and_alternates() {
        for born in [0u32,8,16,96,96000,u32::MAX-16]{
            for tick in [0u32,8,16,96,96000,u32::MAX-16]{
                for x in 0..6{
                    for y in 0..6{
                        let a=diagonal_order(born,tick,x,y);
                        assert!(a==[0,1]||a==[1,0]);
                        assert_eq!(a,diagonal_order(born,tick,x,y));
                        assert_eq!(a,[diagonal_order(born,tick,x+1,y)[1],diagonal_order(born,tick,x+1,y)[0]]);
                        assert_eq!(a,[diagonal_order(born,tick,x,y+1)[1],diagonal_order(born,tick,x,y+1)[0]]);
                        if tick<=u32::MAX-8 {
                            assert_eq!(a,[diagonal_order(born,tick+8,x,y)[1],diagonal_order(born,tick+8,x,y)[0]]);
                        }
                    }
                }
            }
        }
    }
}
