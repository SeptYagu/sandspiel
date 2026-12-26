"""Actual producer root payment on original R344 positive consumer mechanism; two immutable old fields."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-root')")
q={'__file__':str(Q),'__name__':'r347_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['a701406cdb6dcfcef0eb47c0a3116724586bc359','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='be46f510d0292992b432dbfca3a2df16abd982c10fb5ec79ebd3de2372d768d8'
seals={'grassland':'8a49af23139928a549abeb4f36a413d23c849e38d8bfcf212c9d29ba7e1a73f4','wetland':'01d4cbd6382814fb7995746c6780e22c9703dcb639814980634c1f333ec92ea7'}
def coord(j):return divmod(j,300)
def rooted_step(i,j):
 x,y=coord(i);a,b=coord(j);return (a-x,b-y)in ((0,1),(-1,0),(1,0))
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];assert a['arm']=='crown-wet-litter-near-detrital-energy-mineral-isolated-last' and b['arm']==a['arm']+'-root'
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True)
 rows=b['actualR347RootMineralPayments'];by=collections.Counter();owners=set();young=set();last=b['openingTick']
 for r in rows:
  tick=r['actualTick'];assert tick>=last;last=tick
  owner=r['actualRootOwner'];assert isinstance(owner,int) and owner>=0 and r['actualRootBirthStamp']>0;owners.add(owner)
  i,j,k=(r[n]for n in ('root','immediateSoil','secondarySoil'));assert len({i,j,k})==3 and rooted_step(i,j) and rooted_step(j,k)
  c,z,m,d,f=(r[n]for n in ('rootBefore','rootAfter','immediateBeforeAfter','secondaryBefore','secondaryAfter'))
  assert c['species']==z['species']=='Plant' and c['rb']>>4==0 and c['rb']&15>0 and z['rb']==c['rb']+16
  assert {n:v for n,v in c.items()if n!='rb'}=={n:v for n,v in z.items()if n!='rb'}
  assert m['species']==d['species']==f['species']=='Soil' and m['ra']==0 and m['rb']>0 and d['rb']>0 and r['immediateHeat']>0 and r['secondaryHeat']>0
  assert d['ra']==f['ra']+1 and f['ra']>=1 and {n:v for n,v in d.items()if n!='ra'}=={n:v for n,v in f.items()if n!='ra'}
  if r['actualYoung']:
   assert r['actualAgePhase']>0 and c['ra']<r['actualExistingSeedEnergyThreshold'];young.add(owner);by['later-young']+=1
  else:by['established-nonyoung']+=1
 first=rows[0]if rows else None;n=9
 if first:
  t=first['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for key,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
 else:
  assert daytable(A)==daytable(B)
  assert a=={k:(a['arm']if k=='arm'else v)for k,v in b.items()if k!='actualR347RootMineralPayments'}
 return {'environment':env,'actualR344PriorIsolatedLastMineral':old,'actualProducerRootMineralOnSameR344Policy':new,'actualPaidRootMineralTransfers':len(rows),'actualDistinctRootOwners':len(owners),'actualDistinctYoungRootOwners':len(young),'actualPaidRootMineralByLifeStage':dict(by),'actualFirstRootMineralPayment':first,'actualPriorSameCompleteDailyPrefix':n,'actualSameMitePolicyAndTrueRootMineralClosed':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='4a6ca7fe0eddf971f5f12b0fa62d29dbe07b18915e208d235006296f1f4d3ac0';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   f=raw/('r347-f0-'+env+'-energy-mineral-root');seal(f);r=read(f/'comparison.json');assert r['actualSameMitePolicyAndTrueRootMineralClosed'] and r['environment']==env
   assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
   t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
   prev=next(v for v in hist['actualTwoTrueNewPaidLastMineralFields']if v['environment']==env);assert r['actualR344PriorIsolatedLastMineral']==prev['actualNewIsolatedLastMineral'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualTwoRealProducerRecoveryFields':results,'actualOldR344FieldsNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
