from pathlib import Path
from hashlib import sha256
import json,os,sys
e,out=map(Path,sys.argv[1:])
cases=('g300-s','w300-u','g450-a','w450-w')
p=lambda k,a:f'worlds/{k}/{a}/'
keys={'Cargo.lock','rustc.txt','allow','source','build.log','local-binary.sha256','old-guard.json',
 'old-guard.log','brace-guard.json','brace-guard.log'}|{
 p(k,a)+f for k in cases for a in ('on','off') for f in ('native.json','opening.json','native.log')}
actual={}
for l in (e/'evidence.sha256').read_text().splitlines():
 h,k=l.split('  ./',1);assert k in keys and k not in actual
 assert sha256((e/k).read_bytes()).hexdigest()==h
 actual[k]=h
assert keys==set(actual)
assert {f.relative_to(e).as_posix() for f in e.rglob('*') if f.is_file()}==keys|{'evidence.sha256'}
assert actual['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
assert (e/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
assert (e/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
for rule in ('old-guard','brace-guard'):
 assert 'test result: ok. 1 passed; 0 failed' in (e/(rule+'.log')).read_text()
 read=json.loads((e/(rule+'.json')).read_bytes())
 assert read['native'] and read['noTreatment']
 assert read['exactPairs']==(3 if rule=='old-guard' else 6)
 if rule=='brace-guard':
  assert [x['case'] for x in read['results']]==list(range(6))
  for entry in read['results']:
   k=entry['case'];m=entry['body'][0]['movements'][0];b=m['lateralExistingBraces']
   assert m['kind']=='litterDown' and m['natalEmptyFall']==(k<4)
   if k<4:
    assert entry['body'][0]['actualTerminal'][1]=='Detached'
    assert any(a[0] is not None for a in b)==(k==0) and any(a[1] is not None for a in b)==(k==1)
   else:assert b is None
D=9600
results=[]
for k in cases:
 a,b=(json.loads((e/(p(k,i)+'native.json')).read_bytes()) for i in ('on','off'))
 for obj in (a,b):
  path=p(k,obj['arm'])
  assert obj['case']==k and obj['normalAge'] and obj['opening']==json.loads((e/(path+'opening.json')).read_bytes())
  assert 'test result: ok. 1 passed; 0 failed' in (e/(path+'native.log')).read_text()
 assert a['arm']=='on' and b['arm']=='off' and a['trace'] is not None and b['trace'] is None
 assert {n:v for n,v in a.items() if n not in ('trace','arm')}=={n:v for n,v in b.items() if n not in ('trace','arm')}
 assert len(a['checks'])==15
 assert all(d==i and t==a['opening']['openingTick']+D*i and len(h)==64 and w==a['checks'][0][4]
            for i,(d,t,h,_,w) in enumerate(a['checks']))
 actual_by_id={r[0]:r for r in a['trueGerminants']}
 assert len(actual_by_id)==len(a['trueGerminants'])
 assert len({r['child'] for r in a['trace']})==len(a['trace'])
 assert all(q['child'] in actual_by_id and q['actualTerminal']==actual_by_id[q['child']][4] for q in a['trace'])
 terminal={r[0] for r in a['trueGerminants'] if r[4] is not None and r[4][1]=='Detached' and 0<=r[4][0]-r[3]<=120}
 hits=[];other=[];ambiguous=0
 for q in a['trace']:
  c=q['child']
  if c not in terminal or q['firstAllDisconnected']!=q['actualTerminal'][0]:continue
  died=q['actualTerminal'][0]
  actual=[m for m in q['movements'] if m['natalEmptyFall'] and 0<=died-m['tick']<=8]
  if len(actual)>1:
   ambiguous+=1;continue
  if not actual:continue
  m=actual[0];g=m['lateralExistingBraces']
  assert m['kind']=='litterDown' and m['swap'] and m['targetBefore']['species']=='Empty'
  assert m['paidBed'] and m['currentLastOwnContacts']==[q['paidBed']] and m['src']==q['paidBed']
  assert m['src']==q['origin']+1 and m['dst']==m['src']+1
  record=dict(child=c,mother=q['mother'],paidOrganic=q['paidBed'],tick=m['tick'],realUnrooted=died,
      hard=any(z[0] is not None for z in g),soil=any(z[1] is not None for z in g))
  (hits if record['hard'] or record['soil'] else other).append(record)
 mothers={h['mother'] for h in hits};assert None not in mothers
 admit=len(mothers)>=5 and len(hits)>=6 and 4*len(hits)>=len(terminal)
 results.append(dict(case=k,board=a['opening']['n'],genuineDirectChildren=len(actual_by_id),observableVisible=len(a['trace']),
  actualEarlyDetachments=len(terminal),authenticatedNatalEmptyUnbraced=len(other),ambiguous=ambiguous,
  authenticatedNatalEmptySideBraced=len(hits),distinctActualMothers=len(mothers),observerOnOffExact=True,exactStateDays=15,
  qualify=admit,ids=hits))
admit={r['board'] for r in results if r['qualify']}=={300,450}
status='R215_ACTUAL_BRACE_EXPOSURE_REQUIRES_CAUSAL_GUARD' if admit else 'R215_NO_SCOPE_FOR_BRACED_NATAL_LITTER'
summary=dict(status=status,guardExactPairs=9,unchangedNative=True,notCausal=True,notRepro10=True,noRelease=True,results=results)
out.write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n');print(status)
