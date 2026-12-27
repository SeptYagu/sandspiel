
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
