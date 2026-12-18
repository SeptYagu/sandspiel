//! Safety policy for this isolated trial, independent of the game's clocks.
use std::{fs,time::{Duration,Instant}};
#[derive(Clone,Copy)]
pub struct Limits{
    pub rss:u64,
    pub mem:u64,
    pub temp:Option<i64>,
    pub psi:Option<f64>,
    pub psi_total_us:Option<u64>,
}
pub(super) fn pressure(text: &str) -> (Option<f64>, Option<u64>) {
    let Some(line)=text.lines().find(|l|l.starts_with("full ")) else{return (None,None)};
    let mut fields=line.split_ascii_whitespace();
    let avg=fields.clone().find_map(|s|s.strip_prefix("avg10=")).and_then(|s|s.parse().ok()).filter(|x|(0.0..=100.0).contains(x));
    let total=fields.find_map(|s|s.strip_prefix("total=")).and_then(|s|s.parse().ok());
    (avg,total)
}
pub fn optional_status()->(Option<i64>,Option<f64>,Option<u64>){
    let temp=fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok()
        .and_then(|s|s.trim().parse::<i64>().ok()).filter(|t|(-40_000..=150_000).contains(t));
    let (avg,total)=fs::read_to_string("/proc/pressure/memory").ok().map_or((None,None),|s|pressure(&s));
    (temp,avg,total)
}
const WINDOW:Duration=Duration::from_secs(6);
const MAX_WINDOW:Duration=Duration::from_secs(12);
#[derive(Default)]
struct StallWindows {
    anchor:Option<(Instant,u64)>, last:Option<u64>, high:u8, recent:[(u64,u64);3],
}
impl StallWindows {
    // Only regular running polls enter here. Adjacent windows share an endpoint
    // but never any stall time; three windows reject even a boundary-straddling spike.
    fn observe(&mut self,now:Instant,total:u64)->bool{
        let previous=self.last.replace(total);
        let (at,count)=*self.anchor.get_or_insert((now,total));
        let span=now.checked_duration_since(at);
        if previous.is_some_and(|last|total<last) || span.is_none_or(|d|d>MAX_WINDOW){
            *self=Self::default();return true; // cannot confirm continuity
        }
        let span=span.unwrap();
        if span<WINDOW{return false;}
        self.anchor=Some((now,total));
        self.recent.rotate_left(1);self.recent[2]=(total-count,span.as_micros() as u64);
        // 0.25% exactly = 1/400. Normalize by the elapsed monotonic time, not by 6 s.
        self.high=if u128::from(total-count)*400_000 >= span.as_nanos(){
            self.high.saturating_add(1)
        }else{0};
        self.high>=3
    }
}
#[derive(Default)]
pub struct Gate {
    state:Option<&'static str>, streak:u8, windows:StallWindows, defer_write:bool,
    pub confirmed_windows:Option<[(u64,u64);3]>,
}
impl Gate {
    pub fn reason(&self)->Option<&'static str>{self.state}
    pub fn checkpoint_blocked(&self)->bool{self.state.is_some() || self.defer_write}
    pub fn inspect(&mut self,m:Option<Limits>,cap:u64,external:bool,regular:bool)->Result<(),&'static str>{
        self.inspect_at(m,cap,external,regular,Instant::now())
    }
    pub(super) fn inspect_at(&mut self,m:Option<Limits>,cap:u64,external:bool,regular:bool,now:Instant)->Result<(),&'static str>{
        let m=m.ok_or("memory_unreadable")?;
        if m.rss==0||m.rss>cap||m.mem<48*1024{return Err("hard_memory");}
        if m.temp.is_some_and(|t|t>=80_000){return Err("hard_temperature");}
        self.confirmed_windows=None;
        let missing=m.psi.is_none() || m.psi_total_us.is_none();
        let instant_high=m.psi.is_some_and(|x|x>=0.25);
        // One-shot checkpoint writes still decline the original instantaneous
        // pressure signal. Do not debounce final writes using a fresh gate.
        self.defer_write=missing || instant_high;
        let other=if external{Some("operator_or_site_hold")}
            else if m.mem<72*1024{Some("available_memory")}
            else if m.rss>20*1024{Some("observer_rss")}
            else if m.temp.is_some_and(|t|t>=65_000){Some("temperature")}
            else{None};
        let stall=if missing{true}
            else if self.state.is_some(){instant_high}
            else if regular && other.is_none(){self.windows.observe(now,m.psi_total_us.unwrap())}
            else{false};
        self.defer_write |= self.windows.high>0;
        if let Some(reason)=other.or(if stall{Some("memory_stall")}else{None}){
            if self.windows.high>=3 {self.confirmed_windows=Some(self.windows.recent);}
            self.state=Some(reason);self.streak=0;self.windows=StallWindows::default();
        }else if let Some(old)=self.state{
            let ready=m.mem>=80*1024&&m.rss<=18*1024&&
                m.temp.map_or(old!="temperature",|t|t<=58_000)&&
                m.psi.is_some_and(|x|x<=0.05);
            if ready{self.streak=self.streak.saturating_add(1);if self.streak>=3{self.state=None;self.streak=0;}}
            else{self.streak=0;}
        }
        Ok(())
    }
}

// A one-shot checkpoint requires clear instantaneous resource readings.
// Return the actual blocked condition from the original snapshot.
pub fn final_write_refusal(m:Option<Limits>,cap:u64)->Option<&'static str>{
    let mut fresh=Gate::default();
    match fresh.inspect(m,cap,false,false) {
        Err(reason)=>Some(reason),
        Ok(())=>match m {
            Some(_) if fresh.reason().is_some() && fresh.reason()!=Some("memory_stall")=>fresh.reason(),
            Some(x) if x.psi_total_us.is_none()||x.psi.is_none()=>Some("memory_psi_unreadable"),
            Some(x) if fresh.checkpoint_blocked() && x.psi.is_some_and(|n|n>=0.25)=>Some("instantaneous_memory_psi"),
            _ if fresh.checkpoint_blocked()=>Some("unsafe_to_save"),
            _=>None,
        },
    }
}
