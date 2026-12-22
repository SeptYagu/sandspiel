use super::*;
use crate::{Cell,botany,scenarios::Scenario};
use serde_json::{json,Value};
use std::{cell::Cell as RustCell,env,fs,path::PathBuf,time::Instant};
thread_local!{static ON:RustCell<bool> = const { RustCell::new(false) };}
pub(super) fn enabled()->bool{ON.with(RustCell::get)}
fn arm(on:bool){ON.with(|c|c.set(on));}

// Only the online traversal changes. Physical actions are generated directly
// from the checked stock match and continue rules in install.py.
pub(super) fn fast<const DEPTH:bool>(u:&mut Universe) {
    use Species::*;
    u.marks.clear();
    let (w,h)=(u.width as usize,u.height as usize);
    let tick=u.simulation_ticks;
    let sun=daylight(tick);
    let season=season_at(tick);
    for x in 0..w{
        let mut column=Sunlight::new(sun);
        let mut y=0;
        // An exact Q16 zero cannot grow under any current material, even an
        // out-of-range but finite test-only Water transmission coefficient.
        while y<h && column.0!=0 {
            let i=x*h+y;
            let s=u.cells[i].species;
            let light=column.percent();
            if r119_cell::<DEPTH>(u,x,y,w,h,light,sun,season,&mut column,s){
                column.shade(u.cells[i].species,u);
            }
            y+=1;
        }
        for y in y..h{
            let s=u.cells[x*h+y].species;
            if matches!(s,Steam|Cloud|Water|Plant|Seed|Fungus|TreeSeed|TreeRoot|TreeStem|TreeLeaf){
                r119_cell::<DEPTH>(u,x,y,w,h,0,sun,season,&mut column,s);
            }
        }
    }
    u.marks.clear();
}

fn generated(name:&str,offset:u32)->Scenario {
    use sha2::{Digest,Sha256};
    let path=PathBuf::from(env::var("R119_LAYOUT").unwrap()).join(name);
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
fn board(key:&str)->Scenario{
    use Species::*;
    match key {
        "grass300-day"=>generated("grass300",1504),
        "grass300-night"=>generated("grass300",7040),
        "wet450-day"=>generated("wet450",720),
        "wet450-night"=>generated("wet450",7960),
        "empty300"=>{
            let mut s=Scenario::new(300,300);
            s.u.seed_initial_simulation(2582004);s.u.restore_simulation_ticks(1504);s
        },
        "active450"=>{
            let mut s=Scenario::new(450,450);
            s.u.seed_initial_simulation(4502906);
            s.u.restore_simulation_ticks(30*DAY_TICKS+7784);
            for x in 0..450{
                let roof=36+(x%13);
                s.set(x,roof,Stone);
                for y in roof+1..449{
                    let (k,a,b,t)=match (x/4+y/16)%12{
                        0=>(Water,110,0,29),1=>(Steam,110,HUMID_VAPOR,7),
                        2=>(Cloud,110,19,-4),3=>(Ice,110,0,-2),
                        4=>(Soil,4,3,22),5=>(Organic,botany::pack(3,4),12,22),
                        6=>(Fungus,40,botany::pack(1,1),18),
                        7=>(Lava,110,0,680),8=>(Stone,110,0,17),
                        9=>(Wall,110,0,16),10=>(Gas,110,0,16),_=>(Empty,0,0,16),
                    };
                    s.set_with(x,y,k,a,b);
                    let i=s.idx(x,y);s.u.temperatures[i]=t;
                }
                s.set(x,449,Wall);
            }
            s
        },
        _=>panic!("unknown board {key}"),
    }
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

const CASES:[&str;6]=["grass300-day","grass300-night","wet450-day","wet450-night","empty300","active450"];

fn optical_snapshot(u:&Universe)->[usize;3]{
    let (w,h)=(u.width as usize,u.height as usize);
    let mut counts=[0;3];
    for x in 0..w{
        let mut light=Sunlight::new(daylight(u.simulation_ticks));
        for cell in &u.cells[x*h..(x+1)*h]{
            if light.0==0{
                counts[0]+=1;
                counts[1]+=usize::from(matches!(cell.species,Species::Soil|Species::Sand|Species::Stone|Species::Wall|Species::Ice));
                counts[2]+=usize::from(matches!(cell.species,Species::Water|Species::Cloud|Species::Steam|Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf));
            }
            light.shade(cell.species,u);
        }
    }
    counts
}

fn proof(key:&str)->Value{
    let mut a=board(key);let mut b=board(key);
    for q in [&mut a,&mut b]{
        q.u.start_water_flow_observation();q.u.start_grass_mineral_flow_observation();
    }
    let d=a.u.ecology_stats();
    let first=optical_snapshot(&a.u);
    let start=a.u.simulation_ticks();
    exact(&a.u,&b.u,key,0);
    for t in 1..=1200{
        arm(false);a.u.tick();
        arm(true);b.u.tick();
        exact(&a.u,&b.u,key,t);
    }
    arm(false);
    assert_eq!(a.u.ecology_stats(),b.u.ecology_stats());
    let e=b.u.ecology_stats();
    json!({"case":key,"size":b.u.width,"steps":1200,"initialShadow":first,
        "tick":[start,b.u.simulation_ticks()],"same":true,"openingWn":[d[25],d[26]],"closingWn":[e[25],e[26]]})
}

fn physical_fixture(variant:bool,transmission:u32,depth:bool)->([usize;4],Universe) {
    use Species::*;
    let mut s=Scenario::new(8,40);
    s.u.seed_initial_simulation(45);
    s.u.restore_simulation_ticks(30*DAY_TICKS);
    s.u.habitat.transmission=Some(transmission);
    s.u.habitat.uptake=true;
    s.u.temperatures.fill(15);
    // Authentic shadow at y=1 including thermal inactivity and cloud/steam.
    s.set(0,1,Stone);s.set(0,2,Ice);
    let ice=s.idx(0,2);s.u.temperatures[ice]=-2;
    s.set_with(0,3,Soil,9,4);
    s.set(1,1,Stone);
    s.set_with(1,4,Cloud,110,25);
    let cloud=s.idx(1,4);s.u.temperatures[cloud]=-4;
    s.set(2,1,Stone);
    s.set_with(2,2,Steam,110,HUMID_VAPOR);
    let trapped=s.idx(2,2);s.u.temperatures[trapped]=-10;
    s.set(3,1,Stone);
    s.set(3,4,Water);s.set_with(3,5,Plant,38,botany::pack(1,1));s.set_with(3,6,Soil,7,4);
    s.set(4,1,Stone);s.set(4,3,Water);s.set(4,4,Water);s.set(4,5,Water);
    s.set_with(5,4,Cloud,110,25); // conversion before the light read beneath
    s.set(5,5,Ice);let bright=s.idx(5,5);s.u.temperatures[bright]=-2;
    s.set(6,2,Water);s.set(6,3,Water);s.set(6,4,Water);s.set(6,5,Sand);
    s.set(7,1,Wall);s.set_with(7,2,Seed,55,botany::pack(2,1));s.set_with(7,3,Soil,8,4);
    s.u.start_water_flow_observation();
    arm(variant);
    if depth{run::<true>(&mut s.u)}else{run::<false>(&mut s.u)};
    arm(false);
    ([ice,cloud,trapped,bright],s.u)
}

fn timed(key:&str,on:bool,passes:usize,engine:bool)->u64{
    let mut q=board(key);
    arm(on);
    for _ in 0..64{q.u.tick();}
    let start=Instant::now();
    if engine {
        for _ in 0..passes{q.u.tick();}
    }else{
        for _ in 0..passes{
            // Standalone climate cost: normal eight-tick clock cadence.
            q.u.simulation_ticks+=8;
            step(&mut q.u);
        }
    }
    let ns=start.elapsed().as_nanos() as u64;
    std::hint::black_box(&q.u.cells);
    std::hint::black_box(&q.u.temperatures);
    arm(false);
    ns
}
fn timings(key:&str,engine:bool)->Value{
    let passes=384;
    let mut pairs=Vec::new();
    for k in 0..7{
        let order=if k%2==0{[false,true]}else{[true,false]};
        let a=timed(key,order[0],passes,engine);let b=timed(key,order[1],passes,engine);
        pairs.push(if order[0]{[b,a]}else{[a,b]});
    }
    json!({"case":key,"mode":if engine{"whole-native-tick"}else{"climate-only"},
           "passesEach":passes,"pairsNs":pairs})
}

#[test]
fn r119_exact_native_shadow(){
    let mut micro=Vec::new();
    for depth in [false,true] {
        for transmission in [0,92,100,140] {
            let (i,a)=physical_fixture(false,transmission,depth);
            let (j,b)=physical_fixture(true,transmission,depth);
            assert_eq!(i,j);
            exact(&a,&b,"active dark native",1);
            assert_eq!(b.temperatures[i[0]],-2);
            assert_eq!(b.cells[i[1]].species,Species::Ice);
            assert_eq!(b.cells[i[2]].species,Species::Cloud);
            assert_eq!(b.temperatures[i[3]],if transmission==0{-2}else{-1});
            assert_eq!(b.habitat.absorbed,1);
            assert_eq!(b.climate.precipitation,2);
            assert_eq!(b.climate.snow,1);
            micro.push(json!({"depth":depth,"transmission":transmission,"trueColdPrecip":true,
                "trueTrappedVapor":true,"stillNoHeatUnderStone":true,"postConversionLighting":true,"warmingAfterDrop":transmission!=0,
                "trueLeafInterception":true,"same":true}));
        }
    }
    let parity:Vec<_>=CASES.iter().map(|&k|proof(k)).collect();
    let timing:Vec<_>=CASES.iter().flat_map(|&k|[timings(k,false),timings(k,true)]).collect();
    println!("R119_NATIVE {}",json!({"boundary":micro,"parity":parity,"timing":timing,
        "release":false,"physicalHardware":false}));
}
