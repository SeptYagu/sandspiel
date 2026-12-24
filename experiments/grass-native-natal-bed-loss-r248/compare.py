"""Exact older native replay; distinguish actual bed departure from a later unsupported death."""
from pathlib import Path
import json,hashlib,os,sys
from collections import Counter,defaultdict
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];D=9600
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
if case=='summary':
 rows=[]
 for c in cases:
  d=p/('r248-'+c);h=seal(d);assert all(k in h for k in ['result.json','r248_actual_litter_motion_precedes_same_root_loss.log','litter.json','resting.json']);v=read(d/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'diagnosticOnly':True,'worldChanges':0,'noProductionOrHardware':True});sys.exit()
assert case in cases;old=read(p/'result.json');assert old['source']=='b0f06d76f878d4a3ef13bc533be33b64fe5a3660' and old['case']==case
seal(p);assert (p/'source').read_text().splitlines()[:2]==[old['source'],'b73cf4b29c3c7d0f1070647e0de4d0bdd8b1044d']
results={}
for mode in ['litter','resting']:
 v=read(o/(mode+'.json'));f=v.pop('r248');assert v==read(p/(mode+'.json')) # complete state, RNG/lineage, climate, food, all 57 real budget edges
 G={x[0]:x for x in v['realGerminatedDirectChildren']};S={x[0]:x for x in v['newRealDirectSeeds']};M={x[0] for x in v['originalParents']};assert len(M)==100
 paid={r[2]:r for r in v['r246']['facts']['paid']};beds={r[2]:r for r in v['r247']['facts']['beds']};assert paid.keys()==beds.keys()
 falls=defaultdict(list);deaths=defaultdict(list);C=Counter();floors=defaultdict(Counter);linked=[]
 for t,id,seed,born,i,j,below,under,parts,sides,plants,energy,reserve,stamp in f['falls']:
  assert i+1==j and below in [0,18] and under==23 and 0<=t-born<=D and parts>=1
  if id in paid and id in G and seed in S:
   rec=paid[id];assert rec[:4]==[born,seed,id,S[seed][1]] and G[id][:3]==[id,seed,born] and S[seed][1] in M
   falls[id].append([t,i,j,parts,sides,plants,stamp,below]);C['organicFallReceiptsNearChild']+=1
 for a in f['detach']:
  t,id,seed,born,i,j,below,under,parts,sides,plants,energy,reserve,stamp=a
  assert i+1==j and 0<=t-born<=D and parts>=1
  if id in paid and id in G and seed in S:deaths[id].append(a)
 for id,rec in paid.items():
  born,seed,child,mom,i,j=rec[:6]
  if id not in G:continue
  assert id==child and seed in S and S[seed][1]==mom and G[id][:3]==[id,seed,born]
  floor=beds[id][6];c=floors[str(floor)];C['allOrganicG1']+=1;c['all']+=1
  W=G[id][4];c['own7Edible']+=int(bool(W and W[1]));end=G[id][3]
  if falls[id]:C['individualsWithActualOrganicFall']+=1
  if not end or end[0]-born>D:continue
  if end[1]=='Eaten':C['firstDayEaten']+=1;c['firstDayEaten']+=1
  if end[1]!='Detached':continue
  C['firstDayDetached']+=1;c['firstDayDetached']+=1
  ds=[r for r in deaths[id] if r[0]==end[0] and r[8]==1];C['recordedLastTrueTissue']+=bool(ds)
  natal=[r for r in ds if r[4]==i];C['atBirthTile']+=bool(natal)
  candidates=[(last,k) for last in natal for k in falls[id] if k[1]==i and last[13]==k[6] and 0<last[0]-k[0]<=8]
  if not candidates:C['noExactImmediateNatalFallMatch']+=1;continue
  C['actualSameNatalBedFallWithin8']+=1;c['actualSameNatalBedFallWithin8']+=1
  exact=[(last,k) for last,k in candidates if k[3:6]==[1,0,0] and last[6] not in [22,23] and last[9:11]==[0,0]]
  if exact:
   last,k=exact[-1];C['isolatedSameSoleTissueAtMoveAndEnd']+=1;c['isolatedSameSoleTissueAtMoveAndEnd']+=1
   linked.append([id,seed,mom,i,j,born,floor,k[0],last[0],k[7],last[6],last[13]])
 assert len(linked)==len({x[0] for x in linked}) and C['noExactImmediateNatalFallMatch']+C['actualSameNatalBedFallWithin8']==C['firstDayDetached']
 energy={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  A,B=(v['r244']['days'][i]['calories'] for i in (lo-1,hi));coarse=sum(B[:4])-sum(A[:4]);small=v['r239']['days'][hi]['actual']['actualEaten']-v['r239']['days'][lo-1]['actual']['actualEaten'];assert small>=0
  energy[f'{lo}-{hi}']=[coarse,small,coarse+7*small]
 results[mode]={'sameAsOfficialR247':True,'directF0':len(S),'genuineG1':len(G),'facts':dict(C),'byOriginalUnderbed':floors,'exactLinked':linked,'foodInclusive':energy,'R247Metrics':old['metrics'][mode]}
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'modes':results,'diagnosticOnly':True,'noProductionOrHardware':True})
