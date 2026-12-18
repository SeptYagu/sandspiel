//! Isolated native candidate: reduce the collision BODY of grass seeds only, without resizing the sprite or cells.
use super::super::{Species,Species::*,Universe,Cell,SandApi};
use super::super::{scenarios::Scenario,botany,lifecycle};
use super::Trial;
const MAX_GRASS:usize=4;
// Return distance to the FIRST free cell directly below a thin, grass-only stack.
// Landing must be connected around the local grass by real air. In a completely
// filled/capped or sealed pocket report blocked; never swap, shred or replace grass.
fn route(u:&Universe,x:usize,y:usize)->Result<usize,u8> {
    let h=u.height as usize;let w=u.width as usize;let i=x*h+y;
    for dy in 1..=MAX_GRASS+1 {
        if y+dy>=h {return Err(64);}
        match u.cells[i+dy].species {
            Plant if dy<=MAX_GRASS=>continue,
            Plant=>return Err(16), Empty if dy>1=>{
                // A clear top and bottom horizontal plus a side column proves the two
                // pockets share air; a small void sealed below the canopy is NOT a landing site.
                for sign in [-1isize,1] {
                    for dx in 1..=3 {
                        let nx=x as isize+sign*dx;if nx<0 || nx>=w as isize {break;}
                        let top=nx as usize*h+y;
                        if u.cells[top].species!=Empty || u.cells[top+dy].species!=Empty {break;}
                        if (1..dy).all(|d|u.cells[top+d].species==Empty){return Ok(dy);}
                    }
                }
                return Err(32);
            },_=>return Err(8)
        }
    }Err(16)
}
pub(crate) fn try_cross(api:&mut SandApi,c:Cell)->bool {
    let x=api.x as usize;let y=api.y as usize;
    let r=route(api.universe,x,y);
    let act=c.species==Seed && api.universe.habitat.thin_grass_seed && r.is_ok();
    let i=x*api.universe.height as usize+y;
    if let Some(t)=api.universe.life_trial.as_mut(){
        if t.collision_observing(){let id=t.positions[i].expect("untracked falling seed");
            t.records[id].thin_contact |=1 | r.map_or_else(|v|v,|_|2) | if act{4}else{0};}
    }
    if act {
        // The generic particle API is intentionally limited to two cells. Do not relax
        // that guard. This dedicated grass-only vertical transfer is reachable only
        // after route has validated every intervening cell and connected empty landing.
        let u=&mut api.universe;let dy=r.unwrap();let j=i+dy;
        assert!((2..=MAX_GRASS+1).contains(&dy) && c.species==Seed && u.cells[j].species==Empty);
        if let Some(t)=u.life_trial.as_mut() {t.transfer(i,j,false);}
        u.cells.swap(i,j);u.birth.swap(i,j);u.temperatures.swap(i,j);
        u.cells[i]=super::super::EMPTY_CELL;lifecycle::clear(u,i);
        u.cells[j].clock=u.generation.wrapping_add(1);u.marks.write(j);
    }
    act
}
pub(super) fn report(u:&Universe)->Vec<[u64;11]> {
    let t=u.life_trial.as_ref().unwrap();
    [Seed,TreeSeed].iter().map(|&sp|{
        let mut v=[0;11];for a in t.records.iter().filter(|a|a.species==sp){
            v[0]+=1;for pos in 0..7 {v[pos+1]+=u64::from(a.thin_contact&(1<<pos)!=0);}
            v[8]+=u64::from(a.finish.map_or(false,|x|x.1==lifecycle::Outcome::Germinated));
            v[9]+=u64::from(a.arrival);v[10]+=u64::from(a.finish.is_none());
        }v
    }).collect()
}
#[test]
fn lowered_seed_collision_same_column_and_closed_controls() {
    let mut count=[0;2];
    for thin in [false,true] {for kind in [Seed,TreeSeed] {for depth in 1..=4 {for dx in 0..8 {
        let mut s=Scenario::new(20,16);let x=4+dx;let y=2;let bottom=y+depth+1;
        s.set_with(x,y,kind,21,botany::pack(2,1));
        for row in y+1..bottom {s.set_with(x,row,Plant,70,botany::pack(2,1));}
        s.set_with(x,bottom+1,Soil,3,4);
        Trial::start(&mut s.u,false);super::seed_bed::enable(&mut s.u);s.u.habitat.thin_grass_seed=thin;
        let src=s.idx(x,y);let dest=s.idx(x,bottom);s.u.birth[src]=lifecycle::stamp(2400);
        let keep=s.u.cells[src+1..dest].to_vec();let donor=s.u.cells[src];
        let id=s.u.life_trial.as_ref().unwrap().positions[src];let temp=s.u.temperatures[src];
        s.u.simulation_ticks=(16-(x*5+y*3)%16) as u32;
        let api=SandApi{x:x as i32,y:y as i32,universe:&mut s.u};
        super::super::species::update_seed(donor,api);
        let passed=s.u.cells[dest].species==kind;assert_eq!(passed,thin&&kind==Seed);
        if kind==Seed {count[usize::from(thin)]+=usize::from(passed);}
        assert_eq!(&s.u.cells[src+1..dest],&keep[..]);let stop=if passed{dest}else{src};
        assert_eq!((s.u.cells[stop].rb,s.u.cells[stop].ra,s.u.birth[stop],s.u.temperatures[stop]),(donor.rb,donor.ra,lifecycle::stamp(2400),temp));
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[stop],id);
        assert_eq!((s.u.cells[dest+1].species,s.u.cells[dest+1].ra,s.u.cells[dest+1].rb),(Soil,3,4));
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }}}}
    assert_eq!(count,[0,32]);println!("TINY_FIXTURE ordinary={} thin={} lanes=32",count[0],count[1]);
    let mut s=Scenario::new(9,12);let (x,y)=(4,2);s.set(x,y+1,Plant);
    for stop in [Soil,Organic,Wall,Stone,Wood,TreeLeaf,TreeStem,Seed,TreeSeed,Water,Ice,Mite] {
        s.set(x,y+2,stop);assert_eq!(route(&s.u,x,y),Err(8));
    }
    s.set(x,y+2,Empty);s.set(x-1,y+2,Wall);s.set(x+1,y+2,Wall);s.set(x,y+3,Wall);
    assert_eq!(route(&s.u,x,y),Err(32));
    for k in 1..=5{s.set(x,y+k,Plant);}assert_eq!(route(&s.u,x,y),Err(16));
}

#[test] #[ignore]
fn seed_collision_cpu_pairs() {
    use std::time::Instant;
    fn one(size:usize,scene:usize,on:bool)->(u128,usize,usize) {
        let mut s=Scenario::new(size,size);
        s.u.seed_initial_simulation(137);
        if scene!=0 {for x in (3..size-3).step_by(4) {for y in (2..size-6).step_by(9){
            s.set_with(x,y,Seed,21,botany::pack(1,0));s.set_with(x,y+1,Plant,80,botany::pack(2,1));
            if scene==1 {s.set(x,y+2,Wall);}else{s.set_with(x,y+3,Soil,3,3);}
        }}}
        s.u.habitat.thin_grass_seed=on;
        let start=Instant::now();s.run(96);(start.elapsed().as_nanos(),s.count(Seed),s.count(Plant))
    }
    for size in [300,450]{for scene in 0..3 {
        let mut v=Vec::new();
        for p in 0..5{
            let (a,b)=if p%2==0 {let a=one(size,scene,false);(a,one(size,scene,true))}
                else {let b=one(size,scene,true);(one(size,scene,false),b)};
            if scene!=2 {assert_eq!((a.1,a.2),(b.1,b.2));}
            if p>0 {v.push((a.0 as u64,b.0 as u64));}
        }
        println!("TINY_CPU {}",serde_json::json!({"size":size,"scene":scene,"pairs":v,"steps":96}));
    }}
}
