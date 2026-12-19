"""Insert strictly passive telemetry into a disposable, already instrumented, test-only source.
--anchors examines replacements in memory; no writes/Rust execution. No extra fixtures."""
import hashlib,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
RUST=r'''
use std::{cell::RefCell,fs::OpenOptions,io::{BufWriter,Write}};
thread_local! {static LOG: RefCell<Option<BufWriter<std::fs::File>>> = RefCell::new(None);}
pub fn begin(h:&str,age:bool) {
 let path=format!("{}/events-{}-{}.bin",std::env::var("PROOF").unwrap(),h,age);
 LOG.with(|l|{let mut w=l.borrow_mut();assert!(w.is_none());*w=Some(BufWriter::new(OpenOptions::new().create_new(true).write(true).open(path).unwrap()));});
}
pub fn event(xs:&[i32]){
 assert!(xs.len()<=24); let mut bytes=[0u8;96];
 for (i,n) in xs.iter().enumerate(){bytes[i*4..i*4+4].copy_from_slice(&n.to_le_bytes());}
 LOG.with(|l| l.borrow_mut().as_mut().expect("event before world start").write_all(&bytes).unwrap());
}
pub fn finish(){LOG.with(|l|l.borrow_mut().take().unwrap().flush().unwrap());}
'''
def replace(s,a,b):
 if s.count(a)!=1: raise ValueError('nonunique source anchor: '+a)
 return s.replace(a,b)
def instrument(src,dry,arm):
 crate=src/'crate/src'; files={}
 def srcfile(p):
  if p=='lifetime/fungal_founder.rs' and dry:
   parity=HERE/'parity'
   return (parity/'fungi.inc.rs').read_text()+'\n'+(parity/'normal-fields.inc.rs').read_text()
  s=(crate/p).read_text()
  if dry and p=='lifetime.rs':s+='\n#[cfg(test)] mod fungal_founder;\n'
  if dry and p=='botany.rs' and arm=='B':s=replace(s,'if t<=TEMP_MIN {if (phase+i)%32==0 {1}else{0}}else{2}','if t<=TEMP_MIN {if (phase+i)%64==0 {1}else{0}}else{2}')
  return s
 def now(p): return files[p] if p in files else srcfile(p)
 def edit(p,was,new):files[p]=replace(now(p),was,new)
 def inj(p,anchor,extra,where='after'):
  edit(p,anchor,(anchor+'\n'+extra) if where=='after' else (extra+'\n'+anchor))
 def obs(args):return 'crate::cold_lab::event(&['+args+']);'
 files['cold_lab.rs']=RUST
 files['lib.rs']=now('lib.rs')+'\n#[cfg(test)] mod cold_lab;\n'
 # This branch is ONLY compiled as a native test process. Each trial has explicit begin/end, same RNG.
 py='lifetime/fungal_founder.rs'
 inj(py,'assert!(s.u.test_shared_bed);','crate::cold_lab::begin(&habitat,no_expiry);')
 edit(py,'        }\n    }\n    out.flush().unwrap();','            crate::cold_lab::finish();\n        }\n    }\n    out.flush().unwrap();')
 p='botany.rs'
 orig=now(p)
 # All below are guarded by scope of this single test copy (not a shippable module).
 i=orig.index('        Species::Fungus=>{\n            lifecycle::ensure(u,i);')
 j=orig.index('        },_=>{}',i); s=orig[i:j]
 def sub(a,b):
  nonlocal s
  s=replace(s,a,b)
 def after(a,b):sub(a,a+'\n'+b)
 def before(a,b):sub(a,b+'\n'+a)
 before('let suitable=suitable||', '''let id=u.life_trial.as_ref().unwrap().positions[i].unwrap() as i32;
 let hab=if (1..TEMP_MIN).contains(&t){fungus_habitat_blocker(u,&ns,wt) as i32}else{-1};''')
 after('let mut e=c.ra.min(100).saturating_sub(maintenance);','''let pre=c.ra as i32;let paid=c.ra.min(100) as i32-e as i32;
 let wet=wt as i32;let mut f=0i32;let(mut wg,mut lg,mut spend)=(0i32,0i32,0i32);''')
 # At the real predicate, query independently without advancing random draws; flag rolls and actual meals.
 before('if u.rng.gen_range(0..8)==0 {','if ns.iter().flatten().copied().any(|j|u.cells[j].species==Species::Wood){f|=1;}')
 after('if u.rng.gen_range(0..8)==0 {','f|=2;')
 sub('e=(e+26).min(100);','let old=e;e=(e+26).min(100);wg=e as i32-old as i32;f|=4;')
 before('if u.rng.gen_range(0..4)==0 {','if ns.iter().flatten().copied().any(|j|fungus_can_digest_litter(u,j)){f|=8;}')
 after('if u.rng.gen_range(0..4)==0 {','f|=16;')
 sub('e=(e+8).min(100);','let old=e;e=(e+8).min(100);lg=e as i32-old as i32;f|=32;')
 # Credit starter energy to the actual receiving individual, whether it is the same ID or a new one.
 for anchor,fee in [('u.temperatures[j]=t;e-=10;',10),('u.cells[j]=new_cell(Species::Fungus,30,pack(1,0),u.generation.wrapping_add(1));',20)]:
  after(anchor,'spend+='+str(fee)+';'+obs('2,u.simulation_ticks as i32,i as i32,id,j as i32,u.life_trial.as_ref().unwrap().positions[j].unwrap() as i32,u.cells[j].ra as i32,'+str(fee)))
 before('u.cells[i].ra=e;u.cells[i].rb=pack(wt,nt);',obs('1,u.simulation_ticks as i32,i as i32,id,t as i32,wet,suitable as i32,generous as i32,matches!(stage,Stage::Old) as i32,pre,maintenance as i32,paid,wg,lg,spend,e as i32,f,wt as i32,hab,(phase+i) as i32'))
 # Optional early-event diagnostics: events do not execute nested RNG/predicates not already evaluated.
 s=replace(s,'if matches!(stage,Stage::Expired) {die(u,i,Outcome::Expired);return;}','if matches!(stage,Stage::Expired) {'+obs('5,u.simulation_ticks as i32,i as i32,u.life_trial.as_ref().unwrap().positions[i].unwrap() as i32,t as i32,4')+'die(u,i,Outcome::Expired);return;}')
 files[p]=orig[:i]+s+orig[j:]
 before_orig='if u.marks.skip(i,c.clock,u.generation) {return;}\n    let ns=near(x,y,w,h);'
 edit(p,before_orig,'if u.marks.skip(i,c.clock,u.generation) {if c.species==Species::Fungus {'+obs('5,u.simulation_ticks as i32,i as i32,u.life_trial.as_ref().unwrap().positions[i].unwrap() as i32,u.temperatures[i] as i32,1')+'}return;}\n    let ns=near(x,y,w,h);')
 edit(p,'if danger {die(u,i,if t < -12 || t>55 {Outcome::Temperature}else{Outcome::Hazard});return;}','if danger {if c.species==Species::Fungus {'+obs('5,u.simulation_ticks as i32,i as i32,u.life_trial.as_ref().unwrap().positions[i].unwrap() as i32,t as i32,if t < -12 || t>55 {2}else{3}')+'} die(u,i,if t < -12 || t>55 {Outcome::Temperature}else{Outcome::Hazard});return;}')
 inj('lifetime.rs','let id=self.positions[i].take().expect("tissue removal without identity");','if role==Species::Fungus {'+obs('3,tick as i32,i as i32,id as i32,cell.ra as i32,outcome as i32')+'}')
 inj('colonization.rs','u.cells[site]=Cell{species:s,ra:energy,rb:reserve,clock:u.generation};','if s==Fungus {'+obs('4,u.simulation_ticks as i32,site as i32,u.life_trial.as_ref().unwrap().positions[site].unwrap() as i32,u.cells[site].ra as i32')+'}')
 for p,v in files.items():
  if dry: print(p,hashlib.sha256(v.encode()).hexdigest())
  else:(crate/p).write_text(v)
if __name__=='__main__':instrument(Path(sys.argv[-1]),sys.argv[1] in ('--anchors','--anchors-B'),'B' if sys.argv[1]=='--anchors-B' else 'A')
