"""Stage only the native experimental binary, never WASM or production source."""
from pathlib import Path as P
def rep(path, old, new):
 p=P(path);t=p.read_text();assert t.count(old)==1,(path,old,t.count(old));p.write_text(t.replace(old,new))
l='crate/src/lib.rs';sp='crate/src/species.rs';h='crate/src/lifetime.rs';pr='crate/src/lifetime/ordinary0804.rs'
rep(l,'#[cfg(test)] test_n2_buffer:bool,','#[cfg(test)] test_n2_buffer:bool,\n    #[cfg(test)] o1_radius:u8,')
rep(l,'#[cfg(test)] test_n2_buffer:false,','#[cfg(test)] test_n2_buffer:false,\n            #[cfg(test)] o1_radius:0,')
rep(h,'#[serde(default)] ordinary_site:usize,','#[serde(skip)] o1_events:[u32;6],\n    #[serde(default)] ordinary_site:usize,')
rep(h,'Self {route_pos:0,','Self {o1_events:[0;6],route_pos:0,')
with P(h).open('a') as f:f.write("""
pub(super) fn o1_note(u:&mut Universe,src:usize,d:u8,moved:bool){
    if let Some(t)=&mut u.life_trial {
        let id=t.positions[src].expect("untracked resident seed at native canopy decision");
        assert_eq!(t.records[id].species,Seed);
        let a=&mut t.records[id].o1_events;
        a[d as usize]+=1;if moved {a[5]+=1;}
    }
}
""")
# SandApi.get is deliberately limited to adjacent interaction. For a read-only scan use
# bounded grid coordinates; actual moves are always one step.
rep(sp,'pub fn update_seed(cell: Cell, mut api: SandApi)',"""
#[cfg(test)]
fn o1_lip(u:&super::Universe,x:i32,y:i32)->(u8,i32){
    if y<0 || y+1>=u.height || x<0 || x>=u.width {return (0,0);}
    let prefer=if y%2==0 {-1_i32}else{1_i32};
    let mut best=(0u8,0_i32);
    for dx in [prefer,-prefer].iter().copied(){
        for d in 1..=4_i32 {
            let nx=x+dx*d;if nx<0 || nx>=u.width{break;}
            let j=u.get_index(nx,y);
            if u.cells[j].species!=Species::Empty {break;}
            match u.cells[j+1].species {
                Species::Plant=>continue,
                Species::Empty=>{if best.0==0 || (d as u8)<best.0 {best=(d as u8,dx);}break;}
                _=>break
            }
        }
    }
    best
}
pub fn update_seed(cell: Cell, mut api: SandApi)""")
needle='if super::shared_bed::try_park(api.universe,src){return;}'
rep(sp,needle,needle+"""
        #[cfg(test)] {
            let (d,dx)=o1_lip(api.universe,api.x,api.y);
            let move_it=d>0 && d<=api.universe.o1_radius;
            super::lifetime::o1_note(api.universe,src,d,move_it);
            if move_it {api.move_to(dx,0,cell,true);return;}
        }""")
with P(sp).open('a') as f:f.write("""
#[test]
fn o1_geometry_micro(){
    use self::Species::*;
    let mut u=super::Universe::new(11,9);u.reset();
    for c in &mut u.cells {c.species=Empty;}
    fn put(u:&mut super::Universe,x:i32,y:i32,s:Species){let i=u.get_index(x,y);u.cells[i].species=s;}
    let (x,y)=(5,4);put(&mut u,x,y,Seed);put(&mut u,x,y+1,Plant);
    assert_eq!(o1_lip(&u,x,y),(1,-1)); // equidistant tie constant for row
    put(&mut u,x-1,y,Wall);for dx in 1..=3{put(&mut u,x+dx,y+1,Plant);}
    assert_eq!(o1_lip(&u,x,y),(4,1));
    put(&mut u,x+3,y,Seed);assert_eq!(o1_lip(&u,x,y),(0,0));
    put(&mut u,x+3,y,Empty);put(&mut u,x+2,y+1,Soil);assert_eq!(o1_lip(&u,x,y),(0,0));
    put(&mut u,x+2,y+1,Plant);put(&mut u,x+4,y+1,Plant);assert_eq!(o1_lip(&u,x,y),(0,0)); // outside frozen radius
    assert_eq!(o1_lip(&u,0,8),(0,0)); // no wrap
}
""")
rep(pr,'u.test_n2_buffer=buffer;', """u.test_n2_buffer=buffer;
    u.o1_radius=env::var("O1").unwrap().parse::<u8>().unwrap();assert!([0,1,4].contains(&u.o1_radius));""")
rep(pr,'    let routes:Vec<_>=emitted.keys()',"""    let o1:Vec<_>=emitted.keys().map(|&id|json!({"seed":id,"events":tr.records[id].o1_events})).collect();
    fs::write(env::var("O1TRACE").unwrap(),serde_json::to_vec(&o1).unwrap()).unwrap();
    let routes:Vec<_>=emitted.keys()""")
