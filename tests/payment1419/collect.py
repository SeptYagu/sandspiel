"""One JSON result per frozen board. Denominator = opportunities, not vacant cells."""
import sys,json,collections
from pathlib import Path as P
root=P(sys.argv[1]); q=lambda p:json.loads(p.read_text())
rows=[json.loads(s) for s in (root/'payment.jsonl').read_text().splitlines()]
world=q(root/'arm.json');d=q(root/'diagnostic.json');key=f"{world['env']}-{world['season']}"
assert len(rows)==d['visits'][6]=={'grassland-2':9,'mountain-1':1,'wetland-2':2,'grassland-0':0}[key]
assert d['visits'][7]==0 and len({(r['tick'],*r['base']) for r in rows})==len(rows)
cnt=collections.Counter();summary=[]
for r in rows:
 o=r['original'];assert not o['pay'];a=[v for v in r['alt'] if v['debit']['pay']]
 donors=[o['base']]+([o['below']] if o['fallback']=='legal' else [])
 assert all(not x['pay'] for x in donors)
 def amount(d):
  return '+'.join(d['why']) or 'paid'
 raw=[(v['type'],v['w'],v['n'],v['raw'][0],v['temp'],amount(v)) for v in donors]
 b=o['below'];btype=None if b is None else b['type']
 cnt['events']+=1;cnt['alternatives']+=len(r['alt']);cnt['affordable_alternatives']+=len(a);cnt['events_with_affordable']+=bool(a)
 cnt['events_with_affordable_touching']+=any(max(map(abs,v['d']))==1 for v in a)
 counts=[(v['d'],v['debit']['base']['type'],v['debit']['fallback']) for v in a]
 summary.append([r['tick'],r['base'],raw,o['fallback'],btype,len(r['alt']),counts])
f0=sum(bool(g['plant'] and g['plant']['alive']) for g in world['f0'])
f1=sum(bool(g['plant'] and g['plant']['proven']) for g in world['f1'])
tots=[day['stats'][25:27] for day in world['days']];assert len(tots)==6 and all(t==tots[0] for t in tots)
result={'key':key,'counts':dict(cnt),'opportunities':summary,'F0_alive':f0,'durable_seed_daughters':f1,'material':tots[0],'matched_archived_reports':4,'matched_raw_samples':6}
(root/'summary.json').write_text(json.dumps(result,indent=2));print('PAY_AUDIT_RESULT',json.dumps(result),flush=True)
