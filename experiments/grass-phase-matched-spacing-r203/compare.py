from collections import Counter
from hashlib import sha256
import json,os,sys
from pathlib import Path
from statistics import mean
D=9600
CUT=42
END=49
labs=['spring-east','spring-west','autumn-east','autumn-west']
arms=('uniform3','unclustered')
base,out=map(Path,sys.argv[1:])
assert {p.name for p in base.iterdir()}=={f'r203-world-{n}-{a}' for n in labs for a in arms}
sha=lambda b:sha256(b).hexdigest()
def load(case,arm):
 d=base/f'r203-world-{case}-{arm}'; led={}
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 for row in (d/'evidence.sha256').read_text().splitlines():
  h,n=row.split('  ./',1);assert n not in led and '/' not in n and sha((d/n).read_bytes())==h
  led[n]=h
 assert set(led)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
 assert led['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 a=json.loads((d/'native.json').read_bytes())
 assert a['case']==case and a['arm']==arm and a['normalAge']
 o=a['opening'];layout=json.loads((d/'layout.json').read_bytes())
 assert led['layout.json']==o['mapLayout']
 assert (layout['width'],layout['height'],layout['row'],layout['absPhaseCycle'],layout['changed'])==(449,41,14,192,14)
 assert (layout['baseProfile'],layout['spreadProfile'])==([99,3,22450],[72,9,22450])
 nom=layout['base' if arm=='uniform3' else 'spread']
 actual=[448-x if o['mirror'] else x for x in nom]
 assert actual==o['byLabel'] and len(set(actual))==100
 assert [x%192 for x in actual]==o['phaseResiduesByLabel']
 assert (o['closePairs'],o['maxGap'])==((99,3) if arm=='uniform3' else (72,9))
 return a

def summarize(x):
 o=x['opening'];ds=x['days'];begin=ds[0]['tick'];assert begin==o['start']
 assert len(ds)==END+1 and all(v['tick']==begin+i*D and i==v['day'] for i,v in enumerate(ds))
 w,n=x['budget']
 assert (w,n)==(o['afterW'],o['afterN'])==(o['beforeW']+100,o['beforeN']+200)
 assert all(sum(z['water'])==w and sum(z['minerals'])==n for z in ds)
 moms={r[0]:r for r in x['mothers']}
 assert len(x['mothers'])==len(moms)==100
 assert sorted((m[1],m[2],m[3]) for m in moms.values())==list(zip(range(100),o['byLabel'],o['phaseResiduesByLabel']))
 assert set(ds[0]['livingParents'])==set(moms)
 assert all(begin<=m[4]<=begin+CUT*D for m in moms.values())
 for d in ds:
  assert set(d['livingParents'])<={m[0] for m in moms.values() if d['tick']<=m[4]}
  assert 0<=d['edibleOriginal']<=len(d['livingParents'])
 assert not ds[-1]['livingParents']
 seeds={q[0]:q[1:] for q in x['seeds']}
 assert len(seeds)==len(x['seeds'])==ds[-1]['directSeeds']
 outputs=Counter();early=Counter()
 for g,(id,t,finish) in seeds.items():
  assert g>id and begin<=t<=moms[id][4]
  assert finish is None or t<=finish[0]<=begin+END*D
  key=moms[id][1];outputs[key]+=1;early[key]+=int(t-begin<5*D)
 germ={s:(c,t) for c,s,t in x['children'] if s in seeds}
 assert len(germ)==sum(r[1] in seeds for r in x['children'])
 for g,(c,t) in germ.items():
  assert c>g and seeds[g][1]<=t and seeds[g][2]==[t,'Germinated']
 roots={m[0]:m for m in x['durable']}
 assert len(roots)==len(x['durable'])
 food_by=Counter()
 for c,(c1,g,t,seen,edible,m) in roots.items():
  assert c==c1 and c>g and g in germ and germ[g]==(c,t) and m==seeds[g][0]
  assert t<=begin+CUT*D and 7*D<=seen-t<8*D and type(edible) is bool
  food_by[moms[m][1]]+=int(edible)
 normal=mean(m[4]-begin for m in moms.values())
 early_days=ds[1:15];late=ds[29:43]
 r=dict(actual100=True,normalMeanTicks=normal,earlyDeaths=sum(m[4]-begin<7*D for m in moms.values()),
    trueSeeds=len(seeds),seedsBeforeDay5=sum(early.values()),foundersProducing=len(outputs),
    atLeast10=sum(v>=10 for v in outputs.values()),maximum=max(outputs.values(),default=0),
    rootsAt7=len(roots),edibleAt7=sum(food_by.values()),edibleMotherCount=sum(v>0 for v in food_by.values()),
    seedByRealOriginalLabel=[outputs[i] for i in range(100)],earlyByRealOriginalLabel=[early[i] for i in range(100)],
    earlyFoliage=sum(v['foliage'] for v in early_days),lateFoliage=sum(v['foliage'] for v in late),
    lateFungi=sum(v['fungi'] for v in late),lateMites=sum(v['mites'] for v in late),
    latePredators=sum(v['predators'] for v in late),lateLiquid=sum(v['water'][0] for v in late),
    lateFertile=sum(v['wetFertileSurface'] for v in late))
 for k,index in (('Leaf',0),('Seed',1),('Fungus',2),('Predator',5)):
  for m in ('typedMeals','typedMealEnergy'):
   r[f'late{k}{m}']=ds[42][m][index]-ds[28][m][index]
 for k in ('fungalBirths','miteBirths','predatorBirths'):
  r[f'late{k}']=ds[42][k]-ds[28][k]
 return r

report=[]
for n in labs:
 x,y=[load(n,a) for a in arms]
 xx,yy=x['opening'],y['opening']
 ignore={'byLabel','closePairs','maxGap'}
 assert {k:v for k,v in xx.items() if k not in ignore}=={k:v for k,v in yy.items() if k not in ignore}
 assert x['budget']==y['budget']
 changed={i for i,(a,b) in enumerate(zip(xx['byLabel'],yy['byLabel'])) if a!=b}
 assert len(changed)==14 and all((xx['byLabel'][i]-yy['byLabel'][i])%192==0 for i in changed)
 a,b=map(summarize,(x,y));reg=[]
 for stat in ('rootsAt7','earlyFoliage','lateFoliage','lateFungi','lateMites','latePredators','lateLiquid','lateFertile',
              'lateLeaftypedMeals','lateSeedtypedMeals','lateFungustypedMeals','latePredatortypedMeals',
              'lateLeaftypedMealEnergy','lateSeedtypedMealEnergy','lateFungustypedMealEnergy','latePredatortypedMealEnergy',
              'latefungalBirths','latemiteBirths','latepredatorBirths','foundersProducing','trueSeeds'):
  delta=1 if stat=='rootsAt7' else 2 if 'typedM' in stat or 'Births' in stat or stat=='trueSeeds' else 5
  if 5*b[stat]<4*a[stat] and a[stat]-b[stat]>delta:reg.append(stat)
 if b['edibleAt7']<a['edibleAt7']:reg.append('edibleAt7')
 if b['normalMeanTicks']<0.95*a['normalMeanTicks'] and a['normalMeanTicks']-b['normalMeanTicks']>D/4:reg.append('normalMeanTicks')
 if b['earlyDeaths']>a['earlyDeaths']+5:reg.append('earlyDeaths')
 # A bright stock block without animals has no literal meals in either arm;
 # require durable real foliage instead, not a substitute claimed as a bite.
 later=(b['lateLeaftypedMeals']>=a['lateLeaftypedMeals'] and b['lateLeaftypedMeals']>0 or
        b['lateFoliage']>=a['lateFoliage']+max(5,(a['lateFoliage']+9)//10))
 gains=sum(q>p for p,q in zip(a['seedByRealOriginalLabel'],b['seedByRealOriginalLabel']))
 passes=not reg and gains>=5 and b['trueSeeds']>=a['trueSeeds']+max(15,(a['trueSeeds']+9)//10) and (
        b['edibleAt7']>=a['edibleAt7']+1 and b['rootsAt7']>=a['rootsAt7'] and later)
 report.append(dict(case=n,stock=a,lessCrowded=b,actualSpreadLabels=sorted(changed),realLabelsWithNetSeedGain=gains,
   nearSpacingPairs=[99,72],materialRegression=reg,physicalSeedAndFoodGain=passes,
   absoluteNormal100To1000=[a['trueSeeds']>=1000,b['trueSeeds']>=1000]))
win={x['case'].split('-')[0] for x in report if x['physicalSeedAndFoodGain']}
regression=sum(bool(x['materialRegression']) for x in report)
good=not regression and win=={'spring','autumn'}
result=dict(status='R203_CROWDING_SUPPORTS_SEPARATE_NATURAL_GATE' if good else 'R203_MATCHED_CROWDING_NO_ADVANCE',
   naturalMapsNotTested=True,phaseMatchedActualNormal100=True,nonCausalSubMechanism=True,officialRelease=False,
   usefulSeasons=sorted(win),regressionBlocks=regression,report=report)
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status'])
