
// Current exact v331 standalone root-only cross-source prefix. Cover the
// first *actual* Organic-to-F0 transfers in the already archived #116 worlds,
// not merely the no-payment first day; never rerun the previous full D42.
fn standalone_root_references()->(PathBuf,Value,Vec<Value>,Vec<Value>){
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_STANDALONE_PRIOR_REFERENCE").unwrap());
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference.join("native-reference.ndjson")).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs.last().unwrap()["kind"],"actual-complete");
    assert_eq!(refs.last().unwrap()["arm"],"organic-mineral");
    assert_eq!(refs.last().unwrap()["noExpiry"],false);
    let days:Vec<_>=refs.into_iter().filter(|r|matches!(r["kind"].as_str(),Some("actual-native-D0"|"actual-native-day"))).collect();
    let payments:Vec<Value>=BufReader::new(File::open(reference.join("prior-organic-payments.ndjson")).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!((days.len(),payments.len()),(40,39));
    (opening,meta,days,payments)
}
#[test]
#[ignore]
fn actual_v331_root_only_cross_source_three_day_prefix(){
    assert!(cfg!(feature="grass-root-organic-mineral"));
    assert!(!cfg!(feature="grass-root-organic-second-reserve"));
    let (opening,meta,days,pays)=standalone_root_references();
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-root-prefix.ndjson")).unwrap();
    let mut receipts=File::create(outdir.join("actual-root-prefix-payments.ndjson")).unwrap();
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let mut actual=initial(&opening,&meta,true);let ledger=actual.ecology_stats()[25..=26].to_vec();
    let d0=json!({"kind":"actual-native-D0","physical":snapshot(&actual),"lineage":lineage(&actual,deadline)});
    emit(&mut out,&d0);assert_eq!(d0,days[0]);
    let mut prior=start;let mut total=0usize;let mut maternal=0usize;
    crate::botany::root_organic_mineral::begin();
    for (j,day) in days[1..=3].iter().enumerate(){
        let tick=value_u32(&day["physical"]["tick"]);assert_eq!(tick,start+(j as u32+1)*9600);
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        let row=json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l});
        emit(&mut out,&row);
        let paid=crate::botany::root_organic_mineral::drain();
        let p=json!({"startTick":prior,"endTick":tick,"paid":paid.len(),"actualPayments":paid});
        emit(&mut receipts,&p);assert_eq!(row,*day,"actual same-root D{}",j+1);assert_eq!(p,pays[j],"actual old root payment D{}",j+1);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        total+=paid.len();maternal+=paid.iter().filter(|r|value_u32(&r["owner"])<100).count();prior=tick;
    }
    crate::botany::root_organic_mineral::finish();
    assert!(total>0&&maternal>0,"genuine root-only prefix requires actual previously measured mineral delivery");
    assert_eq!(actual.simulation_ticks(),start+3*9600);
    emit(&mut out,&json!({"kind":"actual-root-prefix-complete","lastTick":actual.simulation_ticks(),
        "actualD0ToD3PhysicalAndLineageExact":true,"actualRootPaymentReceiptsExact":true,"actualPaidOrganicMinerals":total,"actualPaidF0Minerals":maternal,
        "notNewRootOnlyD42":true,"notFormalQualification":true}));
}

// New actual standalone second-reserve ordinary world. No old mechanical
// research features. Old #116 root-only native field is a historical actual
// comparator accepted only after the separately executed current root prefix.
#[test]
#[ignore]
fn actual_v331_standalone_second_100_founder_d42(){
    assert!(cfg!(all(feature="grass-root-organic-mineral",feature="grass-root-organic-second-reserve")));
    let prefix=read_json(Path::new(&std::env::var("SAND_STANDALONE_PREFIX_PROOF").unwrap()));
    assert_eq!(prefix["actualRootD0D3AndPaidReceiptsExact"],true);
    assert!(value_u32(&prefix["actualRootPrefixPaidF0Minerals"])>0);
    let (opening,meta,days,_)=standalone_root_references();
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut minerals=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let mut no_tracker=initial(&opening,&meta,false);let mut actual=initial(&opening,&meta,true);
    let d0=snapshot(&actual);let ledger=actual.ecology_stats()[25..=26].to_vec();check_full(&d0,&snapshot(&no_tracker));
    let row=json!({"kind":"actual-native-D0","physical":d0,"lineage":lineage(&actual,deadline)});
    emit(&mut out,&row);assert_eq!(row,days[0]);
    while no_tracker.simulation_ticks()<start+9600{no_tracker.tick();}
    let control_d1=snapshot(&no_tracker);drop(no_tracker);
    let mut prior=start;let mut total=0usize;let mut second=0usize;
    crate::botany::root_organic_mineral::begin();
    for day in &days[1..]{
        let tick=value_u32(&day["physical"]["tick"]);
        while actual.simulation_ticks()<tick{actual.tick();}
        let state=snapshot(&actual);let l=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&state,&control_d1);emit(&mut out,&json!({"kind":"actual-native-D1-observer-off","physical":control_d1}));}
        let paid=crate::botany::root_organic_mineral::drain();
        assert!(paid.iter().all(|r|{let t=value_u32(&r["tick"]);t>prior&&t<=tick}));
        let extra=paid.iter().filter(|r|r["rootMineralBefore"]==1).count();total+=paid.len();second+=extra;
        emit(&mut minerals,&json!({"startTick":prior,"endTick":tick,"paid":paid.len(),"secondReservePaid":extra,"actualPayments":paid}));
        prior=tick;
        emit(&mut out,&json!({"kind":"actual-native-day","tick":tick,"physical":state,"lineage":l}));
    }
    crate::botany::root_organic_mineral::finish();
    assert_eq!(actual.simulation_ticks(),start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-complete","arm":"standalone-organic-mineral+second-reserve","noExpiry":false,"oldRootD0Exact":true,
        "currentRootPrefixD0D3AndPaidReceiptsExact":true,"observerOffOnD1Exact":true,"individualF0":100,"deadline":deadline,
        "lastTick":actual.simulation_ticks(),"actualPaidOrganicMinerals":total,"actualSecondReservePays":second,"notNewRootOnlyD42":true,"notFormalQualification":true}));
}
