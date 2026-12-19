from pathlib import Path
import os,subprocess
def worlds():
 return [(sd,ss) for sd in (17040001,17040002) for ss in (1,3)]
def name(sd,ss):return f'dev-{sd}-s{ss}'
def run_native(parent,sd,ss):
 dest=parent/name(sd,ss);dest.mkdir(parents=True,exist_ok=False)
 for habitat in ('mixed','forest'):
  env=dict(os.environ,PROOF=str(dest.resolve()),FUNGAL_DEVSEED=str(sd),FUNGAL_SEASON=str(ss),FUNGAL_HABITAT=habitat,FUNGAL_OUT=str((dest/('fungi-'+habitat+'.jsonl')).resolve()))
  subprocess.run(['cargo','test','--quiet','--release','--manifest-path','exact-source/crate/Cargo.toml','--lib','fungal_founder_life_reference','--','--ignored'],env=env,stdout=__import__('sys').stderr,check=True)
 return dest
