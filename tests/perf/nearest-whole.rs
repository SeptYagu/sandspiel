// Cloud-only whole native tick comparison; deliberately no GPU or claim of real-time speed.
use super::{Cell,Species::*,Universe,Wind};
use sha2::{Digest,Sha256};
use std::{hint::black_box,time::Instant};

fn census(u:&Universe)->(usize,usize) {
    (u.cells.iter().filter(|c|c.species==Mite).count(),
     u.cells.iter().filter(|c|c.species==Predator).count())
}

fn feed(u:&mut Universe,n:i32,heavy:bool,i:u32) {
    for x in (12..n-12).step_by(if heavy {8} else {32}) {
        let h=n-13-(x%3);
        u.paint(x,h,2,Plant);
        u.paint(x+2,h,2,Fungus);
        u.paint(x+3,h+2,2,Organic);
        u.paint(x+4,h-2,if heavy {2} else {1},Mite);
        if (x/8+i as i32)%2==0 {u.paint(x+5,h-6,1,Predator);}
    }
}

fn load(n:i32,active:bool,heavy:bool)->Universe {
    let mut u=Universe::new(n,n);
    u.seed_initial_simulation(73);
    u.restore_simulation_ticks(2400);
    for x in 0..n {
        u.paint(x,n-1,1,Wall);
        for y in n-12..n-1 {u.paint(x,y,1,Soil);}
        if x%13==0 {u.paint(x,n-17,3,Water);}
    }
    for c in &mut u.cells {if c.species==Soil {c.rb=5;}}
    if active {
        for x in 0..n {
            for y in 0..n {
                let idx=(x*n+y) as usize;
                if (x/19+y/13)%3==0 {
                    u.winds[idx]=Wind{dx:if y%2==0 {138} else {114},dy:132,pressure:0,density:0};
                }
            }
        }
    } else {u.confirm_calm_wind();}
    feed(&mut u,n,heavy,0);
    u
}

fn state(u:&Universe)->String {
    let mut hash=Sha256::new();
    for Cell{species,ra,rb,clock} in &u.cells {hash.update([*species as u8,*ra,*rb,*clock]);}
    for x in &u.temperatures {hash.update(x.to_le_bytes());}
    for x in &u.birth {hash.update(x.to_le_bytes());}
    for f in u.winds.iter().chain(&u.burns) {hash.update([f.dx,f.dy,f.pressure,f.density]);}
    for q in u.weather_checkpoint(){hash.update(q.to_le_bytes());}
    for q in u.simulation_random_state(){hash.update(q.to_le_bytes());}
    for q in u.ecology_stats(){hash.update(q.to_le_bytes());}
    hash.update(u.simulation_ticks().to_le_bytes());
    format!("{:x}",hash.finalize())
}

#[test]
fn nearest_whole_screen() {
    for n in [300,450] {
        for regime in ["calm-heavy","active-heavy","active-sparse"] {
            let mut u=load(n,regime.starts_with("active"),regime.ends_with("heavy"));
            let start=census(&u);
            for _ in 0..32 {u.tick();}
            let mut ns=[0_u64;3];let mut chk=String::new();
            for k in 0..3 {
                feed(&mut u,n,regime.ends_with("heavy"),(k+1) as u32);
                let before=u.simulation_ticks();
                let t=Instant::now();
                for _ in 0..192 {black_box(&mut u).tick();}
                ns[k]=t.elapsed().as_nanos() as u64;
                assert_eq!(u.simulation_ticks()-before,192);
                chk.push_str(&state(&u));chk.push(',');
            }
            let end=census(&u);
            println!("NEAREST_WHOLE {n} {regime} {} {} {} {} {} {} {} {chk}",
                ns[0],ns[1],ns[2],start.0,start.1,end.0,end.1);
        }
    }
}
