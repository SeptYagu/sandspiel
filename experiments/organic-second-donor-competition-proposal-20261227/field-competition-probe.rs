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
