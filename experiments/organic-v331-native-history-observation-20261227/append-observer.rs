
// Independent observation only. Existing original fixed historical tests
// and original private replay function are untouched. Capture the genuinely
// missing public-open native samples plus the prior never-output mode data.
#[cfg(all(test,feature="grass-root-organic-mineral"))]
#[test]
fn actual_paid_organic_historical_missing_modes_observe(){
    let arm=if cfg!(feature="grass-root-organic-second-reserve"){"second"}else{"root"};
    for (w,h,day,steps) in [(93,79,0,512),(300,300,30,160),(450,450,12,160)] {
        // Legacy and current non-open modes did not emit any actual samples
        // in the previous native failure, even for 93. Preserve their actual
        // historic fixture evolution without changing any of its parameters.
        let prev=replay(w,h,day,steps,true,false,false);
        let current=replay(w,h,day,steps,false,false,false);
        for (mode,rows) in [("previous",&prev),("current",&current)]{
            assert_eq!(rows.len(),(steps/8)as usize);
            println!("ACTUAL_ORGANIC_HISTORY_MODE {}",serde_json::json!({"arm":arm,"width":w,"height":h,"day":day,"steps":steps,"mode":mode,"actualRows":rows}));
        }
        if w==93 {
            let closed=replay(w,h,day,steps,false,true,false);
            assert_eq!(closed.len(),64);
            let actual_earlier_closed=if arm=="root"{"4d18057a73bbe65a9fc42be610919e0b874f8da2647791033f1d9c8b9b11d0a2"}else{"90a414b4d43a16e0bc74cb56d9194d8229275155debc15a57ecb5f80d5fdb94c"};
            // Verify the actual prior departure is reproducible, never
            // replace the original required pinned history with this digest.
            assert_eq!(closed.last().unwrap().0,actual_earlier_closed);
            println!("ACTUAL_ORGANIC_HISTORY_MODE {}",serde_json::json!({"arm":arm,"width":w,"height":h,"day":day,"steps":steps,"mode":"closed","actualRows":closed}));
        }else{
            // This original private function emits ENGINE_PARITY rows with
            // actual raw state and resource hashes whenever open=true.
            // Do not repeat the 64 actual native open checkpoints of width93.
            let hydrated=replay(w,h,day,steps,false,true,true);
            assert_eq!(hydrated.len(),20);
            println!("ACTUAL_ORGANIC_HISTORY_MODE {}",serde_json::json!({"arm":arm,"width":w,"height":h,"day":day,"steps":steps,"mode":"hydrated","actualRows":hydrated}));
        }
    }
    println!("ACTUAL_ORGANIC_HISTORY_COMPLETE arm={arm} newOpenSamples=40 otherModes=7 priorOpenSamplesNotRepeated=64");
}
