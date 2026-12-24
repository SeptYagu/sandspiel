"""Exact old first 12 real days and true whole-original root-loss provenance, no behavior pass claim."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,re,sys
root,out,oldroot=map(Path,sys.argv[1:]);base='3704d79955030cc188ad031eafab149bd6c24a2c';hashb=lambda b:sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());canon=lambda x:hashb(json.dumps(x,sort_keys=True,separators=(',',':')).encode());
lock=read(Path(__file__).with_name('old-lock.json'));assert set(lock)=={'300-s1','300-s2','450-s1','450-s2'}
def seal(d,head=None,parent=base):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h) and not Path(n).is_absolute() and '..'not in Path(n).parts and n not in m;assert hashb((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={p.relative_to(d).as_posix() for p in d.rglob('*')if p.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],parent]
def raw(t,k):return [l[len(k)+1:]for l in t.splitlines()if l.startswith(k+' ')]
def one(t,k):r,=raw(t,k);return json.loads(r)
seal(root);assert (root/'observer-source').read_text().splitlines()==['85c92bba3a6373ce297ad3c9f929e67a9bceb1c3','2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'];assert 'test result: ok. 1 passed; 0 failed' in (root/'guard.log').read_text() and 'actual regular eaten basal tissue' in (root/'guard.log').read_text();results=[];sums={a:Counter()for a in ('near','nearwet')};tot={a:0 for a in sums};parts={a:Counter()for a in sums}
for c in sorted(lock):
 d=root/'cases'/c;q=oldroot/('r274-'+c);seal(q,'85c92bba3a6373ce297ad3c9f929e67a9bceb1c3','b8aa15a7b5a40d67770dd7a12ae2c9c56e985974')
 rr={}
 for a in ('near','nearwet'):
  l=lock[c][a];b=(q/(a+'.log')).read_bytes();assert hashb(b)==l['fileSha'];old=b.decode();new=(d/(a+'.log')).read_text();o=one(old,'WET_BANK_NATIVE_OPEN');n=one(new,'WET_BANK_NATIVE_OPEN');assert n==o and n['initialState']==l['initial']and all(n['meta'][k]==l[k]for k in ('cells','temperature','rngSeed','start'))
  od=raw(old,'WET_BANK_NATIVE_DAY');nd=raw(new,'WET_BANK_NATIVE_DAY');assert len(od)==43 and len(nd)==13 and nd==od[:13] and [hashb(x.encode())for x in nd]==l['days'];days=list(map(json.loads,nd));assert [v['day']for v in days]==list(range(13));assert all(v['budget']==n['nativeBudget']and sum(v['waterPhases'])==v['budget'][0]for v in days)
  cut=n['start']+12*9600;oldf=one(old,'WET_BANK_NATIVE_FATES')['openingPlants'];known=[]
  for x in oldf:
   if x['born']>cut:continue
   y=dict(x);y['finish']=x['finish']if x['finish']and x['finish'][0]<=cut else None;y['alive']=y['finish']is None;known.append(y)
  f=one(new,'WET_BANK_NATIVE_FATES')['openingPlants'];assert f==known and canon(f)==l['fatesDigest'];assert one(new,'WET_BANK_NATIVE_CLOSED')['end']==cut
  assert one(new,'WET_BANK_NATIVE_RESIDUAL')==[] # exact early ordinary R274 opening has no later residual source in this run
  trace=one(new,'WET_BANK_SUPPORT_TRACE');term=trace['terminal'];actual={x['id']:x for x in f if x['born']<=n['start']+4*9600 and x['finish']and x['finish'][1]=='Detached'};assert sorted(actual)==sorted(l['actualEarlyDetachedIDs'])==sorted(v['owner']for v in term);assert len(term)==len(actual)
  own=trace['ownerTraces'];assert len(own)==trace['tracked'];assert sum(len(v['departures'])for v in own.values())==trace['actualDepartureEvents'];assert sum(len(v['losses'])for v in own.values())==trace['actualOwnTissueLossEvents'];assert trace['originalOpening']==n['meta']['stock']['grass']+n['meta']['stock']['tree']+n['meta']['stock']['fungi']
  ct=Counter();part=Counter();
  for t in term:
   k=t['owner'];f0=actual[k];assert t['seed']==f0['openingSeed'] and t['birth']==f0['born']and t['tick']==f0['finish'][0] and str(k)in own;last=t['last_rooted'];before=t['before_death'];assert before is not None and before['tick']==t['tick']and before['engine_rooted']==0 and not before['contacts'] and before['parts']>=1;part[str(before['parts'])]+=1;label=t['classification'];m=t['matching'];lss=t['prior_losses']
   if last:
    assert last['engine_rooted']>0 and last['seq']<before['seq'];contacts={(x['root'],x['root_stamp'],x['substrate'])for x in last['contacts']};assert len(contacts)==len(last['contacts']);last_roots={(x['root'],x['root_stamp'])for x in last['contacts']}
    hits=set();
    for x in m:
     p=(x['root'],x['root_stamp'],x['src']);assert p in contacts and p not in hits;hits.add(p);assert x in own[str(k)]['departures']and x['owner']==k and last['seq']<x['seq']<before['seq']and x['root_remains']and [x['root'],x['root_stamp']]in before['tissues'];assert x['substrate_cell']['species']in ('Soil','Organic')and x['destination']['species']==x['substrate_cell']['species']and x['replacement']['species']not in ('Soil','Organic')
    for x in lss:
     assert x in own[str(k)]['losses']and x['owner']==k and last['seq']<x['seq']<before['seq'] and (x['index'],x['stamp'])in last_roots and [x['index'],x['stamp']]not in before['tissues']and x['cause']!='Detached'
    if contacts and len(hits)==len(contacts):expect='all_last_direct_substrate_departures_observed'
    elif contacts and len(lss)==len(contacts):expect='all_last_direct_tissues_removed_observed'
    elif hits or lss:expect='partial_direct_contact_loss_observed'
    elif not contacts:expect='previous_engine_rooted_without_own_direct_contact'
    else:expect='unresolved_direct_contact_loss'
   else:
    assert not m and not lss;expect='no_prior_rooted_observation'
   assert label==expect;ct[label]+=1
  assert sum(ct.values())==len(actual);sums[a].update(ct);tot[a]+=len(actual);parts[a].update(part);rr[a]={'trueEarlyDetached':len(actual),'classification':dict(ct),'partsAtPreDeath':dict(part),'actualDepartureEvents':trace['actualDepartureEvents'],'actualOwnTissueLossEvents':trace['actualOwnTissueLossEvents'],'trackedOriginals':trace['tracked'],'actualTerminalRecords':term,'exact13DailyRows':True,'exactCompletePriorEndpointsAtDay12':True}
 results.append({'case':c,'arms':rr})
report={'source':os.environ['GITHUB_SHA'],'inputOriginalOfficialRun':51580844671,'cases':results,'newActualTwelveDayWorlds':8,'allHistorical13RowsExact':True,'allActualEarlyWholeDetachedIdentitiesExact':True,'actualEarlyDetachedTotals':tot,'classificationSums':{a:dict(v)for a,v in sums.items()},'partsAtPreDeath':{a:dict(v)for a,v in parts.items()},'testOnlyNoBehaviorChange':True,'notReleaseCandidate':True};assert tot=={'near':26,'nearwet':51};(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print('Truthful actual root support provenance',report['classificationSums'],'original exact',tot)
