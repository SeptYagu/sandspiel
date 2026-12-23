from pathlib import Path
from collections import Counter
import json,sys
src,out=map(Path,sys.argv[1:]);raw=json.loads(src.read_bytes())
assert raw['experimentalOnly'] is True
labels=('winter-one','winter-two','warm-young','cold-dry','cold-established','extreme-cold')
assert len(raw['pairs'])==len(labels)
score=[]
for j,(label,p) in enumerate(zip(labels,raw['pairs'])):
    a,b=p['stock'],p['candidate']
    assert a['label']==b['label']==label and a['enabled'] is False and b['enabled'] is True
    for k in ('opening','start','duration','origStamps','normalOriginals','wholeWN','checkpoints'):
        assert a[k]==b[k],(label,k)
    assert a['checkpoints'] and a['checkpoints'][-1][0]==a['start']+a['duration']
    originals=set(a['normalOriginals'])
    assert len(originals)==len(a['origStamps']) and len(originals)>=5
    measures=[]
    for o,enabled in ((a,False),(b,True)):
        e=Counter()
        for t,id,c,temp,v,w,bed,stock,did in o['focalColdDebits']:
            assert o['start']<t<o['start']+4800 and t%8==0 and (t//8)%32==0 and (t//8)%300>=32
            assert -12<=temp<3 and min(v,w,bed,stock)>0 and stock==1 and did is enabled and id in originals
            e[id]+=1
        food=o['firstOriginalRootedEdibleSpring']
        stamps=o['origStamps']
        assert len({id for id,t in food})==len(food)
        exits={id:stop for id,birth,stop in o['originalEndpoints']}
        assert set(exits)==originals
        assert all(id in originals and t>=o['start']+97200 and (exits[id] is None or t<exits[id][0]) for id,t in food)
        seeds=o['trueDirectSeeds']
        assert len({id for id,p,t,end in seeds})==len(seeds)
        assert all(id not in originals and p in originals and o['start']<t<=o['start']+o['duration']
            and (exits[p] is None or t<=exits[p][0]) for id,p,t,end in seeds)
        measures.append({'numberParents':len(originals),'nativeCostSlots':sum(e.values()),'parentsSixOrMore':sum(v>=6 for v in e.values()),
                         'foodSameOriginal':len(food),'trueDirectSeeds':len(seeds),
                         'actualOriginalEndpointCauses':dict(Counter(end[1] if end else 'still living' for end in exits.values()))})
    na,nb=measures
    if j<2:
        qualifies=(min(na['parentsSixOrMore'],nb['parentsSixOrMore'])>=2 and nb['foodSameOriginal']>na['foodSameOriginal']
                    and nb['trueDirectSeeds']>=na['trueDirectSeeds'])
    else:
        assert a['end']==b['end'] and not a['focalColdDebits'] and not b['focalColdDebits'],label
        if label=='extreme-cold': assert na['actualOriginalEndpointCauses']=={'Temperature':len(originals)}
        qualifies=True
    score.append(dict(label=label,stock=na,candidate=nb,qualifies=qualifies,
        closedAbsoluteWN=a['wholeWN'],startEquals=True,exactNegativeParity=(j>=2)))
positive=all(s['qualifies'] for s in score) and any(s['candidate']['trueDirectSeeds']>s['stock']['trueDirectSeeds'] for s in score[:2])
result={'status':'R146_CONTROLLED_YOUNG_COLD_RECOVERY_NOT_FIELD' if positive else 'R146_NO_CONTROLLED_YOUNG_COLD_RECOVERY',
        'experimentalOnly':True,'noFieldOrRelease':True,'pairs':score,'actual':raw}
out.write_text(json.dumps(result,sort_keys=True,indent=2)+"\n")
print(result['status']);sys.exit(0 if positive else 2)
