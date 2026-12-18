#[path = "uzpilot_governor.rs"]
mod policy;
use policy::{Gate, Limits};
use std::time::{Duration,Instant};

const CAP:u64=24*1024;
fn sample(avg:f64,total:u64)->Limits{Limits{rss:3024,mem:106696,temp:Some(36000),psi:Some(avg),psi_total_us:Some(total)}}
fn read(g:&mut Gate,t:Instant,ms:u64,m:Limits,regular:bool)->Option<&'static str>{
    g.inspect_at(Some(m),CAP,false,regular,t+Duration::from_millis(ms)).unwrap();g.reason()
}
#[test] fn spike_across_boundary_and_overlapping_avg10_are_not_sustained(){
    let t=Instant::now();let mut g=Gate::default();
    for (s,total) in [(0,0),(2,0),(4,0),(6,100_000),(8,200_000),(10,200_000),(12,200_000),(14,200_000),(16,200_000),(18,200_000),(24,200_000)]{
        assert_eq!(read(&mut g,t,s*1000,sample(0.54,total),true),None);
    }
    assert!(g.checkpoint_blocked(),"single-sample cutoff still protects writes");
}
#[test] fn three_raw_disjoint_intervals_at_exact_boundary_and_recovery(){
    let t=Instant::now();let mut g=Gate::default();
    for s in (0..=18).step_by(2) {
        let got=read(&mut g,t,s*1000,sample(0.30,s*2500),true);
        assert_eq!(got,if s<18{None}else{Some("memory_stall")});
    }
    assert_eq!(g.confirmed_windows,Some([(15000,6000000);3]));
    for (s,avg,held) in [(28,0.05,true),(38,0.051,true),(48,0.05,true),(58,0.05,true),(68,0.05,false)]{
        assert_eq!(read(&mut g,t,s*1000,sample(avg,45000),true).is_some(),held);
    }
}
#[test] fn interrupted_or_just_under_threshold_does_not_hold(){
    let t=Instant::now();let mut g=Gate::default();let mut total=0;
    for (i,inc) in [0,15000,14999,15001,15001,14999].into_iter().enumerate(){
        total+=inc;assert_eq!(read(&mut g,t,i as u64*6000,sample(0.71,total),true),None);
    }
    // Six seconds and one millisecond is not six seconds: precisely 15000 us is below 0.25%.
    let mut g=Gate::default();for i in 0..5 {assert_eq!(read(&mut g,t,6001*i,sample(0.72,15000*i),true),None);}
}
#[test] fn signal_start_stop_reads_do_not_vote(){
    let mut g=Gate::default();let t=Instant::now();
    for i in 0..=100 {assert_eq!(read(&mut g,t,i*60,sample(0.54,i*600),false),None);}
    assert_eq!(read(&mut g,t,6000,sample(0.54,60000),true),None);
    for i in 1..=2 {assert_eq!(read(&mut g,t,6000+i*6000,sample(0.54,60000+i*20000),true),None);}
    assert_eq!(read(&mut g,t,24000,sample(0.54,120000),true),Some("memory_stall"));
    let mut fresh=Gate::default();assert_eq!(read(&mut fresh,t,0,sample(0.25,0),false),None);assert!(fresh.checkpoint_blocked());
    assert_eq!(read(&mut fresh,t,1,sample(0.249,10),false),None);assert!(!fresh.checkpoint_blocked());
}
#[test] fn missing_counter_clock_gap_and_reset_fail_closed(){
    let mut g=Gate::default();let t=Instant::now();let m=sample(0.0,1000);
    assert_eq!(read(&mut g,t,0,m,true),None);let mut missing=m;missing.psi_total_us=None;
    assert_eq!(read(&mut g,t,2000,missing,true),Some("memory_stall"));
    for i in 1..6{assert_eq!(read(&mut g,t,i*10000,missing,true),Some("memory_stall"));}
    for (dt,next) in [(2000,999),(12001,1000)] {let mut g=Gate::default();
        assert_eq!(read(&mut g,t,0,m,true),None);assert_eq!(read(&mut g,t,dt,sample(0.0,next),true),Some("memory_stall"));}
    let mut missing_avg=m;missing_avg.psi=None;assert_eq!(read(&mut Gate::default(),t,0,missing_avg,false),Some("memory_stall"));
}
#[test] fn absolute_guards_and_operator_hold_are_not_debounced(){
    let base=sample(0.0,0);let t=Instant::now();
    for (m,reason) in [(Limits{mem:72*1024-1,..base},"available_memory"),(Limits{rss:20*1024+1,..base},"observer_rss"),(Limits{temp:Some(65000),..base},"temperature")]{
        assert_eq!(read(&mut Gate::default(),t,0,m,false),Some(reason));
    }
    assert_eq!(read(&mut Gate::default(),t,0,Limits{rss:20*1024,mem:72*1024,temp:Some(64999),..base},true),None);
    let mut g=Gate::default();g.inspect_at(Some(base),CAP,true,false,t).unwrap();assert_eq!(g.reason(),Some("operator_or_site_hold"));
    for (m,reason) in [(Some(Limits{mem:48*1024-1,..base}),"hard_memory"),(Some(Limits{rss:CAP+1,..base}),"hard_memory"),(Some(Limits{rss:0,..base}),"hard_memory"),(Some(Limits{temp:Some(80000),..base}),"hard_temperature"),(None,"memory_unreadable")]{
        assert_eq!(Gate::default().inspect_at(m,CAP,false,false,t),Err(reason));
    }
}
#[test] fn full_and_some_are_distinct_total_and_average_fields(){
    assert_eq!(policy::pressure("some avg10=20.0 total=90000\nfull avg10=0.54 avg60=0.01 total=1234"),(Some(0.54),Some(1234)));
    assert_eq!(policy::pressure("some avg10=20.0 total=90000"),(None,None));
    assert_eq!(policy::pressure("full avg10=nan total=999"),(None,Some(999)));
}

#[test] fn final_write_tags_original_snapshot_and_never_confuses_hard_or_missing_with_psi(){
    let deny=policy::final_write_refusal;
    let m=sample(0.25,20000);
    assert_eq!(deny(Some(m),CAP),Some("instantaneous_memory_psi"));
    assert_eq!(deny(Some(sample(0.249,20000)),CAP),None);
    assert_eq!(deny(None,CAP),Some("memory_unreadable"));
    assert_eq!(deny(Some(Limits{mem:1,..m}),CAP),Some("hard_memory"));
    assert_eq!(deny(Some(Limits{rss:CAP+1,..m}),CAP),Some("hard_memory"));
    assert_eq!(deny(Some(Limits{temp:Some(80000),..m}),CAP),Some("hard_temperature"));
    assert_eq!(deny(Some(Limits{temp:Some(65000),..m}),CAP),Some("temperature"));
    assert_eq!(deny(Some(Limits{mem:60*1024,..m}),CAP),Some("available_memory"));
    assert_eq!(deny(Some(Limits{psi_total_us:None,..m}),CAP),Some("memory_psi_unreadable"));
}
