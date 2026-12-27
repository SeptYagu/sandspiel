#!/usr/bin/env python3
"""Exact new narrow native root reserve option and separate test-only observer."""
import pathlib,json,hashlib,copy,difflib,tomllib
D=pathlib.Path(__file__).parent
A=pathlib.Path('sand-single-grass-soil-follow-proposal-20261227')
P=pathlib.Path('sand-single-grass-litter-follow-proposal-20261227')
O=pathlib.Path('sand-organic-root-mineral-proposal-20261227')
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
def repl(s,a,b):
 assert s.count(a)==1,(a,s.count(a));n=s.replace(a,b);assert n.count(b)==1 and n.replace(b,a)==s;return n
cargo=(D/'check/crate/Cargo.toml').read_bytes()
root=(D/'check/crate/src/root_organic_mineral_research.rs').read_bytes()
field=(D/'check/crate/src/root_organic_mineral_field_research.rs').read_bytes()
assert (git(cargo),git(root),git(field))==('f0c8e8e45d7d3d475bd73a75f0e880b8a42bb336','623a4b63d8cfc2a3776d76f9c69cf9fe2feecc5d','a3882e6eab9959367744489c3d443a203ac012c1')
c=repl(cargo,b'grass-follows-moving-soil = []\n',b'grass-follows-moving-soil = []\n# Separate optional paid litter working reserve N1 to N2.\ngrass-root-organic-second-reserve = ["grass-root-organic-mineral"]\n')
oc,nc=tomllib.loads(cargo.decode()),tomllib.loads(c.decode());assert nc['features'].pop('grass-root-organic-second-reserve')==['grass-root-organic-mineral'] and oc==nc
r=repl(root,b'    if water(c.rb)==0||nutrient(c.rb)!=0{return;}\n',b'    let n=nutrient(c.rb);\n    let limit=if cfg!(feature="grass-root-organic-second-reserve"){2}else{1};\n    if water(c.rb)==0||n>=limit{return;}\n')
r=repl(r,b'    u.cells[i].rb=pack(water(c.rb),1);\n',b'    u.cells[i].rb=pack(water(c.rb),n+1);\n')
assert r.split(b'#[cfg(test)]\nmod census')[1]==root.split(b'#[cfg(test)]\nmod census')[1]
prod={'crate/Cargo.toml':(cargo,c),'crate/src/root_organic_mineral_research.rs':(root,r)}
rr=repl(r,b'            assert_eq!((root.ra,root.clock,water(root.rb),nutrient(root.rb)),(now.ra,now.clock,water(now.rb),0));\n            assert_eq!(nutrient(now.rb),1);',b'            assert_eq!((root.ra,root.clock,water(root.rb)),(now.ra,now.clock,water(now.rb)));\n            let n=nutrient(root.rb);assert!(n==0||(cfg!(feature="grass-root-organic-second-reserve")&&n==1));\n            assert_eq!(nutrient(now.rb),n+1);')
rr=repl(rr,b'"rootMineralBefore":0,"rootMineralAfter":1,',b'"rootMineralBefore":n,"rootMineralAfter":nutrient(now.rb),')
rr=repl(rr,b'let should_pay=enabled&&matches!(case,0|1|2|10|13|14);',b'let should_pay=enabled&&(matches!(case,0|1|2|10|13|14)||(cfg!(feature="grass-root-organic-second-reserve")&&matches!(case,7|9)));')
rr=repl(rr,b'let expected_root=root_n+u8::from(should_pay||case==9);',b'let expected_root=root_n+u8::from(should_pay)+u8::from(case==9);')
rr=repl(rr,b'assert_eq!(organic_paid,if enabled{6*64}else{0});',b'assert_eq!(organic_paid,if cfg!(feature="grass-root-organic-second-reserve"){8*64}else if enabled{6*64}else{0});')
rr+=(D/'control-append.rs').read_bytes()
fa=(A/'field-append.rs').read_text().replace('actual_single_soil_follow_independent_100_founder_field','actual_organic_second_reserve_independent_100_founder_field').replace('feature="grass-follows-moving-soil")))','feature="grass-follows-moving-soil",feature="grass-root-organic-second-reserve")))')
fa=fa.replace('Independent Soil mechanics on the identical actual #121 mineral+Organic candidate.','Independent paid second Organic reserve on identical actual #122 mineral+Organic+Soil candidate.')
fa=fa.replace('refs.last().unwrap()["arm"],"organic-mineral+single-grass-follow"','refs.last().unwrap()["arm"],"organic-mineral+single-grass-follow+soil-follow"')
fa=fa.replace('let mut total_paid=0usize;','let mut total_paid=0usize;let mut total_second=0usize;')
fa=fa.replace('total_paid+=paid.len();','total_paid+=paid.len();let second=paid.iter().filter(|r|r["rootMineralBefore"]==1).count();total_second+=second;')
fa=fa.replace('"paid":paid.len(),"actualPayments":paid','"paid":paid.len(),"secondReservePaid":second,"actualPayments":paid')
fa=fa.replace('"arm":"organic-mineral+single-grass-follow+soil-follow"','"arm":"organic-mineral+single-grass-follow+soil-follow+second-reserve"')
fa=fa.replace('"oldOrganicFollowNativeD0Exact":true','"oldOrganicFollowNativeD0Exact":true,"oldSoilFollowNativeD0Exact":true')
fa=fa.replace('"actualPaidOrganicMinerals":total_paid,','"actualPaidOrganicMinerals":total_paid,"actualSecondReservePays":total_second,')
assert 'actualSecondReservePays' in fa and 'feature="grass-root-organic-second-reserve"' in fa
(D/'field-append.rs').write_text(fa)
test={'crate/src/root_organic_mineral_research.rs':(r,rr),'crate/src/root_organic_mineral_field_research.rs':(field,field+fa.encode())}
def mk(name,files):
 out=[]
 for p,(a,b)in files.items():
  out.append(f'diff --git a/{p} b/{p}\n')
  out.extend(difflib.unified_diff(a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='a/'+p,tofile='b/'+p,n=3))
 q=D/name;q.write_text(''.join(out));return dict(bytes=q.stat().st_size,git=git(q.read_bytes()),sha256=sha(q.read_bytes()))
m=json.loads((O/'static-patchproof.json').read_text());r115=json.load(open('sand-organic-root-mineral-run115-actual-20261227/archive/static-repair-proof.json'))
p121=json.loads((P/'static-proof.json').read_text());r120=json.load(open('sand-single-grass-litter-follow-run120-actual-20261227/static-repair-proof.json'));p122=json.loads((A/'static-proof.json').read_text())
trees=json.load(open('sand-canopy-formal-qualification-20261227/original-tree-entries.json'))
def tree(entries):
 d=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+bytes([0])+bytes.fromhex(e['sha'])for e in sorted(entries,key=lambda e:e['path']+('/' if e['type']=='tree'else'')))
 return hashlib.sha1(b'tree '+str(len(d)).encode()+bytes([0])+d).hexdigest()
for v in trees.values():assert tree(v['tree'])==v['sha']
def compose(stage):
 x=copy.deepcopy(trees)
 for p,v in stage.items():
  k='c'if p=='crate/Cargo.toml'else's';n=p.split('/')[-1];e=x[k]['tree'];ss=[e for e in e if e['path']==n]
  if v['oldGit']is None:assert not ss;e.append(dict(path=n,type='blob',mode='100644',sha=v['newGit']))
  else:assert len(ss)==1 and ss[0]['sha']==v['oldGit'];ss[0]['sha']=v['newGit']
 ts=tree(x['s']['tree']);next(z for z in x['c']['tree']if z['path']=='src')['sha']=ts
 tc=tree(x['c']['tree']);next(z for z in x['r']['tree']if z['path']=='crate')['sha']=tc
 return dict(root=tree(x['r']['tree']),crate=tc,src=ts)
def addmeta(stage,files):
 meta={}
 for p,(a,b) in files.items():
  meta[p]=dict(oldGit=git(a),newGit=git(b),newSHA256=sha(b),bytes=len(b))
  if p in stage:assert git(a)==stage[p]['newGit'];stage[p]['newGit']=git(b)
  else:stage[p]=meta[p].copy()
 return meta
def addold(stage,meta):
 for p,v in meta.items():
  if p in stage:assert stage[p]['newGit']==v['oldGit'],p;stage[p]['newGit']=v['newGit']
  else:stage[p]=copy.deepcopy(v)
base=copy.deepcopy(m['candidate']);base[r115['path']]['newGit']=r115['newGit']
addold(base,p121['candidateFiles']);assert compose(base)==p121['newCandidateTree']
addold(base,p122['candidateFiles']);assert compose(base)==p122['newCandidateTree']
newruntime=copy.deepcopy(base);newprodmeta=addmeta(newruntime,prod);rt=compose(newruntime)
comb=copy.deepcopy(base);addold(comb,m['testOnly'])
# Previous old overlays touch the old Organic-only species tree before the Soil
# feature: exact intermediate source receipts from #122 are already known.
comb['crate/src/species.rs']['newGit']=p121['candidateFiles']['crate/src/species.rs']['newGit']
addold(comb,p121['testOnlyFiles'])
comb['crate/src/species.rs']['newGit']=p122['combinedPriorTestSpeciesGit']
oldbroken=copy.deepcopy(comb);assert compose(oldbroken)==p122['newCombinedBeforeOldTestRepairTree']
comb[r120['path']]['newGit']=r120['newGit'];assert compose(comb)==p122['newCandidateWithOldTestTree']
addold(comb,p122['testOnlyFiles']);assert compose(comb)==p122['newTestTree']
# Record every changed intermediate tree when identical prior test patches
# are applied after new runtime factors, no changes to old patch text.
def with_new(q):x=copy.deepcopy(q);addmeta(x,prod);return compose(x)
intermediate={'combinedBeforeOldTestRepair':with_new(oldbroken)}
repair=copy.deepcopy(oldbroken);repair[r120['path']]['newGit']=r120['newGit']
intermediate['combinedAfterOldTestRepair']=with_new(repair)
intermediate['combinedAfterOldSoilTest']=with_new(comb)
addmeta(comb,prod);testmeta=addmeta(comb,test)
proof=dict(scope='Passive isolated new second reserve, actual #122 native parent; no new native run',
 originalMaster=m['oldPhysics'],oldActualRuntimeTree=p122['newCandidateTree'],oldActualTestTree=p122['newTestTree'],
 newRuntimeTree=rt,oldOverlayIntermediateWithNewRuntime=intermediate,newTestTree=compose(comb),newFeatureDefaultOff=True,
 originalDrawProtectionAndAllOriginalPhysicsApartFromReserveCapacityUnchanged=True,candidateFiles=newprodmeta,testOnlyFiles=testmeta,
 candidatePatch=mk('candidate.patch',prod),testPatch=mk('test-only-native.patch',test),nativeNotRun=True)
(D/'static-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))
