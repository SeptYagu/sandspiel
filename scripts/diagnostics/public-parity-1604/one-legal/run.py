"""Actions-only paired experiment. Patch the temporary observed exact-source checkout, not shipping sources."""
from pathlib import Path
import subprocess, os, sys, shutil
D=Path(__file__).resolve().parent
SRC=Path('exact-source/crate/src')
PROOF=Path(os.environ['PROOF'])
def one(s,a,b):
 assert s.count(a)==1,(a,s.count(a))
 return s.replace(a,b)
def swap(name,a,b):
 p=SRC/name;p.write_text(one(p.read_text(),a,b))
# One-time semantic is per founding object, not its initial location/F0 label; available in trial only.
swap('lifetime.rs','    endpoint: Option<(usize,Cell,i16)>,','    #[serde(default, skip_serializing_if="meal_is_false")]\n    one_meal_seen: bool,\n    endpoint: Option<(usize,Cell,i16)>,')
swap('lifetime.rs','impl Individual {','fn meal_is_false(v:&bool)->bool{!*v}\nimpl Individual {')
swap('lifetime.rs','Self {endpoint:None,species:organism(species)','Self {one_meal_seen:false,endpoint:None,species:organism(species)')
with (SRC/'lifetime.rs').open('a') as f:
 f.write('''
pub(super) fn startup_witness(u:&Universe,i:usize)->Option<(usize,u32,bool)> {
 let tr=u.life_trial.as_ref()?;let id=tr.positions[i]?;let r=&tr.records[id];let age=u.simulation_ticks.checked_sub(r.birth)?;
 if r.species==Species::Fungus && r.finish.is_none() && !r.one_meal_seen && r.parts[0]==1 && (1..=96).contains(&age){Some((id,age,tr.no_expiry))}else{None}
}
pub(super) fn mark_actual_meal(u:&mut Universe,i:usize){
 if !u.test_one_first_meal {return;}
 let tr=u.life_trial.as_mut().unwrap();let id=tr.positions[i].unwrap();
 tr.records[id].one_meal_seen=true;
}
''')
swap('lib.rs','    test_shared_bed: bool,','    test_shared_bed: bool,\n    #[cfg(test)] test_one_first_meal: bool,')
swap('lib.rs','#[cfg(test)] test_shared_bed:false,','#[cfg(test)] test_shared_bed:false,\n            #[cfg(test)] test_one_first_meal:false,')
p=SRC/'lifetime/fungal_founder.rs';s=p.read_text()
s=one(s,'s.u.test_shared_bed=true;', '''s.u.test_shared_bed=true;
            s.u.test_one_first_meal=std::env::var("ONE_MEAL").as_deref()==Ok("on");''')
s=one(s,'fn dump_public_fields(u:&crate::Universe,habitat:&str){','fn paired_public_bytes(u:&crate::Universe)->Vec<u8>{')
s=one(s,' let dir=std::env::var("PROOF").unwrap();',' out\n}\nfn dump_public_fields(u:&crate::Universe,habitat:&str){\n let out=paired_public_bytes(u);\n let dir=std::env::var("PROOF").unwrap();')
s=one(s,'s.run(1200);','''s.run(1200);
                    let pub0=paired_public_bytes(&s.u);
                    let id0=serde_json::to_vec(s.u.life_trial.as_ref().unwrap()).unwrap();
                    let restored:Trial=serde_json::from_slice(&id0).unwrap();
                    assert_eq!(&restored,s.u.life_trial.as_ref().unwrap());
                    s.run(0);
                    assert_eq!(pub0,paired_public_bytes(&s.u));
                    assert_eq!(id0,serde_json::to_vec(s.u.life_trial.as_ref().unwrap()).unwrap());''')
p.write_text(s)
p=SRC/'botany.rs';full=p.read_text();n=full.index('        Species::Fungus=>{',full.index('pub fn step_cell'));begin,rest=full[:n],full[n:];n=rest.index('        },_=>{}');s,end=rest[:n],rest[n:]
s=one(s,'            if active {','''            if active {
                let mut missed_wood:i64=0;
                let mut missed_lit:i64=0;''')
for n,k,fam in [(8,0,'wood'),(4,1,'lit')]:
 a='let hit=u.rng.gen_range(0..%d)==0;'%n
 s=one(s,a,a+f'if u.test_one_first_meal && !hit {{missed_{fam}=first_meal::mask(u,&ns,{k});}}')
for a in ['u.temperatures[j]=t;e=(e+26).min(100);','e=(e+8).min(100);']:
 s=one(s,a,a+'super::lifetime::mark_actual_meal(u,i);')
s=one(s,'                // Hyphae can also extend', '''                // Isolated test-only rule. No reroll; both ordinary digestion decisions have already run.
                if u.test_one_first_meal && matches!(stage,Stage::Young) && (missed_wood!=0 || missed_lit!=0)
                    && !ns.iter().flatten().any(|&j|u.cells[j].species==Species::Fungus) {
                    if let Some((id,age,off))=super::lifetime::startup_witness(u,i){
                        let choice=if wt>0 {ns.iter().enumerate().find_map(|(b,&j)|j.filter(|&z|missed_wood&(1<<b)!=0 && u.cells[z].species==Species::Wood)).map(|j|(j,0))}else{None};
                        let choice=choice.or_else(||ns.iter().enumerate().find_map(|(b,&j)|j.filter(|&z|missed_lit&(1<<b)!=0 && fungus_can_digest_litter(u,z))).map(|j|(j,1)));
                        if let Some((j,kind))=choice{
                            let old=u.cells[j];let before=e;let water_before=wt;
                            if kind==0 {
                                wt-=1;u.cells[j]=new_cell(Species::Organic,pack(1,4),0,u.generation.wrapping_add(1));
                                u.temperatures[j]=t;e=(e+26).min(100);
                            }else{
                                u.cells[j].rb=(u.cells[j].rb+4).min(super::soil::DECAY_DONE);e=(e+8).min(100);
                            }
                            super::lifetime::mark_actual_meal(u,i);
                            assert!(super::lifetime::startup_witness(u,i).is_none());
                            use std::io::Write;
                            let mut log=std::fs::OpenOptions::new().create(true).append(true).open(format!("{}.legal",std::env::var("FUNGAL_OUT").unwrap())).unwrap();
                            let out=serde_json::json!({"tick":u.simulation_ticks,"off":off,"id":id,"age":age,"index":i,"at":j,"kind":kind,"old":[old.species as u8,old.ra,old.rb],"new":[u.cells[j].species as u8,u.cells[j].ra,u.cells[j].rb],"gain":e-before,"waterBefore":water_before,"waterAfter":wt,"missedWood":missed_wood,"missedLitter":missed_lit});
                            writeln!(log,"{out}").unwrap();
                        }
                    }
                }
                // Hyphae can also extend''')
p.write_text(begin+s+end)
# The previous stage ran its own traced/original baseline 4 worlds + normal archived WASM.
for setting in ['off','on']:
 dest=PROOF/('paired-'+setting);dest.mkdir()
 for h in ['mixed','forest']:
  env=dict(os.environ, ONE_MEAL=setting,PROOF=str(dest),FUNGAL_HABITAT=h,FUNGAL_SEASON='0',FUNGAL_OUT=str(dest/('fungi-'+h+'.jsonl')))
  subprocess.run(['cargo','test','--release','--quiet','--manifest-path','exact-source/crate/Cargo.toml','--lib','fungal_founder_life_reference','--','--ignored'],env=env,check=True)
subprocess.run([sys.executable,str(D/'compare.py')],check=True)
