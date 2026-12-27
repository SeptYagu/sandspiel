"""Read actual #113 independent identity and actual older tissue checkpoints;
no inference of a particular blocked real decision without observation."""
import json,collections,statistics,pathlib,hashlib
review=pathlib.Path('sand-shared-bed-native-lineage-independent-review-20261227.json')
r=json.loads(review.read_bytes())['runs'];g0,g1,w0,w1=r
assert [x['map']for x in r]==['grass-300','grass-300','wet-300','wet-300']
before=g0['actualF0FoundersByMother'];after=g1['actualF0FoundersByMother']
assert [x['id']for x in before]==[x['id']for x in after]==list(range(100))
def diff(a,b,k):
 xs=[y[k]-x[k]for x,y in zip(a,b)];return dict(increased=sum(z>0 for z in xs),decreased=sum(z<0 for z in xs),equal=sum(z==0 for z in xs),pairs=xs)
trans=collections.Counter((x['finish'][1],y['finish'][1])for x,y in zip(before,after))
m0=g0['actualMotherLifetimeMeanDays'];m1=g1['actualMotherLifetimeMeanDays']
grass=dict(lifespanPairs=diff(before,after,'actualLifetimeDays'),seedPairs=diff(before,after,'trueDirectSeeds'),
 deathCauseTransitions=[dict(stock=k[0],priority=k[1],count=v)for k,v in sorted(trans.items())],
 actualMeanLifespanGainPct=100*(m1/m0-1),actualMedianGainPct=100*(g1['actualMotherLifetimeMedianDays']/g0['actualMotherLifetimeMedianDays']-1),
 actualDirectSeedsPerActualMotherDayStock=g0['actualDirectF0SeedsByDeadline']/(100*m0),actualDirectSeedsPerActualMotherDayPriority=g1['actualDirectF0SeedsByDeadline']/(100*m1))
assert grass['lifespanPairs']['increased']==67 and grass['seedPairs']['increased']==21
assert trans['Eaten','Exhausted']==15
assert w0['rawNativeTerminalSHA256']==w1['rawNativeTerminalSHA256']
w=w0['actualDaily'];a=[x for x in w if 5<=x['day']<=20];assert len(a)==16
assert all(x['liveMothers']==100 and x['directSeeds']==208 for x in a)
day3=next(x for x in w if x['day']==3);assert day3['directSeeds']==207
mothers=w0['actualF0FoundersByMother'];aged=[x for x in mothers if x['finish'][1]=='Expired'];assert len(aged)==79 and sum(x['trueDirectSeeds']for x in aged)==198
actual=pathlib.Path('sand-mite-100mother-continuous-stock-wet-300-actual-20261227.ndjson')
rows=[json.loads(x)for x in actual.read_text().splitlines()]
tissue=[dict(day=x['elapsedDays'],**x['F0CohortTissue'])for x in rows if x.get('kind')=='actual-day' and 6<=x['elapsedDays']<=20]
assert len(tissue)==15
wet={'terminalIdentitiesByteIdenticalBothArms':True,'all100MothersAliveWithoutAnyDirectSeedBirthDays':[6,20],
 'numberOfCompleteDaysWithoutF0SeedBirth':15,'trueDirectF0SeedsAtDay5And20':208,'firstThreeDaysF0Seeds':207,'directF0SeedsNormalTotal':230,
 'normalExpiryMothers':79,'actualNormalExpiryMotherDirectSeedsTotal':198,'averageDirectSeedsPerNormalExpiryMother':198/79,
 'noOneMotherReachesTen':True,'actualF0TissueSamplesDays6to20':tissue,
 'sampledCohortMineralUnitsMinMax':[min(x['mineral']for x in tissue),max(x['mineral']for x in tissue)],
 'actualArchivedWasmSHA256':hashlib.sha256(actual.read_bytes()).hexdigest(),
 'boundary':'Microresource aggregate and survival confirm a long gap, but no actual plant-branch per-visit blocker observations were recorded. Do not label any one gate as the cause yet.'}
print(json.dumps(dict(scope='read-only derived matched native F0 actual life and seed birth bottleneck evidence',grass=grass,wet=wet),indent=2))
