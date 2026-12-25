"""Exact prior actual R295 comparison and new physical visible-root-seat receipts."""
from pathlib import Path
import sys,os,json,hashlib,collections
sys.path.insert(0,str(Path('experiments/whole-seed-saturated-cap-r295').resolve()))
from audit import audit
D=9600;dg=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());L=read(Path(__file__).with_name('prior-lock.json'))
HEAD='99147c8c22e0b810c2e83eaf2b716183a938f9c4'
def seal(p):
 a={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in a and not Path(n).is_absolute()and '..'not in Path(n).parts and dg((p/n).read_bytes())==h;a[n]=h
 assert set(a)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return a

def root_receipts(v):
 I={x[0]:x for x in v['initialSeeds']};M={x[0]:x for x in v['originalParents']};F={x[1]:x for x in M.values()};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']};rows=v['r296'];seen_seed=set();seen_child=set();move=[];classes=collections.Counter();causes=collections.Counter();g1=[];f0=[];rejected=collections.Counter()
 for r in rows:
  i,j,t,s,c=[r[k]for k in ('source','bed','tick','seed','child')];assert i+1==j and c>s and s not in seen_seed and c not in seen_child;seen_seed.add(s);seen_child.add(c)
  pre,pb,source,bed,floor=[r[k]for k in ('pre_seed','pre_bed','source_cell','bed_cell','floor_cell')];assert (pre['species'],pb['species'],r['paid_w'],r['paid_n'],source['species'],source['ra'],bed['species'])==('Seed','Organic',1,1,'Plant',55,'Organic')
  w,n=pb['ra']&15,pb['ra']>>4;assert w>0 and n>0 and bed['ra']==((n-1)<<4)|(w-1) and bed['rb']==pb['rb'];assert source['rb']==(((pre['rb']>>4)+1)<<4)|((pre['rb']&15)+1)
  firm=bed['ra']==0 and floor is not None and floor['species']=='Soil' and not any(r['claims']);eligible=firm and any(r['lateral_open']) and not r['destination_hazard'];assert r['eligible']==eligible and r['moved']==eligible
  if not eligible:
   for key,cond in [('unspent',bed['ra']!=0),('noFirmSoil',floor is None or floor['species']!='Soil'),('existingClaim',any(r['claims'])),('sealed',not any(r['lateral_open'])),('hazard',r['destination_hazard'])]:rejected[key]+=bool(cond)
  moved=r['after_bed']if eligible else r['after_source'];retained=r['after_source']if eligible else r['after_bed'];assert all(moved[k]==source[k]and retained[k]==bed[k]for k in ('species','ra','rb'));assert r['after_stamp']==r['stamp'] and r['actual_position']==(j if eligible else i);assert (r['after_source_heat'],r['after_bed_heat'])==((r['bed_heat'],r['source_heat'])if eligible else(r['source_heat'],r['bed_heat']))
  if s in I:assert I[s][2]==[t,'Germinated'] and F[s][:3]==[c,s,t] and F[s][3]==r['child_finish'];cls='F0'
  elif s in S:assert S[s][3]==[t,'Germinated'] and G[s][:3]==[c,s,t] and G[s][3]==r['child_finish'];cls='directG1'
  else:cls='other'
  if r['child_finish']is not None:assert r['child_finish'][0]>=t
  if not eligible:continue
  move.append(r);classes[cls]+=1;causes[(r['child_finish'][1]if r['child_finish']else'Alive')]+=1
  if cls=='directG1':g1.append(s)
  if cls=='F0':f0.append(c)
 def children(ids):return {'germinated':len(ids),'rooted7':sum(bool(G[k][4]and G[k][4][0])for k in ids),'edible7':sum(bool(G[k][4]and G[k][4][1])for k in ids),'endAlive':sum(G[k][3]is None for k in ids),'detachedBeforeOwnDay1':sum(bool(G[k][3]and G[k][3][0]-G[k][2]<D and G[k][3][1]=='Detached')for k in ids)}
 return {'actualPaidLitterBirths':len(rows),'actualFirmSeats':len(move),'actualMovedByLineage':dict(classes),'actualMovedWholeFates':dict(causes),'ineligibleReasonCountsNotAdditive':dict(rejected),'actualMovedDirectG1':children(g1),'actualMovedF0Own7Rooted':sum(bool(v['r293FounderAge7'].get(str(i),[False])[0])for i in f0),'actualMovedF0Own7Edible':sum(bool(v['r293FounderAge7'].get(str(i),[False,False])[1])for i in f0),'firstActualSeat':min(move,key=lambda x:x['tick'],default=None)}

def early(v):return dict(collections.Counter(g[3][1]for g in v['realGerminatedDirectChildren']if g[3]and g[3][0]-g[2]<D))
k=sys.argv[1]
if k=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];sig=None
 for k in L:
  p=A/('r296-field-'+k);seal(p);r=read(p/'result.json');v=read(p/'native.json');assert (r['source'],r['key'])==(os.environ['GITHUB_SHA'],k) and r['candidate']==audit(v,'hydration') and r['actualRootSeatReceipts']==root_receipts(v)
  h=(p/'binary.sha256').read_bytes();sig=h if sig is None else sig;assert h==sig;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'oneActualNativeBinarySHA':sig.decode().strip(),'actualNewFields':6,'actualPreviousR295Fields':6,'noNewHistoricalRuns':True,'normalAgeTrueResourcesLineage':True,'noDeployment':True,'cases':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);a=L[k];assert seal(A)==a['members'] and (A/'source').read_text().splitlines()==a['sourceLines'] and a['sourceLines'][0]==HEAD;assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if k.startswith('external-'):assert (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');v=read(B/'native.json');prior=read(A/'result.json');assert (prior['source'],prior['key'])==(HEAD,k);old=audit(o,'hydration');assert old==prior['candidate'];r=audit(v,'hydration',o);e=root_receipts(v)
first=e['firstActualSeat'];n=sum(d['tick']<(first['tick']if first else v['days'][-1]['tick']+1)for d in o['days']);prefix=o['days'][:n]==v['days'][:n];assert prefix
copy=dict(v);copy.pop('r296');raw_equal=copy==o
if not first:assert raw_equal
result={'source':os.environ['GITHUB_SHA'],'key':k,'previousR295':old,'historicalStockOriginalR295Context':prior['oldArchived'],'historicalR293OriginalR295Context':prior['previousR293'],'historicalR294OriginalR295Context':prior['previousR294'],'candidate':r,'actualRootSeatReceipts':e,'oldEarlyChildCauses':early(o),'candidateEarlyChildCauses':early(v),'completeDaysBeforeActualFirstSeat':n,'rawCompleteDayPrefixEqual':prefix,'wholeRawAfterRemovingOnlyNewObserverEqual':raw_equal,'noDeployment':True}
(B/'result.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
