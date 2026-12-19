# Apply only to the temporary native GitHub Actions checkout after exact P1 staging.
from pathlib import Path as P
c=P('crate/src/colonization.rs')
s=c.read_text()
needle='    if s==Predator {u.corridor_visits[6]+=1;}'
assert s.count(needle)==1
c.write_text(s.replace(needle,needle+'\n    if s==Predator && u.prey_site_rule==1 { audit_slot(u,i,roll); }')+'\n'+P('tests/payment1419/audit.rs').read_text())
