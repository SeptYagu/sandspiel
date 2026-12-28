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

// Independent new biological candidate, run only with a newly qualified
// native feature. Existing genuine stock field is read, not rerun.
#[test]
#[ignore]
fn actual_wet_litter_mineral_independent_100_founder_field(){
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_WASM_DAILY").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut receipts=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs[0]["engine"],"stock");assert_eq!(refs[0]["wasmSha256"],meta["wanted"]);
    assert_eq!(refs[0]["opening"],meta["opening"]);
    assert_eq!(refs[0]["birthOpening"],meta["birthOpening"]);
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    let mut control=initial(&opening,&meta,false);let mut actual=initial(&opening,&meta,true);
    check_full(&snapshot(&control),&snapshot(&actual));
    let d0=snapshot(&actual);let ledger=actual.ecology_stats()[25..=26].to_vec();daily_check(&d0,&refs[1]);
    emit(&mut out,&json!({"kind":"actual-native-D0","physical":d0,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    crate::botany::root_organic_mineral::begin();
    let days:Vec<_>=refs.iter().filter(|r|r["kind"]=="actual-day").collect();assert_eq!(days.len(),40);
    let mut oldtick=start;let mut total_paid=0usize;
    for day in &days[1..]{
        let tick=value_u32(&day["tick"]);
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let lineage_data=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&state,&d1control);
            emit(&mut out,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let payments=crate::botany::root_organic_mineral::drain();
        assert!(payments.iter().all(|r|{let t=value_u32(&r["tick"]);t>oldtick&&t<=tick}));
        total_paid+=payments.len();
        emit(&mut receipts,&json!({"startTick":oldtick,"endTick":tick,"paid":payments.len(),"actualPayments":payments}));
        oldtick=tick;
        emit(&mut out,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":lineage_data}));
    }
    crate::botany::root_organic_mineral::finish();
    assert_eq!(actual.simulation_ticks(),start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-complete","arm":"organic-mineral","noExpiry":false,"newCandidateActualNativeOnly":true,
        "oldStockD0Exact":true,"observerOffOnD1Exact":true,"individualF0":100,"deadline":deadline,
        "lastTick":actual.simulation_ticks(),"actualPaidOrganicMinerals":total_paid,"notFormalQualification":true}));
}

// Fresh predeclared ordinary WORLD-02 pair, new true F0 native comparator in both arms.
// No simulator changes. The 100 real funded mothers are already checked by initial().
#[test]
#[ignore]
fn actual_locked_fresh_ordinary_02_true_mother_field(){
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert!(arm=="root"||arm=="second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

// Fresh predeclared ordinary WORLD-02 pair, new true F0 native comparator in both arms.
// No simulator changes. The 100 real funded mothers are already checked by initial().
#[cfg(feature="mite-paid-low-plant-graze")]
#[test]
#[ignore]
fn actual_locked_fresh_02_paid_graze_field(){
    assert!(cfg!(feature="mite-paid-low-plant-graze"));
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert_eq!(arm,"second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    let mut bites=File::create(outdir.join("actual-proven-low-grazes.ndjson")).unwrap();
    crate::fauna::fresh_low_graze::begin();
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        let grazed=crate::fauna::fresh_low_graze::drain();
        assert!(grazed.iter().all(|x|{let t=value_u32(&x["tick"]);prev<t&&t<=tick}));
        emit(&mut bites,&json!({"startTick":prev,"endTick":tick,"count":grazed.len(),"actualPaidGrazes":grazed}));
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    crate::fauna::fresh_low_graze::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

#[cfg(all(feature="mite-paid-low-plant-graze",feature="mite-paid-detrital-energy"))]
#[test]
#[ignore]
fn actual_locked_02_detrital_energy_field(){
    assert!(cfg!(feature="mite-paid-detrital-energy"));assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));
    assert!(cfg!(feature="mite-paid-low-plant-graze"));
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert_eq!(arm,"second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    let mut bites=File::create(outdir.join("actual-proven-low-grazes.ndjson")).unwrap();
    let mut det=File::create(outdir.join("actual-detrital-energy.ndjson")).unwrap();crate::fauna::actual_detritus02::begin();
    crate::fauna::fresh_low_graze::begin();
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        let actual_meals=crate::fauna::actual_detritus02::drain();emit(&mut det,&json!({"startTick":prev,"endTick":tick,"actualPaid":actual_meals}));
        let grazed=crate::fauna::fresh_low_graze::drain();
        assert!(grazed.iter().all(|x|{let t=value_u32(&x["tick"]);prev<t&&t<=tick}));
        emit(&mut bites,&json!({"startTick":prev,"endTick":tick,"count":grazed.len(),"actualPaidGrazes":grazed}));
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    crate::fauna::actual_detritus02::finish();crate::fauna::fresh_low_graze::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

#[cfg(all(feature="mite-paid-low-plant-graze",feature="mite-paid-detrital-energy",feature="fertile-crown-seed"))]
#[test]
#[ignore]
fn actual_locked_02_fertile_crown_field(){
    assert!(cfg!(feature="fertile-crown-seed"));assert!(!cfg!(feature="fertile-crown-seed-saturated-wait"));
    assert!(cfg!(feature="mite-paid-detrital-energy"));assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));
    assert!(cfg!(feature="mite-paid-low-plant-graze"));
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert_eq!(arm,"second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    let mut bites=File::create(outdir.join("actual-proven-low-grazes.ndjson")).unwrap();
    let mut det=File::create(outdir.join("actual-detrital-energy.ndjson")).unwrap();crate::fauna::actual_detritus02::begin();
    let mut crowns=File::create(outdir.join("actual-crown-renewals.ndjson")).unwrap();crate::botany::actual_crown02::begin();
    crate::fauna::fresh_low_graze::begin();
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        let actual_crowns=crate::botany::actual_crown02::drain();emit(&mut crowns,&json!({"startTick":prev,"endTick":tick,"actualRenewals":actual_crowns}));
        let actual_meals=crate::fauna::actual_detritus02::drain();emit(&mut det,&json!({"startTick":prev,"endTick":tick,"actualPaid":actual_meals}));
        let grazed=crate::fauna::fresh_low_graze::drain();
        assert!(grazed.iter().all(|x|{let t=value_u32(&x["tick"]);prev<t&&t<=tick}));
        emit(&mut bites,&json!({"startTick":prev,"endTick":tick,"count":grazed.len(),"actualPaidGrazes":grazed}));
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    crate::botany::actual_crown02::finish();crate::fauna::actual_detritus02::finish();crate::fauna::fresh_low_graze::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

#[cfg(all(feature="mite-paid-low-plant-graze",feature="mite-paid-detrital-energy",feature="fertile-crown-seed",feature="established-root-secondary-mineral"))]
#[test]
#[ignore]
fn actual_locked_02_secondary_soil_field(){
    assert!(cfg!(feature="established-root-secondary-mineral"));assert!(!cfg!(feature="established-root-secondary-mineral-young-reserve"));
    assert!(cfg!(feature="fertile-crown-seed"));assert!(!cfg!(feature="fertile-crown-seed-saturated-wait"));
    assert!(cfg!(feature="mite-paid-detrital-energy"));assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));
    assert!(cfg!(feature="mite-paid-low-plant-graze"));
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert_eq!(arm,"second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    let mut bites=File::create(outdir.join("actual-proven-low-grazes.ndjson")).unwrap();
    let mut det=File::create(outdir.join("actual-detrital-energy.ndjson")).unwrap();crate::fauna::actual_detritus02::begin();
    let mut crowns=File::create(outdir.join("actual-crown-renewals.ndjson")).unwrap();crate::botany::actual_crown02::begin();
    let mut seconds=File::create(outdir.join("actual-secondary-soil-n.ndjson")).unwrap();crate::botany::actual_secondary02::begin();
    crate::fauna::fresh_low_graze::begin();
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        let secondary_paid=crate::botany::actual_secondary02::drain();emit(&mut seconds,&json!({"startTick":prev,"endTick":tick,"actualSecondarySoilMinerals":secondary_paid}));
        let actual_crowns=crate::botany::actual_crown02::drain();emit(&mut crowns,&json!({"startTick":prev,"endTick":tick,"actualRenewals":actual_crowns}));
        let actual_meals=crate::fauna::actual_detritus02::drain();emit(&mut det,&json!({"startTick":prev,"endTick":tick,"actualPaid":actual_meals}));
        let grazed=crate::fauna::fresh_low_graze::drain();
        assert!(grazed.iter().all(|x|{let t=value_u32(&x["tick"]);prev<t&&t<=tick}));
        emit(&mut bites,&json!({"startTick":prev,"endTick":tick,"count":grazed.len(),"actualPaidGrazes":grazed}));
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    crate::botany::actual_secondary02::finish();crate::botany::actual_crown02::finish();crate::fauna::actual_detritus02::finish();crate::fauna::fresh_low_graze::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

#[cfg(all(feature="mite-paid-low-plant-graze",feature="mite-paid-detrital-energy",feature="fertile-crown-seed",feature="established-root-secondary-mineral",feature="old-terminal-paid-seed"))]
#[test]
#[ignore]
fn actual_locked_02_old_terminal_field(){
    assert!(cfg!(feature="old-terminal-paid-seed"));
    assert!(cfg!(feature="established-root-secondary-mineral"));assert!(!cfg!(feature="established-root-secondary-mineral-young-reserve"));
    assert!(cfg!(feature="fertile-crown-seed"));assert!(!cfg!(feature="fertile-crown-seed-saturated-wait"));
    assert!(cfg!(feature="mite-paid-detrital-energy"));assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));
    assert!(cfg!(feature="mite-paid-low-plant-graze"));
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let arm=std::env::var("SAND_FRESH_ARM").unwrap();
    assert_eq!(arm,"second");
    assert_eq!(arm=="second",cfg!(feature="grass-root-organic-second-reserve"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||
            meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut full=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut payments=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let mut actual=initial(&input,&meta,true);let mut control=initial(&input,&meta,false);
    let initial_physical=snapshot(&actual);check_full(&initial_physical,&snapshot(&control));
    let ledger=actual.ecology_stats()[25..=26].to_vec();
    emit(&mut full,&json!({"kind":"actual-native-D0","physical":initial_physical,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let mut stops:Vec<u32>=(1..=42).map(|q|start+q*9600).collect();
    stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    let mut prev=start;let mut total=0usize;let mut extra=0usize;
    let mut bites=File::create(outdir.join("actual-proven-low-grazes.ndjson")).unwrap();
    let mut det=File::create(outdir.join("actual-detrital-energy.ndjson")).unwrap();crate::fauna::actual_detritus02::begin();
    let mut crowns=File::create(outdir.join("actual-crown-renewals.ndjson")).unwrap();crate::botany::actual_crown02::begin();
    let mut seconds=File::create(outdir.join("actual-secondary-soil-n.ndjson")).unwrap();crate::botany::actual_secondary02::begin();
    let mut old_terminal=File::create(outdir.join("actual-old-terminal-normalseeds.ndjson")).unwrap();crate::botany::actual_old_terminal02::begin();
    crate::fauna::fresh_low_graze::begin();
    crate::botany::root_organic_mineral::begin();
    for tick in stops {
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&d1control,&state);emit(&mut full,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let paid=crate::botany::root_organic_mineral::drain();
        let mut hits=0usize;for p in &paid{
            let t=value_u32(&p["tick"]);assert!(prev<t&&t<=tick);
            let n=value_u32(&p["rootMineralBefore"]);assert!(n==0||(arm=="second"&&n==1));
            assert_eq!(value_u32(&p["rootMineralAfter"]),n+1);
            assert_eq!(value_u32(&p["donorMineralBefore"]),value_u32(&p["donorMineralAfter"])+1);
            hits+=usize::from(n==1);
        }
        total+=paid.len();extra+=hits;
        let old_paid=crate::botany::actual_old_terminal02::drain();emit(&mut old_terminal,&json!({"startTick":prev,"endTick":tick,"actualOldTerminalSeeds":old_paid}));
        let secondary_paid=crate::botany::actual_secondary02::drain();emit(&mut seconds,&json!({"startTick":prev,"endTick":tick,"actualSecondarySoilMinerals":secondary_paid}));
        let actual_crowns=crate::botany::actual_crown02::drain();emit(&mut crowns,&json!({"startTick":prev,"endTick":tick,"actualRenewals":actual_crowns}));
        let actual_meals=crate::fauna::actual_detritus02::drain();emit(&mut det,&json!({"startTick":prev,"endTick":tick,"actualPaid":actual_meals}));
        let grazed=crate::fauna::fresh_low_graze::drain();
        assert!(grazed.iter().all(|x|{let t=value_u32(&x["tick"]);prev<t&&t<=tick}));
        emit(&mut bites,&json!({"startTick":prev,"endTick":tick,"count":grazed.len(),"actualPaidGrazes":grazed}));
        emit(&mut payments,&json!({"startTick":prev,"endTick":tick,"paid":paid.len(),"secondReservePaid":hits,"actualPayments":paid}));
        emit(&mut full,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));prev=tick;
    }
    crate::botany::root_organic_mineral::finish();
    crate::botany::actual_old_terminal02::finish();crate::botany::actual_secondary02::finish();crate::botany::actual_crown02::finish();crate::fauna::actual_detritus02::finish();crate::fauna::fresh_low_graze::finish();
    assert_eq!(prev,start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","arm":arm,"noExpiry":false,"individualF0":100,"deadline":deadline,"lastTick":prev,"actualPaidOrganicMinerals":total,"actualSecondReservePays":extra,"observerOffOnD1Exact":true,"notFormalQualification":true}));
}

#[cfg(feature="physical-plant-operation-links")]
fn enable_quarter_link_oracle(u:&mut Universe){
    let h=u.height as usize;let t=u.life_trial.as_mut().expect("falsifying true native identity observer");
    t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
}
#[cfg(feature="physical-plant-operation-links")]
#[test]
#[ignore]
fn actual_locked_02_independent_plant_links_paid_quarter_fields(){
    assert!(cfg!(feature="old-terminal-paid-seed"));assert!(cfg!(feature="established-root-secondary-mineral"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    // First ordinary physical topology with actual life observer disabled
    // versus actual independent owner observer. No quarter physics in either.
    let mut on=initial(&input,&meta,true);enable_quarter_link_oracle(&mut on);let mut off=initial(&input,&meta,false);
    assert!(off.life_trial.is_none());let mut proof=File::create(outdir.join("actual-ordinary-link-observer-pair.ndjson")).unwrap();
    for day in 0..=3 {
        let stop=start+day*9600;
        while on.simulation_ticks()<stop{on.tick();}
        while off.simulation_ticks()<stop{off.tick();}
        check_full(&snapshot(&on),&snapshot(&off));
        let x=crate::plant_links::audit(&on);let y=crate::plant_links::audit(&off);assert_eq!(x,y);
        on.life_trial.as_ref().unwrap().audit(&on);
        emit(&mut proof,&json!({"day":day,"physical":snapshot(&on),"independentLinksObserverOn":x,"independentLinksObserverOff":y,"actualObserverOffHasNoTrial":off.life_trial.is_none()}));
    }
    drop(on);drop(off);
    let mut u=initial(&input,&meta,true);enable_quarter_link_oracle(&mut u);
    use crate::botany::quarter_bridge;
    u.test_quarters.mode=1;u.test_quarters.r374_prefer_wet_upper_one=true;u.test_quarters.r374_require_operation_edge=true;
    u.test_quarters.independent_runtime_link_decisions=true;
    let stock=quarter_bridge::stock_plus_quarters(&u);assert_eq!(stock,[value_u32(&meta["stock"][0])as u64,4*value_u32(&meta["stock"][1])as u64]);
    let mut full=File::create(outdir.join("actual-quarter-physical-lineage.ndjson")).unwrap();
    let start_link=crate::plant_links::audit(&u);
    emit(&mut full,&json!({"kind":"actual-quarter-D0","physical":snapshot(&u),"lineage":lineage(&u,deadline),"quarter":quarter_bridge::receipt(&u),"wholeWaterAndQuarterMinerals":stock,"physicalLinkProof":start_link,"actualRuntimeLinkAdmissionChecks":u.test_quarters.independent_runtime_link_checks}));
    let mut stops:Vec<u32>=(1..=42).map(|day|start+day*9600).collect();stops.push(deadline);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),43);
    for tick in stops {
        while u.simulation_ticks()<tick {u.tick();}
        assert_eq!(quarter_bridge::stock_plus_quarters(&u),stock);
        let proof=crate::plant_links::audit(&u);
        emit(&mut full,&json!({"kind":"actual-quarter-day","physical":snapshot(&u),"lineage":lineage(&u,deadline),"quarter":quarter_bridge::receipt(&u),"wholeWaterAndQuarterMinerals":stock,"physicalLinkProof":proof,"actualRuntimeLinkAdmissionChecks":u.test_quarters.independent_runtime_link_checks}));
    }
    u.life_trial.as_ref().unwrap().audit(&u);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),u.life_trial.as_ref().unwrap()).unwrap();
    serde_json::to_writer(File::create(outdir.join("actual-quarter-receipts.json")).unwrap(),&quarter_bridge::final_evidence(&u)).unwrap();
    emit(&mut full,&json!({"kind":"actual-complete","noExpiry":false,"individualF0":100,"lastTick":u.simulation_ticks(),"deadline":deadline,"actualRuntimeProofIndependentFromLifetimeForGraphAdmission":true,"ordinaryGraphObserverOnOffD3Exact":true,"realPaidPacketCount":u.test_quarters.packets,"actualRuntimeLinkAdmissionChecks":u.test_quarters.independent_runtime_link_checks,"quarterBankStillResearchOnlyNotObserverFree":true}));
}


// Follow the actual #141 validated paid mode without changing any ecological threshold.
// The witness arm retains every original identity receipt; the no-witness arm has no Trial.
#[cfg(feature="physical-plant-operation-links")]
fn configure_validated_quarter_mode(u:&mut Universe,observer_free:bool){
    assert_eq!(u.life_trial.is_none(),observer_free);
    u.test_quarters.mode=1;
    u.test_quarters.r374_prefer_wet_upper_one=true;
    u.test_quarters.r374_require_operation_edge=true;
    u.test_quarters.independent_runtime_link_decisions=true;
    u.test_quarters.observer_free_physics=observer_free;
}
#[cfg(feature="physical-plant-operation-links")]
#[test]
fn actual_observerless_quarter_no_same_age_proximity_payment(){
    use crate::{scenarios::Scenario,lifecycle,botany,Species};use Species::*;
    for seed in 1..=32u32{
        let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
        let (x,y)=(4usize,3usize);let site=s.idx(x,y);let below=site+1;
        s.set_with(x,y,Plant,90,botany::pack(2,0));
        s.set_with(x,y+1,Plant,55,botany::pack(1,0));
        s.set_with(x,y+2,Soil,4,3);s.u.temperatures.fill(18);
        lifecycle::born(&mut s.u,site);lifecycle::born(&mut s.u,below);
        assert_eq!(s.u.birth[site],s.u.birth[below]);
        assert!(s.u.life_trial.is_none()&&!s.u.plant_links.direct(site)&&s.u.plant_links.graph_path(site).is_none());
        configure_validated_quarter_mode(&mut s.u,true);
        let before=snapshot(&s.u);let total=botany::quarter_bridge::stock_plus_quarters(&s.u);
        assert!(!botany::quarter_bridge::offer(&mut s.u,site,2,0,90));
        check_full(&snapshot(&s.u),&before);assert_eq!(botany::quarter_bridge::stock_plus_quarters(&s.u),total);
        let counts=botany::quarter_bridge::physical_counters(&s.u);
        assert_eq!(&counts[..6],&[0u64;6]);assert_eq!(counts[6],1);
    }
    println!("ACTUAL_OBSERVERLESS_QUARTER_NO_LINK cases=32 paid=0 same_age_independent=true witness_absent=true");
}

#[cfg(feature="physical-plant-operation-links")]
#[test]
#[ignore]
fn actual_locked_02_paid_quarter_observerless_physical_fields(){
    assert!(cfg!(feature="old-terminal-paid-seed")&&cfg!(feature="established-root-secondary-mineral"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut on=initial(&input,&meta,true);enable_quarter_link_oracle(&mut on);configure_validated_quarter_mode(&mut on,false);
    let mut off=initial(&input,&meta,false);configure_validated_quarter_mode(&mut off,true);
    use crate::botany::quarter_bridge;
    let stock=quarter_bridge::stock_plus_quarters(&on);assert_eq!(stock,[value_u32(&meta["stock"][0])as u64,4*value_u32(&meta["stock"][1])as u64]);
    assert_eq!(quarter_bridge::stock_plus_quarters(&off),stock);
    let mut witness=File::create(outdir.join("actual-witness-physical-lineage.ndjson")).unwrap();
    let mut parity=File::create(outdir.join("actual-observerless-quarter-parity.ndjson")).unwrap();
    let mut ecology_checks=0u64;let mut changed_event_checks=0u64;let mut previous=quarter_bridge::physical_counters(&on);
    let mut stops:Vec<u32>=(1..=42).map(|day|start+day*9600).collect();stops.push(deadline);stops.insert(0,start);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),44);
    for tick in stops{
        while on.simulation_ticks()<tick{
            on.tick();off.tick();assert_eq!(on.simulation_ticks(),off.simulation_ticks());
            if on.simulation_ticks()%8==0{
                quarter_bridge::assert_same_physical(&on,&off);
                assert_eq!(on.plant_links,off.plant_links);
                assert_eq!(on.simulation_random_state(),off.simulation_random_state());ecology_checks+=1;
                let current=quarter_bridge::physical_counters(&on);
                if current!=previous{
                    assert_eq!(on.cells,off.cells);assert_eq!(on.birth,off.birth);assert_eq!(on.temperatures,off.temperatures);
                    assert_eq!(on.shared_bed_checkpoint(),off.shared_bed_checkpoint());
                    assert_eq!(on.grass_seed_birth_observation(),off.grass_seed_birth_observation());
                    assert_eq!(on.grass_germination_observation(),off.grass_germination_observation());
                    assert_eq!(on.animal_birth_observation(),off.animal_birth_observation());
                    assert_eq!(on.animal_death_observation(),off.animal_death_observation());
                    assert_eq!(on.natural_colony_arrivals(),off.natural_colony_arrivals());
                    changed_event_checks+=1;previous=current;
                }
            }
        }
        quarter_bridge::assert_same_physical(&on,&off);
        assert_eq!(quarter_bridge::stock_plus_quarters(&on),stock);assert_eq!(quarter_bridge::stock_plus_quarters(&off),stock);
        let a=snapshot(&on);let b=snapshot(&off);check_full(&a,&b);
        let graph_on=crate::plant_links::audit(&on);let graph_off=crate::plant_links::audit(&off);assert_eq!(graph_on,graph_off);
        let bank_on=quarter_bridge::physical_snapshot(&on);let bank_off=quarter_bridge::physical_snapshot(&off);assert_eq!(bank_on,bank_off);
        on.life_trial.as_ref().unwrap().audit(&on);assert!(off.life_trial.is_none());
        emit(&mut witness,&json!({"kind":if tick==start{"actual-quarter-D0"}else{"actual-quarter-day"},"physical":&a,"lineage":lineage(&on,deadline),"quarter":quarter_bridge::receipt(&on),"wholeWaterAndQuarterMinerals":stock,"physicalLinkProof":&graph_on,"actualRuntimeLinkAdmissionChecks":on.test_quarters.independent_runtime_link_checks}));
        emit(&mut parity,&json!({"tick":tick,"witnessPhysical":&a,"observerlessPhysical":&b,"witnessBank":&bank_on,"observerlessBank":&bank_off,"witnessGraph":&graph_on,"observerlessGraph":&graph_off,"wholeWaterAndQuarterMinerals":stock,"observerlessHasNoTrial":off.life_trial.is_none(),"actualEcologyChecks":ecology_checks,"actualChangedEventChecks":changed_event_checks}));
    }
    on.life_trial.as_ref().unwrap().audit(&on);quarter_bridge::assert_same_physical(&on,&off);
    assert_eq!(ecology_checks,u64::from((on.simulation_ticks()/8)-(start/8)));
    assert!(on.test_quarters.packets>0&&on.test_quarters.genuine_germination>0&&on.test_quarters.genuine_eaten>0&&changed_event_checks>0);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),on.life_trial.as_ref().unwrap()).unwrap();
    serde_json::to_writer(File::create(outdir.join("actual-quarter-receipts.json")).unwrap(),&quarter_bridge::final_evidence(&on)).unwrap();
    emit(&mut witness,&json!({"kind":"actual-complete","noExpiry":false,"individualF0":100,"lastTick":on.simulation_ticks(),"deadline":deadline,"actualRuntimeProofIndependentFromLifetimeForGraphAdmission":true,"realPaidPacketCount":on.test_quarters.packets,"actualRuntimeLinkAdmissionChecks":on.test_quarters.independent_runtime_link_checks,"quarterBankStillResearchOnly":true,"actualObserverlessQuarterPhysicalParity":true,"actualEcologyChecks":ecology_checks,"actualChangedEventChecks":changed_event_checks}));
    emit(&mut parity,&json!({"kind":"actual-complete","observerlessHasNoTrial":off.life_trial.is_none(),"actualEcologyChecks":ecology_checks,"actualChangedEventChecks":changed_event_checks,"physicalBankStillResearchOnly":true,"lastTick":off.simulation_ticks()}));
}


// Stable layer rehydration on real active worlds, not public save integration.
// Both worlds run the already proved no-Trial physical Bank. Only one restores
// exact physical grain/husk and operation graph checkpoints at specified days.
#[cfg(feature="physical-plant-operation-links")]
#[test]
#[ignore]
fn actual_locked_02_observerless_quarter_layer_checkpoint_continuation(){
    assert!(cfg!(feature="old-terminal-paid-seed")&&cfg!(feature="established-root-secondary-mineral"));
    let input=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());fs::create_dir(&outdir).unwrap();
    let meta=read_json(&input.join("opening.json"));let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    assert!(meta["opening"]=="feef9aa872cfd385525ebd759eda2f9843d0650707471754426f5a5fe4884a41"||meta["opening"]=="757f0f8f708c5193a40c06b38c4fea411caba4b1b83202314804bf175bfa4a68");
    let mut reference=initial(&input,&meta,false);configure_validated_quarter_mode(&mut reference,true);
    let mut restored=initial(&input,&meta,false);configure_validated_quarter_mode(&mut restored,true);
    use crate::botany::quarter_bridge;
    let stock=quarter_bridge::stock_plus_quarters(&reference);assert_eq!(stock,[value_u32(&meta["stock"][0])as u64,4*value_u32(&meta["stock"][1])as u64]);
    assert_eq!(quarter_bridge::stock_plus_quarters(&restored),stock);
    let restore_ticks=[start+7*9600,start+28*9600];
    let mut proof=File::create(outdir.join("actual-layer-restore-transactions.ndjson")).unwrap();
    let mut daily=File::create(outdir.join("actual-layer-continuation-physical.ndjson")).unwrap();
    let mut ecology_checks=0u64;let mut changed_event_checks=0u64;let mut restores=0u64;let mut previous=quarter_bridge::physical_counters(&reference);
    let mut stops:Vec<u32>=(1..=42).map(|day|start+day*9600).collect();stops.push(deadline);stops.insert(0,start);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),44);
    for tick in stops{
        while reference.simulation_ticks()<tick{
            reference.tick();restored.tick();assert_eq!(reference.simulation_ticks(),restored.simulation_ticks());
            if reference.simulation_ticks()%8==0{
                quarter_bridge::assert_same_observerless_physical(&reference,&restored);
                assert_eq!(reference.simulation_random_state(),restored.simulation_random_state());ecology_checks+=1;
                let current=quarter_bridge::physical_counters(&reference);
                if current!=previous{
                    assert_eq!(reference.cells,restored.cells);assert_eq!(reference.birth,restored.birth);assert_eq!(reference.temperatures,restored.temperatures);
                    assert_eq!(reference.shared_bed_checkpoint(),restored.shared_bed_checkpoint());
                    assert_eq!(reference.grass_seed_birth_observation(),restored.grass_seed_birth_observation());
                    assert_eq!(reference.grass_germination_observation(),restored.grass_germination_observation());
                    assert_eq!(reference.animal_birth_observation(),restored.animal_birth_observation());
                    assert_eq!(reference.animal_death_observation(),restored.animal_death_observation());
                    assert_eq!(reference.natural_colony_arrivals(),restored.natural_colony_arrivals());
                    changed_event_checks+=1;previous=current;
                }
            }
        }
        if restore_ticks.contains(&tick){
            let before=snapshot(&restored);
            let bank_before=quarter_bridge::physical_snapshot(&restored);
            let graph_before=crate::plant_links::audit(&restored);
            let state=quarter_bridge::stable_observerless_layers(&restored).expect("real active stable physical layers");
            let (bank_words,graph_words,counters,stock_at)=state.clone();
            assert_eq!(stock_at,stock);assert!(bank_words.len()>10&&graph_words.len()>12);
            assert!(bank_before["actualLiveGrains"].as_u64().unwrap()>0);
            assert!(bank_before["actualQuarterMineralInLayer"].as_u64().unwrap()>bank_before["actualLiveGrains"].as_u64().unwrap());
            assert!(graph_before["actualGraphEdges"].as_u64().unwrap()>0&&graph_before["actualDirectMarks"].as_u64().unwrap()>0);
            // Defined malformed copies of the genuine current checkpoint, not fake events.
            let mut bad_bank=bank_words.clone();bad_bank.pop();
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bad_bank,&graph_words,counters,stock));
            let mut bad_bank=bank_words.clone();bad_bank[5]=bad_bank[0];
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bad_bank,&graph_words,counters,stock));
            let mut bad_bank=bank_words.clone();let live=bad_bank.chunks_exact(5).position(|r|r[1]!=0).unwrap();
            bad_bank[live*5+2]=tick+1;
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bad_bank,&graph_words,counters,stock));
            let mut bad_graph=graph_words.clone();bad_graph[0]=0;
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bank_words,&bad_graph,counters,stock));
            let wrong=[stock[0]+1,stock[1]];
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bank_words,&graph_words,counters,wrong));
            let mut bad_counts=counters;bad_counts[0]+=1;
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&bank_words,&graph_words,bad_counts,stock));
            // Absent old-format layer words cannot silently erase live real material.
            assert!(!quarter_bridge::restore_observerless_layers(&mut restored,&[],&[],[0;7],stock));
            assert_eq!(quarter_bridge::stable_observerless_layers(&restored),Some(state.clone()));
            check_full(&snapshot(&restored),&before);
            assert!(quarter_bridge::restore_observerless_layers(&mut restored,&bank_words,&graph_words,counters,stock));
            assert_eq!(quarter_bridge::stable_observerless_layers(&restored),Some(state));
            check_full(&snapshot(&restored),&before);
            assert_eq!(quarter_bridge::physical_snapshot(&restored),bank_before);
            assert_eq!(crate::plant_links::audit(&restored),graph_before);
            restores+=1;
            emit(&mut proof,&json!({"actualTick":tick,"actualPhysicalBankWords":bank_words,"actualOperationGraphWords":graph_words,"actualPhysicalCounters":counters,"actualWholeWaterQuarterMinerals":stock,"actualPhysicalBefore":before,"actualPhysicalAfter":snapshot(&restored),"actualBankBefore":bank_before,"actualBankAfter":quarter_bridge::physical_snapshot(&restored),"actualGraphBefore":graph_before,"actualGraphAfter":crate::plant_links::audit(&restored),"actualMalformedRestoresRejectedWithoutMutation":7,"actualCheckpointRehydrated":true,"actualObserverAbsent":restored.life_trial.is_none()}));
        }
        quarter_bridge::assert_same_observerless_physical(&reference,&restored);
        assert_eq!(quarter_bridge::stock_plus_quarters(&reference),stock);assert_eq!(quarter_bridge::stock_plus_quarters(&restored),stock);
        let a=snapshot(&reference);let b=snapshot(&restored);check_full(&a,&b);
        let ga=crate::plant_links::audit(&reference);let gb=crate::plant_links::audit(&restored);assert_eq!(ga,gb);
        let pa=quarter_bridge::physical_snapshot(&reference);let pb=quarter_bridge::physical_snapshot(&restored);assert_eq!(pa,pb);
        assert!(reference.life_trial.is_none()&&restored.life_trial.is_none());
        emit(&mut daily,&json!({"tick":tick,"referencePhysical":a,"restoredPhysical":b,"referenceBank":pa,"restoredBank":pb,"referenceGraph":ga,"restoredGraph":gb,"wholeWaterAndQuarterMinerals":stock,"bothObserverless":true,"actualRestoreCount":restores,"actualEcologyChecks":ecology_checks,"actualChangedEventChecks":changed_event_checks}));
    }
    assert_eq!(restores,2);assert_eq!(ecology_checks,u64::from((reference.simulation_ticks()/8)-(start/8)));
    assert!(reference.test_quarters.packets>0&&reference.test_quarters.genuine_germination>0&&reference.test_quarters.genuine_eaten>0&&changed_event_checks>0);
    emit(&mut daily,&json!({"kind":"actual-complete","bothObserverless":true,"actualRestoreCount":restores,"actualEcologyChecks":ecology_checks,"actualChangedEventChecks":changed_event_checks,"physicalLayerCodecResearchOnly":true,"lastTick":reference.simulation_ticks()}));
}
