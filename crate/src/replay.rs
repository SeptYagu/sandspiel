//! Native counterpart to tests/engine-replay.cjs. Encode each field in
//! wasm32 order explicitly, without hashing padding or host-sized integers.
use super::{Species::*, Universe};
use sha2::{Digest,Sha256};

#[cfg(not(any(feature="soil-wet-upward-mineral", feature="grass-root-organic-mineral")))]
#[test]
fn native_replay() {
    // The winter 300 end pins include the cold-rest debit change at step 120.
    for (w,h,day,steps,first,legacy) in [
        (93,79,0,512,72,
         "210310db1b9cc023b6641eacfe7917d548e37e0649d5ace8373954743be0cfcd"),
        (300,300,30,160,80,
         "66b390040b855fca5729cf5f87b7fe9807d1b507c5cd8ac636e23972a4367549"),
        (450,450,12,160,48,
         "48b16a27d3e0148296f5c18ba7811a22d5ef01a2bf29822d412ee7e7054ef71a"),
    ] {
        let previous=replay(w,h,day,steps,true,false,false);
        let current=replay(w,h,day,steps,false,false,false);
        let hydrated=replay(w,h,day,steps,false,true,true);
        if w==93 {
            let closed=replay(w,h,day,steps,false,true,false);
            assert_eq!(closed.last().unwrap().0,"a18f61ccd934d35abcf448e18f7bca9bab0efaf022a109d0cb203ce3d4c491b2");
            assert_eq!(closed.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0),Some(4));
            assert!(closed.iter().zip(&hydrated).all(|(a,b)|a.2==b.2));
        }
        let changed=current.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0);
        assert_eq!(changed.map(|i|(i+1)*8),Some(if w==93 {24}else{16}));
        let (prefix,ledger)=match w {
            93=>("30c1af74637d82c1689691c105a4e4bccd11a23847654aee0f481318e1658cc9",
                "d8b0e32e12942e229aa68d206ac9f8504f075c2eb31d9e4fcc6b4c16c2628e11"),
            300=>("b139b3101371d761cbe8bdec5cc26299feba32d86debfdaa32b9cb0bef9b4d5e",
                "fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e"),
            450=>("45ee4ce9051be875be31340accfb33ac5f9ff7632dc954eb8cf97acf18413001",
                "75a2d252a08770cfc013f10a3f16b3cebe55bb895967a3e2225a03e0ecac2f1c"),
            _=>unreachable!(),
        };
        assert_eq!(current[3].0,prefix);
        assert_eq!(current.last().unwrap().2,ledger);
        let meal_hash=match w {
            93=>"1f6d689f97ff9117b2e10442d76e9da7e75944439ed41b716be960272598f2f9",
            300=>"58ac92d38aa34967ba4d58bd2fe947a6f8815bc1915f233e9d9ee481e2a4780f",
            _=>"e2017bbe1342eb22e4f0486130548603ac1c1a1535dc40e871d0d94ff4dbaf38",
        };
        assert_eq!(current.last().unwrap().0,meal_hash,"pre-hydration replay {w}");
        assert_eq!(previous.last().unwrap().0,legacy,"pre-meal replay {w}");
        let i=previous.iter().zip(&current).position(|(a,b)|a.0!=b.0).unwrap();
        assert_eq!((i+1)*8,first);
        assert!(previous[i].1>current[i].1,"expected a deferred kill on {} at {}",w,first);
    }
}


// The opt-in paid vertical mineral transport intentionally changes physical
// trajectories. Its pins below are the actual independently reproduced ON
// native/WASM states and ledgers from official R362c run 51945051042,
// artifact 17911106311, not a new expected default. The entire original
// default native_replay function above and all its prior assertions remain.
#[cfg(feature="soil-wet-upward-mineral")]
#[test]
fn native_replay() {
    for (w,h,day,steps,first,hydration,legacy,prefix,meal_hash,ledger,hydrated_end,hydrated_ledger) in [
        (93,79,0,512,72,24,
         "acb604a7ed682a2d98401958c13e56f05ad854a91605e74370c94d7c09612126",
         "a9615f1c485676b265d277df8d768c47f3092d45af2b18573b88b465b7b7c845",
         "cdf792efa5d467dab6eb057ded00be1a4761470d6bd54af8be0536f8662593f0",
         "d8b0e32e12942e229aa68d206ac9f8504f075c2eb31d9e4fcc6b4c16c2628e11",
         "0485215831b839ef8c22bd77bde859c2da16f3cd853d0d60317a47210bc7e39a",
         "c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f"),
        (300,300,30,160,80,16,
         "09b65279dcca4fc6888a50dbaacaa461d027fa76f84959784367908eac48b2fb",
         "0b2ec52ba3fd69f47a5efb76f1ed3d5819f0c273c03a8ae0c5faf1ec8bc378b0",
         "999bcdc54973fdc6f8e8cb4d05c89ea90568e3d345ce2535e1e3134b4497215a",
         "fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e",
         "faa9ee24ad858e6df58c79099865636cfaade7cc51ccf72c818428b452cff7fb",
         "fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e"),
        (450,450,12,160,48,16,
         "c1e735944eeb144f5e2cfb6249d7f8e1d0c8e17be6319030458f3b0bd2bd5f2d",
         "16ecc393e344b9259e728b45e344bf97128dfb57857dd7426bcda4817ea6eaf6",
         "9e061859fb68c7ee39dda11f348382556c40eb0fe9e645f56340855c2baeeac5",
         "75a2d252a08770cfc013f10a3f16b3cebe55bb895967a3e2225a03e0ecac2f1c",
         "e6e8239e3e03acfa5f486fba9dfe5653ecb90b5cacbd091b72b244dda0ed143c",
         "b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5"),
    ] {
        let previous=replay(w,h,day,steps,true,false,false);
        let current=replay(w,h,day,steps,false,false,false);
        let hydrated=replay(w,h,day,steps,false,true,true);
        assert_eq!(hydrated.len(),(steps/8) as usize);
        if w==93 {
            let closed=replay(w,h,day,steps,false,true,false);
            assert_eq!(closed.last().unwrap().0,"6312b8a553620d4c92df78ec27c8839bbaecbd4b536fe14393c7aa293d2a68e7");
            assert_eq!(closed.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0),Some(4));
            assert!(closed.iter().zip(&hydrated).all(|(a,b)|a.2==b.2));
        }
        let changed=current.iter().zip(&hydrated).position(|(a,b)|a.0!=b.0);
        assert_eq!(changed.map(|i|(i+1)*8),Some(hydration));
        assert_eq!(current[3].0,prefix);
        assert_eq!(current.last().unwrap().2,ledger);
        assert_eq!(current.last().unwrap().0,meal_hash,"feature ON pre-hydration replay {w}");
        assert_eq!(previous.last().unwrap().0,legacy,"feature ON pre-meal replay {w}");
        assert_eq!(hydrated.last().unwrap().0,hydrated_end,"feature ON actual hydrated physical replay {w}");
        assert_eq!(hydrated.last().unwrap().2,hydrated_ledger);
        let i=previous.iter().zip(&current).position(|(a,b)|a.0!=b.0).unwrap();
        assert_eq!((i+1)*8,first);
        assert!(previous[i].1>current[i].1,"expected a deferred kill on {w} at {first}");
        assert_eq!([previous[i].1,current[i].1],[1,0]);
    }
}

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

fn replay(w:i32,h:i32,day:u32,steps:u32,early:bool,hydrated:bool,open:bool)->Vec<(String,u32,String)> {
        let mut checkpoints=Vec::new();
        let mut u=Universe::new(w,h);
        u.habitat.early_kill=early;
        u.habitat.closed=!open;
        if !hydrated {u.habitat.retain_water=Some([false;2]);u.habitat.winter=Some([false;2]);}
        u.seed_initial_simulation(73);
        u.restore_simulation_ticks(day*9600+32);
        for x in 0..w {
            u.paint(x,h-1,1,Wall);
            for y in h-10..h-1 {u.paint(x,y,1,Soil);}
            u.paint(x,h-11,1,[Plant,Seed,Organic,Fungus,TreeSeed,Wood,Water][x as usize%7]);
            if x%9==0 {u.paint(x,h-12,1,if x%27!=0 {Mite}else{Predator});}
        }
        for c in &mut u.cells {if c.species==Soil {c.rb=5;}}
        u.paint(8,15,10,Water);
        u.paint(30,10,7,Cloud);
        u.paint(55,20,6,Sand);
        u.paint(41,6,2,Mite);
        u.paint(23,42,3,Fungus);
        u.paint(w-3,5,3,Fire);
        let mut hash=Sha256::new();
        let mut ledger=Sha256::new();
        let mut buffer=Vec::with_capacity(w as usize*h as usize*12);
        for i in 1..=steps {
            match i {
                65=>{u.push_undo();u.paint(22,12,4,Soil);}
                81=>{assert!(u.pop_undo());u.paint(42,14,5,Water);}
                97=>u.heat_brush(42,18,7,5),
                _=>{}
            }
            u.tick();
            if i%8!=0 {continue;}
            buffer.clear();
            for c in &u.cells {buffer.extend([c.species as u8,c.ra,c.rb,c.clock]);}
            for t in &u.temperatures {buffer.extend(t.to_le_bytes());}
            for b in &u.birth {buffer.extend(b.to_le_bytes());}
            for f in &u.burns {buffer.extend([f.dx,f.dy,f.pressure,f.density]);}
            for q in u.weather_checkpoint() {buffer.extend(q.to_le_bytes());}
            for r in u.simulation_random_state() {buffer.extend(r.to_le_bytes());}
            let stats=u.ecology_stats();
            for n in &stats {buffer.extend(n.to_le_bytes());}
            for n in &stats[25..=26] {ledger.update(n.to_le_bytes());}
            hash.update(&buffer);
            hash.update(u.simulation_ticks.to_string().as_bytes());
            let state=format!("{:x}",hash.clone().finalize());
            if open {
                println!("ENGINE_PARITY {w} {i} {state} {:x} {} {}",
                    ledger.clone().finalize(),stats[25],stats[26]);
            }
            checkpoints.push((state,u.test_fauna_tally[1],format!("{:x}",ledger.clone().finalize())));
        }
        checkpoints
}
