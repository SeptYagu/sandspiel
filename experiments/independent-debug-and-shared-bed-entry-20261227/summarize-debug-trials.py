#!/usr/bin/env python3
"""Passive, strict parser of actual original debug test receipts, never a release verdict."""
from pathlib import Path
import json, re, sys
p=Path(sys.argv[1])
order=['1-baseline','2-candidate','3-candidate','4-baseline']
status={}
if (p/'diagnostic-status.txt').is_file():
    for ln in (p/'diagnostic-status.txt').read_text().splitlines():
        k,v=ln.split('=',1)
        if k in status or k not in order:
            raise ValueError('duplicate or unknown diagnostic receipt')
        status[k]=int(v)
out=[]
for k in order:
    log=p/(k+'-native.log')
    t=log.read_text() if log.is_file() else ''
    guards=re.findall(r'^test bench::tests::perf_empty_world_tick_stays_cheap \.\.\. (ok|FAILED|ignored)$',t,re.M)
    elapsed=re.findall(r'an empty 300x300 tick took ([0-9.]+) ms',t)
    result=re.findall(r'^test result: (?:ok|FAILED)\..*$',t,re.M)
    # Success does not reveal an exact per-tick measure; only failures print
    # rounded 0.1ms. Never substitute suite elapsed for guard elapsed.
    files={v:(p/(k+'-'+v)).is_file() for v in ['native.log','time.txt','before.txt','after.txt','guard.txt']}
    complete=(k in status and all(files.values()) and len(guards)==1 and guards[0] in ['ok','FAILED']
        and len(result)==1 and ((guards[0]=='FAILED' and len(elapsed)==1) or (guards[0]=='ok' and not elapsed))
        and ((status[k]==0 and result[0].startswith('test result: ok')) or (status[k]!=0 and result[0].startswith('test result: FAILED'))))
    out.append(dict(trial=k,exit=status.get(k),guard=guards,printedFailurePerTickMs=elapsed,
                    nativeSuiteResult=result,receiptFilesPresent=files,complete=bool(complete)))
complete=all(r['complete'] for r in out)
counts={arm:{'pass':sum(r['guard']==['ok'] for r in out if r['trial'].endswith('-'+arm)),
             'fail':sum(r['guard']==['FAILED'] for r in out if r['trial'].endswith('-'+arm))}
             for arm in ['baseline','candidate']}
print(json.dumps(dict(scope='diagnostic only, never formal qualification',priorFullRun=52106489539,
    priorFullRunConclusion='failure',thresholdSeconds=0.02,thresholdUnchanged=True,
    samePhysicalRunnerWithinThisNewJob=True,samePhysicalRunnerAsRun110NotClaimed=True,
    assertSuccessDoesNotPrintPerTick=True,allActualReceiptsComplete=complete,trials=out,
    guardOutcomeCounts=counts,formalQualification=False,productionPublication=False,
    warning='Four paired outcomes can support or weaken a candidate-specific regression hypothesis; no causal certainty from four runs, no deployment/release inference.'),indent=2))
if not complete: sys.exit(3)
