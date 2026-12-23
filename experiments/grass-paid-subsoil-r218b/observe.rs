// Data collection only. Called after the ordinary transport function physically processed
// an existing neighboring soil cell. Accept the SAME owner's destination at the same
// index only during the first 8-tick ecology interval after insertion. Do not infer uptake from reserves.
pub(super) fn field_debit(u:&mut Universe,i:usize,j:usize,prior:Cell) {
    let now=u.simulation_ticks as usize;
    if j!=i+1 || prior.species!=Species::Soil || (prior.ra==u.cells[j].ra && prior.rb==u.cells[j].rb) {return;}
    let owner=u.life_trial.as_ref().and_then(|t|t.positions[i]);
    if let Some(t)=u.r218b_tickets.iter_mut().rev().find(|t|t[1]==i && Some(t[2])==owner) {
        if now!=t[0]+8{return;}
        if prior.rb>u.cells[j].rb && t[3]==0 {assert_eq!(prior.rb-u.cells[j].rb,1);t[3]=now;}
        if prior.ra>u.cells[j].ra && t[4]==0 {assert_eq!(prior.ra-u.cells[j].ra,1);t[4]=now;}
    }
}
