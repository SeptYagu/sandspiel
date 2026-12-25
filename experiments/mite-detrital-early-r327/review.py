"""Actual earlier funded reserve vs immutable true due-only R313 ordinary worlds."""
from pathlib import Path
import hashlib,json,sys,collections,os
P=Path(__file__).resolve().parent;root=P.parent/'mite-f0-diet-producer-r307'/'review.py'
s=root.read_text().split("\nP=Path(__file__).resolve().parent;L=",1)[0]
s=s.replace("('control','crown','crown-wet')","('control','crown','crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-litter-early')").replace("if arm!='crown-wet':","if arm not in ('crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-litter-early'):")
s=s.replace('maintenance=drink=vent=0','maintenance=drink=vent=litter=0').replace('a0[2]+g[2]-b[2]','a0[2]+g[2]+q.get("litter_mineral",0)-b[2]').replace("maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent']","maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent'];litter+=q.get('litter_mineral',0)").replace('initial[2]+totals[2]-debit[2]','initial[2]+totals[2]+litter-debit[2]')
c={'__file__':str(root)};exec(compile(s,str(root),'exec'),c)
read=c['read'];one=c['one'];digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=['269b527b38e57e8a1a84acc81371290914c13ecf','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binary='00ad0aeb601c31c33f2995d919c65c8bfbe8d877e54f11044f2f6c6e2662a5a3'
prior={'grassland':'50f267490070c5cc7155f671a05bbdfcf4124d74aa9db55f90c271ec7ef46b6e','wetland':'a47d44bab8e9c718db8793e565728b8a58819b34ad15e10e1241679d80a85435'}
def seal(d):
 m={n.relative_to(d).as_posix():digest(n)for n in d.rglob('*')if n.is_file()}
 assert {n:v for n,v in m.items()if n!='evidence.sha256'}=={n.removeprefix('./'):v for v,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())};return m
def records(d,tag):return [l for l in(d/'native.log').read_text().splitlines()if l.startswith(tag+' ')]
def daytable(d):
 a=[dict(x.split('=',1)for x in l.split()[1:])for l in records(d,'MITE_F0_DAY')];assert [int(x['d'])for x in a]==list(range(9));return a
def enrich(d,mode):
 a=read(d/'window.json');f={x['id']:x for x in a['founders']};q=a['actualLitterSupplements'];counts=collections.Counter();early=[];due=0
 window_births=collections.defaultdict(list)
 for x in a['actualWindowRows']:
  if x['outcome']=='actual-birth':window_births[x['parent']].append(x['tick'])
 for r in q:
  aa,ab,z,b=(r[k]for k in ('actualMiteBefore','actualMiteAfter','actualLitterBefore','actualLitterAfter'))
  assert aa['species']==ab['species']=='Mite' and z['species']==b['species']=='Organic'
  assert aa['ra']==ab['ra'] and aa['ra']>=72 and aa['rb']&15==ab['rb']&15 and aa['rb']&15>0 and aa['rb']>>4==0 and ab['rb']>>4==1
  assert z['ra']&15==b['ra']&15 and z['ra']>>4==1+(b['ra']>>4) and b['ra']>>4>=1
  assert (z['rb'],z['clock'])==(b['rb'],b['clock'])
  assert [r['actualEnergyGain'],r['actualWaterGain'],r['actualMineralGain']]==[0,0,1] and r['actualRNGUnchangedDuringTransfer']
  if mode=='early':
   assert r['actualSupportedVacancyAtTransfer'] and r['actualBirthStamp']>0
   expected=r['actualTick']%1200==((r['actualBirthStamp']-1)*37*8)%1200
   assert r['actualOriginalBroodWindowDue']==expected
  else:expected=True # original exact due-only source proves this, not measured raw flag
  due+=expected
  if r['actualF0']:
   i=r['actualMite'];assert i in f;counts[i]+=1
   if not expected:
    t=r['actualTick'];assert f[i]['birth']<=t<=f[i]['end']
    later=[x for x in window_births[i]if x>t];assert t not in window_births[i]
    early.append({'actualFounder':i,'actualPaidEarlierTick':t,'actualFirstLaterTrueBroodTick':min(later)if later else None,'actualIndividualDirectBirths':f[i]['direct']})
 assert all(counts[i]==r['actualLifeAccount']['litter_mineral']for i,r in f.items())
 return {'actualAllLitterTransfers':len(q),'actualDueLitterTransfers':due,'actualEarlierLitterTransfers':len(q)-due,'actualF0LitterTransfers':sum(counts.values()),'actualDistinctF0LitterBeneficiaries':len(counts),'actualF0EarlierTransferRecordsAndSubsequentBirthsNotCausalAttribution':early,'actualDistinctEarlierFundedF0':len({x['actualFounder']for x in early}),
 'actualPreviouslyFundedF0WithLaterRealBirth':len({x['actualFounder']for x in early if x['actualFirstLaterTrueBroodTick']is not None}),
 'actualTrueF0GrossNInflowPlusInitialOnThisTrajectory':sum(x['actualLifeAccount']['initial'][2]+x['actualLifeAccount']['food_gain'][2]+x['actualLifeAccount']['litter_mineral']for x in f.values()),
 'actualF0NeverReceivedAnyNIncludingLitter':sum(x['actualLifeAccount']['food_gain'][2]+x['actualLifeAccount']['litter_mineral']==0 for x in f.values()),'actualMaterialPaidNoEnergyOrWater':True}
def metrics(d,mode):
 a=one(d/'window.json');rows=daytable(d);a.update(actualDayTable=rows,actualLivingGrassStartEnd=[int(rows[0]['grass']),int(rows[-1]['grass'])],actualDaySumEdibleGrass=sum(int(x['edible'])for x in rows),actualDirectGrassSeedsAllParents=int(rows[-1]['grass_seeds']),actualTrueGrassSeedGerminationAllParents=int(rows[-1]['germinated']))
 a.update(enrich(d,mode));assert a['actualTrueF0GrossNInflowPlusInitialOnThisTrajectory']>=a['actualDirect']
 return a
def pair(A,B):
 old=read(A/'window.json');new=read(B/'window.json');env=old['environment'];assert env==new['environment'] and old['seed']==new['seed']
 seal(A);assert digest(A/'evidence.sha256')==prior[env]
 assert (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 assert old['arm']=='crown-wet-litter' and new['arm']=='crown-wet-litter-early'
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes() and old['openingTick']==new['openingTick']
 assert [x['id']for x in old['founders']]==[x['id']for x in new['founders']]
 assert records(A,'MITE_F0_START')==records(B,'MITE_F0_START') and records(A,'MITE_F0_PLACED')==records(B,'MITE_F0_PLACED')
 assert old['finalLedger']==new['finalLedger']
 a,b=metrics(A,'old'),metrics(B,'early');assert a['actualDayTable'][0]==b['actualDayTable'][0]
 # Compare prior exact daily physical totals until first true new earlier
 # acquisition, not an alleged earlier consequence or a random roll win.
 first=min((x['actualTick']for x in new['actualLitterSupplements']if not x['actualOriginalBroodWindowDue']),default=None)
 if first is not None:
  days=(first-new['openingTick']-1)//9600+1
  assert a['actualDayTable'][:days]==b['actualDayTable'][:days]
 else:
  days=9;assert a['actualDayTable']==b['actualDayTable'] and old['actualWindowRows']==new['actualWindowRows'] and old['founders']==new['founders']
 assert 'MITE_WINDOW_NEUTRAL' in(B/'neutral.log').read_text()
 return {'environment':env,'actualOld':a,'actualNew':b,'actualFirstEarlierAcquisitionTick':first,'actualSameDailyRowsBeforeNewPolicy':days,'actualTrueF0BirthsNotTotalAllGeneration':True,'actualNoEnergyWaterOrLastMineralFabrication':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,previous,out=map(Path,sys.argv[2:]);assert digest(previous/'summary.json')=='eeb09d809a674bb917c76e5a62d9c52b82121a8b734722f9e416adaa3a37d77c';h=read(previous/'summary.json');assert h['actualComparableHistoricalSource']==source[1]
  rows=[];sig=None
  for env in ('grassland','wetland'):
   d=raw/('r327-f0-'+env);seal(d);r=read(d/'comparison.json');assert r['environment']==env and r['actualTrueF0BirthsNotTotalAllGeneration']
   q=(d/'binary.sha256').read_text().strip();sig=q if sig is None else sig;assert sig==q
   old=next(x for x in h['actualTwoNewF0Fields']if x['environment']==env)
   assert all(r['actualOld'][k]==old[k]for k in ('actualDirect','actualMeanLifetimeTicks','actualF0BroodDebitsEWN','actualDirectGrassSeedsAllParents','actualTrueGrassSeedGerminationAllParents','actualDaySumEdibleGrass'))
   rows.append(r)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualTwoNewF0Fields':rows,'actualNativeBinarySHA':sig,'actualPriorR313Reused':True,'actualSource':os.environ['GITHUB_SHA'],'actualNoProduction':True},indent=2,sort_keys=True)+'\n')
