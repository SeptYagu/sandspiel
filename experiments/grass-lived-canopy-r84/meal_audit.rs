//! Original R71 test-only actual meal observer; no production path.
use crate::Species;
use std::cell::RefCell;
thread_local!{static MEALS:RefCell<[u64;4]>=RefCell::new([0;4]);}
pub(crate) fn standard_meal(mite:Species,edible:Species) {
    if mite!=Species::Mite{return;}
    let k=match edible {Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,_=>3};
    MEALS.with(|m|m.borrow_mut()[k]+=1);
}
fn food_totals()->[u64;4] {MEALS.with(|m|*m.borrow())}
