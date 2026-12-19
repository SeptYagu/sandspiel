from pathlib import Path
import shutil, subprocess, os, sys
base=Path('exact-source/crate/src')
d=Path(__file__).resolve().parent
proof=Path(os.environ.get('PROOF',str(Path('proof').resolve())))
ref=proof/'control';ref.mkdir(exist_ok=True)
p=base/'lifetime/fungal_founder.rs';s=p.read_text()
needle='if !no_expiry {dump_public_fields(&s.u,&habitat);}'
assert s.count(needle)==2
s=s.replace(needle,'''{
 dump_public_fields(&s.u,&format!("raw-{}-{}",habitat,no_expiry));
 if !no_expiry {dump_public_fields(&s.u,&habitat);}
 let name=format!("{}/id-{}-{}-{:06}.json",std::env::var("PROOF").unwrap(),habitat,no_expiry,s.u.simulation_ticks);
 std::fs::write(name,serde_json::to_vec(s.u.life_trial.as_ref().unwrap()).unwrap()).unwrap();
}''')
p.write_text(s)
# Independently compile and run the otherwise unchanged model before introducing any gameplay-source observer.
for habitat in ['mixed','forest']:
 env=dict(os.environ,PROOF=str(ref),FUNGAL_HABITAT=habitat,FUNGAL_SEASON='0',FUNGAL_OUT=str(ref/('fungi-'+habitat+'.jsonl')))
 subprocess.run(['cargo','test','--quiet','--release','--manifest-path','exact-source/crate/Cargo.toml','--lib','fungal_founder_life_reference','--','--ignored'],env=env,check=True,stdout=sys.stderr)
# The isolated development controls are compiled & advanced BEFORE any observation hooks.
sys.path.insert(0,str(d.parent/'dev-cal'))
from panel import worlds, run_native
for sd,ss in worlds():
 run_native(ref,sd,ss)
with (base/'lifetime.rs').open('a') as f:
 f.write('''\nstatic FIRST_MEAL_F0_ORIGIN:std::sync::OnceLock<u32>=std::sync::OnceLock::new();
pub(crate) fn first_meal_f0(u:&Universe,i:usize)->Option<(usize,bool)>{
 let t=u.life_trial.as_ref()?;let id=t.positions[i]?;let a=&t.records[id];
 if a.species==Species::Fungus && a.birth==*FIRST_MEAL_F0_ORIGIN.get_or_init(||std::env::var("FUNGAL_SEASON").unwrap_or_else(|_|"0".into()).parse::<u32>().unwrap()*10*DAY_TICKS) && !a.arrival && a.parent.is_none() && a.finish.is_none(){Some((id,t.no_expiry))}else{None}
}\n''')
shutil.copyfile(d/'row.rs',base/'meal_ledger_row.inc')
p=base/'botany.rs';full=p.read_text()
def one(s,x,y):
 assert s.count(x)==1, (x,s.count(x))
 return s.replace(x,y)
full=one(full,'// New offspring must not grow again','let mut mt=if c.species==Species::Fungus{first_meal::start(u,i)}else{None};\n    // New offspring must not grow again')
full=one(full,'    if danger {die(u,i,','    if let Some(q)=mt.as_mut(){q.0[4]=1;}\n    if danger {die(u,i,')
n=full.index('        Species::Fungus=>{',full.index('pub fn step_cell')); begin=full[:n];remain=full[n:];n=remain.index('        },_=>{}');s=remain[:n];end=remain[n:]
s=one(s,"if matches!(stage,Stage::Expired)","if let Some(q)=mt.as_mut(){q.0[4]=(2) as i64;q.0[13]=(match &stage {Stage::Young=>0,Stage::Mature=>1,Stage::Old=>2,Stage::Expired=>3}) as i64;}\n            if matches!(stage,Stage::Expired)")
s=one(s,"let (mut wt,mut nt)","if let Some(q)=mt.as_mut(){q.0[4]=(3) as i64;} \n            let (mut wt,mut nt)")
s=one(s,"match u.cells[j].species {","if let Some(q)=mt.as_mut(){q.0[22]=(j) as i64;}\n                    match u.cells[j].species {")
s=one(s,"let cost=if !suitable {","if let Some(q)=mt.as_mut(){q.0[14]=(suitable) as i64;q.0[15]=(active) as i64;q.0[23]=(wt) as i64;}\n            let cost=if !suitable {")
s=one(s,"if active {\n                // Slow","if let Some(q)=mt.as_mut(){q.0[34]=(maintenance) as i64;q.0[35]=(c.ra.min(100)-e) as i64;}\n            if active {\n                // Slow")
s=one(s,"wt-=1;\n                        u.cells[j]=new_cell(Species::Steam","if let Some(q)=mt.as_mut(){q.0[39]=(1) as i64;}wt-=1;\n                        u.cells[j]=new_cell(Species::Steam")
s=one(s,"if u.rng.gen_range(0..8)==0 {","if {let hit=u.rng.gen_range(0..8)==0;if let Some(q)=mt.as_mut(){q.0[24]=(first_meal::mask(u,&ns,0)) as i64;q.0[25]=(hit) as i64;}hit} {")
s=one(s,"u.temperatures[j]=t;e=(e+26).min(100);","u.temperatures[j]=t;if let Some(q)=mt.as_mut(){q.0[26]=(j) as i64;q.0[27]=((e+26).min(100)-e) as i64;}e=(e+26).min(100);")
s=one(s,"u.temperatures[j]=t;e-=10;","u.temperatures[j]=t;if let Some(q)=mt.as_mut(){q.0[28]=(j) as i64;}e-=10;")
s=one(s,"if u.rng.gen_range(0..4)==0 {","if {let hit=u.rng.gen_range(0..4)==0;if let Some(q)=mt.as_mut(){q.0[29]=(first_meal::mask(u,&ns,1)) as i64;q.0[30]=(hit) as i64;}hit} {")
s=one(s,"e=(e+8).min(100);","if let Some(q)=mt.as_mut(){q.0[31]=(j) as i64;q.0[32]=((e+8).min(100)-e) as i64;}e=(e+8).min(100);")
s=one(s,"wt-=1;nt-=1;e-=20;","if let Some(q)=mt.as_mut(){q.0[33]=(j) as i64;}wt-=1;nt-=1;e-=20;")
s=one(s,"u.cells[i].ra=e;u.cells[i].rb=pack(wt,nt);","if let Some(q)=mt.as_mut(){q.0[36]=(e) as i64;q.0[37]=(wt) as i64;q.0[38]=(nt) as i64;}u.cells[i].ra=e;u.cells[i].rb=pack(wt,nt);")
p.write_text(begin+s+end+'\nmod first_meal { include!("meal_ledger_row.inc"); }\n')
