
#[allow(dead_code)]
mod quarter_physical_dry_key;
#[allow(dead_code)]
mod quarter_storage;
#[cfg(test)]
pub(crate) fn r308_physical_dry_key(before:u64,born:u32,p:(usize,usize),width:usize,height:usize,i:usize,tick:u32)->Option<u64>{
    quarter_physical_dry_key::physical_local_key(before,born,p.0,p.1,width,height,i,tick)
}
#[cfg(test)]
pub(crate) fn r308_actual_bank(grains:&[(usize,usize,u32,u8,u8)],husks:&[(usize,usize,u32,u32)],w:usize,h:usize)->(Vec<u32>,(u64,u64)){
    let mut b=quarter_storage::Bank::default();
    for &(x,y,born,water,energy) in grains{
        assert!(b.grains.insert((x,y),quarter_storage::Grain{born,water,energy}).is_none());
    }
    for &(x,y,q,water) in husks{
        assert!(b.husks.insert((x,y),quarter_storage::Husk{quarter_mineral:q,water}).is_none());
    }
    let words=b.checkpoint(w,h).expect("actual stable physical state must encode");
    let decoded=quarter_storage::Bank::decode(&words,w,h).expect("actual physical checkpoint must decode");
    assert_eq!(b,decoded);assert_eq!(decoded.checkpoint(w,h),Some(words.clone()));
    (words,b.totals())
}
