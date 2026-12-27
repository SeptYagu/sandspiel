#!/usr/bin/env python3
"""Compare two genuine official LIFE artifacts, validating original raw hashes and links first.
Do not generate candidate data or mislabel a prior baseline as a new result.
"""
import csv,io,json,hashlib,zipfile,sys
from pathlib import Path
BASE='cf73d78a2c3fee45b278e8b75c3c3d4600ac9645'
CAND='b3c50469510db35da72c80f4edbbe55bfe9caf03'
BASE_ZIP_SHA='30a6c22b585f84e935dea29cb17c69f3a04d532b791f284235e1d076070334a2'
H=lambda b:hashlib.sha256(b).hexdigest()
J=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
def rec(b):return dict(bytes=len(b),sha256=H(b),git=J(b))
def csvrows(z,n):return list(csv.DictReader(io.TextIOWrapper(z.open(n),encoding='utf-8',newline='')))
def audit(z,source):
    seeds=((16,73,191,1,2),(3,4,5,6,7),(8,9,10,11,12),(13,14,15,17,18))
    expected={'cohorts.csv','individuals.csv','timeline.csv'}
    worlds={};heads={};physical=0;all_entries={}
    for season,values in enumerate(seeds):
      for seed in values:
       for arm in (0,1):
        w=f'{season}-{seed}-{arm}';expected.add(f'{w}/limits.json');chunks=[];prev=None;run=None
        for i in range(7):
          n=f'{w}/{i}';expected.update([n+'.json',n+'.sha256'])
          b=z.read(n+'.json');d=H(b);h=z.read(n+'.sha256')
          assert h.decode().strip()==d,(source,w,i,'raw SHA')
          j=json.loads(b);r=j['run']
          if i==0:
            run=r;prev=r['initial']
            assert r['sha']==source and (r['season'],r['seed'],r['no_expiry'])==(season,seed,bool(arm))
          assert r==run and j['index']==i and j['previous']==prev,(source,w,i,'chain')
          prev=d;chunks.append(j['state']);physical+=1
        heads[w]=prev;worlds[w]=({k:v for k,v in run.items()if k!='sha'},chunks,z.read(f'{w}/limits.json'))
    assert len(z.namelist())==len(set(z.namelist()))==len(expected)==603
    assert set(z.namelist())==expected and len(worlds)==40 and physical==280
    individuals=csvrows(z,'individuals.csv');assert len(individuals)==7167,(source,len(individuals))
    for r in individuals:
      assert r['sha']==source and r['head']==heads[r['world']],(source,r['world'],'report head link')
      del r['sha'];del r['head']
    for name in sorted(expected):all_entries[name]=rec(z.read(name))
    return dict(worlds=worlds,individuals=individuals,cohorts=z.read('cohorts.csv'),timeline=z.read('timeline.csv'),heads=heads,
      entries=all_entries,actualFiles=603,actualWorlds=40,actualCheckpointHashes=280,actualLinkedIndividuals=7167)
def qualify(base,candidate,candidate_sha):
    base_raw=base.read_bytes();new_raw=candidate.read_bytes();assert H(base_raw)==BASE_ZIP_SHA and len(base_raw)==2086520
    assert H(new_raw)==candidate_sha
    with zipfile.ZipFile(io.BytesIO(base_raw))as zb,zipfile.ZipFile(io.BytesIO(new_raw))as zc:
      b=audit(zb,BASE);a=audit(zc,CAND);assert b['worlds']==a['worlds'],'actual OFF native physical, resources, limits or full lineage differs'
      assert b['individuals']==a['individuals'],'actual OFF normalized individual rows differ'
      assert b['cohorts']==a['cohorts'] and b['timeline']==a['timeline'],'actual official LIFE reports differ'
      count=0
      for w in sorted(b['worlds']):
       for i in range(7):
        n=f'{w}/{i}.json';bb=zb.read(n);aa=zc.read(n)
        oldj=json.loads(bb);newj=json.loads(aa)
        # Every original serialized byte must agree after substituting only
        # the actual source identifier and the independently validated prior
        # checkpoint digest in their explicit JSON field occurrences.
        assert newj['run']['sha']==CAND and oldj['run']['sha']==BASE
        oldtag=b'"sha":"'+BASE.encode()+b'"';newtag=b'"sha":"'+CAND.encode()+b'"'
        oldprev=b'"previous":"'+oldj['previous'].encode()+b'"';newprev=b'"previous":"'+newj['previous'].encode()+b'"'
        assert bb.count(oldtag)==1 and bb.count(oldprev)==1
        assert bb.replace(oldtag,newtag,1).replace(oldprev,newprev,1)==aa,(w,i,'raw beyond metadata')
        count+=1
      assert count==280
    return dict(scope='actual original official LIFE gate regression; candidate default OFF; not ecological LIFE-120 final goal',
      actualBaselineArtifactId=17986396314,actualBaselineSource=BASE,actualCandidateSource=CAND,actualBaselineRaw=rec(base_raw),actualCandidateRaw=rec(new_raw),
      actualFilesEach=603,actualWorldsEach=40,actualRawHashesAndChainVerifiedEach=280,actualPhysicalStatesTrueLineageResourceLimitsExact=280,
      actualRawJsonExactExceptSourceAndPredecessorHash=280,actualAll40LimitsRawExact=True,actualLinkedNormalizedIndividualsExact=7167,
      actualCohortsRawByteExact=True,actualTimelineRawByteExact=True,actualCohortRows=len(b['cohorts'].splitlines())-1,actualTimelineRows=len(b['timeline'].splitlines())-1,
      actualOldSourceHeads=b['heads'],actualNewSourceHeads=a['heads'],actualBaselineEntries=b['entries'],actualCandidateEntries=a['entries'])
if __name__=='__main__':
 if sys.argv[1]=='--baseline-only':
  p=Path(sys.argv[2]);assert H(p.read_bytes())==BASE_ZIP_SHA and p.stat().st_size==2086520
  with zipfile.ZipFile(p)as z:
   x=audit(z,BASE);print(json.dumps(dict(scope='only actual preceding official v331 baseline audited; new run not measured yet',actualBaselineRaw=rec(p.read_bytes()),actualBaselineArtifactId=17986396314,actualFiles=x['actualFiles'],actualWorlds=x['actualWorlds'],actualHashesAndLinks=x['actualCheckpointHashes'],actualLinkedIndividuals=x['actualLinkedIndividuals']),indent=2))
 else:
  print(json.dumps(qualify(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3]),indent=2))
