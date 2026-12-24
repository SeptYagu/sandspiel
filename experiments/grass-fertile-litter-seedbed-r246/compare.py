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
modes=('two','litter')
if case=='summary':
 rows=[]
 for c in cases:
  d=p/('r246-'+c);h=seal(d);assert all(k in h for k in ['result.json','r246_wet_organic_requires_payment_and_preserves_decay.log','two.json','litter.json']);v=read(d/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 write(o/'summary.json',{'cases':rows,'allFourSeedTarget':all(x['metrics']['litter']['target'] for x in rows),'positive':[x['case'] for x in rows if x['positive']],'noAutomaticProduction':True});sys.exit()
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
metrics={};facts={};windows={};quota={}
for mode in modes:
 v=read(o/(mode+'.json'));extra=v.pop('r246');assert extra['mode']==mode
 if mode=='two':assert v==read(last/'two.json')
 obs=v.pop('r244');assert obs['mode']=='two';incoming=v;a,h2o=one('two');metrics[mode]=a;quota[mode]=h2o
 if mode=='two':assert a==prev244['metrics']['two'] and h2o==prior['receipts']['two']
 fathers={r[0] for r in v['originalParents']};S={r[0]:r for r in v['newRealDirectSeeds']};g1={r[1]:r for r in v['realGerminatedDirectChildren']};allgrains={k:(t,mom) for t,i,mom,e,ids in v['r239']['packets'] for k in ids}
 valid={r[0]:r for r in v['r239']['quarterEvents']['stockWholePayments']};paid=extra['facts']['paid'];ready={r[1]:r for r in extra['facts']['firstReady']};assert len(ready)==len(extra['facts']['firstReady'])
 seen=set();count=Counter()
 for sid,(t,_,mom,i,j,n,w,decay) in ready.items():
  assert sid in allgrains and allgrains[sid][0]<=t and allgrains[sid][1]==mom and j==i+1 and 0<n<=15 and 0<w<=15 and 0<=decay<=255
  if mom in fathers:count['distinctDirectEligible']+=1;assert S[sid][1]==mom
 for t,sid,pid,mom,i,j,raw0,raw1,d0,d1,gwater,sproutwater in paid:
  assert sid in ready and sid not in seen and j==i+1 and d0==d1 and ready[sid][0]<=t and allgrains[sid][1]==mom and gwater+1==sproutwater
  seen.add(sid);n0,n1,w0,w1=raw0>>4,raw1>>4,raw0&15,raw1&15
  assert n0-n1==w0-w1==1 and valid[sid]==[sid,pid,t,i,j,n0,n1,w0,w1];count['allPaidOrganic']+=1
  if mom in fathers:
   assert g1[sid][:3]==[pid,sid,t];count['paidDirect']+=1;count['paidDirectOwn7Rooted']+=bool(g1[sid][4] and g1[sid][4][0]);count['paidDirectOwn7Edible']+=bool(g1[sid][4] and g1[sid][4][1])
 if mode=='two':assert not paid
 count['allFirstReady']=len(ready);facts[mode]=count
 ds=obs['days'];assert len(ds)==57 and all(d['tick']==dd['tick'] and d['meals'][:3]==dd['typedMeals'][:3] and d['meals'][4]==dd['typedMeals'][5] for d,dd in zip(ds,v['days']))
 windows[mode]={}
 for lo,hi in ((1,7),(8,14),(15,28),(29,42),(43,56),(15,56)):
  A,B=ds[lo-1],ds[hi];windows[mode][f'{lo}-{hi}']={'leafMeals':B['meals'][0]-A['meals'][0],'leafEnergyActuallyDelivered':B['calories'][0]-A['calories'][0],'miteFoodEnergyExceptPhysicalTiny':sum(B['calories'][:4])-sum(A['calories'][:4])}
  if mode=='two':assert all(prev244['realTransactions']['two']['actualCalories'][f'{lo}-{hi}'][k]==val for k,val in windows[mode][f'{lo}-{hi}'].items())
a=metrics['litter'];reg=[]
for label,b in [('same-world-r243-two',metrics['two']),('r239-crown',h239['crown']),('public',h239['base'])]:
 for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
  if a[k]<b[k]:reg.append([label,k,b[k],a[k]])
 for w,A in b['windows'].items():
  B=a['windows'][w]
  for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
   x,y=A[k],B[k]
   if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append([label,w,k,x,y])
for w,A in windows['two'].items():
 if int(w.split('-')[0])>=15:
  for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   if windows['litter'][w][k]<A[k]:reg.append(['r243-two',w,k,A[k],windows['litter'][w][k]])
positive=not reg and a['target'] and facts['litter']['paidDirectOwn7Edible']>0 and a['germs']>metrics['two']['germs']
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'metrics':metrics,'quota':quota,'genuineBed':facts,'actualCalories':windows,'regressions':reg,'positive':positive,'noProductionOrHardware':True})
