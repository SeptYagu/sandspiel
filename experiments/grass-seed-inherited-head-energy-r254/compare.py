"""Audit the whole physical handoff and all prior energy, survival and ordinary-field controls."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['flat','funded']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
guard='r254_finite_head_energy_is_measured_in_four_physical_grains_and_the_same_child.log'
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r254-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json',guard]);r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':[r['case'] for r in rs if r['positive']],'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5']
old251=Path('.prior251/experiments/grass-hydrated-grain-dry-soil-r251/compare.py');assert sha(old251)=='d333f012605e7733c635ee3a074c3b221931324f4ab567bafd4e9178d41646b5'
arms={};proof={};regs=[];days={}
for m in modes:
 v=read(o/(m+'.json'));z=v.pop('r254');assert z['mode']==m;F=z['facts'];g=F['groups'];spr=F['sprouts']
 if m=='flat':assert v==read(p/'local.json')
 r252=v.pop('r252');assert r252['mode']=='local' and v['r251']['mode']=='own';rr=r252['facts']
 if rr['first']:assert rr['first'][4]==3 and rr['first'][7]==rr['first'][8]
 assert rr['acceptedDraws']==len(v['r251']['facts']['paid'])<=rr['attempts']
 q=v['r239'];assert len(g)==len(q['packets'])
 mothers={x[0] for x in v['originalParents']};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']};assert len(mothers)==100
 allot={};allF0={};sums={'allHeads':len(g),'f0Heads':0,'allSurplus':0,'f0Surplus':0,'actualInheritedSurplus':0,'f0ActualInheritedSurplus':0,'germinatedWithExtra':0,'directG1WithExtra':0,'extraOwn7Rooted':0,'extraOwn7Edible':0};seen=set()
 for (t,i,par,e,ids,shares),event in zip(g,q['packets']):
  assert [t,i,par,e,ids]==event and 76<=e<=100 and len(ids)==len(set(ids))==len(shares)==4 and not set(ids)&seen;seen.update(ids)
  turn=(t//8+i)%4;expect=[e//4+int((j+4-turn)%4<e%4) for j in range(4)] if m=='funded' else [19]*4
  assert shares==expect and sum(shares)<=e and max(shares)-min(shares)<=1
  if m=='funded':assert sum(shares)==e
  sums['allSurplus']+=e-76;sums['actualInheritedSurplus']+=sum(shares)-76
  if par in mothers:
   assert all(S[k][1:3]==[par,t] for k in ids);sums['f0Heads']+=1;sums['f0Surplus']+=e-76;sums['f0ActualInheritedSurplus']+=sum(shares)-76
  for k,x in zip(ids,shares):allot[str(k)]=x;allF0[k]=par in mothers
 st={x[0]:x for x in q['quarterEvents']['stockWholePayments']};assert len(spr)==len(st)
 used=set();ct=[]
 for t,seed,k,e,actual,site in spr:
  assert seed not in used and e==actual==allot[str(seed)] and st[seed][:5]==[seed,k,t,site,site+1];used.add(seed)
  if actual>19:
   sums['germinatedWithExtra']+=1
   if allF0[seed]:
    assert G[seed][:3]==[k,seed,t];sums['directG1WithExtra']+=1
    cp=G[seed][4];sums['extraOwn7Rooted']+=int(bool(cp and cp[0]));sums['extraOwn7Edible']+=int(bool(cp and cp[1]))
    ct.append([seed,k,e,t,G[seed][3],cp])
 assert used==set(st);proof[m]={'summary':sums,'fundedDirectIndividuals':ct};days[m]=[x['state'] for x in v['days']];assert len(days[m])==57
 with tempfile.TemporaryDirectory() as td:
  d=Path(td);shutil.copyfile('.proof251/two.json',d/'two.json');write(d/'own.json',v);runner=old251
  if m=='funded':
   # Only the one newly varied dimension changes: require the exact energy previously measured in the physical seed; no material conditions loosen.
   s=old251.read_text();assert s.count('and e==19 and top')==1 and s.count('\narms={}\n')==1
   s=s.replace('\narms={}\n',"\nenergy_by_id=read(o/'r254-energy.json')\narms={}\n").replace('and e==19 and top','and e==energy_by_id[str(seed)] and top')
   write(d/'r254-energy.json',allot);runner=d/'validator.py';runner.write_text(s)
  subprocess.run([sys.executable,str(runner),case,'.proof244',str(d)],check=True);r=read(d/'result.json');arms[m]=r['arms']['own']
  if m=='flat':assert arms[m]==hist['arms']['local']
  else:regs=list(r['regressions'])
A=arms['funded'];M=A['metric']
for label,B in [('r251-global',hist['arms']['own']),('r252-local',arms['flat'])]:
 b=B['metric']
 for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
  if M[k]<b[k]:regs.append([label,k,b[k],M[k]])
 for w,X in b['windows'].items():
  for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
   x,y=X[k],M['windows'][w][k]
   if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):regs.append([label,w,k,x,y])
 for w,x in B['inclusiveFood'].items():
  y=A['inclusiveFood'][w]
  if y<x:regs.append([label,w,'totalDelivered',x,y])
  for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   x,y=B['transactions'][w][k],A['transactions'][w][k]
   if y<x:regs.append([label,w,k,x,y])
positive=M['target'] and not regs and proof['funded']['summary']['extraOwn7Edible']>0 and (M['edible7']>arms['flat']['metric']['edible7'] or A['inclusiveFood']['15-56']>arms['flat']['inclusiveFood']['15-56'])
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'precursorAllocation':proof,'commonDailyPrefix':next((i for i,(x,y) in enumerate(zip(days['flat'],days['funded'])) if x!=y),57),'regressions':regs,'positive':positive,'noProductionOrHardware':True})
