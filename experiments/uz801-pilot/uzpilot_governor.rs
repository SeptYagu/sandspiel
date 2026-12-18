//! Safety policy for this isolated trial, independent of the game's clocks.
use std::fs;
#[derive(Clone,Copy)]
pub struct Limits{
    pub rss:u64,
    pub mem:u64,
    pub temp:Option<i64>,
    pub psi:Option<f64>,
}
pub fn optional_status()->(Option<i64>,Option<f64>){
    // Missing kernel PSI/thermal interfaces do not get reported as zero.
    let temp=fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok()
        .and_then(|s|s.trim().parse::<i64>().ok()).filter(|t|(-40_000..=150_000).contains(t));
    let psi=fs::read_to_string("/proc/pressure/memory").ok().and_then(|s|{
        s.lines().find(|l|l.starts_with("full "))?.split_whitespace()
            .find_map(|x|x.strip_prefix("avg10="))?.parse::<f64>().ok()
    }).filter(|x|(0.0..=100.0).contains(x));
    (temp,psi)
}
#[derive(Default)]
pub struct Gate{
    state:Option<&'static str>,
    streak:u8,
}
impl Gate{
    pub fn reason(&self)->Option<&'static str>{self.state}
    pub fn inspect(&mut self,m:Option<Limits>,cap:u64,external:bool)->Result<(),&'static str>{
        let m=m.ok_or("memory_unreadable")?;
        if m.rss==0||m.rss>cap||m.mem<48*1024{return Err("hard_memory");}
        if m.temp.is_some_and(|t|t>=80_000){return Err("hard_temperature");}
        let soft=if external{Some("operator_or_site_hold")}
            else if m.mem<72*1024{Some("available_memory")}
            else if m.rss>20*1024{Some("observer_rss")}
            else if m.temp.is_some_and(|t|t>=65_000){Some("temperature")}
            else if m.psi.is_some_and(|x|x>=0.25){Some("memory_stall")}
            else{None};
        if soft.is_some(){self.state=soft;self.streak=0;}
        else if let Some(old)=self.state {
            // Do not leave a pause caused by missing or still-elevated evidence.
            let ready=m.mem>=80*1024&&m.rss<=18*1024&&
                m.temp.map_or(old!="temperature",|t|t<=58_000)&&
                m.psi.map_or(old!="memory_stall",|x|x<=0.05);
            if ready{self.streak=self.streak.saturating_add(1);if self.streak>=3{self.state=None;self.streak=0;}}
            else{self.streak=0;}
        }
        Ok(())
    }
}
