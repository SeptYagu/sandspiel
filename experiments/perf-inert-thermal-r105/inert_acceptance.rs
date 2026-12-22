use super::*;
use crate::{botany,scenarios::Scenario};
use serde_json::json;
use std::cell::Cell;
use std::time::Instant;

thread_local!{static BASE:Cell<bool> = Cell::new(false);}
pub(super) fn use_baseline()->bool{BASE.with(Cell::get)}
fn arm(v:bool){BASE.with(|s|s.set(v));}

fn board(n:usize,case:&str,seed:u32)->Scenario {
    use Species::*;
    let mut q=Scenario::new(n,n);
    q.u.seed_initial_simulation(seed);
    q.u.restore_simulation_ticks(2*crate::climate::DAY_TICKS);
    let mid=n/2;
    match case {
        "terrain"=>{
            for x in 0..n{
              let surface=mid+((x+seed as usize)%31)/4;
              for y in surface..n-1{
                if y<n*3/4{q.set_with(x,y,Soil,3,4);}
                else if (x+207+seed as usize)%20>=3 {q.set(x,y,Stone);}
                else {q.set(x,y,Sand);}
                if (x+2*y)%141==0&&y>=n*3/4 {q.set_with(x,y,Organic,botany::pack(3,4),18);}
              }
              q.set(x,n-1,Wall);
              if x%7==4{q.set_with(x,surface-1,Plant,60,botany::pack(2,1));}
              if x%17==3{q.set_with(x,surface-1,Seed,35,botany::pack(1,1));}
            }
        },
        "dense_sand"=>{
            for x in 0..n {
              q.set(x,n-1,Wall);
              for y in n/4..n-1 {q.set(x,y,Sand);}
            }
        },
        "water"=>{
            for x in 0..n {
              q.set(x,n-1,Wall);
              for y in mid..n-1{
                let z= match (x/8+y/16)%5 {0=>Water,1=>Ice,2=>Steam,3=>Lava,_=>Stone};
                q.set(x,y,z);
                let i=q.idx(x,y);
                q.u.temperatures[i]=match z{Water=>if x%3==0{-2}else{100},Ice=>2,
                    Steam=>85,Lava=>700,_=>20};
              }
            }
        },
        "empty"=>{},
        _=>panic!("unrecognized physical context")
    }
    q
}
fn same(a:&Universe,b:&Universe){
    assert_eq!(a.simulation_ticks(),b.simulation_ticks());
    assert_eq!(a.thermal_tick,b.thermal_tick);
    assert_eq!(a.generation,b.generation);
    assert!(a.cells==b.cells&&a.temperatures==b.temperatures&&a.birth==b.birth&&a.winds==b.winds&&a.burns==b.burns,
        "real cell/temperature/age/wind bytes");
    assert_eq!(a.simulation_random_state(),b.simulation_random_state());
    assert_eq!(a.weather_checkpoint(),b.weather_checkpoint());
    assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint());
    assert_eq!(a.ecology_stats(),b.ecology_stats());
    assert_eq!(a.animal_birth_observation(),b.animal_birth_observation());
    assert_eq!(a.animal_death_observation(),b.animal_death_observation());
    assert_eq!(a.grass_seed_birth_observation(),b.grass_seed_birth_observation());
    assert_eq!(a.grass_germination_observation(),b.grass_germination_observation());
}
fn proof(n:usize,case:&str,seed:u32)->serde_json::Value{
    let mut a=board(n,case,seed);let mut b=board(n,case,seed);
    same(&a.u,&b.u);
    let starts=b.u.cells.chunks_exact(n).map(|c|c.chunks_exact(16).filter(|r|r.iter().all(no_air_or_phase)).count()).sum::<usize>();
    if matches!(case,"terrain"|"dense_sand"){assert!(starts>n*3);}
    if matches!(case,"empty"){assert_eq!(starts,0);}
    for t in 1..=1200{
        if t==127 {for q in [&mut a,&mut b]{
            q.u.push_undo();q.u.paint(83,24,5,Species::Water);q.u.paint(39,40,3,Species::Lava);
        }}
        if t==146 {for q in [&mut a,&mut b] {assert_ne!(q.u.pop_undo_checkpoint(),0);}}
        arm(true);a.u.tick();
        arm(false);b.u.tick();
        same(&a.u,&b.u);
    }
    let d=b.u.ecology_stats();
    json!({"width":n,"case":case,"seed":seed,"steps":1200,"same":true,
            "actualInitiallyInertGroups":starts,"actualW":d[25],"actualN":d[26]})
}
fn measure(n:usize,case:&str,seed:u32,before:bool)->u64{
    let mut q=board(n,case,seed);
    arm(before);
    for _ in 0..96{q.u.tick();}
    let start=Instant::now();
    for _ in 0..420{q.u.tick();}
    let ns=start.elapsed().as_nanos() as u64;
    std::hint::black_box(&q.u.cells);
    std::hint::black_box(&q.u.temperatures);
    arm(false);
    ns
}
#[test]
fn r105_inert_thermal_groups_are_exact(){
    use Species::*;
    let air=[19i16;16];
    let temps=[101i16,710,-15,0,2,85,100,-2,18,19,20,42,700,55,62,455];
    let plain=[Sand,Stone,Organic,Soil];
    let mut authored:Vec<_>=(0..16).map(|i|crate::Cell{species:plain[i%4],ra:31,rb:6,clock:12}).collect();
    assert!(stable_group::<true>(&authored,&temps,&air) && !stable_group::<false>(&authored,&temps,&air));
    for j in 0..16{
        for kind in [Water,Ice,Steam,Lava,Empty]{
            let prev=authored[j];authored[j].species=kind;
            assert!(!stable_group::<true>(&authored,&temps,&air));
            authored[j]=prev;
        }
    }
    let specs=[(300,"terrain",308011),(450,"terrain",485031),(450,"dense_sand",64184),
               (300,"empty",219877),(450,"water",790911)];
    let parity:Vec<_>=specs.iter().map(|&(n,s,r)|proof(n,s,r)).collect();
    let timing:Vec<_>=specs.iter().map(|&(n,s,r)|{
        let mut pairs=Vec::new();
        for k in 0..9{
            let seed=r+k;
            let [a,b]=if k%2==0{[measure(n,s,seed,true),measure(n,s,seed,false)]}
            else{let b=measure(n,s,seed,false);[measure(n,s,seed,true),b]};
            pairs.push([a,b]);
        }
        json!({"width":n,"case":s,"stepsEach":420,"pairsNs":pairs})
    }).collect();
    println!("R105_NATIVE {}",json!({"parity":parity,"timing":timing,"boundaryCases":80,"hardwareOrBrowserTiming":false}));
}
