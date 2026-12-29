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
    #[cfg(feature="physical-quarter-self-funded-native-branch")]
    assert!(actual_self_funded_qualification_profile());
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

// Independent true 450 native identity qualification of the already executed
// no-Trial runtime physical policy. Existing same-repository generated terrain
// is verified by exact public game artifact hash; no old raw output is copied.
#[cfg(feature="physical-quarter-bank-runtime")]
#[derive(Clone,Debug,serde::Serialize)]
struct ActualMiteFamily450 {
    all_mite_births:u32, all_mite_immigrants:u32, all_mite_living:u32,
    original_mite_living:u32, original_family_living:u32,
    original_family_true_descendants:u32, original_family_descendants_by_initial_normal_limit:u32,
    original_mite_direct_births:u32, original_mite_direct_by_normal_limit:u32,
    independent_immigrant_family_living:u32,
}
#[cfg(feature="physical-quarter-bank-runtime")]
fn actual_mite_family450(u:&Universe,limit:u32)->ActualMiteFamily450{
    let t=u.life_trial.as_ref().unwrap();let mut own=vec![false;t.records.len()];
    let mut a=ActualMiteFamily450{all_mite_births:0,all_mite_immigrants:0,all_mite_living:0,original_mite_living:0,
        original_family_living:0,original_family_true_descendants:0,original_family_descendants_by_initial_normal_limit:0,
        original_mite_direct_births:0,original_mite_direct_by_normal_limit:0,independent_immigrant_family_living:0};
    for(i,r)in t.records.iter().enumerate(){
        if i<100{assert_eq!(r.species,Species::Plant);assert!(r.ordinary_founder());continue;}
        if (100..200).contains(&i){assert_eq!(r.species,Species::Mite);assert!(r.ordinary_founder());own[i]=true;}
        if r.species!=Species::Mite{continue;}
        if i>=200{
            if let Some(parent)=r.parent{
                assert!(parent<i&&!r.arrival&&t.records[parent].species==Species::Mite);
                assert!(t.records[parent].birth<=r.birth&&t.records[parent].finish.map_or(true,|x|r.birth<=x.0));
                own[i]=own[parent];a.all_mite_births+=1;
                if own[i]{a.original_family_true_descendants+=1;a.original_family_descendants_by_initial_normal_limit+=u32::from(r.birth<=limit);}
                if (100..200).contains(&parent){a.original_mite_direct_births+=1;a.original_mite_direct_by_normal_limit+=u32::from(r.birth<=limit);}
            }else{
                assert!(r.arrival,"new parentless mite is actual natural recruitment, never initial family");
                a.all_mite_immigrants+=1;
            }
        }
        if r.finish.is_none(){
            a.all_mite_living+=1;
            if (100..200).contains(&i){a.original_mite_living+=1;}
            if own[i]{a.original_family_living+=1;}else{a.independent_immigrant_family_living+=1;}
        }
    }
    assert_eq!(a.all_mite_living,a.original_family_living+a.independent_immigrant_family_living);
    a
}

#[cfg(feature="physical-quarter-bank-runtime")]
fn actual_self_funded_qualification_profile()->bool{
    cfg!(feature="physical-quarter-paid-saturated-min-share")&&cfg!(feature="physical-quarter-reserve-branch-packet")&&
    cfg!(feature="physical-quarter-rooted-reserve-source")&&cfg!(feature="physical-quarter-reserve-native-energy")&&
    cfg!(feature="physical-quarter-self-funded-native-branch")&&cfg!(feature="grass-root-organic-second-reserve")&&
    cfg!(feature="mite-paid-low-plant-graze")&&cfg!(feature="mite-paid-detrital-energy")&&cfg!(feature="fertile-crown-seed")&&
    cfg!(feature="established-root-secondary-mineral")&&cfg!(feature="old-terminal-paid-seed")&&
    !cfg!(feature="physical-quarter-paid-wet-min-share")&&!cfg!(feature="physical-quarter-strong-half-phase")&&
    !cfg!(feature="physical-quarter-firm-organic-germination")&&!cfg!(feature="physical-quarter-mite-paid-need")&&
    !cfg!(feature="physical-quarter-mite-ready-plant-appetite")
}

#[cfg(feature="physical-quarter-bank-runtime")]
#[test]
#[ignore]
fn actual_locked_450_paid100_grass_and_mite_original_lineage(){
    // Preserve the historical switches-off cohort. The newly qualified
    // exact fixed self-funded profile is one separately identified arm.
    let qualified=actual_self_funded_qualification_profile();
    let historical=!cfg!(feature="physical-quarter-paid-wet-min-share")&&!cfg!(feature="physical-quarter-paid-saturated-min-share");
    assert!(historical||qualified);
    use crate::botany::quarter_bridge;
    let input=PathBuf::from(std::env::var("SAND_NATIVE_450_TERRAIN").unwrap());
    let out=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());fs::create_dir(&out).unwrap();
    let raw=fs::read(input).unwrap();let terrain:Value=serde_json::from_slice(&raw).unwrap();let digest=sha(&raw);
    let scene=std::env::var("SAND_NATIVE_450_SCENE").unwrap();
    let(expected_open,seed_name,recipe,version,expected_cells,expected_birth,expected_heat,expected_stock,expected_rng,expected_sites)=match scene.as_str(){
        "grass-450"=>("7abe1d3fb4799186012e0f4421f0b21a755d38584c6bcd3fabdfc2ece1bc2beb","r373-external-grass-000","seed-free",3u32,"c9ba2ea8432869f6274dae3406f52076bc61d79500dc7383928697623bdb8122","32a4297194699268ad2ad8332b77a083694743e66865043b8d67cb0de41ce7bf","05c6ecbbb96eed4796d9bd610010ac0131e3a0a02fd6b8cd56bf594f0e561a1e",[84319u32,114930],[2237661433u32,1934584713,0],281usize),
        "wet-450"=>("67985d759e4f5137ebb16dea4ebdaf50769faf98e5a93c9f1c4d3c0227f6871a","r373-external-wet-001","wet-shore-seed-free",4u32,"45e2e1c4fd678cc23a9bbbcd007af426c4f1734b846c4d956badd0ce89a090c5","66850728115281960c91f2edcb35e125523c6248a7e12b25c46b79914aa74509","8af295e27ed79268ea59b36323edd9f4b5ef97b8f6282689cb9256f717211ef0",[98865u32,125481],[1174933300u32,1934584713,0],270usize),
        _=>panic!("predeclared actual terrain")
    };
    assert_eq!(digest,expected_open);assert_eq!(terrain["size"],450);assert_eq!(terrain["seed"],seed_name);assert_eq!(terrain["recipe"],recipe);
    assert_eq!(terrain["terrain_version"],version);assert_eq!(terrain["opening_ticks"],0);assert_eq!(terrain["environment"],"grassland");
    let n=450usize;let start=1199u32;let plant_limit=331200u32;let mite_limit=62400u32;
    assert_eq!(start+lifecycle::assigned_limit_ticks(Species::Plant,start),plant_limit);assert_eq!(start+lifecycle::assigned_limit_ticks(Species::Mite,start),mite_limit);
    let mut u=Universe::new(n as i32,n as i32);u.seed_initial_simulation(value_u32(&terrain["simulation_seed"]));u.restore_simulation_ticks(start);u.test_shared_bed=true;
    let vals=v32(&terrain["cells"]);assert_eq!(vals.len(),4*n*n);
    for(c,v)in u.cells.iter_mut().zip(vals.chunks_exact(4)){
        let species=match v[0]{0=>Species::Empty,1=>Species::Wall,2=>Species::Sand,3=>Species::Water,13=>Species::Stone,22=>Species::Soil,_=>panic!("actual seed-free terrain only")};
        *c=Cell{species,ra:u8::try_from(v[1]).unwrap(),rb:u8::try_from(v[2]).unwrap(),clock:u8::try_from(v[3]).unwrap()};
    }
    u.temperatures=v_i32(&terrain["heat"]).into_iter().map(|v|i16::try_from(v).unwrap()).collect();assert_eq!(u.temperatures.len(),n*n);
    u.confirm_calm_wind();
    assert!(u.birth.iter().all(|&x|x==0));assert_eq!(u.ecology_stats()[25..=26],expected_stock);
    let rng=u.simulation_random_state();assert_eq!(rng,expected_rng);
    Trial::start(&mut u,false);enable_quarter_link_oracle(&mut u);assert!(u.life_trial.as_ref().unwrap().records.is_empty());
    let mut plants=Vec::new();let mut mites=Vec::new();let mut used=std::collections::BTreeSet::new();
    let bstamp=lifecycle::stamp(start);assert_eq!(bstamp,1);
    for slot in terrain["slots"].as_array().unwrap(){
        let x=value_u32(&slot[0])as usize;let y=value_u32(&slot[1])as usize;let i=x*n+y;let bed=i+1;
        assert!(used.insert(i)&&used.insert(bed));let before=u.cells[bed];assert_eq!(u.cells[i].species,Species::Empty);
        assert!(before.species==Species::Soil&&before.ra>=3&&before.rb>=2&&u.temperatures[bed]>0);
        u.paint(x as i32,y as i32,1,Species::Plant);let brush=u.cells[i];assert_eq!((brush.species,brush.ra,brush.rb),(Species::Plant,55,0));
        assert_eq!(u.birth[i],bstamp);let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();assert_eq!(id,plants.len());assert!(t.records[id].ordinary_founder()&&t.records[id].birth==start);
        u.cells[i].ra=70;u.cells[i].rb=17;u.cells[bed].ra-=2;u.cells[bed].rb-=1;
        plants.push(json!({"site":i,"bed":bed,"brush":brush,"sourceBefore":before,"sourceAfter":u.cells[bed],"plantAfter":u.cells[i],"paid":[1,2],"actualBirthStamp":u.birth[i],"actualOriginalId":id}));
    }
    assert_eq!(plants.len(),100);assert_eq!(u.ecology_stats()[25..=26],expected_stock);assert_eq!(u.simulation_random_state(),expected_rng);
    let candidates=(2*n..(n-2)*n).filter(|&i|i%n+1<n&&u.cells[i].species==Species::Empty&&u.cells[i+1].species==Species::Soil&&u.cells[i+1].ra>=3&&u.cells[i+1].rb>=2).collect::<Vec<_>>();assert_eq!(candidates.len(),expected_sites);
    for j in 0..100usize{
        let i=candidates[(2*j+1)*candidates.len()/200];let bed=i+1;assert!(used.insert(i)&&used.insert(bed));
        let before=u.cells[bed];u.paint((i/n)as i32,(i%n)as i32,1,Species::Mite);let brush=u.cells[i];
        assert_eq!((brush.species,brush.ra,brush.rb),(Species::Mite,65,0));assert_eq!(u.birth[i],bstamp);
        let t=u.life_trial.as_ref().unwrap();let id=t.positions[i].unwrap();assert_eq!(id,100+j);assert!(t.records[id].ordinary_founder()&&t.records[id].birth==start);
        u.cells[i].rb=1;u.cells[bed].ra-=1;u.cells[bed].rb-=1;
        mites.push(json!({"site":i,"bed":bed,"brush":brush,"sourceBefore":before,"sourceAfter":u.cells[bed],"miteAfter":u.cells[i],"paid":[1,1],"actualBirthStamp":u.birth[i],"actualOriginalId":id}));
    }
    assert_eq!(mites.len(),100);u.flush_undos();let initial=snapshot(&u);
    assert_eq!(initial["cellsSha"],expected_cells);assert_eq!(initial["birthSha"],expected_birth);assert_eq!(initial["temperatureSha"],expected_heat);
    assert_eq!(u.simulation_random_state(),expected_rng);assert_eq!(u.ecology_stats()[25..=26],expected_stock);
    assert_eq!(u.ecology_stats()[11],100);assert_eq!(u.ecology_stats()[15],100);
    assert_eq!(u.natural_colony_arrivals(),[start,start,0,0,0,0,0]);assert_eq!(u.animal_birth_observation(),[start,0,0,0]);assert_eq!(u.grass_seed_birth_observation(),[start,0,0,0]);
    let t=u.life_trial.as_ref().unwrap();assert_eq!(t.records.len(),200);t.audit(&u);
    configure_validated_quarter_mode(&mut u,false);let stock=quarter_bridge::stock_plus_quarters(&u);
    assert_eq!(stock,[u64::from(expected_stock[0]),4*u64::from(expected_stock[1])]);
    #[cfg(feature="mite-old-normal-paid-brood")] crate::fauna::begin_old_mite_brood_receipts();
    #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")] crate::fauna::begin_paid_litter_producer_receipts();
    #[cfg(feature="mite-paid-soil-drink-spare-mineral")] crate::fauna::begin_paid_soil_drink_receipts();
    #[cfg(feature="grass-real-diagonal-soil-root")] crate::botany::begin_diagonal_soil_root_witness();
    #[cfg(feature="mite-paid-young-plant-minimum-graze")] crate::fauna::begin_paid_young_graze_receipts();
    #[cfg(feature="mite-paid-direct-root-reserve-graze")] crate::fauna::begin_paid_direct_root_grazes();
    #[cfg(feature="mite-paid-soil-direct-brood")] crate::fauna::begin_soil_direct_brood_receipts();
    #[cfg(feature="grass-gravity-isolated-root-seat")] crate::botany::begin_gravity_root_seat_witness();
    #[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")] crate::botany::quarter_bridge::begin_needed_fine_producer_witness();
    #[cfg(feature="grass-root-contiguous-third-mineral")] crate::botany::begin_third_root_mineral_witness();
    #[cfg(feature="grass-unlinked-root-last-mineral")] crate::botany::begin_unlinked_last_witness();
    let mut f=File::create(out.join("actual-450-lineage.ndjson")).unwrap();let mut peakfile=File::create(out.join("actual-450-family-peak.ndjson")).unwrap();
    let mut pure_peak=0u32;let mut all_peak=0u32;let mut first_pure_live=None;let mut first_pure_descendants=None;let mut first_original_direct=None;let mut checks=0u64;
    let mut prior_records=u.life_trial.as_ref().unwrap().records.len();
    let mut stops:Vec<u32>=(0..=42).map(|d|start+d*9600).collect();stops.extend([mite_limit,mite_limit+16,plant_limit,plant_limit+16]);stops.sort_unstable();stops.dedup();assert_eq!(stops.len(),47);
    let mut check_peak=|u:&Universe,a:&ActualMiteFamily450|{
        if a.original_family_living>pure_peak||a.all_mite_living>all_peak{
            u.life_trial.as_ref().unwrap().audit(u);
            assert_eq!(u.ecology_stats()[15],a.all_mite_living);
            assert_eq!(quarter_bridge::stock_plus_quarters(u),stock);
            pure_peak=pure_peak.max(a.original_family_living);all_peak=all_peak.max(a.all_mite_living);
            emit(&mut peakfile,&json!({"tick":u.simulation_ticks(),"actualFamily":a,"actualFoundingMitesLivePeak":pure_peak,"actualWholeFieldMitePeak":all_peak,"actualCoarseMites":u.ecology_stats()[15],"actualPhysicalStock":stock}));
        }
        if first_pure_live.is_none()&&a.original_family_living>=1000{first_pure_live=Some(u.simulation_ticks());}
        if first_pure_descendants.is_none()&&a.original_family_true_descendants>=1000{first_pure_descendants=Some(u.simulation_ticks());}
        if first_original_direct.is_none()&&a.original_mite_direct_by_normal_limit>=1000{first_original_direct=Some(u.simulation_ticks());}
    };
    emit(&mut f,&json!({"kind":"actual-opening","terrainSHA":digest,"scene":scene,"actual200RealPaidOpening":true,"actualPlantReceipts":plants,"actualMiteReceipts":mites,"actualNormalPlantDeadline":plant_limit,"actualNormalMiteDeadline":mite_limit,"actualOpening":initial,"actualStock":stock,"actualNoLaterNutrition":true,"actualSelfFundedQualificationProfile":qualified,"actualOldMiteNormalPaidBrood":cfg!(feature="mite-old-normal-paid-brood"),"actualPaidLitterInsteadProducer":cfg!(feature="physical-quarter-mite-spare-litter-instead-producer"),"actualPaidSoilDrinkSpareMineral":cfg!(feature="mite-paid-soil-drink-spare-mineral"),"actualRealDiagonalSoilRoot":cfg!(feature="grass-real-diagonal-soil-root"),"actualPaidYoungPlantMinimumGraze":cfg!(feature="mite-paid-young-plant-minimum-graze"),"actualSupportedDensityRoll":cfg!(feature="physical-quarter-supported-density-roll"),"actualExposedPaidHuskMineral":cfg!(feature="physical-quarter-exposed-paid-husk-mineral"),"actualPaidDirectRootReserveGraze":cfg!(feature="mite-paid-direct-root-reserve-graze"),"actualCompletePaidGrainMineral":cfg!(feature="physical-quarter-complete-paid-grain-mineral"),"actualPaidSoilDirectBrood":cfg!(feature="mite-paid-soil-direct-brood"),"actualGravityIsolatedRootSeat":cfg!(feature="grass-gravity-isolated-root-seat"),"actualNeededCrowdedFineInsteadPlant":cfg!(feature="physical-quarter-mite-needed-crowded-grain-instead-plant"),"actualThirdContiguousRootMineral":cfg!(feature="grass-root-contiguous-third-mineral"),"actualUnlinkedRootLastMineral":cfg!(feature="grass-unlinked-root-last-mineral"),"actualDormantDryHead":cfg!(feature="physical-quarter-paid-dormant-dry-head")}));
    for tick in stops{
        while u.simulation_ticks()<tick{
            u.tick();let len=u.life_trial.as_ref().unwrap().records.len();
            if u.simulation_ticks()%8==0||len!=prior_records{
                let a=actual_mite_family450(&u,mite_limit);check_peak(&u,&a);checks+=1;prior_records=len;
            }
        }
        let family=actual_mite_family450(&u,mite_limit);check_peak(&u,&family);
        assert_eq!(u.ecology_stats()[15],family.all_mite_living);assert_eq!(quarter_bridge::stock_plus_quarters(&u),stock);
        let true_lineage=lineage(&u,plant_limit);let physical=snapshot(&u);
        let graph=crate::plant_links::audit(&u);
        let a=quarter_bridge::physical_snapshot(&u);
        let t=u.life_trial.as_ref().unwrap();t.audit(&u);
        emit(&mut f,&json!({"kind":"actual-day","tick":tick,"physical":physical,"actualGrassLineage":true_lineage,"actualFamily":family,"actualBank":a,"actualGraph":graph,"actualStock":stock,"actualFamilyChecks":checks}));
    }
    drop(check_peak);assert!(checks>=50400);
    u.life_trial.as_ref().unwrap().audit(&u);
    serde_json::to_writer(File::create(out.join("actual-terminal-trial.json")).unwrap(),u.life_trial.as_ref().unwrap()).unwrap();
    serde_json::to_writer(File::create(out.join("actual-quarter-receipts.json")).unwrap(),&quarter_bridge::final_evidence(&u)).unwrap();
    #[cfg(feature="mite-old-normal-paid-brood")]
    serde_json::to_writer(File::create(out.join("actual-normal-old-mite-broods.json")).unwrap(),&crate::fauna::take_old_mite_brood_receipts()).unwrap();
    #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]
    serde_json::to_writer(File::create(out.join("actual-paid-litter-instead-producer.json")).unwrap(),&crate::fauna::take_paid_litter_producer_receipts()).unwrap();
    #[cfg(feature="mite-paid-soil-drink-spare-mineral")]
    serde_json::to_writer(File::create(out.join("actual-paid-soil-drink-mineral.json")).unwrap(),&crate::fauna::take_paid_soil_drink_receipts()).unwrap();
    #[cfg(feature="grass-real-diagonal-soil-root")]
    serde_json::to_writer(File::create(out.join("actual-real-diagonal-soil-root.json")).unwrap(),&crate::botany::take_diagonal_soil_root_witness()).unwrap();
    #[cfg(feature="mite-paid-young-plant-minimum-graze")]
    serde_json::to_writer(File::create(out.join("actual-paid-young-graze.json")).unwrap(),&crate::fauna::take_paid_young_graze_receipts()).unwrap();
    #[cfg(feature="mite-paid-direct-root-reserve-graze")]
    serde_json::to_writer(File::create(out.join("actual-paid-direct-root-graze.json")).unwrap(),&crate::fauna::take_paid_direct_root_grazes()).unwrap();
    #[cfg(feature="mite-paid-soil-direct-brood")]
    serde_json::to_writer(File::create(out.join("actual-paid-soil-direct-brood.json")).unwrap(),&crate::fauna::take_soil_direct_brood_receipts()).unwrap();
    #[cfg(feature="grass-gravity-isolated-root-seat")]
    serde_json::to_writer(File::create(out.join("actual-gravity-isolated-root-seat.json")).unwrap(),&crate::botany::take_gravity_root_seat_witness()).unwrap();
    #[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")]
    serde_json::to_writer(File::create(out.join("actual-needed-crowded-fine-instead-plant.json")).unwrap(),&quarter_bridge::take_needed_fine_producer_witness()).unwrap();
    #[cfg(feature="grass-root-contiguous-third-mineral")]
    serde_json::to_writer(File::create(out.join("actual-third-contiguous-root-mineral.json")).unwrap(),&crate::botany::take_third_root_mineral_witness()).unwrap();
    #[cfg(feature="grass-unlinked-root-last-mineral")]
    serde_json::to_writer(File::create(out.join("actual-unlinked-root-last-mineral.json")).unwrap(),&crate::botany::take_unlinked_last_witness()).unwrap();
    let family=actual_mite_family450(&u,mite_limit);
    emit(&mut f,&json!({"kind":"actual-complete","lastTick":u.simulation_ticks(),"noExpiry":false,"actualInitial100Plants":100,"actualInitial100Mites":100,"actualFamilyChecks":checks,"actualOriginalFamilyLivePeak":pure_peak,"actualWholeFieldMitePeak":all_peak,"actualFirstOriginalFamilyLive1000":first_pure_live,"actualFirstOriginalFamilyDescendants1000":first_pure_descendants,"actualFirstOriginalDirectNormal1000":first_original_direct,"actualFinalFamily":family,"actualNoPostOpeningNutrition":true}));
}
