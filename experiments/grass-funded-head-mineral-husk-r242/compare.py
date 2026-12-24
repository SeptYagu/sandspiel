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
modes=('base','crown','husk')
if case=='summary':
 rs=[]
 for c in cases:
  q=p/('r242-'+c);h=seal(q);assert all(k in h for k in [m+'.json' for m in modes]+['result.json','r242_paid_husk_and_fallbacks.log'])
  r=read(q/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'qualifiedCases':[r['case'] for r in rs if r['positive']],'targetCount':sum(r['metrics']['husk']['target'] for r in rs),'experimentalOnly':True,'noProductionOrHardware':True});sys.exit()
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


def one(m):
 v=read(o/(m+'.json'));ex=v.pop('r242');assert ex['mode']==v['r239']['mode']==m
 if m in ('base','crown'):assert v==read(p/(m+'.json'))
 n=dict(v);n['r239']=dict(v['r239']);n['r239']['mode']='base' if m=='base' else 'crown'
 a=audit(n,n['r239']['mode'])
 mothers={b[0]:b for b in v['originalParents']};S={s[0]:s for s in v['newRealDirectSeeds']};germs={r[1]:r for r in v['realGerminatedDirectChildren']}
 groups=v['r239']['packets'];first={ids[0]:(t,i,parent,e,ids) for t,i,parent,e,ids in groups}
 allsmall={k for t,i,parent,e,ids in groups for k in ids};prior=None;fallback_ids=set();seen=set();own=set();treatids=set();counts=Counter();fates={}
 def bump(k,sid):
  b=fates.setdefault(k,{'seeds':0,'germs':0,'edible7':0,'eaten':0});b['seeds']+=1;b['germs']+=sid in germs;b['edible7']+=int(bool(sid in germs and germs[sid][4] and germs[sid][4][1]));b['eaten']+=int(bool(S[sid][3] and S[sid][3][1]=='Eaten'))
 for tick,i,sid,owner,w,nr,e,shared,mask,liveBodies,alive,seedW,seedN in ex['fallback']:
  assert sid not in fallback_ids and sid not in allsmall and (seedW,seedN)==(w,nr) and 0<=mask<16 and alive in (0,1);fallback_ids.add(sid)
  if owner not in mothers:continue
  assert S[sid][1:3]==[owner,tick];own.add(sid);counts['terminalWhole']+=1
  count=min(4,w,e//19,4096-liveBodies);phys=bool(shared and alive and not mask)
  if phys and count==4 and nr==0:assert m=='base'
  if not phys:cat='occupiedOrNoLiveSameStalk'
  elif count==4:cat='fourFundedWithSpareN' if nr else 'fourFundedNoSpareN'
  elif count>=2:cat='partialWithSpareN' if nr else 'partialWithoutSpareN'
  else:cat='lessThanTwoFunded'
  bump(cat,sid);counts[cat]+=1
  if phys and count in (2,3) and nr==0:counts['partialOnlyCounterfactualMaxExtraNotBirths']+=count-1
 for tick,i,mom,e,w,nr,previous,final,k0 in ex['paid']:
  assert m=='husk' and k0 not in seen and nr>0 and final-previous==4*nr and e>=76 and w>=4;seen.add(k0)
  t,ii,mm,ee,ids=first[k0];assert (t,ii,mm,ee)==(tick,i,mom,e)
  if mom in mothers:
   counts['actualExtraReserveGroups']+=1;counts['actualExtraMineralUnits']+=nr
   for k in ids:
    assert S[k][1:3]==[mom,tick] and k not in treatids;treatids.add(k);bump('actualFourPaidHuskChildren',k)
 if m=='husk':assert counts['fourFundedWithSpareN']==0
 assert len(own)<=a['directWhole'] and len(treatids)==4*counts['actualExtraReserveGroups']
 counts['separateNonterminalWholeDirect']=a['directWhole']-len(own)
 return a,dict(counts),fates
metrics={};counts={};fates={}
for m in modes:metrics[m],counts[m],fates[m]=one(m)
assert metrics['base']==h['base'] and metrics['crown']==h['crown']
b=metrics['husk'];reg=[]
for name in ('base','crown'):
 ref=metrics[name]
 if b['complete']!=100:reg.append([name,'completed',b['complete']])
 for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
  if b[k]<ref[k]:reg.append([name,k,ref[k],b[k]])
 for win,A in ref['windows'].items():
  B=b['windows'][win]
  for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
   ov,nv=A[k],B[k]
   if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and nv<ov) or (k in ('foliage','fungi','wetFertileSurface') and nv*5<ov*4 and ov-nv>32):reg.append([name,win,k,ov,nv])
win=not reg and fates['husk'].get('actualFourPaidHuskChildren',{}).get('edible7',0)>0 and (b['direct']>metrics['crown']['direct'] or b['edible7']>metrics['crown']['edible7'])
write(o/'result.json',{'case':case,'source':os.environ['GITHUB_SHA'],'metrics':metrics,'sourceRejections':counts,'fates':fates,'regressions':reg,'positive':win,'R239Frozen':{k:hm[k] for k in ('base.json','crown.json','lateral.json','result.json')},'sourceParity':True})
