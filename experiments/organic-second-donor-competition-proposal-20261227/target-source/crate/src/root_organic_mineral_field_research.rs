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

// Independent passive ordinary-prefix reproduction, with exact existing
// physical/lineage/payment checkpoints from actual #126 before analysis.
#[cfg(feature="grass-root-organic-second-reserve")]
#[test]
#[ignore]
fn actual_organic_second_donor_competition_prefix(){
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_DONOR_COMPETITION_REFERENCE").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    let target=std::env::var("SAND_DONOR_COMPETITION_TARGET_DAY").unwrap().parse::<u32>().unwrap();
    assert!(target==20||target==29);
    let meta=read_json(&opening.join("opening.json"));
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);
    assert_eq!((start,deadline),(1199,331200));
    let rows=|name:&str|->Vec<Value>{
        BufReader::new(File::open(reference.join(name)).unwrap()).lines()
            .map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect()
    };
    let ref_rows=rows("actual-native-lineage.ndjson");
    assert_eq!(ref_rows.last().unwrap()["arm"],"standalone-organic-mineral+second-reserve");
    assert_eq!(ref_rows.last().unwrap()["noExpiry"],false);
    let days:Vec<_>=ref_rows.into_iter().filter(|r|matches!(r["kind"].as_str(),Some("actual-native-D0"|"actual-native-day"))).collect();
    let pays=rows("actual-organic-payment-days.ndjson");
    assert_eq!((days.len(),pays.len()),(40,39));
    fs::create_dir(&outdir).unwrap();
    let mut main=File::create(outdir.join("actual-prefix-lineage.ndjson")).unwrap();
    let mut pay_out=File::create(outdir.join("actual-prefix-payments.ndjson")).unwrap();
    let mut obs=File::create(outdir.join("actual-donor-competition.ndjson")).unwrap();
    let mut actual=initial(&opening,&meta,true);
    let stock=actual.ecology_stats()[25..=26].to_vec();
    let d0=json!({"kind":"actual-native-D0","physical":snapshot(&actual),"lineage":lineage(&actual,deadline)});
    emit(&mut main,&d0);assert_eq!(d0,days[0]);
    let mut prev=start;let mut second_total=0usize;
    crate::botany::root_organic_mineral::begin();
    crate::botany::root_organic_mineral::competition_begin();
    for j in 1..=target as usize {
        let day=&days[j];let t=value_u32(&day["physical"]["tick"]);
        assert_eq!(t,start+j as u32*9600);
        while actual.simulation_ticks()<t{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        let row=json!({"kind":"actual-native-day","tick":t,"physical":state,"lineage":l});
        emit(&mut main,&row);
        let paid=crate::botany::root_organic_mineral::drain();
        let observations=crate::botany::root_organic_mineral::competition_drain();
        let extra=paid.iter().filter(|p|p["rootMineralBefore"]==1).collect::<Vec<_>>();
        let ps=json!({"startTick":prev,"endTick":t,"paid":paid.len(),"secondReservePaid":extra.len(),"actualPayments":paid});
        let seen=observations.iter().filter(|o|o["kind"]=="actual-second-payment").collect::<Vec<_>>();
        let attempt=observations.iter().filter(|o|o["kind"]=="actual-later-zero-reserve-attempt").count();
        emit(&mut pay_out,&ps);
        emit(&mut obs,&json!({"startTick":prev,"endTick":t,"n1ActualPaid":seen.len(),"actualLaterRootAttemptsWithEarlierExhaustedContact":attempt,"observations":observations}));
        assert_eq!(*day,row,"actual same previous #126 physical/lineage D{j}");
        assert_eq!(&pays[j-1],&ps,"actual same previous #126 paid receipts D{j}");
        assert_eq!(seen.len(),extra.len());
        for (a,b) in seen.iter().zip(extra.iter()){
            assert_eq!(a["tick"],b["tick"]);assert_eq!(a["payer"],b["owner"]);assert_eq!(a["payerSite"],b["rootSite"]);assert_eq!(a["donorSite"],b["donorSite"]);
            assert_eq!(a["rootBefore"][2].as_u64().unwrap()>>4,1);
            assert_eq!(a["donorBefore"][1].as_u64().unwrap()>>4,b["donorMineralBefore"].as_u64().unwrap());
            assert_eq!(a["donorAfter"][1].as_u64().unwrap()>>4,b["donorMineralAfter"].as_u64().unwrap());
        }
        assert_eq!(actual.ecology_stats()[25..=26],stock[..]);second_total+=seen.len();prev=t;
    }
    crate::botany::root_organic_mineral::finish();
    crate::botany::root_organic_mineral::competition_finish();
    assert!(second_total>0);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-prefix-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut main,&json!({"kind":"actual-donor-competition-prefix-complete","actualTargetDay":target,"actualLastTick":prev,"actualAllPriorPhysicalLineageAndPaymentRowsExact":true,
        "actualSecondPaidCount":second_total,"unchangedPhysics":true,"notFullD42Repeat":true,
        "noCandidateIntervention":true,"notFormalQualification":true}));
}
