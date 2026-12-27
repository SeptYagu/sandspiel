// Explicit standalone Organic options have measured physical histories that
// intentionally differ from the original default. These independent #125
// pins retain every original invariant and additionally pin hydrated ends.
// The original default and Soil-specific test bodies remain unchanged. A
// combined Soil+Organic option is NOT qualified by these standalone pins;
// the existing Soil fixed test remains active for that configuration.
#[cfg(all(feature="grass-root-organic-mineral", not(feature="soil-wet-upward-mineral")))]
#[test]
fn native_replay_organic_root() {
    let pins:serde_json::Value=serde_json::from_str(include_str!("../../tests/organic-root-replay-pins.json")).unwrap();
    assert_eq!(pins["schema"],1);
    assert_eq!(pins["sourceCandidateTree"],"4b880c6688b60e2bc7978a9e19c02879269ebaaa");
    let arm=if cfg!(feature="grass-root-organic-second-reserve") {"second"} else {"root"};
    let chosen=&pins["arms"][arm];
    let cases=chosen["cases"].as_array().unwrap();
    assert_eq!(cases.len(),3);
    for ((w,h,day,steps,first,hydration),p) in [(93,79,0u32,512u32,72usize,24usize),(300,300,30,160,80,16),(450,450,12,160,48,16)].iter().copied().zip(cases) {
        assert_eq!([p["width"].as_u64().unwrap(),p["height"].as_u64().unwrap(),p["day"].as_u64().unwrap(),p["steps"].as_u64().unwrap()],[w as u64,h as u64,day as u64,steps as u64]);
        assert_eq!(p["firstMealDifference"].as_u64().unwrap(),first as u64);
        assert_eq!(p["firstHydrationDifference"].as_u64().unwrap(),hydration as u64);
        let previous=replay(w,h,day,steps,true,false,false);
        let current=replay(w,h,day,steps,false,false,false);
        let hydrated=replay(w,h,day,steps,false,true,true);
        assert_eq!([previous.len(),current.len(),hydrated.len()],[(steps/8)as usize;3]);
        if w==93 {
            let closed=replay(w,h,day,steps,false,true,false);
            assert_eq!(closed.len(),hydrated.len());
            assert_eq!(closed.last().unwrap().0.as_str(),chosen["closed93End"].as_str().unwrap());
            assert_eq!(closed.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0),Some(4));
            assert!(closed.iter().zip(&hydrated).all(|(a,b)|a.2==b.2));
        }
        let changed=current.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0);
        assert_eq!(changed.map(|i|(i+1)*8),Some(hydration));
        assert_eq!(current[3].0.as_str(),p["currentPrefix"].as_str().unwrap());
        assert_eq!(previous[3].0.as_str(),p["currentPrefix"].as_str().unwrap());
        assert_eq!(current.last().unwrap().2.as_str(),p["currentLedger"].as_str().unwrap());
        assert_eq!(previous.last().unwrap().2.as_str(),p["currentLedger"].as_str().unwrap());
        assert_eq!(current.last().unwrap().0.as_str(),p["currentEnd"].as_str().unwrap());
        assert_eq!(previous.last().unwrap().0.as_str(),p["previousEnd"].as_str().unwrap());
        assert_eq!(hydrated[3].0.as_str(),p["openPrefix"].as_str().unwrap());
        assert_eq!(hydrated.last().unwrap().0.as_str(),p["openEnd"].as_str().unwrap());
        assert_eq!(hydrated.last().unwrap().2.as_str(),p["openLedger"].as_str().unwrap());
        let i=previous.iter().zip(&current).position(|(a,b)|a.0!=b.0).unwrap();
        assert_eq!((i+1)*8,first);
        assert!(previous[i].1>current[i].1,"expected a deferred kill on {w} at {first}");
        assert_eq!([previous[i].1,current[i].1],[1,0]);
    }
    println!("ORGANIC_OPTION_HISTORY {arm} actual measured contract passed");
}

