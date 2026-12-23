from pathlib import Path,PurePosixPath
from hashlib import sha256
import json,os,re,sys
root=Path(sys.argv[1]); out=Path(sys.argv[2])
keys=('grass-a-seeded','grass-a-bare','grass-b-seeded','grass-b-bare')
expected={f'r214-reference-{k}' for k in keys}|{'r214-one-batch'}
assert {p.name for p in root.iterdir()}==expected

def verify(name,case_names,batch):
    d=root/name;known={'Cargo.lock','allow','source','rustc.txt','guard.log','elapsed.json'}
    known|={f'cases/{k}/{v}' for k in case_names for v in ('opening.json','native.json','native.log')}
    if batch:known|={'build.log','local-binary.sha256'}
    seen={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        dig,n=line.split('  ./',1)
        assert n in known and n not in seen and '..' not in PurePosixPath(n).parts
        assert sha256((d/n).read_bytes()).hexdigest()==dig
        seen[n]=dig
    assert set(seen)==known
    assert seen['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
    src=(d/'source').read_text().splitlines()
    assert len(src)==3 and src[0]==os.environ['GITHUB_SHA'] and src[2]=='61683be02216b2d00d6deaad335c28002828450e'
    t=json.loads((d/'elapsed.json').read_text())
    assert t['mode']==('batch' if batch else 'reference')
    assert t['availableLogicalCPUs']>=4 and t['elapsedNanoseconds']>0
    assert t['compileMode']==('one-local-same-source-test-binary' if batch else 'cargo-matrix')
    log=(d/'guard.log').read_text()
    assert 'test result: ok. 1 passed; 0 failed' in log
    guard=[]
    marker='WATER_FLOW_NATIVE case='
    for line in log.splitlines():
        if marker not in line:continue
        _, evidence=line.split(marker,1)
        fields, end=evidence.rsplit(' exact_state_and_budget=',1)
        case, bins=fields.split(' bins=',1)
        assert re.fullmatch('[0-9]+',case) and end=='true'
        values=json.loads(bins)
        assert isinstance(values,list) and len(values)==7 and all(type(v) is int and v>=0 for v in values)
        guard.append((int(case),values))
    assert [int(i) for i,_ in guard]==list(range(10))
    e={}
    for k in case_names:
        p=d/'cases'/k
        raw=(p/'native.json').read_bytes();opening=(p/'opening.json').read_bytes()
        x=json.loads(raw)
        assert x['opening']==json.loads(opening)
        assert k==f"{x['case']}-{x['arm']}"
        assert x['normalAge'] is x['sameStateObserverOnOff'] is True and len(x['snapshots'])==17
        assert all([sum(s['water']),sum(s['mineral'])]==s['budget'] for s in x['snapshots'])
        assert 'test result: ok. 1 passed; 0 failed' in (p/'native.log').read_text()
        e[k]=(raw,opening)
    build_file=d/'build.log' if batch else d/'cases'/case_names[0]/'native.log'
    builds=re.findall(r'Finished `release` profile [^\n]*? in (?:(?P<m>[0-9]+)m )?(?P<s>[0-9]+(?:[.][0-9]+)?)s[ \t]*$',build_file.read_text(),re.MULTILINE)
    assert len(builds)==1,"an exact cold test compile receipt is required per selected build"
    if batch:
        assert re.fullmatch(r'[0-9a-f]{64}\n',(d/'local-binary.sha256').read_text())
    return t,e,guard,src,60*int(builds[0][0] or 0)+float(builds[0][1])

batch, b_data, guard, src, batch_compile=verify('r214-one-batch',keys,True)
refs=[]; per=[]
for k in keys:
    t,one,g,one_src,compile_time=verify(f'r214-reference-{k}',(k,),False)
    assert guard==g and src==one_src and batch['availableLogicalCPUs']==t['availableLogicalCPUs']
    assert b_data[k]==one[k]
    refs.append(t['elapsedNanoseconds'])
    per.append(dict(caseArm=k,matchedRawNativeSHA=sha256(one[k][0]).hexdigest(),
       matchedRawOpeningSHA=sha256(one[k][1]).hexdigest(),referenceColdCompileSeconds=compile_time,
       referenceMeasuredStepSeconds=t['elapsedNanoseconds']/1e9))
nb=batch['elapsedNanoseconds']; total=sum(refs); peak=max(refs)
occupancy=5*nb<=4*total; comparable_wall=10*nb<=13*peak
status='R214_LOCAL_REUSE_VALIDATED_FOR_THIS_WORKLOAD' if occupancy and comparable_wall else 'R214_REUSE_NOT_ADMITTED_FOR_THIS_WORKLOAD'
r=dict(status=status,allFourRawIdentical=True,actualGuardCases=len(guard),
       stepOccupancyGate=occupancy,stepCriticalPathGuard=comparable_wall,
       repeatedReferenceCompileSeconds=sum(p['referenceColdCompileSeconds'] for p in per),
       referenceStepSumSeconds=total/1e9,referenceMaxStepSeconds=peak/1e9,
       batchStepSeconds=nb/1e9,batchColdCompileSeconds=batch_compile,observedAvailableLogicalCPUs=batch['availableLogicalCPUs'],
       referenceCases=per,notGameSpeed=True,notEcologyGain=True,noRelease=True)
out.write_text(json.dumps(r,sort_keys=True,indent=2)+'\n');print(status)
