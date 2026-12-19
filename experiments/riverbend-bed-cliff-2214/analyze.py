#!/usr/bin/env python3
"""Classify archived evidence, never equate matching counts with full historical replay."""
import json,re,sys,os
from pathlib import Path
P=Path(sys.argv[1])
r=re.compile(r'STATE tick=(\d+) plants=(\d+) seeds=(\d+) mites=(\d+) pred=(\d+) fungi=(\d+) tree_seeds=(\d+) water=(\d+) mineral=(\d+) fnv=([0-9a-f]{16}) rng=\[(\d+), (\d+), (\d+)\]')
def load(label):
 p=P/(label+'.log');rc=P/(label+'.rc')
 rows={};summary={};removals=[]
 if p.exists():
  for l in p.read_text(errors='replace').splitlines():
   m=r.search(l)
   if m:
    q=list(m.groups());k=int(q[0]);assert k not in rows
    rows[k]=[int(x) for x in q[1:9]]+[q[9]]+[int(x) for x in q[10:]]
   if l.startswith('RB seed='):
    d=dict(re.findall(r'(\w+)=([\w/]+)',l))
    if d:summary[int(d['tick'])]=d
   if 'RB_cumulative_grass_cell_removals' in l:removals.append(l)
 return {'rc':int(rc.read_text()) if rc.exists() else None,'rows':rows,'lineage':summary,'branch_cause_counts':removals}
def build_report(p):
 r={k:load(k) for k in ['gold','A','B','holdA','holdB']}
 g,a,b=r['gold']['rows'],r['A']['rows'],r['B']['rows']
 expected={0:(377,13,13),325627:(582,8,0),331887:(4,6,0),336504:(9,4,0)}
 optional={1147748:('3749753784fd40b0',2826862272,2440961579,200),1148643:('e499483787270c53',278144586,3516062907,198),1149100:('7b694909fbf28a63',2115896747,1910156107,88)}
 phys={str(t):(None if t not in g else (tuple(g[t][:3])==v and tuple(g[t][6:8])==(61209,57003) and (t!=0 or tuple(g[t][:8])==(377,13,13,2,7,4,61209,57003)))) for t,v in expected.items()}
 late={str(t):(None if t not in g else tuple(g[t][8:])==v) for t,v in optional.items()}
 common=sorted(set(g)&set(a)); tracking_diff=[t for t in common if g[t]!=a[t]]
 t0=bool(0 in a and 0 in b and a[0][:8]==b[0][:8] and a[0][9:]==b[0][9:] and a[0][8]!=b[0][8])
 duration=403200
 actionable=all(v is True for v in phys.values()) and all(r[k]['rc']==0 for k in ('gold','A','B')) and bool(g) and set(g)==set(a)==set(b) and duration in g and not tracking_diff and t0 and all(v is not False for v in late.values())
 paired={str(t):{key:[r[z]['lineage'].get(t,{}).get(key) for z in ('A','B')] for key in ('founder_germ','founder_plants_lived_9600','new_seeds_from_founder_plants','own_plants_born_after25d_live','p','m','pred','fungi','trees','mite_births','pred_births','fungus_births')} for t in (115200,325627,331200,331887,345600,403200) if t in a and t in b}
 labels=('MATCHED_AGGREGATES_AND_INSTRUMENTATION_NOT_PROOF_OF_PHYSICAL_CAUSE' if actionable else ('MISMATCH_NOT_PHYSICAL_REPLAY' if any(v is False for v in phys.values()) or tracking_diff or any(v is False for v in late.values()) else 'INCOMPLETE_OR_UNMATCHED_NO_CAUSAL_ATTRIBUTION'))
 return {'classification':labels,'phase1_archived_count_matches':phys,'optional_physical_tick_fingerprints':late,'same_engine_native_vs_trackedA_ticks':common,'native_tracked_diff':tracking_diff,'initial_A_B_inventory_rng_match_except_layout':t0,'paired_at_actual_tick':paired,'removals_by_reason_A_B':[r[z]['branch_cause_counts'] for z in ('A','B')],'diagnostic_usable':actionable,'holdout_note':'1-day independent RNG smoke check only; not durable outcome or validation','all_phase_results':r}
if __name__=='__main__':
 o=build_report(P);(P/'result.json').write_text(json.dumps(o,indent=2)+'\n');print(o['classification'])
 # Delivery is not ecological success. No match or timeout must not appear as a passed investigation.
 sys.exit(0 if o['diagnostic_usable'] else 2)
