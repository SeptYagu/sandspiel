//! Frozen optional-v2 inputs, stock Universe exact observer ON/OFF.
use super::{begin,set,snapshot};
use super::super::{Cell,Species,Universe,climate,scenarios::Scenario,soil};
use self::Species::{Empty,Soil,Stone,Steam,Wall,Water,Seed,Plant,Fungus,Mite,Predator};
use serde_json::{json,Value};
use std::{env,fs,path::{Path,PathBuf}};

const STEPS:u32=9600;
const SAMPLE:[u32;19]=[0,1,2,4,8,16,32,64,96,128,192,256,384,512,640,1200,2400,4800,9600];
fn num(m:&Value,k:&str)->usize {m[k].as_u64().unwrap() as usize}
fn cells(u:&Universe)->Vec<u8>{u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect()}
fn heat(u:&Universe)->Vec<u8>{u.temperatures.iter().flat_map(|x|x.to_le_bytes()).collect()}
fn same(a:&Universe,b:&Universe,at:u32){
    assert!(a.cells==b.cells&&a.temperatures==b.temperatures&&a.birth==b.birth,"physical raw state mismatch at {at}");
    assert!(a.simulation_ticks==b.simulation_ticks&&a.thermal_tick==b.thermal_tick&&
        a.simulation_random_state()==b.simulation_random_state()&&a.weather_checkpoint()==b.weather_checkpoint()&&
        a.shared_bed_checkpoint()==b.shared_bed_checkpoint()&&a.grass_germination_observation()==b.grass_germination_observation()&&
        a.animal_birth_observation()==b.animal_birth_observation()&&a.animal_death_observation()==b.animal_death_observation(), "raw metadata/RNG at {at}");
    assert!(a.life_trial.is_none()&&b.life_trial.is_none(),"stock default fast particle path");
}
fn image(u:&Universe)->Vec<u8>{
    let mut v=cells(u);v.extend(heat(u));
    for &x in &u.birth {v.extend_from_slice(&x.to_le_bytes());}
    v.extend(serde_json::to_vec(&json!({"tick":u.simulation_ticks(),"phase":u.thermal_tick,"rng":u.simulation_random_state(),
        "weather":u.weather_checkpoint(),"shared":u.shared_bed_checkpoint(),"grass":u.grass_germination_observation(),
        "births":u.animal_birth_observation(),"deaths":u.animal_death_observation(),
        "totals":u.ecology_stats(),"wparts":u.ecology_water_ledger()})).unwrap());
    v
}
fn load(dir:&Path,m:&Value)->(Scenario,[(usize,usize);2]){
    assert_eq!(m["arm"].as_str(),Some("v2"));
    let n=num(m,"n");assert!(matches!(n,300|450));
    let raw=fs::read(dir.join("cells.bin")).unwrap();
    let t=fs::read(dir.join("heat.bin")).unwrap();
    assert_eq!((raw.len(),t.len()),(4*n*n,2*n*n));
    let mut s=Scenario::new(n,n);
    for (i,c) in raw.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected stock board material")};
        s.u.cells[i]=Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([t[i*2],t[i*2+1]]);
    }
    assert_eq!(cells(&s.u),raw);assert_eq!(heat(&s.u),t);
    assert!(s.u.test_generous_ecology&&s.u.test_root_contiguous_reach&&s.u.test_partial_leaf_grazing&&
        !s.u.habitat.uptake&&s.u.life_trial.is_none()&&s.u.birth.iter().all(|&x|x==0)&&s.u.shared_bed_checkpoint().is_empty());
    s.u.test_shared_bed=true;
    let start=num(m,"startDay");assert!(matches!(start,0|10));
    s.u.seed_initial_simulation(num(m,"rngSeed") as u32);
    s.u.restore_simulation_ticks(start as u32*STEPS);
    let v=|k:usize,i:usize|m["pools"][k][i].as_u64().unwrap() as usize;
    let band=[(v(0,0),v(0,1)),(v(1,0),v(1,1))];
    let e=s.u.ecology_stats();
    assert_eq!((e[25] as usize,e[26] as usize,e[Seed as usize] as usize),(num(m,"water"),num(m,"mineral"),num(m,"seeds")));
    assert_eq!([e[Plant as usize],e[Fungus as usize],e[Mite as usize],e[Predator as usize]],[0;4]);
    let mut water=[0usize;2];
    for (i,c) in s.u.cells.iter().enumerate(){
        if c.species==Water{
            let x=i/n;let k=band.iter().position(|&(a,b)|(a..=b).contains(&x)).expect("opening liquid not in either real basin");
            water[k]+=1;
        }
    }
    assert_eq!(water,[v(0,3),v(1,3)]);
    (s,band)
}

#[test]
#[ignore]
fn map02_pond_flux_1849_native(){
    let dir=PathBuf::from(env::var("POND_FIXTURE").unwrap());
    let output=PathBuf::from(env::var("POND_OUT").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(dir.join("meta.json")).unwrap()).unwrap();
    let (mut measured,bands)=load(&dir,&m);let (mut control,b2)=load(&dir,&m);assert_eq!(bands,b2);
    begin(num(&m,"n"),bands);same(&measured.u,&control.u,0);
    let start=measured.u.simulation_ticks();let e=measured.u.ecology_stats();let budget=[e[25],e[26]];
    fs::write(output.join("opened.cells"),cells(&measured.u)).unwrap();
    fs::write(output.join("opened.heat"),heat(&measured.u)).unwrap();
    println!("POND_B_INPUT {}",json!({"layout":m,"absolute_start":start,"steps":STEPS,"rng":measured.u.simulation_random_state(),
        "W":budget[0],"N":budget[1],"provenance":false,"stock_fast":true}));
    for t in 0..=STEPS{
        if t>0{
            set(true);measured.u.tick();set(false);control.u.tick();
            same(&measured.u,&control.u,t);
        }
        assert_eq!(measured.u.simulation_ticks(),start+t);
        if SAMPLE.contains(&t) {
            let (counts,first,side)=snapshot();let a=measured.u.ecology_stats();
            let w=measured.u.ecology_water_ledger();
            assert_eq!(&a[25..27],&budget);
            assert_eq!(w.iter().sum::<u32>(),budget[0]);
            assert_eq!(a[Water as usize],w[0]);
            println!("POND_B_SAMPLE {}",json!({"elapsed":t,"counts":counts,"first":first,
                "water_parts":w,"soil_source_left_right":side,"whole_W":budget[0],"whole_N":budget[1]}));
        }
    }
    let x=image(&measured.u);let y=image(&control.u);
    assert_eq!(x,y);
    fs::write(output.join("end.ON"),x).unwrap();fs::write(output.join("end.OFF"),y).unwrap();
    println!("POND_B_PARITY {}",json!({"exact_steps":STEPS,"observer_off_independent":true,"whole_water":budget[0],"whole_mineral":budget[1],"labelled_particles":0}));
}

fn miniature(kind:&str)->(Scenario,usize){
    let mut s=Scenario::new(7,8);
    s.u.seed_initial_simulation(5519);
    let y=4;let p=s.idx(3,y);
    if kind=="soil_evap"{
        s.set_with(3,y,Soil,4,2);s.u.temperatures[p]=78;
    }else if kind=="ingress" {
        s.set(3,y,Water);s.set_with(3,y+1,Soil,4,2);
    }else{
        s.set(3,y,Water);s.u.temperatures[p]=78;
        if kind!="falling_evap" {s.set(3,y+1,Stone);}
        if kind=="sealed" {s.set(3,y-1,Wall);}
    }
    (s,p)
}
#[test]
fn map02_pond_flux_1849_guard(){
    for (kind,k) in [("ingress",Some(0)),("surface_evap",Some(3)),("falling_evap",Some(4)),("soil_evap",Some(5)),("sealed",None)]{
        let (mut a,p)=miniature(kind);let (mut b,j)=miniature(kind);assert_eq!(p,j);
        begin(8,[(0,6),(7,8)]);
        let st=a.u.ecology_stats();
        if kind=="ingress"{
            set(true);soil::step_rows(&mut a.u,5..6);set(false);soil::step_rows(&mut b.u,5..6);
        }else{
            for i in 1..=2048{
                set(true);climate::step(&mut a.u);set(false);climate::step(&mut b.u);
                same(&a.u,&b.u,i);
                if a.u.ecology_stats()[Steam as usize]>0{break;}
            }
        }
        same(&a.u,&b.u,0);
        assert_eq!(&a.u.ecology_stats()[25..27],&st[25..27]);
        let (counts,first,side)=snapshot();assert_eq!(side,[[0;2];3]);
        if let Some(k)=k{
            assert_eq!(counts[0][k],1);assert_eq!(counts.iter().flatten().sum::<u64>(),1);
            assert!(first[0][k].is_some());
        }else{assert_eq!(counts,[[0;6];3]);assert_eq!(a.u.cells[p].species,Water);}
        println!("POND_B_GUARD {}",json!({"case":kind,"bins":counts,"actual_receipts":first,"state_and_WN_exact":true}));
    }
}

