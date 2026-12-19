// Read inside the real seed update after shared parking returned false, not on rendered frames.
// mask: bit0 left-level, bit1 left-diagonal-down, bit2 right-level, bit3 right-diagonal-down.
// Boundary is closed. Each closed integer tick interval reproduces every measured decision.
#[derive(Serialize)]
struct GapRun { first:u32,last:u32,x:usize,y:usize,mask:u8 }
thread_local!{static GAP:RefCell<BTreeMap<usize,Vec<GapRun>>>=RefCell::new(BTreeMap::new());}
pub fn gap(u:&Universe,i:usize,id:usize,b:Species){
    if !u.test_shared_bed || b!=Plant || below(u,i,2)!=Some(Plant){return;}
    let h=u.height as usize;let x=i/h;let y=i%h;let w=u.width as usize;
    let pair=|xq:Option<usize>|->u8{if let Some(k)=xq {
        let j=k*h+y; u8::from(u.cells[j].species==Empty) | (u8::from(u.cells[j+1].species==Empty)<<1)
    }else{0}};
    let m=pair(x.checked_sub(1))|(pair((x+1<w).then_some(x+1))<<2);let t=u.simulation_ticks;
    GAP.with(|g|{let mut g=g.borrow_mut();let a=g.entry(id).or_default();
        if let Some(last)=a.last_mut(){assert!(t>=last.last,"nonmonotonic native clock");
            if last.last+1==t && last.x==x && last.y==y && last.mask==m{last.last=t;return;}}
        a.push(GapRun{first:t,last:t,x,y,mask:m});});
}
pub fn gaps()->serde_json::Value{GAP.with(|g|serde_json::to_value(&*g.borrow()).unwrap())}
