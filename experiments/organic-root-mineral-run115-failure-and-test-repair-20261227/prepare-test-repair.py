#!/usr/bin/env python3
"""Exact one-line test-only fix for actual compiler E0616 (no native run)."""
import pathlib,json,hashlib,difflib,copy
D=pathlib.Path(__file__).parent
P=pathlib.Path('sand-organic-root-mineral-proposal-20261227')
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
a=(P/'root-organic-mineral.rs').read_bytes();assert git(a)=='c139b38ddb6cdc0568cf5a92cb4265e92a5f721d'
old=b'            let ids:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Seed&&r.parent==Some(owner)&&r.birth==5376).map(|(id,_)|id).collect();'
new=b'            let ids:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|r.species==Seed&&r.parent==Some(owner)).map(|(id,r)|{assert_eq!(serde_json::to_value(r).unwrap()["birth"].as_u64(),Some(5376));id}).collect();'
assert a.count(old)==1
b=a.replace(old,new);assert b.replace(new,old)==a
marker=b'#[cfg(test)]\nmod tests {'
assert a.split(marker)[0]==b.split(marker)[0] # exact production physics and test observer unchanged
assert len(a.splitlines())==len(b.splitlines()) and a.splitlines()[115]==old
name='crate/src/root_organic_mineral_research.rs'
patch=b'diff --git a/'+name.encode()+b' b/'+name.encode()+b'\n'+''.join(difflib.unified_diff(a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='a/'+name,tofile='b/'+name,n=3)).encode()
(D/'test-only-identity-read.patch').write_bytes(patch)
m=json.loads((P/'static-patchproof.json').read_text())
trees=json.loads(pathlib.Path('sand-canopy-formal-qualification-20261227/original-tree-entries.json').read_text())
def tree(entries):
 d=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+bytes([0])+bytes.fromhex(e['sha'])for e in sorted(entries,key=lambda e:e['path']+('/' if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(d)).encode()+bytes([0])+d).hexdigest()
for v in trees.values():assert tree(v['tree'])==v['sha']
def build(fields,repair=False):
 x=copy.deepcopy(trees)
 for path,v in fields.items():
  k='c' if path=='crate/Cargo.toml'else's';n=path.split('/')[-1];e=x[k]['tree'];s=[z for z in e if z['path']==n]
  g=git(b)if repair and path==name else v['newGit']
  if v['oldGit']is None:
   assert not s;e.append(dict(path=n,type='blob',mode='100644',sha=g))
  else:assert len(s)==1 and s[0]['sha']==v['oldGit'];s[0]['sha']=g
 ts=tree(x['s']['tree']);next(z for z in x['c']['tree']if z['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(z for z in x['r']['tree']if z['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
assert build(m['candidate'])==m['candidateTree']
assert build({**m['candidate'],**m['testOnly']})==m['testTree']
r=dict(scope='actual compiler test-only identity access correction, no production physics or verification requirement change',actualFailedRun=52120498345,originalPhysics=m['oldPhysics'],
 originalCandidateTree=m['candidateTree'],originalFieldTestTree=m['testTree'],newCandidateTree=build(m['candidate'],True),
 newFieldTestTree=build({**m['candidate'],**m['testOnly']},True),path=name,oldGit=git(a),newGit=git(b),newSHA256=sha(b),
 patchGit=git(patch),patchSHA256=sha(patch),patchBytes=len(patch),changedLine=116,allTextBeforeTestModuleExact=True,
 identityCheck='all actual direct Seed IDs from the genuine mother are individually asserted against the same true serialized native birth tick5376, not dropped by filtering or inferred from stamp',
 exactOriginalControlAndFieldTestRequirementsPreserved=True,nativeNotRun=True)
(D/'static-repair-proof.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r,indent=2))
