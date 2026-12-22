"""Only classify actual stock native layout guards. No treatment indication."""
import json,re,sys
from pathlib import Path
rows=[]
for line in Path(sys.argv[1]).read_text().splitlines():
    m=re.fullmatch(r'(?:test [\w:]+ \.\.\. )?R66_MICRO (\{.*\})',line)
    if m:rows.append(json.loads(m.group(1)))
assert len(rows)==4 and {k['case'] for k in rows}=={'real_lower_exit','dry_lower_exit','hard_lower_exit','immediate_old_exit'}
for r in rows:
    assert (r['true_stock_seed'],r['wn_exact'],r['rng_exact'],r['no_treatment'])==(1,True,True,True)
    assert r['hypothetical_lower_exits']==int(r['case'] in {'real_lower_exit','immediate_old_exit'})
    assert r['head_side_ready'] is (r['case']=='immediate_old_exit')
print(json.dumps({'guard':'NATIVE_STOCK_OBSERVER_ONLY','cases':rows},sort_keys=True))
