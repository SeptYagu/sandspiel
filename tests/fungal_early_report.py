import json,sys
from collections import Counter
seen={}
for line in open(sys.argv[1]):
 if 'FUNGAL_EARLY ' in line:
  r=json.loads(line.split('FUNGAL_EARLY ',1)[1])
  k=r['layout'],r['season'],r['seed']
  assert k not in seen
  seen[k]=r
assert len(seen)==40
for name in ('same','spacing'):
 group=[x for k,x in seen.items() if k[0]==name]
 assert len(group)==20
 summary=Counter();sources=Counter()
 for row in group:
  assert row['ledger']==seen['same',row['season'],row['seed']]['ledger']
  summary.update(cause for tick,cause in row['founder_losses'])
  for b in row['bites']:
   if b["founder"] and b["last_part"]:
    pos=lambda idx:divmod(idx,row['height'])
    tick=b["tick"]-row["start"]
    sources[str((pos(b['source']),pos(b['target']),tick))]+=1
    if name=='same' and tick==8 and b['target_id']==10:
     print('EARLY_ACTOR',row['season'],row['seed'],b['source_id'],pos(b['source']),pos(b['target']))
 print(json.dumps({'layout':name,'trials':len(group),'endpoint_counts':summary,'terminal_bites':sources}))
