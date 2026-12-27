
// Separate observation-only native study, using the exact previous field
// loader/checks and existing original stock (not another candidate).
#[test]
#[ignore]
fn actual_wet_founder_gate_probe_matches_named_reference(){
    use super::founder_gate_probe as probe;
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let d1=read_json(Path::new(&std::env::var("SAND_NATIVE_FIELD_D1").unwrap()));
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_WASM_DAILY").unwrap());
    let native_reference=PathBuf::from(std::env::var("SAND_NATIVE_GATE_NATIVE_REFERENCE").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-probe-physical-lineage.ndjson")).unwrap();
    let mut gate_out=File::create(outdir.join("actual-founder-gate-census.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    assert_eq!(meta["engine"],"stock");assert_eq!(meta["name"],"wet-300");
    assert_eq!(meta["wanted"],"87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d");
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs.last().unwrap()["kind"],"real-compute");
    let native_refs:Vec<Value>=BufReader::new(File::open(native_reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(native_refs.last().unwrap()["kind"],"actual-complete");
    assert_eq!(native_refs.last().unwrap()["physicalParityAllActualDailyRows"],true);
    assert_eq!(native_refs.last().unwrap()["arm"],"stock");
    assert_eq!(refs[0]["opening"],meta["opening"]);assert_eq!(refs[0]["birthOpening"],meta["birthOpening"]);
    assert_eq!(d1["wanted"],meta["wanted"]);assert_eq!(d1["name"],meta["name"]);
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let days:Vec<_>=refs.iter().filter(|r|r["kind"]=="actual-day").collect();
    let old_native_days:Vec<_>=native_refs.iter().filter(|r|r["kind"]=="actual-native-D0"||r["kind"]=="actual-native-day").collect();
    assert_eq!(days.len(),40);assert_eq!(old_native_days.len(),40);
    let last_day=26u32;
    // Compare with an unchanged real tracked Trial as observation-OFF,
    // not just absent lifecycle identities. Probe thread-local disabled
    // during control ticks, untouched physics and RNG in both.
    let mut control=Some(initial(&opening,&meta,true));let mut actual=initial(&opening,&meta,true);
    let start_state=snapshot(&actual);let start_lineage=lineage(&actual,deadline);
    let old=old_native_days[0];assert_eq!(start_state,old["physical"]);assert_eq!(start_lineage,old["lineage"]);
    check_full(&start_state,&snapshot(control.as_ref().unwrap()));
    assert_eq!(start_lineage,lineage(control.as_ref().unwrap(),deadline));
    daily_check(&start_state,days[0]);
    emit(&mut out,&json!({"kind":"actual-probe-D0","physical":start_state,"lineage":start_lineage}));
    probe::begin(start,last_day);
    let mut checked=0u32;let mut actual_seed_total=0usize;
    for day in 1..=last_day{
        let end=start+day*9600;
        let d=days[day as usize];let old=old_native_days[day as usize];
        assert_eq!(value_u32(&d["tick"]),end);assert_eq!(value_u32(&old["physical"]["tick"]),end);
        while actual.simulation_ticks()<end{
            actual.tick();
            if day==1{probe::enabled(false);control.as_mut().unwrap().tick();probe::enabled(true);}
        }
        let state=snapshot(&actual);let identity=lineage(&actual,deadline);
        // Preserve actual positive, all blocked combinations, and partial
        // physical evidence before any parity assertion.
        let gate=probe::finish_day(day);
        emit(&mut gate_out,&gate);
        emit(&mut out,&json!({"kind":"actual-probe-day","day":day,"tick":end,"physical":state,"lineage":identity}));
        assert_eq!(gate["allChecksValid"],true,"actual branch/receipt count reconciliation");
        let begin=end-9600;
        // Match every real probe seed receipt to the original true parent/ID
        // via passive test-only lifecycle tracker (no count approximation).
        let mut observed:Vec<_>=gate["actualSeedReceipts"].as_array().unwrap().iter().map(|r|{
            (value_u32(&r["seed_id"]),value_u32(&r["parent"]),value_u32(&r["tick"]))
        }).collect();
        let mut expected:Vec<_>=identity["directF0SeedIds"].as_array().unwrap().iter().filter_map(|r|{
            let tick=value_u32(&r["birthTick"]);if tick>begin&&tick<=end{
                Some((value_u32(&r["seedId"]),value_u32(&r["parentF0"]),tick))
            }else{None}
        }).collect();
        observed.sort_unstable();expected.sort_unstable();assert_eq!(observed,expected,"real F0 committed Seed identity and parent receipt");
        actual_seed_total+=observed.len();
        if day==1{
            let other=control.as_ref().unwrap();let cstate=snapshot(other);let cidentity=lineage(other,deadline);
            emit(&mut out,&json!({"kind":"actual-probe-D1-observer-off","physical":cstate,"lineage":cidentity}));
            check_full(&state,&d1);check_full(&cstate,&d1);check_full(&state,&cstate);
            assert_eq!(identity,cidentity);
            assert_eq!(serde_json::to_vec(actual.life_trial.as_ref().unwrap()).unwrap(),
                serde_json::to_vec(other.life_trial.as_ref().unwrap()).unwrap(),"full D1 observer OFF/ON true identity");
            drop(control.take());
        }
        // New probe must exactly preserve all available previous *real
        // native* physical fields and every existing native identity result.
        assert_eq!(state,old["physical"],"actual prior native full physical snapshot");
        assert_eq!(identity,old["lineage"],"actual prior native full lineage snapshot");
        daily_check(&state,d);checked+=1;
    }
    probe::finish(last_day);assert_eq!(checked,26);assert_eq!(actual.simulation_ticks(),start+last_day*9600);
    let final_identity=lineage(&actual,deadline);
    assert_eq!(actual_seed_total as u32,value_u32(&final_identity["directF0SeedCountByNormalDeadline"]));
    serde_json::to_writer(File::create(outdir.join("actual-D26-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-probe-complete","day":last_day,"actualMatchedDailyNativeAndWasm":checked+1,"observerOffOnFullD1":true,
          "allCommittedF0IdsMatched":actual_seed_total,"noExpiry":false,"noProduction":true}));
}
