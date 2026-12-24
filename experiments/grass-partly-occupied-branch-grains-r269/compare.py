from pathlib import Path
from collections import Counter,defaultdict
import hashlib,json,os,sys
case,prev,out=sys.argv[1:];p=Path(prev);o=Path(out);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout'];modes=['stock','one','two']
def read(x):return json.loads(x.read_bytes())
def write(x,v):x.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def seal(d):
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and hashlib.sha256((d/n).read_bytes()).hexdigest()==h
if case=='summary':
 z=[]
 for c in cases:
  q=p/('r269-'+c);seal(q);a=read(q/'result.json');assert a['source']==os.environ['GITHUB_SHA'] and a['case']==c;z.append(a)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':z,'nativeWorlds':12,'candidateAdmission':{m:all(not r['arms'][m]['materialLoss'] for r in z) and all(any(r['arms'][m]['positive']for r in z if r['case'].startswith(f)) for f in ('grass-u','lake-s')) for m in ('one','two')},'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);history=read(p/'result.json');old=read(p/'stock.json')
assert (p/'source').read_text().splitlines()[0]=='2439c7c0bbadd76fbd69a4860bb6461e04ecea94' and history['case']==case
r=read(o/'stock.json');assert r.pop('r269')['mode']=='stock' and r==old
def loss(a,b,absmin,percent):return a-b>=absmin and a>0 and 100*(a-b)>percent*a
arms={}
for mode in modes:
 v=read(o/(mode+'.json'));assert v['r269']['mode']==mode and v['r265']['mode']=='stock' and v['r261']['mode']=='share' and v['r239']['mode']=='two' and v['opening']==old['opening'] and v['normalAge'] and len(v['initialSeeds'])==100
 F={r[0]:r for r in v['originalParents']};S={r[0]:r for r in v['newRealDirectSeeds']};G={r[1]:r for r in v['realGerminatedDirectChildren']};G1={r[0]:r for r in G.values()}
 S2={r[0]:r for r in v['r265']['G2Seeds']};G2={r[1]:r for r in v['r265']['G2Grasses']};GG2={r[0]:r for r in G2.values()}
 assert len(F)==100 and all(r[3]is not None for r in F.values()) and not(S.keys()&S2.keys())
 for s,m,t,f in S.values():assert m in F and F[m][2]<=t<=F[m][3][0]
 for s,m,t,f in S2.values():assert m in G1 and G1[m][2]<=t and (G1[m][3]is None or t<=G1[m][3][0])
 for p,s,t,f,*a in G.values():assert S[s][3]==[t,'Germinated']
 for p,s,t,f in G2.values():assert S2[s][3]==[t,'Germinated']
 second={int(k):x for k,x in v['r269']['G2Own7'].items()};assert second.keys()<=GG2.keys()
 for id,(root,edible,t)in second.items():
  m=GG2[id];assert 7*D<=t-m[2]<8*D and (m[3]is None or t<=m[3][0]) and (root or not edible)
 facts=v['r269']['facts'];op=facts['visits'];assert [sum(row[j]for row in facts['opportunityParents'].values())for j in range(4)]==op and op[3]<=min(op[1],op[2]) and max(op[1],op[2])<=op[0]
 R=v['r239'];r0=v['r244'];allold={i for t,j,m,e,ids in R['packets']for i in ids}
 pay={r[0]:r for r in R['quarterEvents']['stockWholePayments']};own={r[1] for r in v['r251']['facts']['paid']};eaten={r[1]:(r[0],r[2])for r in v['r256']['facts']['eaten']}
 available={i:(m,t,f,cs)for i,m,t,f,cs in facts['fates']};childs={};ids=set();made0=set();made1=set();roots=set()
 for b in facts['births']:
  T,m,i,j=b['tick'],b['mother'],b['src'],b['dst'];before=b['before'];after=b['after'];n=len(b['ids'])
  assert mode!='stock' and n==(1 if mode=='one' else 2) and len(b['slots'])==len(b['energy'])==len(b['water'])==n and 1<=b['occupied_before']<=3 and b['capacity']+b['occupied_before']==4 and n<=b['capacity']
  assert 0<=i<450**2 and 0<=j<450**2 and abs(i//450-j//450)+abs(i%450-j%450)==1 and j!=i+1 and b['bed']in(22,23) and b['mother_birth']<=T
  assert before[1]>=1 and before[2]>=b['seed_threshold'] and b['seed_threshold']in(77,85) and sum(b['energy'])==before[2]-after[2]==30 and all(e==30//n for e in b['energy'])
  assert before[0]-after[0]==sum(b['water'])==int(before[0]>0) and before[1]-after[1]==1 and b['residue_q']+n==4
  assert len({tuple(q)for q in b['slots']})==n and all(0<=x<900 and 0<=y<900 and (x//2)*450+y//2==j for x,y in b['slots'])
  assert not (set(b['ids']) & (ids|allold));ids.update(b['ids']);roots.add(m)
  for sid in b['ids']:
   pm,t,finish,cs=available[sid];assert (pm,t)==(m,T)
   if m in F:
    assert b['mother_birth']==F[m][2]and S[sid]==[sid,m,T,finish];made0.add(sid)
   if m in G1:
    assert b['mother_birth']==G1[m][2]and S2[sid]==[sid,m,T,finish];made1.add(sid)
   if finish and finish[1]=='Germinated':
    assert len(cs)==1 and cs[0][1]==finish[0];child=cs[0][0];assert child not in childs;childs[child]=sid
    pa=pay[sid];assert pa[:3]==[sid,child,finish[0]] and pa[-4]-pa[-3]==1 and pa[-2]-pa[-1]==(0 if sid in own else 1)
    if m in F:assert G[sid][0]==child
    if m in G1:assert G2[sid][0]==child
   else:assert not cs
   if finish and finish[1]=='Eaten':assert eaten[sid]==(finish[0],m)
 assert ids==set(available) and len(facts['births']) <= (op[3] if mode=='two' else op[2])
 assert len(allold)==4*len(R['packets']) and len(allold)+len(ids)==R['days'][-1]['actual']['realBirths']
 assert all(d['totalWQ']==[v['budget'][0],4*v['budget'][1]] for d in R['days'])
 meals={};energy={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  a,b=r0['days'][lo-1],r0['days'][hi];tiny=R['days'][hi]['actual']['actualEaten']-R['days'][lo-1]['actual']['actualEaten'];coarse=sum(b['calories'][:4])-sum(a['calories'][:4]);win=f'{lo}-{hi}';energy[win]=coarse+7*tiny;meals[win]={'coarseEnergy':coarse,'actualTinyEaten':tiny,'leafMeals':b['meals'][0]-a['meals'][0],'actualMiteBirths':v['days'][hi]['miteBirths']-v['days'][lo-1]['miteBirths'],'arrivalsNotBirths':v['days'][hi]['arrivalsNotBirths'][5]-v['days'][lo-1]['arrivalsNotBirths'][5]}
 a={'direct':len(S),'target':len(S)>=1000,'meanF0Ticks':sum(r[3][0]-r[2]for r in F.values())/100,'g1Germ':len(G),'g1Root7':sum(bool(r[4]and r[4][0])for r in G.values()),'g1Edible7':sum(bool(r[4]and r[4][1])for r in G.values()),'g1End':sum(r[3]is None for r in G.values()),'G2Seeds':len(S2),'G2Mothers':len({r[1]for r in S2.values()}),'G2Germ':len(G2),'G2Root7':sum(bool(r[0])for r in second.values()),'G2Edible7':sum(bool(r[1])for r in second.values()),'G2End':sum(r[3]is None for r in G2.values()),'energy':energy,'meals':meals,'opportunityVisits':op,'actualBranchPayments':len(facts['births']),'distinctMothers':len(roots),'actuallyNewSmallSeeds':len(ids),'actualNewF0Seeds':len(made0),'actualNewG2Seeds':len(made1),'realGerminatedNew':len(childs),'actualNewDirectGerm':len(set(childs.values())&made0),'actualNewG2Germ':len(set(childs.values())&made1),'newSeedEdible7':sum(bool(G[s][4]and G[s][4][1])for s in made0&G.keys())+sum(bool(second.get(G2[s][0],(False,False))[1])for s in made1&G2.keys())}
 arms[mode]=a
 if mode=='stock':
  h=history['arms']['stock'];assert a['direct']==h['metric']['direct'] and a['g1Germ']==h['metric']['germs'] and a['g1Edible7']==h['metric']['edible7'] and a['G2Seeds']==h['G2']['allTrueG2Seeds'] and a['G2Germ']==h['G2']['germinatedG2'] and a['energy']==h['inclusiveFood']
b=arms['stock']
for mode,a in arms.items():
 regress=[]
 if not a['target']:regress.append(['F0_target',b['direct'],a['direct']])
 for key,least,pc in [('meanF0Ticks',.25*D,20),('g1Germ',3,20),('g1Edible7',2,20),('g1Root7',2,20),('G2Seeds',5,20),('G2Germ',2,20),('G2Edible7',2,20),('G2Root7',2,20)]:
  if loss(b[key],a[key],least,pc):regress.append([key,b[key],a[key]])
 for win in ('15-28','29-42','43-56','15-56','1-56'):
  for key in ('leafMeals','actualMiteBirths'):
   if loss(b['meals'][win][key],a['meals'][win][key],3,25):regress.append([win,key,b['meals'][win][key],a['meals'][win][key]])
  if loss(b['energy'][win],a['energy'][win],32,20):regress.append([win,'actualFoodEnergy',b['energy'][win],a['energy'][win]])
 a['materialLoss']=regress
 a['positive']=mode!='stock' and a['actualBranchPayments']>0 and a['actualNewDirectGerm']+a['actualNewG2Germ']>0 and (a['direct']>b['direct']or a['G2Seeds']>b['G2Seeds']) and a['newSeedEdible7']>0 and not regress
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'terrain':old['opening']['ShaCells'],'arms':arms,'noProductionOrHardware':True})
