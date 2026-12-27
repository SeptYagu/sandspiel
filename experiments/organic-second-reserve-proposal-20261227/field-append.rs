
// Independent paid second Organic reserve on identical actual #122 mineral+Organic+Soil candidate.
// The archived real OFF field is read and verified; no old D42 rerun.
#[test]
#[ignore]
fn actual_organic_second_reserve_independent_100_founder_field(){
    assert!(cfg!(all(feature="grass-root-organic-mineral",feature="grass-follows-falling-litter",feature="grass-follows-moving-soil",feature="grass-root-organic-second-reserve")));
    use crate::species::grass_litter_follow_research as follow;
    use crate::species::grass_soil_follow_research as soil_follow;
    let opening=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OPENING").unwrap());
    let reference=PathBuf::from(std::env::var("SAND_NATIVE_GATE_NATIVE_REFERENCE").unwrap());
    let outdir=PathBuf::from(std::env::var("SAND_NATIVE_FIELD_OUT").unwrap());
    fs::create_dir(&outdir).unwrap();
    let mut out=File::create(outdir.join("actual-native-lineage.ndjson")).unwrap();
    let mut receipt_out=File::create(outdir.join("actual-litter-follow-days.ndjson")).unwrap();
    let mut soil_receipts=File::create(outdir.join("actual-soil-follow-days.ndjson")).unwrap();
    let mut minerals_out=File::create(outdir.join("actual-organic-payment-days.ndjson")).unwrap();
    let meta=read_json(&opening.join("opening.json"));
    let refs:Vec<Value>=BufReader::new(File::open(reference).unwrap()).lines().map(|l|serde_json::from_str(&l.unwrap()).unwrap()).collect();
    assert_eq!(refs.last().unwrap()["kind"],"actual-complete");
    assert_eq!(refs.last().unwrap()["arm"],"organic-mineral+single-grass-follow+soil-follow");
    let start=value_u32(&meta["start"]);let deadline=value_u32(&meta["normalExpiry"]);assert_eq!((start,deadline),(1199,331200));
    let mut control=initial(&opening,&meta,false);let mut actual=initial(&opening,&meta,true);
    let d0=snapshot(&actual);let ledger=actual.ecology_stats()[25..=26].to_vec();
    check_full(&d0,&snapshot(&control));
    let days:Vec<_>=refs.iter().filter(|r|matches!(r["kind"].as_str(),Some("actual-native-D0"|"actual-native-day"))).collect();
    assert_eq!(days.len(),40);check_full(&d0,&days[0]["physical"]);assert_eq!(lineage(&actual,deadline),days[0]["lineage"]);
    emit(&mut out,&json!({"kind":"actual-native-D0","physical":d0,"lineage":lineage(&actual,deadline)}));
    while control.simulation_ticks()<start+9600{control.tick();}
    let d1control=snapshot(&control);drop(control);
    follow::begin();soil_follow::begin();crate::botany::root_organic_mineral::begin();
    let mut oldtick=start;let mut total_moves=0usize;let mut total_soil=0usize;let mut total_paid=0usize;let mut total_second=0usize;
    for day in &days[1..]{
        let tick=value_u32(&day["physical"]["tick"]);
        while actual.simulation_ticks()<tick{actual.tick();}
        let current=snapshot(&actual);let lineage_data=lineage(&actual,deadline);
        assert_eq!(actual.ecology_stats()[25..=26],ledger[..]);
        if tick==start+9600{check_full(&current,&d1control);emit(&mut out,&json!({"kind":"actual-native-D1-observer-off","physical":d1control}));}
        let moves=follow::drain();
        assert!(moves.iter().all(|r|{let t=value_u32(&r["tick"]);t>=oldtick&&t<=tick}));
        total_moves+=moves.len();
        emit(&mut receipt_out,&json!({"startTick":oldtick,"endTick":tick,"moves":moves.len(),"actualMoves":moves}));
        let soil_moves=soil_follow::drain();
        assert!(soil_moves.iter().all(|r|{let t=value_u32(&r["tick"]);t>=oldtick&&t<=tick}));
        total_soil+=soil_moves.len();
        emit(&mut soil_receipts,&json!({"startTick":oldtick,"endTick":tick,"moves":soil_moves.len(),"actualMoves":soil_moves}));
        let paid=crate::botany::root_organic_mineral::drain();
        assert!(paid.iter().all(|r|{let t=value_u32(&r["tick"]);t>oldtick&&t<=tick}));
        total_paid+=paid.len();let second=paid.iter().filter(|r|r["rootMineralBefore"]==1).count();total_second+=second;
        emit(&mut minerals_out,&json!({"startTick":oldtick,"endTick":tick,"paid":paid.len(),"secondReservePaid":second,"actualPayments":paid}));
        oldtick=tick;
        emit(&mut out,&json!({"kind":"actual-native-day","tick":tick,"physical":current,"lineage":lineage_data}));
    }
    follow::finish();soil_follow::finish();crate::botany::root_organic_mineral::finish();
    assert_eq!(actual.simulation_ticks(),start+42*9600);
    actual.life_trial.as_ref().unwrap().audit(&actual);
    serde_json::to_writer(File::create(outdir.join("actual-terminal-trial.json")).unwrap(),actual.life_trial.as_ref().unwrap()).unwrap();
    emit(&mut out,&json!({"kind":"actual-complete","arm":"organic-mineral+single-grass-follow+soil-follow+second-reserve","noExpiry":false,
        "oldOrganicFollowNativeD0Exact":true,"oldSoilFollowNativeD0Exact":true,"observerOffOnD1Exact":true,"individualF0":100,"deadline":deadline,
        "lastTick":actual.simulation_ticks(),"actualOrganicFollowingMoves":total_moves,"actualSoilFollowingMoves":total_soil,"actualPaidOrganicMinerals":total_paid,"actualSecondReservePays":total_second,
        "notFormalQualification":true}));
}
