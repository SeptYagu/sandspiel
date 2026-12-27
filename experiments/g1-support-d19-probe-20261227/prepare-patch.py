#!/usr/bin/env python3
"""Exact passive D19 support observation overlay on actually proven #116 test tree."""
import pathlib,json,hashlib,difflib,copy
D=pathlib.Path(__file__).parent;P=pathlib.Path('sand-organic-root-mineral-proposal-20261227')
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
B=D/'check/crate/src'
lib=(B/'lib.rs').read_bytes();bot=(B/'botany.rs').read_bytes();sb=(B/'shared_bed.rs').read_bytes();field=(B/'root_organic_mineral_field_research.rs').read_bytes()
assert (git(lib),git(bot),git(sb),git(field))==('447d431697786f8ea43892fb9fe13acd1435f5d4','26bcf26368f4a3fec8572e53edb9956142ef4f42','4b9a1cdae6081dca3c8350a4a36f294c410bc9ca','2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599')
def replace_exact(src,pairs):
 s=src
 for a,b in pairs:assert s.count(a)==1,a[:80];s=s.replace(a,b)
 new=s
 for a,b in reversed(pairs):assert s.count(b)==1;s=s.replace(b,a)
 assert s==src;return new
l=replace_exact(lib,[
 (b'#[cfg(test)]\nmod lifetime;\n',b'#[cfg(test)]\nmod lifetime;\n#[cfg(test)]\nmod g1_support_probe_research;\n'),
 (b'        let b = self.universe.temperatures[dst];\n        #[cfg(test)]\n        if let Some(trial) = &mut self.universe.life_trial {',
  b'        let b = self.universe.temperatures[dst];\n        #[cfg(test)] let support_move=crate::g1_support_probe_research::before_move(self.universe,src,dst,cell,old,swap);\n        #[cfg(test)]\n        if let Some(trial) = &mut self.universe.life_trial {'),
 (b'        if lifecycle::tracks_life(cell.species){self.universe.birth[dst]=birth_src;}\n    }',
  b'        if lifecycle::tracks_life(cell.species){self.universe.birth[dst]=birth_src;}\n        #[cfg(test)] crate::g1_support_probe_research::after_move(self.universe,support_move);\n    }')])
b=replace_exact(bot,[
 (b'    if queue.len()!=plants.len() {',b'    #[cfg(test)] crate::g1_support_probe_research::root_pass(u,plants,&rooted);\n    if queue.len()!=plants.len() {'),
 (b'            if !rooted[i] {die(u,i,Outcome::Detached);}',b'            if !rooted[i] {\n                #[cfg(test)] let support_owner=crate::g1_support_probe_research::before_detach(u,i);\n                die(u,i,Outcome::Detached);\n                #[cfg(test)] crate::g1_support_probe_research::after_detach(u,i,support_owner);\n            }'),
 (b'                let j=i+1;\n                // Loaded seeds',b'                let j=i+1;\n                #[cfg(test)] let support_bed_before=u.cells[j];\n                // Loaded seeds'),
 (b'                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));\n                if observe_direct {',
  b'                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));\n                #[cfg(test)] crate::g1_support_probe_research::germinated(u,i,j,support_bed_before,c,observe_direct);\n                if observe_direct {')])
s=replace_exact(sb,[(b'Plant=>{assert!(ready);put(u,k-1,next);u.grass_observation.record(u.simulation_ticks,true);true}',
 b'Plant=>{assert!(ready);put(u,k-1,next);#[cfg(test)] crate::g1_support_probe_research::hidden_emerged(u,k,k-1);u.grass_observation.record(u.simulation_ticks,true);true}')])
f=field+(D/'field-test-append.rs').read_bytes()
files={'crate/src/lib.rs':(lib,l),'crate/src/botany.rs':(bot,b),'crate/src/shared_bed.rs':(sb,s),
       'crate/src/g1_support_probe_research.rs':(None,(D/'g1-support-probe.rs').read_bytes()),'crate/src/root_organic_mineral_field_research.rs':(field,f)}
patch=[]
for p,(a,b)in files.items():
 patch.append(f'diff --git a/{p} b/{p}\n')
 if a is None:patch.append('new file mode 100644\n')
 patch.extend(difflib.unified_diff([]if a is None else a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='/dev/null'if a is None else'a/'+p,tofile='b/'+p,n=3))
out=D/'passive-g1-support-probe.patch';out.write_text(''.join(patch))
mt=json.loads((P/'static-patchproof.json').read_text());repair=json.load(open('sand-organic-root-mineral-run115-actual-20261227/archive/static-repair-proof.json'))
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(entries):
 d=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+bytes([0])+bytes.fromhex(e['sha'])for e in sorted(entries,key=lambda e:e['path']+('/' if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(d)).encode()+bytes([0])+d).hexdigest()
for v in trees.values():assert tree(v['tree'])==v['sha']
stage={**copy.deepcopy(mt['candidate']),**copy.deepcopy(mt['testOnly'])};stage[repair['path']]['newGit']=repair['newGit']
def compose(stage):
 x=copy.deepcopy(trees)
 for p,v in stage.items():
  k='c'if p=='crate/Cargo.toml'else's';n=p.split('/')[-1];e=x[k]['tree'];ss=[e for e in e if e['path']==n]
  if v['oldGit']is None:assert not ss;e.append(dict(path=n,type='blob',mode='100644',sha=v['newGit']))
  else:assert len(ss)==1 and ss[0]['sha']==v['oldGit'];ss[0]['sha']=v['newGit']
 ts=tree(x['s']['tree']);next(z for z in x['c']['tree']if z['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(z for z in x['r']['tree']if z['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
assert compose(stage)==repair['newFieldTestTree'];old_stage=compose(stage);meta={}
for p,(a,b)in files.items():
 meta[p]=dict(oldGit=None if a is None else git(a),newGit=git(b),newSHA256=sha(b),bytes=len(b))
 if p in stage:assert git(a)==stage[p]['newGit'];stage[p]['newGit']=git(b)
 else:stage[p]=meta[p]
r=dict(scope='passive test-only real G1 support + actual movement diagnosis D19 only; no native run',oldPhysics=mt['oldPhysics'],
 candidateAlreadyRealNative=repair['newCandidateTree']['root'],previousActualTestTree=old_stage,newObserverTestTree=compose(stage),
 nativeSupportTransportGerminationMoveAndRngTextReverseExact=True,files=meta,patchGit=git(out.read_bytes()),patchSHA256=sha(out.read_bytes()),patchBytes=out.stat().st_size,nativeNotRun=True)
(D/'static-probe-proof.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r,indent=2))
