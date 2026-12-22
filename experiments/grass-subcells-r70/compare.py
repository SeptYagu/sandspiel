"""Interpret only the physical guard, never an ecological/release success."""
import re,json,sys
from pathlib import Path
p=Path(sys.argv[1])
proof={}
reg=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )R70_PROOF ')
for ln in p.read_text().splitlines():
    if (m:=reg.match(ln)):
        b=json.loads(ln[m.end():]); a=b['check']
        assert a not in proof
        proof[a]=b
assert set(proof)=={'production_and_root','actual_primitive_meal_and_shell','vigour','water','disabled_exact_repeat','real_whole_branch_blocks'}
a=proof['production_and_root']
assert a['freshGrainCommits']==4 and len(a['physicalIds'])==len(set(a['physicalIds']))==4
assert a['stockLegacySeedAtOwnLaunch']==0 and len(a['born'])==1 and a['trueRootCommits']
assert all(c[0] in a['physicalIds'] and c[4]==c[3]+1 for c in a['trueRootCommits'])
assert a['wholeGrowthCollisionApplied'] and a['steps']
assert all((s[2][1]==s[1][1]+1 and abs(s[2][0]-s[1][0])<=1) or
    (s[2][1]==s[1][1] and abs(s[2][0]-s[1][0])==1) for s in a['steps'])
assert any(s[2][1]==s[1][1] and abs(s[2][0]-s[1][0])==1 for s in a['steps'])
assert a['laterPostMotionSharedCoarse'] or any(s[2][0]//2==s[1][0]//2 and s[2][1]//2==s[1][1]//2 for s in a['steps'])
b=proof['actual_primitive_meal_and_shell']
assert b['closed'] and b['mealE']==28 and b['mealWater']==4 and b['shellStartQ']==4
assert len(b['eatenIds'])==len(set(b['eatenIds']))==4
assert b['nativeFaunaDecisionUntouched'] and sum(x[1] for x in b['returnedReal'])==4
assert all(proof[c]['equal'] and proof[c]['stockSeed']==1 and proof[c]['smallSeeds']==0 for c in ('vigour','water'))
assert proof['real_whole_branch_blocks']['actualReferenceCommits']>0 and proof['real_whole_branch_blocks']['treatmentCommits']==0
assert proof['real_whole_branch_blocks']['fixedNativeTrials']==24 and proof['real_whole_branch_blocks']['noSmallLoss'] and proof['real_whole_branch_blocks']['closed']
assert proof['disabled_exact_repeat']['equal'] and proof['disabled_exact_repeat']['steps']==512
out={'code':'R70_PHYSICAL_QUARTERS_NATIVE_PROOF_ONLY','candidateEcologyGainAuthorized':False,
 'ordinaryNormalLifespanProof':False,'publicReleaseAuthorized':False,'realMechanism':proof}
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['code'])
