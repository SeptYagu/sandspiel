"""No new world or compiler: reconstruct R300 official summary from six exact raw fields."""
from pathlib import Path
import json,hashlib,sys,os,collections
OLD='c6d7e70904c6857d60147c0bc3341e5d424c88f1'
NATIVE='20133ac5dd2ebec903f331420f2c6ce352d8553f3bc9d000c6a0277b599f1126'
WF=os.environ['GITHUB_SHA'];assert WF!=OLD
p=Path(__file__).resolve().parent;original=p.parent/'paid-quarter-current-root-r300';sys.path.insert(0,str(original))
read=lambda f:json.loads(f.read_bytes());dg=lambda b:hashlib.sha256(b).hexdigest()
L=read(p/'prior-lock.json')
# Use unchanged previous source actual validation functions, not rerun its failed summary CLI.
path=original/'compare.py';raw=path.read_text();start=raw.index('case=sys.argv[1]')
ctx={'__file__':str(path)}
exec(compile(raw[:start],str(path),'exec'),ctx)
rows=[]
A,B=map(Path,sys.argv[1:]);assert set(x.name for x in A.iterdir())=={'r300-field-'+k for k in L}
for k,l in L.items():
 d=A/('r300-field-'+k);assert ctx['seal'](d)==l['members'];assert (d/'source').read_text().splitlines()==l['sourceLines']==[OLD,'b9deb65e30afc3c82445b08211e0d24ac56e698c'];assert (d/'binary.sha256').read_text().strip()==NATIVE
 v=read(d/'native.json');r=read(d/'result.json');assert(r['source'],r['key'])==(OLD,k)
 assert r['candidate']==ctx['audit'](v,'hydration')
 q=ctx['pay'](v);assert [a for a in q if q[a]!=r['actualQuarter'][a]]==['waterPaymentGroups']
 # JSON object keys must be strings, and all actual values were already correct.
 assert all(isinstance(a,int)for a in q['waterPaymentGroups']) and all(isinstance(a,str)for a in r['actualQuarter']['waterPaymentGroups'])
 canonical=json.loads(json.dumps(q))
 assert canonical==r['actualQuarter']
 assert r['candidate']['actualDirectSeeds']>=1000 and r['actualQuarter']['materialEveryDay']
 rows.append(r)
assert len(rows)==6
(B/'summary.json').write_text(json.dumps({'source':OLD,'evidenceWorkflowHead':WF,'originalRun':51733417493,'originalFailedSummaryJob':159931804023,'originalFailureRetained':True,'decodedOriginalFailedLogSHA256':'09ac7bfb078fe747ecd183f3d957368560dce871a3ed9fc62bf94a31666264af','onlyActualSummaryAssertionMismatch':'waterPaymentGroups integer dictionary keys vs JSON string keys','actualNewlyExecutedWorlds':0,'noNewCompilation':True,'replayedActualOriginalSuccessfulWorlds':6,'actualNormalAgeTrueResourceAndIdentity':True,'actualAllSixAtLeast1000DirectSeeds':True,'noDeployment':True,'originalBinarySHA':NATIVE,'exactOriginalMemberManifests':L,'results':rows},indent=2,sort_keys=True)+'\n')
