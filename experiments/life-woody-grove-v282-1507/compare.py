"""Audit exact stock original-seed -> whole-wood LIFE study. No game execution."""
from collections import Counter, defaultdict
from fractions import Fraction
from hashlib import sha256
from pathlib import Path
import json, os, re, sys

FROZEN=json.loads(Path(__file__).with_name('frozen.json').read_text())
D=9600
NAMES=['spring','summer','autumn','winter']
P='9bf876313e0b6ec5fbd3e0f8991bc0ec3ac313ad'
STEM='life-woody-grove-v282-1507'
BASE=Path('experiments')/STEM
ALLOW=[f'.github/workflows/study-{STEM}.yml']+[str(BASE/x) for x in ('PREREG.md','compare.py','frozen.json','native.rs')]
HEX=re.compile(r'[0-9a-f]{64}')
FILES={'meta.txt','run.log','scope.txt'}
OUTCOMES={'Expired','Exhausted','Detached','Hazard','Temperature','LeafFall','Eaten','Overwritten'}

def get(text, mark):
    out=defaultdict(list)
    for line in text.splitlines():
        if line.startswith(mark+' '):
            r=json.loads(line[len(mark)+1:])
            assert type(r['ageOff']) is bool
            out[r['season'],r['seed'],r['ageOff']].append(r)
    return out

def verify(p, expected):
    cover=set()
    for line in (p/'evidence.sha256').read_text().splitlines():
        h,name=line.split('  ',1)
        assert name in FILES and name not in cover and HEX.fullmatch(h)
        assert not (p/name).is_symlink() and sha256((p/name).read_bytes()).hexdigest()==h
        cover.add(name)
    assert cover==FILES and {x.name for x in p.iterdir()}==FILES|{'evidence.sha256'}
    assert (p/'scope.txt').read_text().splitlines()==ALLOW
    meta=(p/'meta.txt').read_text().splitlines()
    assert meta[:4]==expected and re.fullmatch(r'[0-9a-f]{64}  crate/Cargo.lock',meta[4])
    return (p/'run.log').read_text()

def checks(w):
    op,day,rows,cl=w
    s,k,arm=op['season'],op['seed'],op['ageOff']
    t0=s*10*D; end=t0+FROZEN['horizonDays']*D; rcut=t0+FROZEN['recruitDays']*D
    assert (op['w'],op['h'],op['start'],op['horizon'])==(40,25,t0,end)
    assert op['sharedBed'] is True and HEX.fullmatch(op['hash'])
    assert op['sourceIds']==[0,1,2,3] and op['x']==FROZEN['locations']
    assert cl['ticks']==end and cl['snapshotSamples']==8*FROZEN['horizonDays']+1 and HEX.fullmatch(cl['terminalDigest'])
    assert len(day)==FROZEN['horizonDays']+1 and len(rows)==4
    assert [q['slot'] for q in rows]==list(range(4))
    seedlings=[]
    for idx,q in enumerate(rows):
        assert q['sourceId']==idx and q['origin']==[op['x'][idx],16]
        assert 0<=q['ownRootStemSamples']<=q['trackedLiveSamples']<=cl['snapshotSamples']
        assert q['unsupportedSamples']==q['trackedLiveSamples']-q['ownRootStemSamples']
        assert 0<=q['adjacentOtherSamples']<=q['trackedLiveSamples']
        assert 0<=q['foliarSamples']<=q['trackedLiveSamples'] and q['maxLeaves']>=0
        assert bool(q['foliarSamples'])==bool(q['maxLeaves'])
        assert (q['firstOwnConnection'] is not None)==bool(q['ownRootStemSamples'])
        assert (q['firstUnsupported'] is not None)==bool(q['unsupportedSamples'])
        obj=q['tree']; seed_end=q['seedEnd']
        if obj is None:
            assert not q['trackedLiveSamples']
            if seed_end is not None:
                assert t0<=seed_end[0]<=end and seed_end[1] in OUTCOMES
                if arm:assert seed_end[1]!='Expired'
            continue
        assert obj['id']>=4 and obj['parent']==idx and t0<obj['birth']<=end
        assert seed_end==[obj['birth'],'Germinated']
        assert type(obj['registered']) is bool and obj['registered']==(obj['birth']<=rcut)
        assert type(obj['censored']) is bool and obj['censored']==(obj['endpoint'] is None)
        assert obj['limit']>0
        et=end if obj['censored'] else obj['endpoint'][0]
        assert obj['observed']==et-obj['birth'] and obj['birth']<=et<=end
        assert (obj['endTissue'] is None)==obj['censored']
        if obj['endpoint'] is not None:
            assert obj['endpoint'][1] in OUTCOMES
            if arm:assert obj['endpoint'][1]!='Expired'
            h=obj['endTissue'];assert h['role'] in ('TreeRoot','TreeStem','TreeLeaf')
        for dt in (q['firstOwnConnection'],q['firstUnsupported']):
            if dt is not None:assert obj['birth']<=dt<=et and (dt-t0)%(D//8)==0
        seedlings.append(obj)
    assert len({q['id'] for q in seedlings})==len(seedlings)
    for i,q in enumerate(day):
        assert q['ticks']==t0+i*D
        assert (q['water'],q['mineral'])==(op['water'],op['mineral'])
        assert len(q['physicalWater'])==8 and sum(q['physicalWater'])==op['water']
        assert 0<=q['directTreesAlive']<=q['directTreesBorn']<=4
        assert q['directTreesBorn']==sum(r['birth']<=q['ticks'] for r in seedlings)
        assert q['directTreesAlive']==sum(r['birth']<=q['ticks'] and (r['endpoint'] is None or r['endpoint'][0]>q['ticks']) for r in seedlings)
        assert q['originalSeedAlive']==sum(r['seedEnd'] is None or r['seedEnd'][0]>q['ticks'] for r in rows)
        assert len(q['tissueCounts'])==3 and all(x>=0 for x in q['tissueCounts'])
        for k in ['realMiteMeals','realPredatorMeals']:
            assert q[k]>= (day[i-1][k] if i else 0)

def arm_summary(rows):
    trees=[r['tree'] for r in rows if r['tree'] is not None]
    enrolled=[r for r in trees if r['registered']]
    return dict(slots=len(rows),germinated=len(trees),late=len(trees)-len(enrolled),
        seedsStillLiving=sum(r['seedEnd'] is None for r in rows),
        seedOutcomes=dict(sorted(Counter('seedRightCensored' if r['seedEnd'] is None else r['seedEnd'][1] for r in rows).items())),
        earlyMeanDays=float(Fraction(sum(o['observed'] for o in enrolled),len(enrolled)*D)) if enrolled else None,
        earlyTreeOutcomes=dict(sorted(Counter('treeRightCensored' if o['censored'] else o['endpoint'][1] for o in enrolled).items())),
        earlySum=sum(o['observed'] for o in enrolled),
        earlyN=len(enrolled),
        earlyCensored=sum(o['censored'] for o in enrolled),
        trueFooted=sum(r['ownRootStemSamples']>0 for r in rows),
        unsupported=sum(r['unsupportedSamples'] for r in rows),
        crossOwnerAdjacent=sum(r['adjacentOtherSamples'] for r in rows),
        originalsWithObservedLeaves=sum(r['foliarSamples']>0 for r in rows))

def decide(worlds):
    out=[]
    for season in range(4):
        pairs=[w for w in worlds if w[0][0]['season']==season]
        assert len(pairs)==5
        left=[r for a,b in pairs for r in a[2]]
        right=[r for a,b in pairs for r in b[2]]
        n,o=map(arm_summary,(left,right))
        assert n['slots']==o['slots']==20
        matching=sum(a['tree'] is not None and b['tree'] is not None and
                     a['tree']['registered'] and b['tree']['registered'] and
                     a['tree']['birth']==b['tree']['birth'] for a,b in zip(left,right))
        topology=all(r['ownRootStemSamples']>0 and not r['unsupportedSamples'] for r in left+right)
        ratio=None
        design='unresolved_not_full_cohort_or_connectivity'
        if matching!=20 or not topology:
            actual='unresolved_not_full_cohort_or_connectivity'
        else:
            if n['earlyCensored'] or not n['earlySum']:
                actual='normal_denominator_unresolved'
            else:
                ratio=Fraction(o['earlySum'],n['earlySum'])
                actual='pass_lower_bound' if ratio>=Fraction(6,5) else 'off_right_censored_unresolved' if o['earlyCensored'] else 'complete_fail'
            design='pass_lower_bound' if o['earlySum']>=5068080*20 else 'off_right_censored_unresolved' if o['earlyCensored'] else 'complete_fail'
        out.append(dict(season=NAMES[season],normal=n,off=o,matchingEarlyRecruitment=matching,
            allTwentySampledOwnConnectivity=topology,actualVerdict=actual,designVerdict=design,
            actualRatioLowerBound=float(ratio) if ratio is not None else None))
    return out

def main(raw,outpath):
    head=os.environ['GITHUB_SHA']
    assert re.fullmatch('[0-9a-f]{40}',head)
    assert {p.name for p in raw.iterdir()}=={f'wood-life-{s}-{b}' for s in range(4) for b in range(2)}
    worlds=[]
    for s in range(4):
        for b in range(2):
            text=verify(raw/f'wood-life-{s}-{b}',[head,P,str(s),str(b)])
            keys=FROZEN['seeds'][s][:3] if b==0 else FROZEN['seeds'][s][3:]
            assert text.count(f'WOOD_LIFE_WITNESS {s} {b} {len(keys)}')==1
            assert 'test result: ok. 1 passed; 0 failed;' in text
            a,ds,rs,z=[get(text,m) for m in ('WOOD_LIFE_OPEN','WOOD_LIFE_DAILY','WOOD_LIFE_END','WOOD_LIFE_CLOSED')]
            groups={(s,k,off) for k in keys for off in (False,True)}
            assert set(a)==set(ds)==set(rs)==set(z)==groups
            for k in keys:
                pair=[]
                for off in (False,True):
                    j=(s,k,off);op,=a[j];cl,=z[j];w=(op,ds[j],rs[j],cl);checks(w);pair.append(w)
                assert {k:v for k,v in pair[0][0].items() if k!='ageOff'}=={k:v for k,v in pair[1][0].items() if k!='ageOff'}
                worlds.append(pair)
    assert len(worlds)==20
    rows=decide(worlds)
    print('WOOD_LIFE_VALID_OBSERVATION originalPlantedSlotsPerMode=80 matchedOpenings=20 days=56')
    for r in rows:
        print(r['season'],r['matchingEarlyRecruitment'],r['normal'],r['off'],r['actualVerdict'],r['designVerdict'])
    outpath.write_text(json.dumps(dict(head=head,scope='native_v282_one_existing_woody_grove',
        pairs=20,ledgerChecksPerWorld=8*56+1,patchedRuntime=False,results=rows,raw=worlds),sort_keys=True,indent=2)+'\n')

if __name__=='__main__':
    main(*map(Path,sys.argv[1:]))
