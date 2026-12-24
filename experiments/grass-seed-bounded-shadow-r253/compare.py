"""Expose repeated sham draws after a single virtual win; keep all native ecology audits."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['unlimited','bounded']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
guard='r253_virtual_occupant_does_not_consume_or_block_real_wet_germination.log'
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r253-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json',guard]);r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'ecologicalTreatment':False,'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5']
path=Path('.prior252/experiments/grass-seed-shared-draw-control-r252/compare.py');assert sha(path)=='eca961babab9f6b271ccc36b17c385e1cab863619ac9aeaf2bc3e9eef0e6bdb8'
arms={};counts={};prefix={};states={};first={}
for m in modes:
 v=read(o/(m+'.json'));mta=v.pop('r253');assert mta['mode']==m;f=mta['facts'];winners=f['winner'];repeat=f['repeat'];skip=f['skipped'];first[m]=f['firstRepeat']
 assert v['r252']['mode']=='shadow' and v['r251']['mode']=='own' and not v['r251']['facts']['paid'];actions=v['r252']['facts'];nattempt=actions['attempts'];nwin=actions['acceptedDraws']
 ready={int(k):(t,owner,site) for t,k,owner,site,*_ in v['r251']['facts']['firstReady']};ids=set()
 for t,k,owner,site in winners:
  assert k not in ids and k in ready and ready[k][0]<=t and ready[k][1]==owner;ids.add(k)
 assert 0<=skip<=repeat and 0<=len(ids)<=nwin<=nattempt and repeat>=0
 if first[m] is not None:
  t,k,owner,site,globalBefore=first[m];assert k in ids and repeat>0 and globalBefore>=0
 else:assert repeat==0
 if m=='bounded':assert nwin==len(ids) and repeat==skip
 else:assert skip==0 and repeat<=nattempt and v==read(p/'shadow.json')
 counts[m]={'actualAdditionalDraws':nattempt,'actualVirtualSuccesses':nwin,'uniqueWinners':len(ids),'uniqueExposed':len(ready),'repeatedAfterFirstSuccess':repeat,'actuallySkipped':skip,'physicalPaidNewDryBirths':0}
 states[m]=[d['state'] for d in v['days']];assert len(states[m])==57
 with tempfile.TemporaryDirectory() as td:
  d=Path(td)
  for arm in ['two','own','local']:shutil.copyfile(p/(arm+'.json'),d/(arm+'.json'))
  write(d/'shadow.json',v);subprocess.run([sys.executable,str(path),case,'.proof251',str(d)],check=True);r=read(d/'result.json')
  if m=='unlimited':assert {k:z for k,z in r.items() if k!='source'}=={k:z for k,z in hist.items() if k!='source'}
  arms[m]=r['arms']['shadow'];assert not arms[m]['qualifying'].get('actuallyPaidAll',0);prefix[m]=r['originalWholeStatePrefixSamples']['shadow']
assert first['unlimited']==first['bounded']
equalDays=next((i for i,(a,b) in enumerate(zip(states['unlimited'],states['bounded'])) if a!=b),57)
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'exposure':counts,'firstRepeatedOpportunity':first['bounded'],'commonDailyPrefix':equalDays,'priorUntouchedDailyPrefix':prefix,'archivedRealPolicies':{m:hist['arms'][m] for m in ['two','own','local']},'archivedRealDraws':hist['nativeDraws']['own']['attempts'],'ecologicalTreatment':False,'noProductionOrHardware':True})
