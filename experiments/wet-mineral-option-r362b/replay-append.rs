
#[test]
fn r362b_actual_on_replay_all_modes_readonly_receipt(){
    assert!(cfg!(feature="soil-wet-upward-mineral"));
    for(w,h,day,steps)in[(93,79,0,512),(300,300,30,160),(450,450,12,160)]{
        let previous=replay(w,h,day,steps,true,false,false);
        let current=replay(w,h,day,steps,false,false,false);
        let hydrated=replay(w,h,day,steps,false,true,true);
        let changed=current.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0);
        let meal_changed=previous.iter().zip(&current).position(|(a,b)|a.0!=b.0);
        let mut close=serde_json::Value::Null;
        if w==93{
            let closed=replay(w,h,day,steps,false,true,false);
            close=serde_json::json!({"actualClosedEnd":closed.last().unwrap().0,"actualClosedVsOpenFirstDifferentIndex":closed.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0),"actualClosedOpenLedgerAllEqual":closed.iter().zip(&hydrated).all(|(a,b)|a.2==b.2)});
        }
        println!("R362B_ACTUAL_ON_REPLAY {}",serde_json::json!({"actualWidth":w,"actualNativeOpenRows":hydrated.len(),"actualLegacyEnd":previous.last().unwrap().0,"actualPreHydrationPrefix":current[3].0,"actualPreHydrationEnd":current.last().unwrap().0,"actualPreHydrationLedger":current.last().unwrap().2,"actualHydratedEnd":hydrated.last().unwrap().0,"actualHydratedLedger":hydrated.last().unwrap().2,"actualHydrationFirstDifferenceTick":changed.map(|i|(i+1)*8),"actualMealFirstDifferenceTick":meal_changed.map(|i|(i+1)*8),"actualAtFirstMealDifferenceKills":meal_changed.map(|i|[previous[i].1,current[i].1]),"actualClosed":close,"actualOldReviewedDefaultPinsNotAssertedByThisSeparateDiagnostic":true}));
    }
}
