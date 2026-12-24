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
modes=('two','appetite','isolated')
if case=='summary':
 rs=[]
 for c in cases:
  q=p/('r245-'+c);hm=seal(q);assert all(k in hm for k in ['result.json','r106_true_root_grazing_recovery_guard.log','r244_root_responds_to_real_appetite.log','r245_only_isolated_tissues_get_reduced_portion.log']+[m+'.json' for m in modes])
  r=read(q/'result.json');assert r['source']==os.environ['GITHUB_SHA'] and r['case']==c;rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':{m:[r['case'] for r in rs if r['criteria'][m]['positive']] for m in modes},'noProductionOrHardware':True});sys.exit()
assert case in cases
last=Path('.proof244');ll=seal(last);h244={"grass-u-default":{"appetite.json":"d5cca47521851c3ecd3918d8054d59f980edb1a31a89bcf42d0390aec6b064b1","result.json":"e994a944615613d7844c3e218170108c8d9bab028cc62ccd9db4a3be447c17f7","two.json":"4736612773aef3eafdc29f111e34da68e7b76839077b4de545f9cf5ca7a88604"},"grass-u-holdout":{"appetite.json":"ae4739b58cfd8bec7a42040b3c08f2baa8887045dd241661bd9cd2384b04f2a3","result.json":"b62df424d28bfc459c4a43ea786b102937eed26c5e3e343003040ec558a7a81f","two.json":"0768cf463c54b6ebf5c3b9375092142866384adba8ebcf64efa886d1f613cb1d"},"lake-s-default":{"appetite.json":"a389a754984fbd4308e30a9a8f114105ae3d895f02374f3c6da677eda5dd2268","result.json":"3e3c5c074e038e3e752d3a5c6ef223b4c4233faa3677fd2ae47584a25fb29cac","two.json":"d6993f12ab07bbe727b6b3792416a13b1c348a8ac91352783e3166013b06342d"},"lake-s-holdout":{"appetite.json":"22dd4f9c99dc0dce4e794402f821e0f11da1c82b79ab286044be892baa782389","result.json":"86d4817b3729331f9b16816abb93c25cdfc355b79fa3033198cb0c521d074d70","two.json":"a0c9f8986392316c202b4cd9f985176ac11f3d62846601907bfe61082a3f97b9"}}[case];assert all(ll[k]==v for k,v in h244.items())
assert (last/'source').read_text().splitlines()[0]=='1955e237eadda659f600d84eb7cc9f3aea4092d8'
prev244=read(last/'result.json');assert prev244['case']==case;geom={}
q=Path('.proof243');hm=seal(q);need={"grass-u-default":{"crown.json":"5f284c77fccb6d4b754a9f953aa8c2f5e7a199c0ae90f0f75b237a352b0e74f1","result.json":"ac0d67f2b7789fa379a57047bb6398e9ab23ab697f33ef4cb29f7dc3be061462","three.json":"b89e086db09d93f09b9a6f31591f21b2a12573bdcd04053dc6ed05b2abfb5228","two.json":"f2605a90948b97a9111373f556710b5b3a7bf9b185f0215538378a16262fa8b3"},"grass-u-holdout":{"crown.json":"9ec0323fdb10331edaee252cc2f227be74ff8e4f6e24f559c22572cf40ef7f22","result.json":"3eabe00265d5622ab8d7899165545afa48d06a81a8c9db6516bc37a53af0e6d6","three.json":"57f60c951ff27834047d7126a15832508e8eccac79bf183801e1454ada1999a9","two.json":"3dda9161f6bb64a10b1778415f850d34aabf2fab707694e5f8067dc83155c6a3"},"lake-s-default":{"crown.json":"a9dd67676f2a192a2ba5229d86924c4d3a0a5a9f8469c15cb92940e77687cb9a","result.json":"f8679e023ee0baf61303862b46c0dda060e2c04ef30f5151276fa30ab3fa74b7","three.json":"9711debdf55151a30ed433629767669e5fc516b538b6b5e629c66c6e869d49c1","two.json":"d8f087572b57e0fcf560740c53bb607d08d6914ccc0dbb002e9c514718fc073b"},"lake-s-holdout":{"crown.json":"2d3740a3644e436b59cf25a33571080a41680baffc269a6b86ca804d5a9257d2","result.json":"a5055db93495d46b495a99c6626fb7340264aa6f98069b88939150b892124786","three.json":"02c4f7629b630827f3f0a0c357a99dce11d9195d4f3a2e18b0d0c2a1da96140b","two.json":"f4885d935473a106ce8473f967451f649006de9debdee33a0341545c08d3bb16"}}[case];assert all(hm[k]==v for k,v in need.items())
assert (q/'source').read_text().splitlines()[0]=='fc7f1f81f6743153884ed83627075e79e8abab9e'
old=read(p/'base.json');old.pop('r239');prior=read(q/'result.json');h239=read(p/'result.json');assert prior['case']==h239['case']==case
s=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text()
exec('def audit(v,mode):'+s.split('def audit(v,mode):',1)[1].split('arms={',1)[0])
s=Path('.prior243/experiments/grass-partly-hydrated-funded-grains-r243/compare.py').read_text()
fn='def one(m):'+s.split('def one(m):',1)[1].split('metrics={}',1)[0]
assert fn.count("v=read(o/(m+'.json'))")==1
exec(fn.replace("v=read(o/(m+'.json'))","v=json.loads(json.dumps(incoming))"))
metrics={};new={};criteria={}
for m in modes:
 v=read(o/(m+'.json'));ext=v.pop('r245');assert ext['mode']==m
 if m!='isolated':assert v==read(last/(m+'.json'))
 z=v.pop('r244');assert z['mode']==('appetite' if m=='isolated' else m);incoming=v
 if m=='two':assert v==read(q/'two.json')
 a,paid=one('two');metrics[m]=a
 if m=='two':assert a==prior['metrics']['two'] and paid==prior['receipts']['two']
 ds=z['days'];assert len(ds)==57;events=z['events'];assert len(events)==sum(len(x['atNextDailySample']) for x in ds)
 assert all(d['tick']==b['tick'] and d['meals'][:3]==b['typedMeals'][:3] and d['meals'][4]==b['typedMeals'][5] and sum(d['greenReserveBands'])==d['meals'][0] for d,b in zip(ds,v['days']))
 day0=ds[0]['tick'];trace=Counter();parents={r[0] for r in v['originalParents']};children={r[0]:r for r in v['realGerminatedDirectChildren']};saved=set();observed=set()
 assert len(ext['geometry'])==len(events)
 geom[m]=Counter()
 for row,gr in zip(events,ext['geometry']):
  t,owner,site,stamp,eater,ep,em,needed,dose,got,rest,birth=row;assert t>=birth and t>=day0 and needed==80-em and 1<=needed<=24
  fit=36<=ep<46;app=ep<46 and ep>=22+needed
  assert fit or app
  gt,gi,gj,mask,p0,p1,died,gd=gr;assert [gt,gi,gj]==[t,owner,site] and 0<=mask<16 and p0>=1
  expect=needed if app and (m=='appetite' or (m=='isolated' and mask==0)) else 0
  assert gd==dose==expect and p0-p1==int(dose==0) and bool(died)==(p1==0)
  k='isolated' if mask==0 else 'connected'
  for label,b in [('Eligible',True),('LastTrueTissue',p0==1),('WholeMealActuallyKilled',died),('PaidPortion',dose>0),('TrueLastTissuePreserved',dose>0 and p0==1)]:geom[m][k+label]+=int(bool(b))
  assert dose==expect and got==min(100-em,(dose if dose else 30));assert rest==(ep-dose if dose else 0)
  ident=(t,owner,site);observed.add(ident);trace['actualQualified']+=1;trace['actualPaidPartial']+=bool(dose);trace['actualWhole']+=not dose
  if dose:saved.add(owner)
  if owner in parents:trace['f0Contacts']+=1
  if owner in children:trace['directChildContacts']+=1
 for d in ds:
  for t,oid,j,keep,same,rooted,energy in d['atNextDailySample']:
   assert (t,oid,j) in observed and 0<=d['tick']-t<=D and (not rooted or same)
   trace['keptAtNextSampleRootedEdible']+=int(bool(keep and rooted and energy>=46))
 trace['distinctPhysicallyKeptOwners']=len(saved)
 trace['directChildrenKeptThenOwnDay7Edible']=sum(bool(x in children and children[x][4] and children[x][4][1] and any(z[1]==x and z[8] and z[0]<=children[x][4][2] for z in events)) for x in saved)
 win={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56)]:
  A,B=ds[lo-1],ds[hi];win[f'{lo}-{hi}']={'leafMeals':B['meals'][0]-A['meals'][0],'leafEnergyActuallyDelivered':B['calories'][0]-A['calories'][0],'miteFoodEnergyExceptPhysicalTiny':sum(B['calories'][:4])-sum(A['calories'][:4]),'greenBands':[b-a for a,b in zip(A['greenReserveBands'],B['greenReserveBands'])]}
 new[m]={'trace':dict(trace),'actualCalories':win,'waterReceipts':paid}
for m in ('two','appetite'):assert metrics[m]==prev244['metrics'][m] and new[m]==prev244['realTransactions'][m]
for m in modes:
 a=metrics[m];reg=[]
 for name,b in [('r243-two',metrics['two']),('r244-appetite',metrics['appetite']),('r239-crown',h239['crown']),('public',h239['base'])]:
  for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
   if a[k]<b[k]:reg.append([name,k,b[k],a[k]])
  for w,A in b['windows'].items():
   B=a['windows'][w]
   for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
    x,y=A[k],B[k]
    if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append([name,w,k,x,y])
 for w,B in new[m]['actualCalories'].items():
  if int(w.split('-')[0])<15:continue
  for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   baseline=new['two']['actualCalories'][w][k]
   if B[k]<baseline:reg.append(['r243-two',w,k,baseline,B[k]])
 evidence=new[m]['trace'];criteria[m]={'positive':a['target'] and not reg and evidence.get('keptAtNextSampleRootedEdible',0)>0 and evidence.get('directChildrenKeptThenOwnDay7Edible',0)>0,'regressions':reg}
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'metrics':metrics,'realTransactions':new,'criteria':criteria,'geometricalVsRealLast':geom,'R244Frozen':h244,'R243Frozen':need,'noRelease':True})
