"""Construct test-only hook patch from exactly identified original sources.
The actual branch predicates, RNG operations and bodies remain unmodified.
"""
from pathlib import Path
import difflib,hashlib,json
O=Path('sand-f0-gate-probe-original-20261227')
sha=lambda b:hashlib.sha256(b).hexdigest()
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
bot=(O/'crate/src/botany.rs').read_bytes();life=(O/'crate/src/lifetime.rs').read_bytes()
assert git(bot)=='31fb7542bd415be46864545720be5a4d1ce141e9' and git(life)=='da3f318f7717edf11690fb30ae1b90594504962a'
old_test=Path('sand-shared-bed-priority-native-mother-field-test-20261227.rs').read_bytes()
assert git(old_test)=='ea1e382d65362f867c982f9bc7c554ddbe43a612'
mod=Path('sand-f0-gate-probe-module-20261227.rs').read_bytes()
append=Path('sand-f0-gate-probe-field-test-append-20261227.rs').read_bytes()
b=bot.decode()
changes=[
('use rand::Rng;\n','use rand::Rng;\n#[cfg(test)] use super::lifetime::founder_gate_probe as f0_gate_probe;\n'),
('            if e==0 {die(u,i,Outcome::Exhausted);return;}\n            // A ripe terminal shoot',
 '            if e==0 {die(u,i,Outcome::Exhausted);return;}\n            #[cfg(test)] f0_gate_probe::terminal(u,i,suitable,lit,matches!(stage,Stage::Mature),e,a,n,light,generous,phase);\n            // A ripe terminal shoot'),
('                #[cfg(test)]\n                if quarter_bridge::offer(u,i,a,n,e) {return;}',
 '                #[cfg(test)] f0_gate_probe::event(u,i,f0_gate_probe::Event::TerminalEnter);\n                #[cfg(test)]\n                if quarter_bridge::offer(u,i,a,n,e) {return;}'),
('                u.grass_seed_birth_observation.record(u.simulation_ticks,false);\n                return;',
 '                u.grass_seed_birth_observation.record(u.simulation_ticks,false);\n                #[cfg(test)] f0_gate_probe::seed_committed(u,i,true);\n                return;'),
('            if suitable && matches!(stage,Stage::Young) && super::sprout::extend(u,i,y,&mut a,&mut n,&mut e) {\n                u.cells[i].ra=e;u.cells[i].rb=pack(a,n);return;\n            }\n            if suitable&&light>=LIGHT_MIN&&e>=65&&n>0&&u.rng.gen_range(0..if generous{u.growth_interval(3)}else{6})==0 {',
 '            if suitable && matches!(stage,Stage::Young) && super::sprout::extend(u,i,y,&mut a,&mut n,&mut e) {\n                #[cfg(test)] f0_gate_probe::event(u,i,f0_gate_probe::Event::YoungExtended);\n                u.cells[i].ra=e;u.cells[i].rb=pack(a,n);return;\n            }\n            #[cfg(test)] f0_gate_probe::side(u,i,suitable,lit,matches!(stage,Stage::Mature|Stage::Old),e,n,&ns,generous);\n            if suitable&&light>=LIGHT_MIN&&e>=65&&n>0&&u.rng.gen_range(0..if generous{u.growth_interval(3)}else{6})==0 {\n                #[cfg(test)] f0_gate_probe::event(u,i,f0_gate_probe::Event::SideDrawPass);'),
('                if let Some(j)=target {\n                    // Some mature shoots',
 '                if let Some(j)=target {\n                    #[cfg(test)] f0_gate_probe::event(u,i,f0_gate_probe::Event::SideTargetSome);\n                    // Some mature shoots'),
('                    let mature=matches!(stage,Stage::Mature|Stage::Old);\n                    let species=if mature&&e>=(if generous{77}else{85})&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};',
 '                    let mature=matches!(stage,Stage::Mature|Stage::Old);\n                    #[cfg(test)] if mature&&e>=(if generous{77}else{85}){f0_gate_probe::event(u,i,f0_gate_probe::Event::SideSeedEligible);}\n                    let species=if mature&&e>=(if generous{77}else{85})&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};\n                    #[cfg(test)] f0_gate_probe::event(u,i,if species==Species::Seed{f0_gate_probe::Event::SideSelectedSeed}else{f0_gate_probe::Event::SideSelectedPlant});'),
('                        u.grass_seed_birth_observation.record(u.simulation_ticks,true);\n                    } else {',
 '                        u.grass_seed_birth_observation.record(u.simulation_ticks,true);\n                        #[cfg(test)] f0_gate_probe::seed_committed(u,j,false);\n                    } else {')
]
for a,c in changes:
 assert b.count(a)==1,a[:50]
 b=b.replace(a,c)
# Exact reverse demonstrates that absolutely no original line, branch or RNG
# operation was deleted or replaced; only test cfg hook lines were inserted.
b_new=b.encode()
for a,c in reversed(changes):b=b.replace(c,a)
assert b.encode()==bot
newlife=life+b'\npub(super) mod founder_gate_probe;\nmod shared_bed_actual_mother_field;\n'
f={
 'crate/src/botany.rs':(bot,b_new),
 'crate/src/lifetime.rs':(life,newlife),
 'crate/src/lifetime/founder_gate_probe.rs':(None,mod),
 'crate/src/lifetime/shared_bed_actual_mother_field.rs':(None,old_test+append)
}
patch=[]
for path,(before,after)in f.items():
 patch.append(f'diff --git a/{path} b/{path}\n')
 if before is None:patch.append('new file mode 100644\n')
 patch.extend(difflib.unified_diff([] if before is None else before.decode().splitlines(keepends=True),after.decode().splitlines(keepends=True),
            fromfile='/dev/null' if before is None else 'a/'+path,tofile='b/'+path,n=3))
out=Path('sand-f0-gate-probe-test-only-20261227.patch');out.write_text(''.join(patch))
meta={'scope':'passive test-only wet F0 actual gate probe, no production/CI, no runtime execution',
 'originalSource':'b72407973f07b6cbf9f27c7c98d2657ae0729b01','originalTree':'97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9',
 'oldPhysicalBranchesAndRngTextUnchanged':True,'newBotanyHookLines':len(b_new.splitlines())-len(bot.splitlines()),
 'files':{p:{'oldGit':None if a is None else git(a),'newGit':git(b),'newSHA256':sha(b),'bytes':len(b)}for p,(a,b)in f.items()},
 'patchSHA256':sha(out.read_bytes()),'patchGit':git(out.read_bytes()),'patchBytes':out.stat().st_size}
Path('sand-f0-gate-probe-patch-proof-20261227.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps(meta,indent=2))
