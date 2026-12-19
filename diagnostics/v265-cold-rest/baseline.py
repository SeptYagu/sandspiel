"""Attest fresh A against exact digest commitments to the EXISTING calibration archive.
--audit-original reads existing archived records, no fixtures or simulator. Normal mode is CI-only."""
import hashlib,json,struct,sys,zipfile
from pathlib import Path
SRC_OLD="82795901e025b4e8e7d69e8ecb2115277d003b23"
ZIP="c529930f40853578a3a99b5517754969775e3cc4d7006103469a11a02d3d6462"
NAMES="header cells temperatures births winds burns rng weather shared-bed ecology water-ledger animal-births animal-deaths grass-germinations".split()
SEEDS=(17040001,17040002)
def ck(ok,m):
 if not ok:raise ValueError(str(m))
def h(b):return hashlib.sha256(b).hexdigest()
def fields(b):
 a=[];p=0
 for _ in range(14):
  n=struct.unpack_from('<I',b,p)[0];p+=4;ck(p+n<=len(b),'field truncation');a.append(b[p:p+n]);p+=n
 ck(p==len(b),'trailing state data');return a
def lj(b):return [json.loads(q) for q in b.splitlines()]
def attest(zpath,proof,commit,roots,diag):
 archive=zpath is not None
 if archive:
  ck(zpath.stat().st_size==19696031 and h(zpath.read_bytes())==ZIP,'wrong original archive')
  z=zipfile.ZipFile(zpath)
 zroots={};checks={};norm=checked=founders=positive=0
 for seed in SEEDS:
  for season in (1,3):
   start=season*96000;case=f'dev-{seed}-s{season}'
   if archive:
    rows=json.loads(z.read(case+'/compared-native-state-identity-sha256.json'));old={n:(l,d) for n,l,d in rows}
    ck(len(rows)==len(old)==520,'bad archived window')
   else:
    folder=proof/case
    pub=json.loads((folder/'normal-world-parity.json').read_bytes())
    ck(len(pub)==2 and [r['habitat'] for r in pub]==['mixed','forest'],'normal habitats')
    for q in pub:
     ck((q['seed'],q['season'],q['normal'],q['matches'],q['count'],q['firstDifference'],q['fields'])==(seed,season,True,65,65,None,NAMES),'normal public mismatch')
     norm+=65
   for habitat in ('mixed','forest'):
    fname=f'fungi-{habitat}.jsonl';rs=lj(z.read('control/'+case+'/'+fname) if archive else (folder/fname).read_bytes())
    ck(len(rs)==8,'incomplete F0')
    for off in (False,True):
     key=f'{seed}/{season}/{habitat}/{int(off)}';w=[];sig=hashlib.sha256()
     def add(rec):
      buf=json.dumps(rec,separators=(',',':'),sort_keys=True).encode('ascii');sig.update(struct.pack('<I',len(buf)));sig.update(buf)
     add(['v264-historical-v1',seed,season,habitat,off])
     group=[r.copy() for r in rs if r['noExpiry'] is off]
     ck(len(group)==len(set(r['id'] for r in group))==4,'founder identity')
     for r in group:
      ck(r.pop('sha')==commit and r['birthTick']==start and r['seed']==seed and r['season']==season and r['habitat']==habitat and r['sharedBed'] is True,'wrong provenance/cohort')
      add(['F0',r]);founders+=1
     for t in range(start,start+76801,1200):
      suffix=f'{habitat}-{str(off).lower()}-{t:06}';n='raw-'+suffix+'.bin';i='id-'+suffix+'.json'
      if archive:vl,vh=old[n];il,ih=old[i]
      else:
       b=(folder/n).read_bytes();parts=fields(b);g=parts[-1];d=(folder/i).read_bytes();prefix=b[:len(b)-4-len(g)]
       ck(len(g)>=16 and len(g)%4==0,'invalid grass vector');v=struct.unpack('<'+'I'*(len(g)//4),g)
       first=max((start+4800)//9600,(t+4800)//9600-27);last=(t+4800)//9600
       ck(v[0]==start and len(v)==1+3*(last-first+1) and list(v[1::3])==list(range(first,last+1)),'grass complete daily coverage')
       ck(t!=start or v==(start,first,0,0),'grass pristine t0')
       positive+=bool(any(v[2::3]) or any(v[3::3]));vl,vh=len(prefix),h(prefix);il,ih=len(d),h(d)
      # Include both filenames, both lengths and both independent full digests at every fixed tick.
      row=['cp',t,n,vl,vh,i,il,ih];add(row);w.append(row);checked+=1
     zroots[key]=sig.hexdigest()
     if not archive:
      checks[key]=w
      if zroots[key]!=roots[key]:
       (diag/f'failed-window-{seed}-{season}-{habitat}-{int(off)}.json').write_text(json.dumps(dict(key=key,expected=roots[key],actual=zroots[key],actualWindow=w)))
       raise ValueError('historical state/identity or F0 mismatch: '+key)
 if archive:z.close()
 ck(len(zroots)==16 and checked==1040 and founders==64,'coverage')
 if archive:return zroots
 ck(set(zroots)==set(roots) and norm==520,'root/window/public coverage')
 (diag/'projected-13-and-ids.json').write_text(json.dumps(checks))
 return dict(worlds=16,normal14FieldWasmCheckpoints=norm,allNative13FieldAndIdArchiveChecks=checked,originalFounders=founders,nativeNonzeroGrassSnapshots=positive,ageOffWasmParity=False,historicalArchive=ZIP,archiveCommitmentMethod='length-prefixed canonical 4 F0 + 65 named, length-bound full digest pairs per world, 16 pinned SHA256s')
if __name__=='__main__':
 if sys.argv[1]=='--audit-original':
  print(json.dumps(attest(Path(sys.argv[2]),None,SRC_OLD,{},None),indent=2,sort_keys=True))
 else:
  roots=json.loads((Path(__file__).resolve().parent/'archive-window-hashes.json').read_bytes())
  print(json.dumps(attest(None,Path(sys.argv[1]),sys.argv[2],roots,Path(sys.argv[3]))))
