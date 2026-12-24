"""Use frozen R239 lineage and budget accounting, track who actually took each physical route."""
from pathlib import Path
from collections import Counter
import json,hashlib,os,re,sys
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);D=9600
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout']
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
if case=='summary':
 rs=[]
 for c in cases:
  z=p/('r240-'+c);h=seal(z);assert all(k in h for k in ['lateral.json','hybrid.json','result.json','r240_single_paid_priority_and_negatives.log'])
  r=read(z/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 eligible=[r for r in rs if r['positive']];all_four=all(r['hybrid']['target'] for r in rs)
 eligible_replication=len({r['case'].split('-')[0] for r in eligible})==2 and not any(r['regressions'] for r in rs)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'qualified':len(eligible),'allFourNormalHundredReach1000':all_four,'status':'REQUIRES_INDEPENDENT_CONFIRMATION' if eligible_replication else 'WHOLE_FIRST_NOT_ADMITTED','noPublicationOrHardware':True});sys.exit()
assert case in cases
hm=seal(p)
assert (p/'source').read_text().splitlines()[0]=='7967a4609604d0c0a9b698bb1341eff3a0eb774c'
assert all(hm[k]==v for k,v in {"grass-u-default":{"base.json":"94f4b9b72b67ac0991a3c44cfc7ccfddf3fcf9a7288ef19907f44386eddf6ba3","crown.json":"8bd9234b04eff71f56d365b9452a188e20aff435edde256e8439716cd9dcd66a","lateral.json":"809032da57910d0690fe8bef86b9ec4f46158d70b63400d319d8e414b4e3ecfc","result.json":"3c9962f0cc91249cecbc8e0b27742740a810394a247e8a1a957afe81b9ff319c"},"grass-u-holdout":{"base.json":"b913d4529cad8d40d1d9503bb0086f9ae56db21fd75706af0411d6756f640f93","crown.json":"703cb864ab02522a6533e243dc457e94686fd2b6df29d2386b87b293905247a9","lateral.json":"48dc8af881390e013ab0e3476d8e5187d57b8188eaa26dbc11777313031590a7","result.json":"9a82519d9819ffb05c1de747da2b36dad6ae38e3a6bcd1bb2581a88611365862"},"lake-s-default":{"base.json":"ea3f5321d2ed51599ffff4cbf5bdc5643eb2368e4d6a24e4f7139bd4dcf140e3","crown.json":"b48c49038ab702e2533d14faf5727c775e65eaedf8c1f08fa839fe847e49b57d","lateral.json":"e644a66b3077b30ea5f13248b733ed48d77e27999c305843df520f7a2818f450","result.json":"33baae8b9ed025b37366c1adf1eebe02bc7f913be718a625043069cc47d01b79"},"lake-s-holdout":{"base.json":"48d333cb6d5c7c0847e67e3daeb0e248faefb3ab5f3982a5fc9f8221352bac24","crown.json":"2cef6bcc25acca09bbe6754979fdd2eb7999ecd146852b5467291bbfc91f4cd9","lateral.json":"7243d34503ab86a8d03654f500cfff71cafef7057c229d5597e55d039a5d8ac9","result.json":"baaebbf865a709ec756f467cb4a73563d4db8f1a8efdd8e43929f7fd938e2518"}}[case].items())
h=read(p/'result.json');assert h['case']==case
old=read(p/'base.json');old.pop('r239')
# Apply the immutable R239 audit to transparent read-only projections. Both current policy arms have real quarter roots;
# the validator's enum is adapted solely for audit; originals keep their actual arm/extra receipt.
orig=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text()
exec('def audit(v,mode):'+orig.split('def audit(v,mode):',1)[1].split('arms={',1)[0])
def test(m):
 v=read(o/(m+'.json'));ex=v.pop('r240');assert ex['mode']==v['r239']['mode']==m
 if m=='lateral':assert v==read(p/'lateral.json')
 n=dict(v);n['r239']=dict(v['r239']);n['r239']['mode']='lateral'
 a=audit(n,'lateral')
 q=v['r239']['quarterEvents'];rr={row[0]:row for row in q['roots']};ss={row[0]:row for row in q['stockWholePayments']}
 mothers={r[0] for r in v['originalParents']};seeds={r[0]:r for r in v['newRealDirectSeeds']};gg={r[1]:r for r in v['realGerminatedDirectChildren']};pack={sid:owner for t,i,owner,e,ids in v['r239']['packets'] for sid in ids}
 seen=set();ds=set();cash=m=='hybrid'
 for tick,sid,pid,i,bed,n,n2,w,w2,whole,owner in ex['readyContacts']:
  assert sid not in seen and pack[sid]==owner and i+1==bed and n>0 and w>0 and w-w2==1 and n-n2==whole and whole==int(cash);seen.add(sid)
  if cash:assert ss[sid]==[sid,pid,tick,i,bed,n,n2,w,w2] and sid not in rr
  else:assert rr[sid]==[sid,pid,tick,i,bed,w,w2,n] and sid not in ss
  if owner in mothers:
   assert seeds[sid][1]==owner and gg[sid][:3]==[pid,sid,tick];ds.add(sid)
 if cash:assert seen==set(ss)
 else:assert not ss and not set(ss)&seen
 own7=sum(bool(gg[k][4] and gg[k][4][1]) for k in ds)
 return a,{'worldReadyActual':len(seen),'originalDirectReadyActual':len(ds),'eligibleOwn7Edible':own7,'earlyExhausted':sum(bool(gg[k][3] and gg[k][3][1]=='Exhausted' and gg[k][3][0]-gg[k][2]<7*D) for k in ds),'earlyDetached':sum(bool(gg[k][3] and gg[k][3][1]=='Detached' and gg[k][3][0]-gg[k][2]<7*D) for k in ds)}
l,ls=test('lateral');b,bs=test('hybrid');assert l==h['lateral'];a=h['base'];c=h['crown'];reg=[]
if b['complete']!=100:reg.append(['founderDeaths',b['complete']])
# Acceptance vs unmodified public baseline; compare also against large confirmed prior crown gains, not just weaker lateral.
for key in ('direct','lateDirect','germs','rooted7','edible7','lifetimeTicks'):
 if b[key]<a[key]:reg.append([key,a[key],b[key]])
for key in ('direct','edible7'):
 if b[key]<c[key]:reg.append(['vsCrown',key,c[key],b[key]])
for w,A in a['windows'].items():
 B=b['windows'][w]
 for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
  ov,nv=A[k],B[k]
  if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and nv<ov) or (k in ('foliage','fungi','wetFertileSurface') and nv*5<ov*4 and ov-nv>32):reg.append([w,k,ov,nv])
win=bs['originalDirectReadyActual']>0 and bs['eligibleOwn7Edible']>0 and b['edible7']>l['edible7'] and not reg
write(o/'result.json',{'case':case,'source':os.environ['GITHUB_SHA'],'r239OriginalVerified':{k:hm[k] for k in ['base.json','crown.json','lateral.json','result.json']},'sourceParity':True,'base':a,'crown':c,'lateral':l,'hybrid':b,'shadowReady':ls,'hybridPaid':bs,'positive':win,'regressions':reg})
