
#[test]
#[ignore]
fn cold_release_replay_receipt() {
    for (w,h,day,steps) in [(93,79,0,512),(300,300,30,160),(450,450,12,160)] {
        for (mode,early,hydrated,open) in [
            ("pre-meal",true,false,false),("pre-hydration",false,false,false),
            ("open",false,true,true),("closed",false,true,false),
        ] {
            if mode=="closed" && w!=93 {continue;}
            println!("COLD_REPLAY_MODE {w} {mode}");
            for (k,(state,kills,ledger)) in replay(w,h,day,steps,early,hydrated,open).iter().enumerate() {
                println!("COLD_REPLAY_POINT {w} {mode} {} {state} {kills} {ledger}",8*(k+1));
            }
        }
    }
}
