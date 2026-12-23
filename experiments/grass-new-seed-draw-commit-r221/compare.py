import sys,json,os,tempfile,subprocess as sp
from pathlib import Path
from hashlib import sha256
from collections import Counter
case,inp,outp=sys.argv[1:];root=Path(inp).resolve();out=Path(outp).resolve()
CASES=('lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout')
OLD='977e7220cb46179fa09554400ec4375131117794'
def digest(p):return sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_bytes())
def save(p,x):p.write_text(json.dumps(x,sort_keys=True,indent=2)+'\n')
def manifest(p):
 m={}
 for s in (p/'evidence.sha256').read_text().splitlines():
  h,n=s.split('  ./',1);q=p/n
  assert n not in m and q.resolve().is_relative_to(p.resolve()) and q.is_file() and digest(q)==h
  m[n]=h
 return m
if case=='summary':
 rows=[]
 for tag in CASES:
  p=root/('r221-'+tag);m=manifest(p);assert {'result.json','paid.json','commit.json','cursor-guard.json'}<=m.keys()
  r=load(p/'result.json');assert r['case']==tag and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 pos=[x for x in rows if x['againstStock']['positive']]
 stable=len(pos)>=2 and len({r['case'].split('-')[0] for r in pos})==2 and not any(r['againstStock']['regressions'] for r in rows)
 status='ADVANCE_INDEPENDENT_NATURAL_MAPS' if stable else 'RNG_BOUNDARY_NOT_ADMITTED'
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,confirmedPositiveCases=len(pos),rows=rows,noDeployment=True,notLIFE120=True))
 print(status);sys.exit(0)
assert case in CASES
cwd=Path.cwd();prior=cwd/'.prior220-proof';m=manifest(prior)
assert {'source','base.json','paid.json','guard.json','result.json'}<=m.keys()
assert (prior/'source').read_text().splitlines()[0]==OLD
assert digest(out/'guard.json')==m['guard.json'],'same original physical R220 positive and negatives unchanged'
old,new=load(out/'paid.json'),load(out/'commit.json')
def decisions(obj,commit):
 draws=obj.pop('r221Cursors')
 expected={(e[0],e[1],e[3],e[4],e[5]=='Seed') for e in obj['r220Branches'] if e[9] and e[6][0]<77}
 observed={(t,o,i,j,k) for t,o,i,j,k,q,b,a in draws}
 assert len(observed)==len(draws)==len(expected) and expected==observed
 counts=Counter()
 for t,o,i,j,k,q,b,a in draws:
  assert len(b)==len(a)==3 and b[2]==a[2] and q>=1
  if not k:
   if commit:assert b==a
   else:assert b!=a
  counts['draws']+=1;counts['realNewSeedRole']+=bool(k);counts['oldCloneRole']+=not k
  counts['cloneCursorUnchanged']+=not k and b==a
  counts['cloneCursorAdvanced']+=not k and b!=a
 return dict(counts)
oldDraws=decisions(old,False);newDraws=decisions(new,True)
assert old==load(prior/'paid.json'),'reproduced R220 must match every original paid field and 57 full state hashes'
# Reuse byte-pinned previous whole-stock comparison without changing its acceptance or source anchor.
with tempfile.TemporaryDirectory(prefix='r221-proof-',dir=os.environ['RUNNER_TEMP']) as t:
 d=Path(t);save(d/'base.json',load(prior/'base.json'));save(d/'paid.json',new)
 cmd=cwd/'.prior220/experiments/grass-funded-mature-branch-r220/compare.py'
 sp.run([sys.executable,str(cmd),case,str(root),str(d)],check=True)
 current=load(d/'result.json')
ref=load(prior/'result.json');assert ref['base']==current['base'] and ref['source']==OLD
r=dict(case=case,source=os.environ['GITHUB_SHA'],r220PaidNativeSha=m['paid.json'],r220BaseNativeSha=m['base.json'],historicalPaidFullMatch=True,oldDraws=oldDraws,transactionalDraws=newDraws,priorR220=ref,againstStock=current)
save(out/'result.json',r)
print(json.dumps(dict(case=case,oldDraws=oldDraws,newDraws=newDraws,direct=[ref['base']['direct'],ref['paid']['direct'],current['paid']['direct']],regressions=current['regressions'])))
