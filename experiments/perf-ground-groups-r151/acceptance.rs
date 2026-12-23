use super::*;
use crate::{Cell,botany,scenarios::Scenario};
use serde_json::{json,Value};
use std::{cell::Cell as RustCell,env,fs,path::PathBuf,time::Instant};
thread_local!{static SWITCH:RustCell<bool>=const{RustCell::new(false)};}
pub(super) fn enabled()->bool{SWITCH.with(RustCell::get)}
fn arm(on:bool){SWITCH.with(|q|q.set(on));}
fn generated(name:&str,offset:u32)->Scenario {
    use sha2::{Digest,Sha256};
    let path=PathBuf::from(env::var("R151_LAYOUT").unwrap()).join(name);
    let meta:Value=serde_json::from_slice(&fs::read(path.join("meta.json")).unwrap()).unwrap();
    let raw=fs::read(path.join("cells.bin")).unwrap();
    let heat=fs::read(path.join("heat.bin")).unwrap();
    let n=meta["size"].as_u64().unwrap() as usize;
    assert_eq!(meta["label"].as_str(),Some(name));
    assert_eq!((raw.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(meta["cells"],json!(format!("{:x}",Sha256::digest(&raw))));
    assert_eq!(meta["heat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut sc=Scenario::new(n,n);
    for (i,c) in raw.chunks_exact(4).enumerate(){
        let species=match c[0] {
            0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,
            13=>Species::Stone,19=>Species::Seed,22=>Species::Soil,
            _=>panic!("unexpected opening material {}",c[0]),
        };
        sc.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        sc.u.temperatures[i]=i16::from_le_bytes([heat[2*i],heat[2*i+1]]);
    }
    sc.u.test_shared_bed=true;
    sc.u.seed_initial_simulation(meta["rng"].as_u64().unwrap() as u32);
    sc.u.restore_simulation_ticks(meta["ticks"].as_u64().unwrap() as u32+offset);
    let d=sc.u.ecology_stats();
    assert_eq!([d[25],d[26],d[Species::Seed as usize]].map(u64::from),
        [meta["W"].as_u64().unwrap(),meta["N"].as_u64().unwrap(),meta["S"].as_u64().unwrap()]);
    sc
}
fn exact(a:&Universe,b:&Universe,tag:&str,t:usize){
    assert!(a.cells==b.cells && a.temperatures==b.temperatures && a.birth==b.birth
       && a.winds==b.winds && a.burns==b.burns, "{tag} state first difference at {t}");
    assert_eq!((a.simulation_ticks(),a.generation,a.thermal_tick),
               (b.simulation_ticks(),b.generation,b.thermal_tick),"{tag} clock at {t}");
    assert_eq!(a.simulation_random_state(),b.simulation_random_state(),"{tag} RNG at {t}");
    assert_eq!(a.weather_checkpoint(),b.weather_checkpoint(),"{tag} weather at {t}");
    assert_eq!(a.shared_bed_checkpoint(),b.shared_bed_checkpoint(),"{tag} bed at {t}");
    assert_eq!(a.natural_colony_arrivals(),b.natural_colony_arrivals(),"{tag} arrivals at {t}");
    assert_eq!(a.water_flow_observation(),b.water_flow_observation(),"{tag} liquid at {t}");
    assert_eq!(a.grass_mineral_flow_observation(),b.grass_mineral_flow_observation(),"{tag} minerals at {t}");
    assert_eq!(a.grass_seed_birth_observation(),b.grass_seed_birth_observation(),"{tag} seed at {t}");
    assert_eq!(a.grass_germination_observation(),b.grass_germination_observation(),"{tag} germination at {t}");
    assert_eq!(a.animal_birth_observation(),b.animal_birth_observation(),"{tag} animal birth at {t}");
    assert_eq!(a.animal_death_observation(),b.animal_death_observation(),"{tag} animal death at {t}");
}

const SCENES:[&str;6]=["grass300","wet450","active300","active450","interrupted450","empty300"];
fn board(key:&str)->Scenario {
    use Species::*;
    match key{
        "grass300"|"wet450"=>generated(key,0),
        "empty300"=>Scenario::new(300,300),
        "active300"|"active450"=>{
            let n=if key=="active300"{300}else{450};
            let mut q=Scenario::new(n,n);q.u.test_shared_bed=true;
            q.u.seed_initial_simulation(98153213+n as u32);
            q.u.restore_simulation_ticks(192000);
            for x in 0..n{
                let y=n/2+(x/23)%9;
                for yy in y..n-1{
                    if (x/29+yy/37)%23==9{q.set_with(x,yy,Organic,botany::pack(2,4),7);}
                    else{q.set_with(x,yy,Soil,5,3);}
                }
                q.set(x,n-1,Wall);
                if x%4==1 {q.set_with(x,y-1,Plant,55,botany::pack(2,1));}
                if x%27==3 {q.set_with(x,y-1,Fungus,33,botany::pack(2,1));}
                if x%23==2 {q.set_with(x,y-2,Mite,55,botany::pack(2,1));}
                if x%53==3 {q.set_with(x,y-3,Predator,65,botany::pack(2,1));}
                if x%17==0 {q.set(x,y-1,Water);}
                if x%37==0 {q.set_with(x,y-2,Seed,30,botany::pack(0,0));}
            }
            q
        },
        "interrupted450"=>{
            let n=450;let mut q=Scenario::new(n,n);q.u.seed_initial_simulation(237104166);
            for x in 0..n{
                for y in 0..n{
                    let v=(x+y)%8;
                    q.set_with(x,y,match v{0|2=>Soil,1=>Organic,3=>Stone,4=>Sand,5=>Water,6=>Wall,_=>Empty},
                       if v==1{botany::pack(2,1)}else if v==0||v==2{4}else if v==7{0}else{110},if v==0||v==2{4}else{0});
                }
            }
            q
        },
        _=>panic!("case"),
    }
}
fn snapshot(a:&Work,b:&Work,tag:&str){
    assert_eq!((&a.ground,&a.animals),(&b.ground,&b.animals),"{tag} changed native spans");
    assert_eq!(&a.plants,&b.plants,"{tag} changed original plant visitation order");
    assert_eq!(&a.trees,&b.trees,"{tag} changed original wood visitation order");
}
fn edge()->u32{
    use Species::*;
    let states=[Soil,Organic,Empty,Plant,TreeRoot,TreeStem,TreeLeaf,Mite,Predator,Seed,Fungus,Water,Ice,Steam,Sand,Wall,Lava];
    let mut rng=1239053301u32;let mut checks=0;
    for h in [1,7,8,9,15,16,17,29,31,65,301,449]{
        for k in 0..48{
            let w=if k%3==0{1}else if k%3==1{2}else{7};
            let mut q=Scenario::new(w,h);
            for x in 0..w{
                for y in 0..h{
                    rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    let off=if k%5==0{0}else if k%5==1{1}else if k%5==2&&y>h/3&&(x+y)%11<9{
                        ((x+y)&1) as u32
                    }else{(rng>>12)%states.len() as u32};
                    q.set(x,y,states[off as usize]);
                }
            }
            let mut a=Work::default();let mut b=Work::default();
            a.scan_scalar(&q.u);b.scan_grouped(&q.u);snapshot(&a,&b,"independent native prepass pattern");
            // Same reused scratch objects must clear previous indices after edit,
            // including trailing edge or emptied cells between exact maps.
            for x in 0..w{q.set(x,h-1,if k%2==0{Plant}else{Empty});}
            a.scan_scalar(&q.u);b.scan_grouped(&q.u);snapshot(&a,&b,"edited pattern");
            checks+=2;
        }
    }
    checks
}
fn real_parity(key:&str)->Value{
    let mut a=board(key);let mut b=board(key);
    for q in [&mut a,&mut b]{
        q.u.start_water_flow_observation();q.u.start_grass_mineral_flow_observation();
    }
    let start=a.u.simulation_ticks();
    exact(&a.u,&b.u,key,0);
    let mut checks=1;
    for i in 1..=7200{
        arm(false);a.u.tick();
        arm(true);b.u.tick();
        if i<=128 || i%64==0||i==7200{exact(&a.u,&b.u,key,i);checks+=1;}
    }
    arm(false);
    let c=b.u.ecology_stats();
    json!({"case":key,"steps":7200,"checkpoints":checks,"absoluteTicks":[start,b.u.simulation_ticks()],
           "finalMatter":[c[25],c[26]],"finalSpecies":c,"exactNativePair":true})
}
fn timed(label:&str,fast:bool,kind:&str)->u64{
    let mut a=board(label);
    arm(fast);
    a.run(96);
    let mut index=Work::default();
    let start=Instant::now();
    if kind=="index-only" {
        for _ in 0..640 {
            if fast {index.scan_grouped(std::hint::black_box(&a.u));}
            else {index.scan_scalar(std::hint::black_box(&a.u));}
            std::hint::black_box(&index);
        }
    }else {
        a.run(768);
        std::hint::black_box(&a.u.cells);
        std::hint::black_box(&a.u.temperatures);
    }
    let ns=start.elapsed().as_nanos() as u64;
    arm(false);ns
}
#[test]
#[ignore]
fn r151_actual_dense_ground_index_contract(){
    let patterns=edge();
    let out=SCENES.iter().copied().map(real_parity).collect::<Vec<_>>();
    fs::write(env::var("R151_PARITY").unwrap(),serde_json::to_vec(&json!({"nativeExact":out,"patterns":patterns})).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r151_actual_paired_ground_speed(){
    let mut out=Vec::new();
    for label in SCENES {
        for kind in ["index-only","whole-native"]{
            let mut pairs=Vec::new();
            for r in 0..9{
                let start=r%2!=0;
                let x=timed(label,start,kind);let y=timed(label,!start,kind);
                pairs.push(if start{[y,x]}else{[x,y]});
            }
            out.push(json!({"case":label,"mode":kind,"pairsNs":pairs,"units":if kind=="index-only"{640}else{768}}));
        }
    }
    fs::write(env::var("R151_TIMING").unwrap(),serde_json::to_vec(&json!({"timings":out,"pairedOrder":"alternating on one runner, equal canonical start"})).unwrap()).unwrap();
}
