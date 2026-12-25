"""Actual four-way structural material accounting; never multiply whole seeds."""
from pathlib import Path
import json,hashlib,sys,os,collections
from audit import audit
D=9600;P=Path(__file__).resolve().parent
SOURCE=os.environ['GITHUB_SHA'];BASE='b9deb65e30afc3c82445b08211e0d24ac56e698c'
read=lambda p:json.loads(p.read_bytes());dg=lambda b:hashlib.sha256(b).hexdigest()
L=read(P/'prior-lock.json')
def seal(p):
 m={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in m and not Path(n).is_absolute()and '..'not in Path(n).parts and dg((p/n).read_bytes())==h;m[n]=h
 assert set(m)=={x.relative_to(p).as_posix() for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return {**m,'evidence.sha256':dg((p/'evidence.sha256').read_bytes())}
def pay(v):
 d=v['r300'];assert d['enabled'];ev=d['detail'];paid=ev['paid'];bites=ev['bites'];line={x[0]:x[1:]for x in ev['actualPacketLineage']};ids=set();groups=[];direct={x[0]:x for x in v['newRealDirectSeeds']};moms={x[0]:x for x in v['originalParents']};G={x[1]:x for x in v['realGerminatedDirectChildren']};s0=v['days'][0]['tick'];s1=v['days'][-1]['tick']
 for t,i,p,w,n,e,g,aw,ae,rw,unused in paid:
  assert n==0 and (w==1 and e>=48 or w>=2 and e>=76);assert 4==len(g)==len(set(g)) and len(aw)==len(ae)==4
  assert not (ids&set(g)) and all(j>p for j in g);ids.update(g);assert s0<=t<=s1
  turn=((t//8)+i)%4
  assert aw==[int((j+4-turn)%4<min(w,4))for j in range(4)]
  assert ae==[e//4+int((j+4-turn)%4<e%4) if w==1 else 19 for j in range(4)]
  assert sum(aw)+rw==w and sum(ae)+unused==e and rw==max(0,w-4) and min(ae)>=12
  for c in g:
   rec,owner,prec=line[c];assert owner==p and rec['parent']==p and rec['species']=='Seed' and not rec['arrival'] and rec['birth']==t and (rec['finish']is None or rec['finish'][0]>=t)
   assert prec['species']=='Plant' and prec['birth']<=t and (prec['finish']is None or t<=prec['finish'][0])
   if p in moms:
    assert not prec['arrival'] and c in direct and direct[c]==[c,p,t,rec['finish']]
  groups.append((t,p,w))
 assert ids==set(line)and len(ids)==4*len(paid) and ev['actual']['realBirths']==len(ids)
 assert set(direct)&ids=={j for j,(_,p,_)in line.items()if p in moms}
 paid_direct=ids&direct.keys();seed_bites=set();energy=0
 for row in bites:
  t,s,p,i,mite,e0,e1,b0,b1,w=row
  assert (s in ids) and s not in seed_bites and s0<=t<=s1 and i!=mite
  assert abs(i//450-mite//450)+abs(i%450-mite%450)==1
  r,owner,_=line[s];assert r['finish']==[t,'Eaten'] and owner==p;assert e1==min(100,e0+7) and b0>>4==b1>>4 and b1&15==min(6,(b0&15)+w)
  energy+=e1-e0;seed_bites.add(s)
 assert len(bites)==ev['actual']['actualEaten']
 assert all((r['finish']or [0,''])[1]!='Eaten' or s in seed_bites for s,(r,_,_)in line.items())
 settled={r[0]:r for r in ev['settled']};assert len(settled)==len(ev['settled'])==ev['actual']['germination']
 for s,child,t,w,childw,bn,an,bw,aw in settled.values():
  assert s in ids and bn-an==1 and bw-aw in (0,1) and childw==w+bw-aw and line[s][0]['finish']==[t,'Germinated']
  if s in paid_direct:assert G[s][:3]==[child,s,t]
 for day,x in enumerate(d['days']):
  assert x['day']==day and x['actual']['batch']*4==x['actual']['realBirths'] and x['actual']['realBirths']<=len(ids)
  k=x['tick'];assert x['actualBitesAndEnergy']==[sum(r[0]<=k for r in bites),sum(r[6]-r[5]for r in bites if r[0]<=k)]
 qdirect=paid_direct&G.keys()
 return {'actualPaidGroups':len(paid),'actualIndividualQuarterSeeds':len(ids),'actualFirstGenerationQuarterSeeds':len(paid_direct),'actualDirectWholeSeeds':len(direct)-len(paid_direct),'realQuarterDirectGerms':len(qdirect),'realQuarterDirectRooted7':sum(bool(G[s][4]and G[s][4][0])for s in qdirect),'realQuarterDirectEdible7':sum(bool(G[s][4]and G[s][4][1])for s in qdirect),'realQuarterDirectLivingAtEnd':sum(G[s][3]is None for s in qdirect),'actualQuarterBites':len(bites),'actualQuarterEnergyGained':energy,'actualLateQuarterBites':sum(r[0]>v['days'][14]['tick']for r in bites),'actualLateQuarterEnergyGained':sum(r[6]-r[5]for r in bites if r[0]>v['days'][14]['tick']),'firstActualPayment':min(paid,key=lambda r:r[0],default=None),'waterPaymentGroups':dict(collections.Counter(w for _,_,w in groups)),'materialEveryDay':True,'genuineCrowdedSettlement':len(ev['crowded']['paid']),'genuineOwnWaterDrySettlement':len(ev['dryPaid']['paid'])}
case=sys.argv[1]
if case=='summary':
 A,B=map(Path,sys.argv[2:]);results=[]
 for k in L:
  p=A/('r300-field-'+k);seal(p);r=read(p/'result.json');v=read(p/'native.json');assert r['source']==SOURCE and r['key']==k and r['candidate']==audit(v,'hydration') and r['actualQuarter']==pay(v);results.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'actualNewCases':6,'actualPriorCases':6,'normalAgeAndPhysicalQuarterBudget':True,'noProduction':True,'results':results},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);lock=L[case];assert seal(A)==lock['members'];assert (A/'source').read_text().splitlines()==lock['sourceLines'];assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if case.startswith('external-'):assert(A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
old=read(A/'native.json');o=read(A/'result.json');v=read(B/'native.json');prev=audit(old,'hydration');assert prev==o['candidate'] and o['source']==BASE and o['key']==case
new=audit(v,'hydration',old);p=pay(v);t=p['firstActualPayment'][0]if p['firstActualPayment']else v['days'][-1]['tick']+1
prefix=sum(x['tick']<t for x in old['days']);assert old['days'][:prefix]==v['days'][:prefix]
if not p['firstActualPayment']:
 tt=dict(v);tt.pop('r300');assert tt==old
R={'source':SOURCE,'key':case,'previousR299':prev,'candidate':new,'actualQuarter':p,'exactBeforeFirstPaymentCompleteDayPrefix':prefix,'historicalR299ActualContext':{k:o[k]for k in ('previousR296','previousR297c','historicalR295OriginalR296Context','historicalStockOriginalR296Context')},'actualDirectSeedsCountNotPacketPotential':True,'noDeployment':True}
(B/'result.json').write_text(json.dumps(R,indent=2,sort_keys=True)+'\n')
