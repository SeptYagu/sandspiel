"""Separate actual hydration-only firm Soil factor against both immutable real predecessors."""
from pathlib import Path
import sys,os,json,hashlib,collections
sys.path.insert(0,str(Path('experiments/whole-seed-saturated-cap-r295').resolve()))
from audit import audit
D=9600;dg=lambda b:hashlib.sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());L=read(Path(__file__).with_name('prior-lock.json'))
EXACT=os.environ['GITHUB_SHA'];OLD='f07b68c2e1d9bbc10fb193e2148ec5ed0c1eb057';MIXED='7bf54175661eeaeaf5ec30178f5b7c223b7862e6';MIXED_WORKFLOW='6473b853d7a7259ca36336bf0d7ecb2dd6c49d53'
def seal(p):
 a={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in a and not Path(n).is_absolute()and '..'not in Path(n).parts and dg((p/n).read_bytes())==h;a[n]=h
 assert set(a)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return {**a,'evidence.sha256':dg((p/'evidence.sha256').read_bytes())}

def root_receipts(v):
 I={x[0]:x for x in v['initialSeeds']};M={x[0]:x for x in v['originalParents']};F={x[1]:x for x in M.values()};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']};rows=v['r299'];seen_seed=set();seen_child=set();move=[];changed=[];changed_mixed=[];classes=collections.Counter();routes=collections.Counter();causes=collections.Counter();g1=[];f0=[];rejected=collections.Counter()
 for r in rows:
  i,j,t,s,c=[r[k]for k in ('source','bed','tick','seed','child')];assert i+1==j and c>s and s not in seen_seed and c not in seen_child;seen_seed.add(s);seen_child.add(c)
  pre,pb,source,bed,floor=[r[k]for k in ('pre_seed','pre_bed','source_cell','bed_cell','floor_cell')];assert (pre['species'],pb['species'],r['paid_w'],r['paid_n'],source['species'],source['ra'],bed['species'])==('Seed','Organic',1,1,'Plant',55,'Organic')
  w,n=pb['ra']&15,pb['ra']>>4;assert w>0 and n>0 and bed['ra']==((n-1)<<4)|(w-1) and bed['rb']==pb['rb'];assert source['rb']==(((pre['rb']>>4)+1)<<4)|((pre['rb']&15)+1)
  common=bed['ra']==0 and not any(r['claims']) and any(r['lateral_open']) and not r['destination_hazard'];old=common and floor is not None and floor['species']=='Soil'
  lower=r['floor_below_cell'];hydrated=(source['rb']&15)>=3;resting=floor is not None and(floor['species']=='Soil' or(floor['species']=='Organic' and floor['ra']>>4>0 and(lower is None or lower['species']not in('Empty','Fungus'))))
  mixed=common and hydrated and resting;eligible=old and hydrated;assert (r['hydrated'],r['resting'],r['original_firm_eligible'],r['prior_r297_eligible'],r['eligible'],r['moved'])==(hydrated,resting,old,mixed,eligible,eligible)
  if old!=eligible:changed.append(r)
  if mixed!=eligible:changed_mixed.append(r)
  if not eligible:
   for key,cond in [('unspent',bed['ra']!=0),('nonSoilGround',floor is None or floor['species']!='Soil'),('belowHalfWater',not hydrated),('existingClaim',any(r['claims'])),('sealed',not any(r['lateral_open'])),('hazard',r['destination_hazard'])]:rejected[key]+=bool(cond)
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
 return {'actualPaidLitterBirths':len(rows),'actualRootSeats':len(move),'actualMovedByLineage':dict(classes),'actualMovedByFloor':dict(routes),'actualChangedAdmissionCountVsOld':len(changed),'actualOrganicAdmissionsNotAppliedInSeparateArm':len(changed_mixed),'firstActualMixedGateChange':min(changed_mixed,key=lambda r:r['tick'],default=None),'actualDeniedOldLowWaterSeats':sum(not r['moved']and r['original_firm_eligible']for r in changed),'firstActualGateChange':min(changed,key=lambda r:r['tick'],default=None),'actualMovedWholeFates':dict(causes),'ineligibleReasonCountsNotAdditive':dict(rejected),'actualMovedDirectG1':children(g1),'actualMovedF0Own7Rooted':sum(bool(v['r293FounderAge7'].get(str(i),[False])[0])for i in f0),'actualMovedF0Own7Edible':sum(bool(v['r293FounderAge7'].get(str(i),[False,False])[1])for i in f0),'firstActualSeat':min(move,key=lambda x:x['tick'],default=None)}

def early(v):return dict(collections.Counter(g[3][1]for g in v['realGerminatedDirectChildren']if g[3]and g[3][0]-g[2]<D))
def same_prefix(v,o,first,oldobserver,oldfield):
 n=sum(d['tick']<(first['tick']if first else v['days'][-1]['tick']+1)for d in o['days'])
 prefix=o['days'][:n]==v['days'][:n];assert prefix
 oc=dict(o);oc.pop(oldobserver);nc=dict(v);nc.pop('r299');raw_equal=oc==nc
 linked=None
 if not first:assert raw_equal
 else:
  oldr=[r for r in o[oldobserver]if (r['tick'],r['source'],r['seed'],r['child'])==(first['tick'],first['source'],first['seed'],first['child'])];assert len(oldr)==1;linked=oldr[0]
  check=('pre_seed','pre_bed','paid_w','paid_n','source_cell','bed_cell','floor_cell','source_heat','bed_heat','stamp','claims','lateral_open','destination_hazard')
  for key in check:assert linked[key]==first[key]
  if oldobserver=='r297':assert linked['floor_below_cell']==first['floor_below_cell']
  assert linked['moved']==first[oldfield]!=first['moved']
 return {'completeDaysBeforeActualFirstGateChange':n,'rawCompleteDayPrefixEqual':prefix,'wholeRawAfterRemovingOnlyRootObserverEqual':raw_equal,'oldFirstChangedGateMatchedReceipt':linked}
k=sys.argv[1]
if k=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];sig=None
 for k in L:
  p=A/('r299-field-'+k);seal(p);r=read(p/'result.json');v=read(p/'native.json');assert (r['source'],r['key'])==(EXACT,k) and r['candidate']==audit(v,'hydration') and r['actualRootSeatReceipts']==root_receipts(v)
  h=(p/'binary.sha256').read_bytes();sig=h if sig is None else sig;assert h==sig;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':EXACT,'oneActualNativeBinarySHA':sig.decode().strip(),'actualNewFields':6,'actualPreviousR296Fields':6,'actualPreviousR297cFields':6,'originalR297FullNativeFailureRetainedSeparately':True,'noNewHistoricalRuns':True,'normalAgeTrueResourcesLineage':True,'noDeployment':True,'cases':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,C,B=map(Path,sys.argv[2:]);a=L[k]
for key,d in [('old',A),('mixed',C)]:
 assert seal(d)==a[key]['members'] and (d/'source').read_text().splitlines()==a[key]['sourceLines']
 assert (d/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 if k.startswith('external-'):assert(d/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
assert a['old']['sourceLines'][0]==OLD and a['mixed']['sourceLines'][0]==MIXED
o=read(A/'native.json');c=read(C/'native.json');v=read(B/'native.json');lo=read(A/'result.json');lc=read(C/'result.json')
assert (lo['source'],lo['key'])==(OLD,k);assert (lc['source'],lc['key'],lc['workflowHead'])==(MIXED,k,MIXED_WORKFLOW) and lc['originalFullNativeFailureRetained'] and lc['researchOnlyNoFormalPass']
old=audit(o,'hydration');mixed=audit(c,'hydration',o);assert old==lo['candidate'] and mixed==lc['candidate']
new=audit(v,'hydration',o);assert new==audit(v,'hydration',c);e=root_receipts(v)
rel1=same_prefix(v,o,e['firstActualGateChange'],'r296','original_firm_eligible')
rel2=same_prefix(v,c,e['firstActualMixedGateChange'],'r297','prior_r297_eligible')
result={'source':EXACT,'key':k,'previousR296':old,'previousR297c':mixed,'historicalR295OriginalR296Context':lc['historicalR295OriginalR296Context'],'historicalStockOriginalR296Context':lc['historicalStockOriginalR296Context'],'historicalR293OriginalR296Context':lc['historicalR293OriginalR296Context'],'historicalR294OriginalR296Context':lc['historicalR294OriginalR296Context'],'candidate':new,'actualRootSeatReceipts':e,'againstOriginalR296':rel1,'againstOriginalR297c':rel2,'oldEarlyChildCauses':early(o),'mixedEarlyChildCauses':early(c),'candidateEarlyChildCauses':early(v),'noDeployment':True,'originalR297NativeFailureRetainedSeparately':True}
(B/'result.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
