import json
from pathlib import Path
import sys
lines=Path(sys.argv[1]).read_text().splitlines()
def rows(k):return [json.loads(i[len(k)+1:]) for i in lines if i.startswith(k+' ')]
true,=rows('R65_OWN_VAPOR_GUARD')
neg=rows('R65_OWN_VAPOR_NEGATIVE')
assert all(true[k] is True for k in ('actual_own_steam','same_packet_and_heat','parent_and_child_rooted','same_parent','rng_equal','age_equal','wn_closed','own_event_native'))
assert (true['paid_e'],true['paid_n'],true['paid_branch_water'],true['new_seeds'])==(30,1,1,0)
assert len(neg)==11 and {n['case'] for n in neg}=={'regular_side','sealed','water','ice','ambient_not_own','no_n','low_energy','heat','mature','bank_source','bank_outlet'}
assert all(n['states_equal']==8 for n in neg)
Path(sys.argv[2]).write_text(json.dumps({'interpretation':'Mechanical native guard only; not ecology or release.','positive':true,'negative':neg},sort_keys=True,indent=2)+'\n')
