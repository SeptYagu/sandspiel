"""Exact prior actual R295 comparison and new physical visible-root-seat receipts."""
from pathlib import Path
import sys,os,json,hashlib,collections
sys.path.insert(0,str(Path('experiments/whole-seed-saturated-cap-r295').resolve()))
from audit import audit
D=9600;dg=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());L=read(Path('experiments/hydrated-resting-litter-root-r297/prior-lock.json'))
EXACT='7bf54175661eeaeaf5ec30178f5b7c223b7862e6';WORKFLOW=os.environ['GITHUB_SHA']
HEAD='f07b68c2e1d9bbc10fb193e2148ec5ed0c1eb057'
def seal(p):
 a={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in a and not Path(n).is_absolute()and '..'not in Path(n).parts and dg((p/n).read_bytes())==h;a[n]=h
 assert set(a)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return a

def root_receipts(v):
 I={x[0]:x for x in v['initialSeeds']};M={x[0]:x for x in v['originalParents']};F={x[1]:x for x in M.values()};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']};rows=v['r297'];seen_seed=set();seen_child=set();move=[];changed=[];classes=collections.Counter();routes=collections.Counter();causes=collections.Counter();g1=[];f0=[];rejected=collections.Counter()
 for r in rows:
  i,j,t,s,c=[r[k]for k in ('source','bed','tick','seed','child')];assert i+1==j and c>s and s not in seen_seed and c not in seen_child;seen_seed.add(s);seen_child.add(c)
  pre,pb,source,bed,floor=[r[k]for k in ('pre_seed','pre_bed','source_cell','bed_cell','floor_cell')];assert (pre['species'],pb['species'],r['paid_w'],r['paid_n'],source['species'],source['ra'],bed['species'])==('Seed','Organic',1,1,'Plant',55,'Organic')
  w,n=pb['ra']&15,pb['ra']>>4;assert w>0 and n>0 and bed['ra']==((n-1)<<4)|(w-1) and bed['rb']==pb['rb'];assert source['rb']==(((pre['rb']>>4)+1)<<4)|((pre['rb']&15)+1)
  common=bed['ra']==0 and not any(r['claims']) and any(r['lateral_open']) and not r['destination_hazard'];old=common and floor is not None and floor['species']=='Soil'
  lower=r['floor_below_cell'];hydrated=(source['rb']&15)>=3;resting=floor is not None and(floor['species']=='Soil' or(floor['species']=='Organic' and floor['ra']>>4>0 and(lower is None or lower['species']not in('Empty','Fungus'))))
  eligible=common and hydrated and resting;assert (r['hydrated'],r['resting'],r['original_firm_eligible'],r['eligible'],r['moved'])==(hydrated,resting,old,eligible,eligible)
  if old!=eligible:changed.append(r)
  if not eligible:
   for key,cond in [('unspent',bed['ra']!=0),('noRestingGround',not resting),('belowHalfWater',not hydrated),('existingClaim',any(r['claims'])),('sealed',not any(r['lateral_open'])),('hazard',r['destination_hazard'])]:rejected[key]+=bool(cond)
  moved=r['after_bed']if eligible else r['after_source'];retained=r['after_source']if eligible else r['after_bed'];assert all(moved[k]==source[k]and retained[k]==bed[k]for k in ('species','ra','rb'));assert r['after_stamp']==r['stamp'] and r['actual_position']==(j if eligible else i);assert (r['after_source_heat'],r['after_bed_heat'])==((r['bed_heat'],r['source_heat'])if eligible else(r['source_heat'],r['bed_heat']))
  if s in I:assert I[s][2]==[t,'Germinated'] and F[s][:3]==[c,s,t] and F[s][3]==r['child_finish'];cls='F0'
  elif s in S:assert S[s][3]==[t,'Germinated'] and G[s][:3]==[c,s,t] and G[s][3]==r['child_finish'];cls='directG1'
  else:cls='other'
  if r['child_finish']is not None:assert r['child_finish'][0]>=t
  if not eligible:continue
  move.append(r);classes[cls]+=1;routes[floor['species']]+=1;causes[(r['child_finish'][1]if r['child_finish']else'Alive')]+=1
  if cls=='directG1':g1.append(s)
  if cls=='F0':f0.append(c)
 def children(ids):return {'germinated':len(ids),'rooted7':sum(bool(G[k][4]and G[k][4][0])for k in ids),'edible7':sum(bool(G[k][4]and G[k][4][1])for k in ids),'endAlive':sum(G[k][3]is None for k in ids),'detachedBeforeOwnDay1':sum(bool(G[k][3]and G[k][3][0]-G[k][2]<D and G[k][3][1]=='Detached')for k in ids)}
 return {'actualPaidLitterBirths':len(rows),'actualRootSeats':len(move),'actualMovedByLineage':dict(classes),'actualMovedByFloor':dict(routes),'actualChangedAdmissionCount':len(changed),'actualNewRestingOrganicAdmits':sum(r['moved']and not r['original_firm_eligible']for r in changed),'actualDeniedOldLowWaterSeats':sum(not r['moved']and r['original_firm_eligible']for r in changed),'firstActualGateChange':min(changed,key=lambda r:r['tick'],default=None),'actualMovedWholeFates':dict(causes),'ineligibleReasonCountsNotAdditive':dict(rejected),'actualMovedDirectG1':children(g1),'actualMovedF0Own7Rooted':sum(bool(v['r293FounderAge7'].get(str(i),[False])[0])for i in f0),'actualMovedF0Own7Edible':sum(bool(v['r293FounderAge7'].get(str(i),[False,False])[1])for i in f0),'firstActualSeat':min(move,key=lambda x:x['tick'],default=None)}

def early(v):return dict(collections.Counter(g[3][1]for g in v['realGerminatedDirectChildren']if g[3]and g[3][0]-g[2]<D))
k=sys.argv[1]
if k=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];sig=None
 for k in L:
  p=A/('r297c-field-'+k);seal(p);assert (p/'workflow-head').read_text().strip()==WORKFLOW and read(p/'verified-original-evidence.json')['originalFullNativeFailureRetained'];r=read(p/'result.json');v=read(p/'native.json');assert (r['source'],r['key'])==(EXACT,k) and r['candidate']==audit(v,'hydration') and r['actualRootSeatReceipts']==root_receipts(v)
  h=(p/'binary.sha256').read_bytes();sig=h if sig is None else sig;assert h==sig;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':EXACT,'workflowHead':WORKFLOW,'originalFullNativeFailureRetained':True,'researchOnlyNoFormalPass':True,'oneActualNativeBinarySHA':sig.decode().strip(),'actualNewFields':6,'actualPreviousR296Fields':6,'noNewHistoricalRuns':True,'normalAgeTrueResourcesLineage':True,'noDeployment':True,'cases':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);assert (B/'workflow-head').read_text().strip()==WORKFLOW;proof=read(B/'verified-original-evidence.json');assert proof['workflowHead']==WORKFLOW and proof['exactNativeSource']==EXACT and proof['originalFullNativeFailureRetained'] and not proof['formalFullNativePass'];a=L[k];assert seal(A)==a['members'] and (A/'source').read_text().splitlines()==a['sourceLines'] and a['sourceLines'][0]==HEAD;assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if k.startswith('external-'):assert (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');v=read(B/'native.json');prior=read(A/'result.json');assert (prior['source'],prior['key'])==(HEAD,k);old=audit(o,'hydration');assert old==prior['candidate'];r=audit(v,'hydration',o);e=root_receipts(v)
first=e['firstActualGateChange'];n=sum(d['tick']<(first['tick']if first else v['days'][-1]['tick']+1)for d in o['days']);prefix=o['days'][:n]==v['days'][:n];assert prefix
oldcopy=dict(o);oldcopy.pop('r296');newcopy=dict(v);newcopy.pop('r297');raw_equal=newcopy==oldcopy
if not first:assert raw_equal
linked=None
if first:
 oldr=[x for x in o['r296']if (x['tick'],x['source'],x['seed'],x['child'])==(first['tick'],first['source'],first['seed'],first['child'])];assert len(oldr)==1;linked=oldr[0]
 # The exact first new admission/rejection occurs on an identical real paid birth, before either world diverges.
 for key in ('pre_seed','pre_bed','paid_w','paid_n','source_cell','bed_cell','floor_cell','source_heat','bed_heat','stamp','claims','lateral_open','destination_hazard'):assert linked[key]==first[key]
 assert linked['moved']==first['original_firm_eligible']!=first['moved']
result={'source':EXACT,'workflowHead':WORKFLOW,'originalFullNativeFailureRetained':True,'researchOnlyNoFormalPass':True,'key':k,'previousR296':old,'historicalR295OriginalR296Context':prior['previousR295'],'historicalStockOriginalR296Context':prior['historicalStockOriginalR295Context'],'historicalR293OriginalR296Context':prior['historicalR293OriginalR295Context'],'historicalR294OriginalR296Context':prior['historicalR294OriginalR295Context'],'candidate':r,'actualRootSeatReceipts':e,'oldFirstChangedGateMatchedReceipt':linked,'oldEarlyChildCauses':early(o),'candidateEarlyChildCauses':early(v),'completeDaysBeforeActualFirstGateChange':n,'rawCompleteDayPrefixEqual':prefix,'wholeRawAfterRemovingOnlyRootObserverEqual':raw_equal,'noDeployment':True}
(B/'result.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
