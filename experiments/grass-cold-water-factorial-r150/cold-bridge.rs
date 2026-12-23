
pub(crate) fn field_begin_cold(on:bool){
    MONITOR.with(|m|{assert!(m.borrow().is_none());*m.borrow_mut()=Some(Trace{active:on,..Default::default()});});
}
pub(crate) fn field_cold_receipts()->Vec<(u32,usize,usize,i16,u8,u8,u8,u8,bool)>{
    MONITOR.with(|m|m.borrow_mut().take().unwrap().changes)
}
