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
modes=('crown','energy','water','both')
if case=='summary':
 rs=[]
 for c in cases:
  z=p/('r241-'+c);h=seal(z);assert all(k in h for k in [m+'.json' for m in modes]+['result.json','r241_real_maternal_reserve_and_exclusions.log'])
  r=read(z/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 summary={}
 for m in modes:
  summary[m]={'targetCount':sum(r['metrics'][m]['target'] for r in rs),'positiveMaps':[r['case'] for r in rs if r['criteria'][m]['positive']],'withoutRegressions':all(not r['criteria'][m]['regressions'] for r in rs),'direct':sum(r['metrics'][m]['direct'] for r in rs),'edible7':sum(r['metrics'][m]['edible7'] for r in rs),'leafMeals':sum(r['metrics'][m]['windows']['15-56']['leafMeals'] for r in rs),'miteBirths':sum(r['metrics'][m]['windows']['15-56']['miteBirths'] for r in rs)}
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'summary':summary,'experimentalOnly':True,'noProductionOrHardware':True});sys.exit()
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
 v=read(o/(m+'.json'));ex=v.pop('r241');assert ex['mode']==v['r239']['mode']==m
 if m=='crown':assert v==read(p/'crown.json')
 n=dict(v);n['r239']=dict(v['r239']);n['r239']['mode']='crown'
 a=audit(n,'crown');real=v['r239']['packets'];rec=ex['transfers'];assert len(real)==len(rec)
 birth={};parents={b[0] for b in v['originalParents']};G={r[1]:r for r in v['realGerminatedDirectChildren']}
 ep=wp=active=0
 for idx,(r,pr) in enumerate(zip(rec,real)):
  t,i,parent,e,w,es,ws,husk=r;tt,ii,mm,ee,ids=pr;assert (t,i,parent,e)==(tt,ii,mm,ee) and w>=4 and 76<=e<=100 and len(es)==len(ws)==len(ids)==4
  assert sum(es)==(e if m in ('energy','both') else 76) and sum(ws)==(w if m in ('water','both') else 4) and sum(ws)+husk==w and min(es)>=19 and min(ws)>=1
  assert max(es)-min(es)<=1 and max(ws)-min(ws)<=1
  if parent in parents:ep+=sum(es)-76;wp+=sum(ws)-4;active+=int(max(es)>19 or max(ws)>1)
  for k,kE,kW in zip(ids,es,ws):assert k not in birth;birth[k]=(parent,kE,kW)
 settled={r[0]:r for r in v['r239']['quarterEvents']['stockWholePayments']};seen=set();boost=set()
 for sid,child,t,ge,gw,ce,cw in ex['settled']:
  assert sid not in seen and settled[sid][:3]==[sid,child,t] and birth[sid][1:]==(ge,gw) and ce==ge and cw==gw+1;seen.add(sid)
  if birth[sid][0] in parents:
   assert G[sid][:3]==[child,sid,t]
   if ge>19 or gw>1:boost.add(sid)
 assert seen==set(settled)
 stats={'actualInitialPaidPackets':sum(z[2] in parents for z in real),'F0EnrichedPackets':active,'F0ExtraEnergyPaid':ep,'F0ExtraWaterPaid':wp,'F0EnrichedActuallyEstablished':len(boost),'F0EnrichedActuallyEdible7':sum(bool(G[s][4] and G[s][4][1]) for s in boost)}
 return a,stats
metrics={};trans={}
for m in modes:metrics[m],trans[m]=one(m)
assert metrics['crown']==h['crown'];a=h['base'];c=h['crown']
criteria={}
for m,b in metrics.items():
 reg=[]
 for name,ref in [('public',a),('historical-crown',c)]:
  if b['complete']!=100:reg.append([name,'completed',b['complete']])
  for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
   if b[k]<ref[k]:reg.append([name,k,ref[k],b[k]])
  for win,A in ref['windows'].items():
   B=b['windows'][win]
   for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
    ov,nv=A[k],B[k]
    if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and nv<ov) or (k in ('foliage','fungi','wetFertileSurface') and nv*5<ov*4 and ov-nv>32):reg.append([name,win,k,ov,nv])
 criteria[m]={'regressions':reg,'positive':not reg and trans[m]['F0EnrichedActuallyEdible7']>0 and (b['edible7']>c['edible7'] or b['direct']>c['direct'])}
write(o/'result.json',{'case':case,'source':os.environ['GITHUB_SHA'],'base':a,'metrics':metrics,'transfers':trans,'criteria':criteria,'R239Frozen':{k:hm[k] for k in ('base.json','crown.json','lateral.json','result.json')},'sourceParity':True})
