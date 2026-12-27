#!/usr/bin/env python3
"""Verify actual controlled native outputs, preserving all non-motion controls."""
import json,sys,copy,collections
from pathlib import Path
def parse(path):
 ret={};g={}
 for l in Path(path).read_text().splitlines():
  for prefix,d in [('ACTUAL_LITTER_FOLLOW_CONTROL ',ret),('ACTUAL_LITTER_FOLLOW_GERMINATED ',g)]:
   if prefix in l:
    x=json.loads(l.split(prefix,1)[1]);key=(x['case'],x['seed'])if'case'in x else x['seed'];assert key not in d;d[key]=x
 assert len(ret)==19*32 and len(g)==64
 return ret,g
def verify_receipt(r,owner=None):
 i,j,k=(r[t]for t in ['bodyFrom','bedFrom','bedTo']);assert j==i+1 and k==j+1 and r['bodyTo']==j
 assert r['bodyBefore']['cell'][0]==11 and r['bedBefore']['cell'][0]==23 and r['destinationBefore']['cell'][0]==0
 assert r['bodyAfter']['cell'][:3]==r['bodyBefore']['cell'][:3] and r['bedAfter']['cell'][:3]==r['bedBefore']['cell'][:3]
 assert r['vacatedBodyAfter']['cell'][0]==0 and r['vacatedBodyAfter']['birthStamp']==0
 for a,b in [('bodyAfter','bodyBefore'),('bedAfter','bedBefore')]:
  for k in ['temperature','birthStamp','owner']:assert r[a][k]==r[b][k]
 assert r['vacatedBodyAfter']['temperature']==r['destinationBefore']['temperature']
 assert r['individualBefore']==r['individualAfter'] and r['individualBefore']['finish'] is None
 assert r['rngBefore']==r['rngAfter'] and r['sharedBefore']==r['sharedAfter']
 if owner is not None:assert r['owner']==owner
 return r['owner']
if __name__=="__main__":
 off,go=parse(sys.argv[1]);on,gn=parse(sys.argv[2]);assert set(off)==set(on)and set(go)==set(gn)
 preserved=0;carried=0;root_gain=0;expiry=0;rows=[]
 for key,a in sorted(off.items()):
  b=on[key];case,seed=key;assert not a['enabled'] and b['enabled'] and a['before']==b['before'] and not a['actualMoves']
  should=case in (0,1,2,3,4,5,14,17)
  assert len(b['actualMoves'])==int(should)
  assert a['afterMove']['stock']==b['afterMove']['stock']==a['before']['stock']==b['afterRoot']['stock']==a['afterRoot']['stock']
  if not should:
   assert a['afterMove']==b['afterMove'] and a['afterRoot']==b['afterRoot'];preserved+=1
  else:
   r=b['actualMoves'][0];owner=verify_receipt(r)
   i,j,k=(b[t]for t in ['body','bed','dest']);assert (i,j,k)==(r['bodyFrom'],r['bedFrom'],r['bedTo'])
   expected=copy.deepcopy(a['afterMove']);c=expected['cells'];oldbody=c[i].copy();oldvac=c[j].copy()
   assert oldbody[0]==11 and oldvac[0]==0
   c[i]=oldvac;c[j]=oldbody[:3]+[oldvac[3]]
   for key2 in ['birth','temperature']:
    v=expected[key2];v[i],v[j]=v[j],v[i]
   v=expected['trial']['positions'];v[i],v[j]=v[j],v[i]
   assert expected==b['afterMove']
   ao=a['afterRoot']['trial']['records'][owner];bo=b['afterRoot']['trial']['records'][owner]
   assert ao['finish'][1]=='Detached'
   if case==17:assert bo['finish'][1]=='Expired';expiry+=1
   else:assert bo['finish'] is None;root_gain+=1
   carried+=1
  rows.append(dict(case=case,seed=seed,actualCarry=should,fullControlUnchanged=not should))
 assert (preserved,carried,root_gain,expiry)==(11*32,8*32,7*32,32)
 germ=[]
 for seed,a in sorted(go.items()):
  b=gn[seed];assert not a['enabled'] and b['enabled'] and a['original']==b['original']
  assert not a['actualMoves'] and len(b['actualMoves'])==3
  id=a['plantId'];assert id==b['plantId'] and a['originalSeedId']==b['originalSeedId']
  orig=a['original']['trial']['records'];assert orig[id]['parent']==a['originalSeedId'] and orig[a['originalSeedId']]['finish'][1]=='Germinated'
  assert a['afterMove']['trial']['records']==b['afterMove']['trial']['records']==orig
  assert a['afterRoot']['stock']==b['afterRoot']['stock']==a['original']['stock']
  last=None
  for r in b['actualMoves']:
   verify_receipt(r,id)
   if last:assert r['bodyFrom']==last['bodyTo'] and r['bodyBefore']['birthStamp']==last['bodyAfter']['birthStamp'] and r['individualBefore']==last['individualAfter']
   last=r
  assert a['afterRoot']['trial']['records'][id]['finish'][1]=='Detached' and b['afterRoot']['trial']['records'][id]['finish'] is None
  germ.append(dict(seed=seed,realSeed=a['originalSeedId'],realPlant=id,actualBodyTransfers=3,offDetached=True,onRootedAlive=True))
 print(json.dumps(dict(scope='actual native controls: no field outcome or formal acceptance implied',pairedControls=len(rows),negativeControlsFullParity=preserved,
  actualSingleMoves=carried,actualLiveAfterRootOld=0,actualLiveAfterRootNew=root_gain,actualExpiredDespiteMotion=expiry,
  actualTrueSeedGerminationPairs=len(germ),actualThreeStepBodyMoves=3*len(germ),actualTrueGerminatedOldDetached=len(germ),actualTrueGerminatedNewRooted=len(germ),rows=rows,germinated=germ),indent=2))
