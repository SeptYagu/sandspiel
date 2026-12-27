#!/usr/bin/env python3
"""Validate actual paired native Soil controls and distinguish true original motion."""
import json,sys,copy,collections
from pathlib import Path
def verify_receipt(r,h):
 i,b,d,k=(r[t]for t in ('bodyFrom','bedFrom','bodyTo','bedTo'))
 dx=r['dx'];assert dx in(-1,0,1)and b==i+1 and d==b+dx*h and k==d+1
 assert r['bodyBefore']['cell'][0]==11 and r['bedBefore']['cell'][0]==22
 assert r['bedDestinationBefore']['cell'][0]==0
 assert dx==0 or r['bodyDestinationBefore']['cell'][0]==0
 assert r['bodyAfter']['cell'][:3]==r['bodyBefore']['cell'][:3] and r['bedAfter']['cell'][:3]==r['bedBefore']['cell'][:3]
 assert r['vacatedBodyAfter']['cell'][0]==0 and r['vacatedBodyAfter']['birthStamp']==0
 for a,c in (('bodyAfter','bodyBefore'),('bedAfter','bedBefore')):
  for q in ('temperature','birthStamp','owner'):assert r[a][q]==r[c][q]
 assert r['vacatedBodyAfter']['temperature']==r['bedDestinationBefore'if dx==0 else'bodyDestinationBefore']['temperature']
 if dx!=0:assert r['originalBedAfter']['cell'][0]==0 and r['originalBedAfter']['temperature']==r['bedDestinationBefore']['temperature']
 assert r['individualBefore']==r['individualAfter'] and r['individualBefore']['finish'] is None
 assert r['rngAfterOriginalDirectionBeforeMoves']==r['rngAfter'] and r['sharedBefore']==r['sharedAfter']
 return r['owner']
def transfer_expected(old,body,dest,clk):
 r=copy.deepcopy(old);c=r['cells'];a=c[body].copy()
 assert a[0]==11 and c[dest][0]==0;c[body]=[0,0,0,clk];c[dest]=a[:3]+[clk]
 for key in ('birth','temperature'):
  v=r[key];v[body],v[dest]=v[dest],v[body]
 v=r['trial']['positions'];v[body],v[dest]=v[dest],v[body]
 return r
def parse(path):
 ret={};g={}
 for l in Path(path).read_text().splitlines():
  for prefix,d in [('ACTUAL_SOIL_FOLLOW_CONTROL ',ret),('ACTUAL_SOIL_FOLLOW_GERMINATED ',g)]:
   if prefix in l:
    x=json.loads(l.split(prefix,1)[1]);key=(x['case'],x['seed'])if'case'in x else x['seed'];assert key not in d;d[key]=x
 assert len(ret)==26*32 and len(g)==64
 return ret,g
if __name__=='__main__':
 off,go=parse(sys.argv[1]);on,gn=parse(sys.argv[2]);assert set(off)==set(on)and set(go)==set(gn)
 rows=[];directions=collections.Counter();negative=0;root_gain=0;expiry=0;preserved_organic=0;blocked_choice=collections.Counter()
 for key,a in sorted(off.items()):
  b=on[key];case,seed=key
  assert not a['enabled']and b['enabled']and a['before']==b['before']and not a['actualMoves']
  assert a['actualBedDestination']==b['actualBedDestination']and a['physicalEligible']==b['physicalEligible']
  assert a['afterMove']['random']==b['afterMove']['random']
  assert a['afterMove']['stock']==b['afterMove']['stock']==a['before']['stock']==b['afterRoot']['stock']==a['afterRoot']['stock']
  should=a['physicalEligible'];assert len(b['actualMoves'])==int(should)
  if not should:
   assert a['afterMove']==b['afterMove']and a['afterRoot']==b['afterRoot'];negative+=1
   blocked_choice[case]+=1
   if case==23:assert b['afterRoot']['cells'][b['bed']][0]==11;preserved_organic+=1
  else:
   r=b['actualMoves'][0];owner=verify_receipt(r,a['h'])
   assert r['bodyFrom']==a['body']and r['bedFrom']==a['bed']and r['bedTo']==a['actualBedDestination']
   assert r['rngAfter']==a['afterMove']['random']
   clk=a['afterMove']['cells'][r['bedTo']][3]
   assert transfer_expected(a['afterMove'],r['bodyFrom'],r['bodyTo'],clk)==b['afterMove']
   directions[r['dx']]+=1
   ao=a['afterRoot']['trial']['records'][owner];bo=b['afterRoot']['trial']['records'][owner]
   assert ao['finish'][1]=='Detached'
   if case==20:assert bo['finish'][1]=='Expired';expiry+=1
   else:assert bo['finish']is None;root_gain+=1
  rows.append(dict(case=case,seed=seed,actualOldBedDestination=a['actualBedDestination'],actualCarry=should,
     actualDirection=b['actualMoves'][0]['dx']if should else None,unchanged=not should))
 assert len(rows)==sum(directions.values())+negative and all(directions[x]>0 for x in(-1,0,1)) and preserved_organic==32 and expiry==32
 # Verify independently each actual original seed germ and both movement receipts.
 g=[];gd=collections.Counter()
 for seed,a in sorted(go.items()):
  b=gn[seed];assert a['original']==b['original']and not a['actualFirst']and not a['actualSecond']
  assert a['firstDestination']==b['firstDestination']and a['rootSeed']==b['rootSeed']and a['plantId']==b['plantId']
  assert len(b['actualFirst'])==len(b['actualSecond'])==1
  r=b['actualFirst'][0];s=b['actualSecond'][0];id=a['plantId'];assert verify_receipt(r,8)==verify_receipt(s,8)==id and r['dx']in(-1,1) and s['dx']==0
  assert r['bodyTo']==s['bodyFrom']and r['bedTo']==s['bedFrom']and r['individualAfter']==s['individualBefore'] and r['bodyAfter']['birthStamp']==s['bodyBefore']['birthStamp']
  records=a['original']['trial']['records'];assert records[id]['parent']==a['rootSeed']and records[a['rootSeed']]['finish'][1]=='Germinated'
  assert transfer_expected(a['afterFirst'],r['bodyFrom'],r['bodyTo'],a['afterFirst']['cells'][r['bedTo']][3])==b['afterFirst']
  expected=transfer_expected(a['afterMove'],r['bodyFrom'],r['bodyTo'],a['afterFirst']['cells'][r['bedTo']][3])
  expected=transfer_expected(expected,s['bodyFrom'],s['bodyTo'],a['afterMove']['cells'][s['bedTo']][3])
  assert expected==b['afterMove']
  assert a['afterMove']['trial']['records']==b['afterMove']['trial']['records']==records
  assert a['afterRoot']['stock']==b['afterRoot']['stock']==a['original']['stock']
  assert a['afterRoot']['trial']['records'][id]['finish'][1]=='Detached'and b['afterRoot']['trial']['records'][id]['finish']is None
  gd[r['dx']]+=1;g.append(dict(seed=seed,realSeed=a['rootSeed'],realPlant=id,actualFirstDirection=r['dx'],actualTwoMoves=True))
 assert gd[-1]>0 and gd[1]>0
 print(json.dumps(dict(scope='actual native controls only, no field effect asserted',pairedControls=len(rows),negativeFullPhysicalParity=negative,
   actualMovesByDirection=dict(directions),actualOldDetachedNewRooted=root_gain,actualExpiredStillExpired=expiry,
   earlierOrganicPhysicalControlsPreserved=preserved_organic,actualNegativeByClass=dict(blocked_choice),
   actualRealGerminationPairs=len(g),actualTwoTrueMovesPerGermination=2*len(g),actualGerminationDiagonalByDirection=dict(gd),rows=rows,germinated=g),indent=2))
