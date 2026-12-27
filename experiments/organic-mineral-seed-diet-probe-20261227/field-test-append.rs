
// Actual candidate #116 baseline exact physical identity; new passive food
// choice evidence ONLY. No alternative is consumed or selected by the observer.
#[test]
#[ignore]
fn actual_paid_organic_grass_f0_seed_meal_context_probe(){
    assert!(cfg!(feature="grass-root-organic-mineral"));
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_GATE_NATIVE_REFERENCE").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-probe-physical-lineage.ndjson")).unwrap();
    let mut meals=File::create(outdir.join("actual-f0-seed-meal-opportunities.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs.last().unwrap()["kind"],"actual-complete");assert_eq!(refs.last().unwrap()["arm"],"organic-mineral");
    let days:Vec<_>=refs.iter().filter(|r|matches!(r["kind"].as_str(),Some("actual-native-D0")|Some("actual-native-day"))).collect();
    assert_eq!(days.len(),40);
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let mut control=initial(&opening,&meta,false);let mut actual=initial(&opening,&meta,true);
    check_full(&snapshot(&control),&snapshot(&actual));
    let d0=snapshot(&actual);check_full(&d0,&days[0]["physical"]);let d0line=lineage(&actual,deadline);assert_eq!(d0line,days[0]["lineage"]);
    emit(&mut out,&json!({"kind":"actual-probe-D0","physical":d0,"lineage":d0line}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    let previous_d1=refs.iter().find(|r|r["kind"]=="actual-native-D1-observer-off").unwrap();
    check_full(&d1control,&previous_d1["physical"]);
    crate::fauna::f0_seed_meal_probe::begin();let mut oldtick=start;let mut total=0usize;
    let mut all_ids=std::collections::BTreeSet::new();
    for d in &days[1..]{
        let tick=value_u32(&d["tick"]);
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let line=lineage(&actual,deadline);
        check_full(&state,&d["physical"]);assert_eq!(line,d["lineage"]);
        if tick==start+9600{check_full(&state,&d1control);
            emit(&mut out,&json!({"kind":"actual-probe-D1-observer-off","physical":d1control}));}
        let receipts=crate::fauna::f0_seed_meal_probe::drain();
        let mut ids=std::collections::BTreeSet::new();
        for r in &receipts{
            let t=value_u32(&r["tick"]);assert!(t>oldtick&&t<=tick);
            let id=value_u32(&r["selectedTrueF0SeedId"]) as usize;assert!(ids.insert(id));assert!(all_ids.insert(id));
        }
        let trial=actual.life_trial.as_ref().unwrap();
        let resolved:std::collections::BTreeSet<usize>=trial.records.iter().enumerate().filter(|(_,r)|
            r.species==Seed&&r.parent.is_some_and(|p|p<100)&&r.finish.is_some_and(|(t,o)|t>oldtick&&t<=tick&&o==Outcome::Eaten)).map(|(i,_)|i).collect();
        assert_eq!(ids,resolved,"all actual native direct F0 eaten seed identities in this interval");
        total+=receipts.len();emit(&mut meals,&json!({"startTick":oldtick,"endTick":tick,"actualCommittedF0SeedMeals":receipts.len(),"receipts":receipts}));
        oldtick=tick;
        emit(&mut out,&json!({"kind":"actual-probe-day","tick":tick,"physical":state,"lineage":line}));
    }
    crate::fauna::f0_seed_meal_probe::finish();
    assert_eq!(actual.simulation_ticks(),start+42*9600);assert_eq!(total,262);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-probe-complete","allActualDailyCandidateMatches":40,"observerOffOnD1":true,
        "actualAllEatenDirectF0SeedIdsMatched":total,"noPhysicalChange":true,"noNewRng":true,"noExpiry":false,"notFormalQualification":true}));
}
