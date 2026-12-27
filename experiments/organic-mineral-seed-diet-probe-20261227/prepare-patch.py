#!/usr/bin/env python3
"""Construct exact passive test-only hook, after the already proven candidate."""
from pathlib import Path
import hashlib,json,difflib,copy
D=Path(__file__).parent;P=Path('sand-organic-root-mineral-proposal-20261227')
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
fa=(D/'original-fauna.rs').read_bytes();sb=(D/'original-shared-bed.rs').read_bytes()
assert git(fa)=='461730a378d20e69e0d78ab6e48170a1bc6fcd61' and git(sb)=='4b9a1cdae6081dca3c8350a4a36f294c410bc9ca'
old=b'                    if !super::shared_bed::consume(u,i,j){eat(u,i,j);}\n'
new=b'                    #[cfg(test)] let meal_probe=f0_seed_meal_probe::before(u,i,j,x,y,offset);\n'+old+b'                    #[cfg(test)] f0_seed_meal_probe::after(u,i,meal_probe);\n'
assert fa.count(old)==1
fa_code=fa.replace(old,new)
mod=b'\n#[cfg(test)]\n#[path="f0_seed_meal_probe_research.rs"]\npub(super) mod f0_seed_meal_probe;\n'
fa_new=fa_code+mod;assert fa_new[:-len(mod)].replace(new,old)==fa
sb_add=b'\n#[cfg(test)]\nimpl Bank {\n    pub(crate) fn f0_seed_meal_probe_peek(&self,k:usize)->Option<(Cell,Option<usize>)>{\n        self.slots.get(&k).filter(|q|q.cell.species==Seed).map(|q|(q.cell,q.id))\n    }\n}\n'
sb_new=sb+sb_add
og=Path('sand-shared-bed-priority-native-mother-field-test-20261227.rs').read_bytes()+(P/'native-field-append.rs').read_bytes()
assert git(og)=='2bb157ddf3b5c2cb20eeabdd5508eeaf81bf1599'
new_field=og+(D/'field-test-append.rs').read_bytes()
files={'crate/src/fauna.rs':(fa,fa_new),'crate/src/shared_bed.rs':(sb,sb_new),
       'crate/src/f0_seed_meal_probe_research.rs':(None,(D/'f0-seed-meal-probe.rs').read_bytes()),
       'crate/src/root_organic_mineral_field_research.rs':(og,new_field)}
patch=[]
for p,(a,b)in files.items():
 patch.append(f'diff --git a/{p} b/{p}\n')
 if a is None:patch.append('new file mode 100644\n')
 patch.extend(difflib.unified_diff([]if a is None else a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='/dev/null'if a is None else'a/'+p,tofile='b/'+p,n=3))
out=D/'passive-seed-meal-probe.patch';out.write_text(''.join(patch))
mt=json.loads((P/'static-patchproof.json').read_text())
repair=json.load(open('sand-organic-root-mineral-run115-actual-20261227/archive/static-repair-proof.json'))
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(entries):
 d=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+bytes([0])+bytes.fromhex(e['sha'])for e in sorted(entries,key=lambda e:e['path']+('/' if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(d)).encode()+bytes([0])+d).hexdigest()
for v in trees.values():assert tree(v['tree'])==v['sha']
stage={**copy.deepcopy(mt['candidate']),**copy.deepcopy(mt['testOnly'])}
stage[repair['path']]['newGit']=repair['newGit']
def compose(stage):
 x=copy.deepcopy(trees)
 for p,v in stage.items():
  k='c'if p=='crate/Cargo.toml'else's';n=p.split('/')[-1];e=x[k]['tree'];ss=[e for e in e if e['path']==n]
  if v['oldGit']is None:assert not ss;e.append(dict(path=n,type='blob',mode='100644',sha=v['newGit']))
  else:assert len(ss)==1 and ss[0]['sha']==v['oldGit'];ss[0]['sha']=v['newGit']
 ts=tree(x['s']['tree']);next(z for z in x['c']['tree']if z['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(z for z in x['r']['tree']if z['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
assert compose(stage)==repair['newFieldTestTree']
old_stage=compose(stage)
meta={}
for p,(a,b)in files.items():
 meta[p]=dict(oldGit=None if a is None else git(a),newGit=git(b),newSHA256=sha(b),bytes=len(b))
 if p in stage:assert git(a)==stage[p]['newGit'];stage[p]['newGit']=git(b)
 else:stage[p]=meta[p]
new_tree=compose(stage)
r=dict(scope='passive test-only actual F0 consumed seed and real adjacent food opportunity diagnostic, one previously actual grass candidate field; no changed physics or CI',baseSource=mt['oldPhysics'],candidateAlreadyRealNative=repair['newCandidateTree']['root'],
 previousActualTestTree=old_stage,newObserverTestTree=new_tree,oldPhysicalMealBranchExact=True,oldPhysicalRngExact=True,oldParkedBedStateExact=True,
 files=meta,patchGit=git(out.read_bytes()),patchSHA256=sha(out.read_bytes()),patchBytes=out.stat().st_size,nativeNotRun=True)
(D/'static-probe-proof.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r,indent=2))
