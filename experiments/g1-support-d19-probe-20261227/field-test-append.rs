
// Same proven actual #116 grass candidate, but stop at D19 after all 24
// known true G1 births and finishes. New passive support/movement records.
#[test]
#[ignore]
fn actual_grass_candidate_g1_support_d19_probe(){
    assert!(cfg!(feature="grass-root-organic-mineral")&&!cfg!(feature="firm-visible-root-seat-hydrated"));
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_GATE_NATIVE_REFERENCE").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();let mut out=File::create(outdir.join("actual-probe-physical-lineage.ndjson")).unwrap();
    let mut ev=File::create(outdir.join("actual-g1-support-events.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    let days:Vec<_>=refs.iter().filter(|r|matches!(r["kind"].as_str(),Some("actual-native-D0")|Some("actual-native-day"))).collect();
    assert_eq!(days.len(),40);
    assert_eq!(refs.last().unwrap()["arm"],"organic-mineral");
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let mut control=initial(&opening,&meta,false);let mut actual=initial(&opening,&meta,true);
    check_full(&snapshot(&control),&snapshot(&actual));
    let d0=snapshot(&actual);check_full(&d0,&days[0]["physical"]);let d0line=lineage(&actual,deadline);assert_eq!(d0line,days[0]["lineage"]);
    emit(&mut out,&json!({"kind":"actual-probe-D0","physical":d0,"lineage":d0line}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    check_full(&d1control,&refs.iter().find(|r|r["kind"]=="actual-native-D1-observer-off").unwrap()["physical"]);
    crate::g1_support_probe_research::begin();let mut last=start;
    for d in &days[1..20]{
        let tick=value_u32(&d["tick"]);
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let line=lineage(&actual,deadline);
        check_full(&state,&d["physical"]);assert_eq!(line,d["lineage"]);
        if tick==start+9600{check_full(&state,&d1control);emit(&mut out,&json!({"kind":"actual-probe-D1-observer-off","physical":d1control}));}
        let support=crate::g1_support_probe_research::drain();
        emit(&mut ev,&json!({"startTick":last,"endTick":tick,"actualSupportObservation":support}));
        last=tick;emit(&mut out,&json!({"kind":"actual-probe-day","tick":tick,"physical":state,"lineage":line}));
    }
    let ids=crate::g1_support_probe_research::finish();
    assert_eq!(actual.simulation_ticks(),start+19*9600);
    let tr=actual.life_trial.as_ref().unwrap();tr.audit(&actual);
    let resolved:Vec<usize>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Plant&&r.parent.is_some_and(|p|tr.records[p].species==Seed&&tr.records[p].parent.is_some_and(|f|f<100))).map(|(i,_)|i).collect();
    assert_eq!(ids,resolved);assert_eq!(ids.len(),24);
    assert_eq!(ids.iter().filter(|&&id|tr.records[id].finish.is_some_and(|(_,c)|c==Outcome::Detached)).count(),21);
    assert!(ids.iter().all(|&id|tr.records[id].finish.is_some()));
    serde_json::to_writer(File::create(outdir.join("actual-D19-trial.json")).unwrap(),tr).unwrap();
    emit(&mut out,&json!({"kind":"actual-probe-complete","allActualDailyCandidateMatches":20,"observerOffOnD1":true,
        "actualG1Ids":ids,"actualDetachedG1":21,"lastTick":actual.simulation_ticks(),"noPhysicalChange":true,"noNewRng":true,"notFormalQualification":true}));
}
