
// Test-only access for separate field instrumentation. No changes above in R190d.
pub(super) fn before_actual_field(on:bool){start(on);}
pub(super) fn actual_field_events()->Vec<Value>{
 ASH.with(|s|s.borrow().as_ref().unwrap().sites.clone())
}
pub(super) fn finish_actual_field(){let _=end();}
