extern crate sha2;
mod uzpilot_checkpoint;
mod uzpilot_governor;
mod uzpilot_rate;

// Built ONLY on the pilot branch. CI appends this main to an exact copy of
// v263 lib.rs, next to the unchanged engine modules. No fixture/test-only
// engine code, alternate ecological rules or JS/GPU wind solver are enabled.
mod pilot {
    use super::{botany, soil, Cell, Species, Universe};
    use std::{env, fs, process, thread,path::PathBuf};
    use super::uzpilot_checkpoint::{State,MAX_TICK,map_name,map_seed};
    use super::uzpilot_governor::{self,Gate,Limits};
    use super::uzpilot_rate;

    use std::os::unix::io::AsRawFd;
    use std::sync::atomic::{AtomicBool,Ordering};
    use std::time::{Duration,Instant};

    const SEED:u32=0x02630001;
    const ENGINE:&str=env!("SAND_OBSERVER_SOURCE");
    const ENGINE_ID:&str=env!("SAND_OBSERVER_COMPAT");
    fn period(tps:u32)->Duration{Duration::from_nanos(1_000_000_000u64.div_ceil(tps as u64))}
    static HOLD:AtomicBool=AtomicBool::new(false);
    static STOP:AtomicBool=AtomicBool::new(false);
    extern "C" { fn signal(sig:i32, handler:extern "C" fn(i32))->usize; fn flock(fd:i32,op:i32)->i32; }
    extern "C" fn stop(_:i32){STOP.store(true,Ordering::Relaxed);}
    extern "C" fn pause_steps(_:i32){HOLD.store(true,Ordering::Relaxed);}
    extern "C" fn resume_steps(_:i32){HOLD.store(false,Ordering::Relaxed);}
    fn sample_memory()->Option<Limits>{
        let (rss,mem)=memory()?;let (temp,psi,psi_total_us)=uzpilot_governor::optional_status();
        Some(Limits{rss,mem,temp,psi,psi_total_us})
    }
    fn emit_hold(event:&str,cause:&str,u:&Universe,start:Instant,paused_for:Duration){
        emit_hold_measurement(event,cause,u,start,paused_for,sample_memory());
    }
    fn emit_hold_measurement(event:&str,cause:&str,u:&Universe,start:Instant,paused_for:Duration,m:Option<Limits>){
        let temp=m.and_then(|x|x.temp).map_or("null".to_owned(),|n|n.to_string());
        let psi=m.and_then(|x|x.psi).map_or("null".to_owned(),|n|n.to_string());
        println!("{{\"event\":\"{event}\",\"reason\":\"{cause}\",\"tick\":{},\"elapsed_ms\":{},\"paused_ms\":{},\"available_kib\":{},\"rss_kib\":{},\"temp_milli_c\":{temp},\"memory_psi_full_avg10\":{psi}}}",u.simulation_ticks(),start.elapsed().as_millis(),paused_for.as_millis(),m.map_or(0,|x|x.mem),m.map_or(0,|x|x.rss));
    }
    fn bounded(s:Option<String>,lo:u32,hi:u32)->u32{
        s.and_then(|s|s.parse::<u32>().ok()).filter(|&n|n>=lo&&n<=hi).unwrap_or_else(||process::exit(64))
    }
    fn field(path:&str,name:&str)->Option<u64>{
        let f=fs::read_to_string(path).ok()?;
        f.lines().find(|s|s.starts_with(name))?.split_whitespace().nth(1)?.parse().ok()
    }
    fn memory()->Option<(u64,u64)>{
        Some((field("/proc/self/status","VmRSS:")?,field("/proc/meminfo","MemAvailable:")?))
    }
    fn make_world(preset:u8)->Universe {
        let mut u=Universe::new(300,300);
        u.seed_initial_simulation(map_seed(SEED,preset));
        // Damp soil under a shallow pond and a mixed meadow. Deterministic
        // laboratory map, not a browser save or browser map-generator replay.
        let mut place=|x:usize,y:usize,s:Species,ra:u8,rb:u8|{
            u.cells[x*300+y]=Cell{species:s,ra,rb,clock:0};
        };
        for x in 0..300 {
            for y in 298..300 {place(x,y,Species::Wall,0,0);}
            let top=if x<65 {264} else if preset==1&&x>=190 {251-(x-190)/11} else {251};
            let stored_water=if preset==1&&x>=190 {if x<240{3}else{1}}else{soil::CAPACITY};
            for y in top..298 {place(x,y,Species::Soil,soil::INITIAL_FERTILITY,stored_water);}
            if x<65 {for y in 251..264 {place(x,y,Species::Water,110,0);}}
            else if x<226 {
                for y in (if x%3==0{top-5}else{top-1})..top {
                    place(x,y,Species::Plant,60,botany::pack(3,3));
                }
                if x%12==0 {place(x,top-6,Species::Mite,70,botany::pack(2,2));}
                if x%61==0 {place(x,top-7,Species::Predator,80,botany::pack(2,2));}
                if x%13==0 {place(x,top-8,Species::Seed,30,botany::pack(2,2));}
            } else {
                if preset==0||x%3!=0 {place(x,top-1,Species::Organic,botany::pack(2,7),0);}
                if x%11==0 {place(x,top-2,Species::Wood,110,0);}
                if x%11==1 {place(x,top-2,Species::Fungus,55,botany::pack(2,2));}
                if x%17==0 {place(x,top-3,Species::TreeSeed,30,botany::pack(2,2));}
            }
        }
        u.initialize_temperatures();
        u.confirm_calm_wind();
        u
    }
    fn emit(kind:&str,u:&Universe,start:Instant,min_interval:Option<Duration>,longest_tick:Duration){
        let s=u.ecology_stats(); let (rss,available)=memory().unwrap_or((0,0));
        let t=u.simulation_ticks();
        let d=super::climate::calendar_day(t);
        // Cell-content fingerprint and RNG position are diagnostic only, not a save.
        let mut hash=0xcbf29ce484222325u64;
        for c in &u.cells {for n in &[c.species as u8,c.ra,c.rb,c.clock] {hash^=*n as u64;hash=hash.wrapping_mul(0x100000001b3);}}
        let rng=u.simulation_random_state();
        println!("{{\"event\":\"{}\",\"tick\":{},\"day\":{},\"elapsed_ms\":{},\"min_interval_us\":{},\"max_tick_us\":{},\"rss_kib\":{},\"available_kib\":{},\"plants\":{},\"seeds\":{},\"mites\":{},\"predators\":{},\"fungi\":{},\"trees_seed\":{},\"water_units\":{},\"mineral_units\":{},\"cells_fnv\":\"{:016x}\",\"rng\":{:?}}}",
            kind,t,d,start.elapsed().as_millis(),min_interval.map_or(0,|d|d.as_micros()),longest_tick.as_micros(),
            rss,available,s[11],s[19],s[15],s[24],s[18],s[27],s[25],s[26],hash,rng);
    }
    pub fn run()->i32{
        let mut args=env::args().skip(1);let mut seconds=600;let mut ticks=None;let mut rss_cap=24576;let mut tps=5;let mut inspect=false;let mut preset=None;
        let (mut path,mut resume)=(None,None);
        let mut rate_path=None;
        while let Some(a)=args.next(){match &*a{
            "--seconds"=>seconds=bounded(args.next(),1,86400),
            "--ticks"=>ticks=Some(bounded(args.next(),1,2592000)),
            "--tps"=>tps=bounded(args.next(),uzpilot_rate::MIN,uzpilot_rate::MAX),
            "--rate-file" if rate_path.is_none()=>match args.next().map(PathBuf::from){
                Some(path) if uzpilot_rate::canonical(&path)=>rate_path=Some(path),_=>return 64,
            },
            "--check-state" if !inspect=>inspect=true,
            "--preset" if preset.is_none()=>match args.next().as_deref(){Some("riverbend-meadow")=>preset=Some(1),_=>return 64},
            "--rss-kib"=>rss_cap=bounded(args.next(),1,24576), // stricter only
            "--state-dir" if path.is_none()=>match args.next(){Some(dir)=>path=Some(PathBuf::from(dir)),None=>return 64},
            "--new" if resume.is_none()=>resume=Some(false),
            "--resume" if resume.is_none()=>resume=Some(true),
            _=>return 64,
        }}
        if inspect&&(path.is_none()||resume.is_some()||rate_path.is_some()){return 64;}
        if preset.is_some()&&resume!=Some(false){return 64;}
        if inspect{resume=Some(true);}
        let persistent=path.is_some();
        if persistent!=resume.is_some(){return 64;}
        let maximum=rate_path.as_ref().map_or(tps,|_|uzpilot_rate::MAX)*if persistent{86400}else{600};
        let ticks=ticks.unwrap_or(maximum);
        if ticks>maximum||(!persistent&&seconds>600){return 64;}
        let lock=match fs::File::open("/proc/self/exe"){Ok(f)=>f,Err(_)=>return 69};
        // LOCK_EX|LOCK_NB on this exact executable inode plus the state dir.
        if unsafe{flock(lock.as_raw_fd(),2|4)}!=0{return 73;}
        if unsafe{signal(2,stop)}==usize::MAX || unsafe{signal(15,stop)}==usize::MAX || unsafe{signal(10,pause_steps)}==usize::MAX || unsafe{signal(12,resume_steps)}==usize::MAX{return 69;}
        let mut gate=Gate::default();
        if let Err(c)=gate.inspect(sample_memory(),rss_cap as u64,false,false){eprintln!("preflight_memory_guard: {c}");return 75;}
        let start=Instant::now();let end=start+Duration::from_secs(seconds as u64);
        let (mut state,mut world,map)=match path{
            None=>(None,make_world(0),0),
            Some(p)=>match State::open(p,resume.unwrap(),ENGINE_ID,SEED,preset.unwrap_or(0)){
                Ok((s,u))=>{let map=s.map;(Some(s),u.unwrap_or_else(||make_world(map)),map)},
                Err(e)=>{eprintln!("checkpoint_open: {e}");return 78;},
            },
        };
        let initial_tick=world.simulation_ticks();
        if inspect{println!("{{\"event\":\"state_verified\",\"tick\":{initial_tick},\"engine\":\"{ENGINE}\",\"compat\":\"{ENGINE_ID}\",\"map\":\"{}\",\"seed\":{}}}",map_name(map),map_seed(SEED,map));return 0;}
        let end_tick=initial_tick.saturating_add(ticks).min(MAX_TICK);
        if end_tick<=initial_tick{return 78;}
        let mut rate_problem=None;
        if let Some(path)=&rate_path{
            match uzpilot_rate::read(path){Ok(n)=>tps=n,Err(c)=>rate_problem=Some(c)}
        }
        let mut spacing=period(tps);
        println!("{{\"event\":\"start\",\"engine\":\"{}\",\"build\":\"{}\",\"map\":\"{}\",\"worlds\":1,\"size\":300,\"seed\":{},\"max_tps\":{},\"compat\":\"{}\",\"seconds\":{},\"max_ticks\":{},\"initial_tick\":{},\"persistent\":{},\"gpu_wind\":false}}",ENGINE,env!("GITHUB_SHA"),map_name(map),map_seed(SEED,map),tps,ENGINE_ID,seconds,ticks,initial_tick,persistent);
        let mut last=None;let mut minimum=None;let mut longest=Duration::ZERO;
        let mut epoch_minimum:Option<Duration>=None;
        if rate_path.is_some(){
            println!("{{\"event\":\"rate_control\",\"tps\":{tps},\"tick\":{initial_tick},\"pid\":{},\"poll_ms\":1000}}",process::id());
            if let Some(reason)=rate_problem{
                println!("{{\"event\":\"rate_file_issue\",\"reason\":\"{reason}\",\"tps\":{tps},\"tick\":{initial_tick}}}");
            }
        }
        emit("initial",&world,start,minimum,longest);
        let mut paused_since=gate.reason().map(|c|{emit_hold("paused",c,&world,start,Duration::ZERO);Instant::now()});
        let mut hold_seen=false;
        let mut due=Instant::now()+spacing;let mut census=start+Duration::from_secs(60);let mut guard_at=start;
        let mut rate_at=Instant::now()+Duration::from_secs(1);
        // Four durable updates per full day; a separate final write only if there
        // are unsaved ticks. No writes on an exhausted-memory or I/O-error exit.
        const SAVE_INTERVAL:Duration=Duration::from_secs(6*3600);
        let mut save_at=start+SAVE_INTERVAL;
        let mut saved_tick=if resume==Some(true){Some(initial_tick)}else{None};
        let mut day=super::climate::calendar_day(initial_tick);
        let (reason,code)=loop{
            let now=Instant::now();
            if STOP.load(Ordering::Relaxed){break ("signal",130);}
            if now>=end{break ("deadline",0);}
            if world.simulation_ticks()>=end_tick{break ("tick_limit",0);}
            let hold=HOLD.load(Ordering::Relaxed);
            if hold!=hold_seen||now>=guard_at{
                let previous=gate.reason();hold_seen=hold;
                if let Err(c)=gate.inspect(sample_memory(),rss_cap as u64,hold,now>=guard_at){
                    emit_hold("hard_stop",c,&world,start,paused_since.map_or(Duration::ZERO,|s|now.duration_since(s)));
                    break ("memory_guard",75);
                }
                if let Some(w)=gate.confirmed_windows {
                    println!("{{\"event\":\"memory_stall_confirmed\",\"tick\":{},\"windows_stall_elapsed_us\":[[{},{}],[{},{}],[{},{}]]}}",world.simulation_ticks(),w[0].0,w[0].1,w[1].0,w[1].1,w[2].0,w[2].1);
                }
                match (previous,gate.reason()){
                    (None,Some(c))=>{paused_since=Some(now);emit_hold("paused",c,&world,start,Duration::ZERO);}
                    (Some(c),None)=>{
                        let paused=paused_since.take().map_or(Duration::ZERO,|s|now.duration_since(s));
                        emit_hold("resumed",c,&world,start,paused);
                        due=if rate_path.is_some(){Instant::now()+spacing}else{now+spacing};
                    },
                    (Some(before),Some(after)) if before!=after=>
                        emit_hold("paused_reason_changed",after,&world,start,paused_since.map_or(Duration::ZERO,|s|now.duration_since(s))),
                    _=>{}
                }
                guard_at=now+Duration::from_secs(if gate.reason().is_some(){10}else{2});
            }
            if let Some(path)=rate_path.as_ref().filter(|_|now>=rate_at){
                let observed=uzpilot_rate::read(path);
                let applied=Instant::now();
                if applied>=end{break ("deadline",0);}
                rate_at=applied+Duration::from_secs(1);
                match observed {
                    Ok(next)=>{
                        rate_problem=None;
                        if next!=tps{
                            let prior=tps;
                            tps=next;spacing=period(tps);due=applied+spacing;
                            println!("{{\"event\":\"rate_changed\",\"pid\":{},\"from\":{prior},\"tps\":{tps},\"tick\":{},\"elapsed_ms\":{},\"prior_min_interval_us\":{},\"paused\":{}}}",process::id(),world.simulation_ticks(),start.elapsed().as_millis(),epoch_minimum.take().map_or(0,|d|d.as_micros()),gate.reason().is_some());
                        }
                    },
                    Err(reason) if rate_problem!=Some(reason)=>{
                        rate_problem=Some(reason);
                        println!("{{\"event\":\"rate_file_issue\",\"reason\":\"{reason}\",\"tps\":{tps},\"tick\":{}}}",world.simulation_ticks());
                    },
                    _=>{}
                }
                continue;
            }
            if let Some(c)=gate.reason(){
                if now>=census{
                    emit_hold("paused_sample",c,&world,start,paused_since.map_or(Duration::ZERO,|s|now.duration_since(s)));
                    census=now+Duration::from_secs(60);
                }
                thread::sleep((end-now).min(Duration::from_millis(100)));continue;
            }
            if now<due{thread::sleep((due.min(end)-now).min(Duration::from_millis(100)));continue;}
            // Refer to the *actual* start; never repay ticks missed under load.
            let step=Instant::now();
            if step>=end{break ("deadline",0);}
            if let Some(prev)=last{
                let dt=step.duration_since(prev);minimum=Some(minimum.map_or(dt,|m:Duration|m.min(dt)));
                if rate_path.is_some(){epoch_minimum=Some(epoch_minimum.map_or(dt,|m|m.min(dt)));}
            }
            last=Some(step);due=step+spacing;world.tick();longest=longest.max(step.elapsed());
            let current_day=super::climate::calendar_day(world.simulation_ticks());
            if current_day!=day{
                // Label this as a new-day census, not a full survival-day estimate.
                let births=world.animal_birth_observation();
                let deaths=world.animal_death_observation();
                if births.len()>=7&&deaths.len()>=23{
                    println!("{{\"event\":\"completed_day\",\"day\":{},\"initial_partial\":{},\"tick\":{},\"births\":[{},{}],\"deaths\":{:?}}}",
                        day,day==0||births[0].max(deaths[0]) as u64>day*super::climate::DAY_TICKS as u64-super::climate::DAY_TICKS as u64/2,
                        world.simulation_ticks(),births[births.len()-5],births[births.len()-4],&deaths[deaths.len()-21..deaths.len()-11]);
                }
                day=current_day;
            }
            if Instant::now()>=census{emit("sample",&world,start,minimum,longest);census=Instant::now()+Duration::from_secs(60);}
            if let Some(ref mut state)=state{
                if Instant::now()>=save_at{
                    if gate.checkpoint_blocked(){continue;}
                    if let Err(e)=state.persist(&world,ENGINE_ID,SEED){eprintln!("checkpoint_store: {e}");break ("checkpoint_error",74);}
                    let t=world.simulation_ticks();saved_tick=Some(t);
                    println!("{{\"event\":\"checkpoint\",\"tick\":{t}}}");
                    save_at=Instant::now()+SAVE_INTERVAL;
                }
            }
        };
        if rate_path.is_some(){
            println!("{{\"event\":\"rate_final\",\"tps\":{tps},\"pid\":{},\"tick\":{},\"elapsed_ms\":{},\"min_interval_us\":{}}}",process::id(),world.simulation_ticks(),start.elapsed().as_millis(),epoch_minimum.map_or(0,|d|d.as_micros()));
        }
        if let Some(ref mut state)=state{
            if matches!(code,0|130)&&saved_tick!=Some(world.simulation_ticks()){
                let snapshot=sample_memory();
                if let Some(cause)=uzpilot_governor::final_write_refusal(snapshot,rss_cap as u64){
                    emit_hold_measurement("checkpoint_skipped_pressure",cause,&world,start,Duration::ZERO,snapshot);
                    emit(reason,&world,start,minimum,longest);return code;
                }
                if let Err(e)=state.persist(&world,ENGINE_ID,SEED){
                    eprintln!("checkpoint_store: {e}");emit("checkpoint_error",&world,start,minimum,longest);return 74;
                }
                println!("{{\"event\":\"checkpoint\",\"tick\":{}}}",world.simulation_ticks());
            }
        }
        emit(reason,&world,start,minimum,longest);code
    }
}
fn main(){std::process::exit(pilot::run());}
