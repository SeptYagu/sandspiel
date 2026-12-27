// Inactive test-only native identity harness proposal. Compile separately with
// exact original v330 (stock) or the independent three-file option (priority).
// Must physically match the actual WASM reference before any lineage inference.
use super::*;
use crate::Wind;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{convert::TryFrom,fs::{self,File},io::{BufRead,BufReader,Write},path::{Path,PathBuf}};

fn sha(bytes:&[u8])->String {format!("{:x}",Sha256::digest(bytes))}
fn value_u32(x:&Value)->u32 {u32::try_from(x.as_u64().expect("u32 JSON")).unwrap()}
fn v32(x:&Value)->Vec<u32>{x.as_array().unwrap().iter().map(value_u32).collect()}
fn v_i32(x:&Value)->Vec<i32>{x.as_array().unwrap().iter().map(|v|i32::try_from(v.as_i64().unwrap()).unwrap()).collect()}
fn bytes_cell(u:&Universe)->Vec<u8>{u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect()}
fn bytes_birth(u:&Universe)->Vec<u8>{u.birth.iter().flat_map(|v|v.to_le_bytes()).collect()}
fn bytes_temperature(u:&Universe)->Vec<u8>{u.temperatures.iter().flat_map(|v|v.to_le_bytes()).collect()}
fn wind_bytes(a:&[Wind])->Vec<u8>{a.iter().flat_map(|w|[w.dx,w.dy,w.pressure,w.density]).collect()}
fn read_json(path:&Path)->Value{serde_json::from_reader(File::open(path).unwrap()).unwrap()}
fn verified_raw(dir:&Path,name:&str,meta:&Value)->Vec<u8>{
    let raw=fs::read(dir.join(format!("{name}.bin"))).unwrap();
    assert_eq!(raw.len(),meta["files"][name]["bytes"].as_u64().unwrap() as usize);
    assert_eq!(sha(&raw),meta["files"][name]["sha256"].as_str().unwrap());
    raw
}
fn initial(dir:&Path,meta:&Value,track:bool)->Universe {
    let n=value_u32(&meta["n"]) as usize;
    let start=value_u32(&meta["start"]);
    let mut u=Universe::new(n as i32,n as i32);
    u.seed_initial_simulation(value_u32(&meta["simulationSeed"]));u.restore_simulation_ticks(start);
    let raw=verified_raw(dir,"cells",meta);
    assert_eq!(raw.len(),4*n*n);
    for (c,b) in u.cells.iter_mut().zip(raw.chunks_exact(4)){
        let species=match b[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,
            11=>Species::Plant,13=>Species::Stone,22=>Species::Soil,_=>panic!("unexpected original opening species")};
        *c=Cell{species,ra:b[1],rb:b[2],clock:b[3]};
    }
    let b=verified_raw(dir,"birth",meta);assert_eq!(b.len(),2*n*n);
    let ages:Vec<_>=b.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect();
    let b=verified_raw(dir,"temperature",meta);assert_eq!(b.len(),2*n*n);
    u.temperatures=b.chunks_exact(2).map(|b|i16::from_le_bytes([b[0],b[1]])).collect();
    for (name,dst) in [("wind",&mut u.winds),("burn",&mut u.burns)]{
        let b=verified_raw(dir,name,meta);assert_eq!(b.len(),4*n*n);
        *dst=b.chunks_exact(4).map(|b|Wind{dx:b[0],dy:b[1],pressure:b[2],density:b[3]}).collect();
    }
    let rng=v32(&meta["rng"]);assert_eq!(rng.len(),3);assert_eq!(rng[2],0);
    u.restore_simulation_random_state(rng[0],rng[1],rng[2] as u8);
    assert!(u.restore_weather_checkpoint(v_i32(&meta["weather"])));
    u.test_shared_bed=true; // actual public default; native tests otherwise false
    assert!(u.test_generous_ecology);assert!(u.life_trial.is_none());
    let founders:Vec<_>=u.cells.iter().enumerate().filter_map(|(i,c)|(c.species==Plant).then_some(i as u32)).collect();
    assert_eq!(founders,v32(&meta["founders"]));assert_eq!(founders.len(),100);
    assert_eq!(u.ecology_stats()[25..=26],v32(&meta["stock"])[..]);
    assert!(u.shared_bed_checkpoint().is_empty());
    if track{
        // Trial register seasonal starting identities before actual age bytes
        // restored; no physical step occurs while this array is zero.
        assert!(u.birth.iter().all(|&v|v==0));
        Trial::start(&mut u,false);
        let tr=u.life_trial.as_ref().unwrap();
        assert_eq!(tr.records.len(),100);
        for (id,&i) in founders.iter().enumerate(){
            assert_eq!(tr.positions[i as usize],Some(id));
            assert!(tr.records[id].ordinary_founder());
            assert_eq!(tr.records[id].species,Plant);
            assert_eq!(tr.records[id].birth,start);
        }
    }
    u.birth=ages;
    assert_eq!(sha(&bytes_cell(&u)),meta["opening"].as_str().unwrap());
    assert_eq!(sha(&bytes_birth(&u)),meta["birthOpening"].as_str().unwrap());
    assert_eq!(u.simulation_random_state(),rng);assert_eq!(u.weather_checkpoint(),v_i32(&meta["weather"]));
    let s=snapshot(&u);
    for k in ["seed","germ","birth","death","arrivals","shared","water","minerals"]{assert_eq!(s[k],meta["observations"][k],"D0 {k}");}
    if let Some(t)=&u.life_trial{t.audit(&u);}
    u
}
fn snapshot(u:&Universe)->Value{
    json!({"tick":u.simulation_ticks(),"cellsSha":sha(&bytes_cell(u)),"birthSha":sha(&bytes_birth(u)),
     "temperatureSha":sha(&bytes_temperature(u)),"windSha":sha(&wind_bytes(&u.winds)),"burnSha":sha(&wind_bytes(&u.burns)),
     "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"stats":u.ecology_stats(),
     "water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger(),
     "seed":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
     "birth":u.animal_birth_observation(),"death":u.animal_death_observation(),
     "arrivals":u.natural_colony_arrivals(),"shared":u.shared_bed_checkpoint()})
}
const FULL:&[&str]=&["tick","cellsSha","birthSha","temperatureSha","windSha","burnSha","rng","weather","stats","water","minerals","seed","germ","birth","death","arrivals","shared"];
fn check_full(actual:&Value,expected:&Value){
    for &k in FULL{assert_eq!(actual[k],expected[k],"actual D1 native/WASM {k}");}
}
fn daily_check(actual:&Value,expected:&Value){
    for k in ["tick","cellsSha","birthSha","water","minerals"]{assert_eq!(actual[k],expected[k],"actual daily physical {k}");}
    for (a,b) in [("seed","seedBirthObserver"),("germ","germinationObserver"),("birth","animalBirthObserver"),("death","animalDeathObserver"),("arrivals","naturalArrivals")]{
        assert_eq!(actual[a],expected[b],"actual daily observation {a}");
    }
    for (i,k) in [(11,"grass"),(15,"mites"),(18,"fungus"),(24,"predators")]{assert_eq!(actual["stats"][i],expected[k],"actual daily census {k}");}
}
fn lineage(u:&Universe,deadline:u32)->Value{
    let tr=u.life_trial.as_ref().expect("real tracker");
    tr.audit(u);
    let mut direct=[0u32;100];let mut direct_all=[0u32;100];let mut direct_germ=[0u32;100];
    let mut all_parent_true_seed_ids=0u32;
    let mut maternal_live=0u32;
    let mut root_cells=[0u32;100];let mut mother_tissue=[0u32;100];
    let mut seed_ids=Vec::new();let mut rooted_g1_ids=std::collections::BTreeSet::new();
    for (id,r) in tr.records.iter().enumerate(){
        if id<100{
            assert_eq!(r.species,Plant);assert!(r.ordinary_founder());
            maternal_live+=u32::from(r.finish.is_none());
        }
        if r.species==Seed&&r.parent.is_some(){
            let owner=r.parent.unwrap();let parent=&tr.records[owner];
            assert_eq!(parent.species,Plant,"true botanical parent");
            assert!(!r.arrival&&owner<id);
            assert!(parent.birth<=r.birth&&parent.finish.map_or(true,|end|r.birth<=end.0));
            all_parent_true_seed_ids+=1;
            if owner<100{
                direct_all[owner]+=1;
                if r.birth<=deadline{direct[owner]+=1;}
                if r.finish.is_some_and(|(_,cause)|cause==Outcome::Germinated){direct_germ[owner]+=1;}
                seed_ids.push(json!({"seedId":id,"parentF0":owner,"birthTick":r.birth,"finish":r.finish}));
            }
        }
    }
    // Explicit root contact from genuine live native identities, not a
    // birth-stamp/cell proxy for counting mothers.
    for (i,pos) in tr.positions.iter().enumerate(){
        if let Some(id)=*pos{
            let r=&tr.records[id];
            if u.cells[i].species==Plant{
                let rooted=i%u.height as usize+1<u.height as usize&&matches!(u.cells[i+1].species,Species::Soil|Species::Organic|Species::TreeRoot);
                if id<100{
                    mother_tissue[id]+=1;root_cells[id]+=u32::from(rooted);
                }else if rooted {
                    if let Some(seed)=r.parent{
                        let seed_record=&tr.records[seed];
                        if seed_record.species==Seed&&seed_record.parent.is_some_and(|mother|mother<100){rooted_g1_ids.insert(id);}
                    }
                }
            }
        }
    }
    let all_observed:u32=u.grass_seed_birth_observation()[1..].chunks_exact(3).map(|r|r[1]+r[2]).sum();
    assert_eq!(all_parent_true_seed_ids,all_observed,"actual independent native seed identities vs public birth observer");
    let maternal_finishes:Vec<_>=tr.records[..100].iter().map(|r|r.finish).collect();
    json!({"maternalLiveIndividualCount":maternal_live,"motherFinish":maternal_finishes,"motherTissue":mother_tissue.to_vec(),
           "motherDirectRootContactCells":root_cells.to_vec(),"directF0SeedCountByNormalDeadline":direct.iter().sum::<u32>(),
           "directF0SeedByMother":direct.to_vec(),"allDirectF0SeedByMother":direct_all.to_vec(),"directF0SeedGerminatedByMother":direct_germ.to_vec(),
           "directF0SeedIds":seed_ids,"rootedSampledG1Ids":rooted_g1_ids,"allParentTrueSeedIds":all_parent_true_seed_ids})
}
fn emit(out:&mut File,v:&Value){serde_json::to_writer(&mut *out,v).unwrap();out.write_all(b"\n").unwrap();out.flush().unwrap();}
#[test]
#[ignore]
fn actual_independent_shared_bed_100_founder_lineage_field(){
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let d1=read_json(Path::new(&std::env::var("SAND_NATIVE_FIELD_D1").unwrap()));
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_WASM_DAILY").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap(); // never overwrite any previous run
    let mut out=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs.last().unwrap()["kind"],"real-compute");
    let arm=std::env::var("SAND_NATIVE_FIELD_ARM").unwrap();
    assert!(arm=="stock"||arm=="priority");
    assert_eq!(cfg!(feature="shared-bed-seed-last-unit-priority"),arm=="priority");
    assert_eq!(refs[0]["engine"],arm);assert_eq!(refs[0]["wasmSha256"],meta["wanted"]);
    assert_eq!(refs[0]["opening"],meta["opening"]);assert_eq!(refs[0]["birthOpening"],meta["birthOpening"]);
    assert_eq!(d1["engine"],arm);assert_eq!(d1["wanted"],meta["wanted"]);
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    let mut no_tracker=Some(initial(&opening,&meta,false));let mut actual=initial(&opening,&meta,true);
    let start_state=snapshot(&actual);check_full(&start_state,&snapshot(no_tracker.as_ref().unwrap()));
    emit(&mut out,&json!({"kind":"actual-native-D0","physical":start_state,"lineage":lineage(&actual,deadline)}));
    let days:Vec<_>=refs.iter().filter(|r|r["kind"]=="actual-day").collect();
    assert_eq!(days.len(),40);
    daily_check(&start_state,days[0]);
    for d in &days[1..]{
        let tick=value_u32(&d["tick"]);
        while actual.simulation_ticks()<tick{
            actual.tick();
            if tick==start+9600{no_tracker.as_mut().unwrap().tick();}
        }
        let state=snapshot(&actual);
        let lineage_data=lineage(&actual,deadline);
        emit(&mut out,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":lineage_data}));
        if tick==start+9600{
            let control=snapshot(no_tracker.as_ref().unwrap());
            emit(&mut out,&json!({"kind":"actual-native-D1-observer-off","physical":control}));
            check_full(&control,&d1);check_full(&state,&d1);check_full(&state,&control);
            drop(no_tracker.take());
        }
        // Before using any identity result, prove same actual daily physical
        // outputs, or preserve mismatch and fail without inventing parity.
        daily_check(&state,d);
    }
    assert_eq!(actual.simulation_ticks(),start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"physicalParityAllActualDailyRows":true,"individualF0":100,"deadline":deadline,"lastTick":actual.simulation_ticks()}));
}
