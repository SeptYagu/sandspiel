"""Validate existing native originals. Report the measured terrain identities, not cases as maps."""
from pathlib import Path
import collections, hashlib, json, os, sys
p,o=map(Path,sys.argv[1:]); cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
heads={'r261':'858910951beebb6cde1c8bb04cebe96d4e3c6588','r263':'7fc335d59b67f39ca19f9229c10637569e35df60'}
def load(q):return json.loads(q.read_bytes())
rows=[]
for stage,head in heads.items():
 for case in cases:
  q=p/(stage+'-'+case);digests={f.relative_to(q).as_posix():hashlib.sha256(f.read_bytes()).hexdigest() for f in q.rglob('*') if f.is_file() and f.name!='evidence.sha256'}
  seals={s.split('  ./',1)[1]:s.split('  ./',1)[0] for s in (q/'evidence.sha256').read_text().splitlines()};assert digests==seals
  r=load(q/'result.json');op=load(q/'opening.json')
  assert (q/'source').read_text().splitlines()[0]==r['source']==head and r['case']==case
  assert [op[k] for k in ('ShaCells','ShaHeat','seed','evolution')]==[r[k] for k in ('terrain','heat','seed','evolution')]
  assert (op['n'],len(op['slots']))==(450,100)
  for mode,a in r['arms'].items():
   v=load(q/(mode+'.json')); assert v['opening']==op
   F={x[0]:x for x in v['originalParents']};G={x[0]:x for x in v['newRealDirectSeeds']};g={x[0]:x for x in v['realGerminatedDirectChildren']};m=a['metric']
   assert len(F)==len(v['originalParents'])==m['parents']==100 and all(f[3] is not None and f[2]<=f[3][0] for f in F.values())
   assert len(G)==len(v['newRealDirectSeeds'])==m['direct'] and all(s[1] in F and F[s[1]][2]<=s[2]<=F[s[1]][3][0] for s in G.values())
   assert len(g)==m['germs'] and all(x[1] in G for x in g.values())
   assert m['rooted7']==sum(bool(x[4] and x[4][0]) for x in g.values()) and m['edible7']==sum(bool(x[4] and x[4][1]) for x in g.values())
   assert a['g1AliveEnd']==sum(x[3] is None for x in g.values())
   assert m['target']==(len(G)>=1000)
  rows.append({'stage':stage,'nativeSource':head,'case':case,'terrain':r['terrain'],'heat':r['heat'],'terrainSeed':r['seed'],'evolution':r['evolution'],'actualArms':r['arms']})
def identities(rs,keys):return {tuple(r[k] for k in keys) for r in rs}
old=[r for r in rows if r['stage']=='r263'];fresh=[r for r in rows if r['stage']=='r261']
for a,b in [(old[0],old[1]),(old[2],old[3])]:
 assert (a['terrain'],a['heat'],a['terrainSeed'])==(b['terrain'],b['heat'],b['terrainSeed']) and a['evolution']!=b['evolution']
assert len(identities(old,['terrain']))==2 and len(identities(fresh,['terrain']))==4 and len(identities(rows,['terrain']))==6
assert len(identities(rows,['terrain','heat','terrainSeed','evolution']))==len(rows)==8
res={'source':os.environ['GITHUB_SHA'],'nativeSourceRuns':{'r261':51544378332,'r263':51548575744},'nativeCases':8,'distinctTerrainHashes':6,'r263Cases':4,'r263TerrainHashes':2,'r261Cases':4,'r261TerrainHashes':4,'sharePassedCases':sum(r['actualArms']['share']['metric']['direct']>=1000 for r in rows),'rows':rows,'qualification':'Original R263 official summary failed; this separately signed-by-commit readout neither reruns nor replaces the four original native jobs. Producer F0 seeds and whole-ecology regressions remain separate. No physical, LIFE-120, mite tenfold or production acceptance.'}
(o/'summary.json').write_text(json.dumps(res,sort_keys=True,indent=2)+'\n');print(res['nativeCases'],res['distinctTerrainHashes'],res['sharePassedCases'])
