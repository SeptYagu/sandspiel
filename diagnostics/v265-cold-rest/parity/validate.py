"""Prospective validation of frozen calibration and one untreated v265 panel. No model execution."""
import hashlib,json,os,struct,sys,zipfile
from pathlib import Path
OLD="82795901e025b4e8e7d69e8ecb2115277d003b23"
OLDZIP="c529930f40853578a3a99b5517754969775e3cc4d7006103469a11a02d3d6462"
NAMES="header cells temperatures births winds burns rng weather shared-bed ecology water-ledger animal-births animal-deaths grass-germinations".split()
def ck(b,msg):
 if not b: raise ValueError(str(msg))
def parsed(data,count):
 p=0;parts=[]
 for _ in range(count):
  n=struct.unpack_from('<I',data,p)[0];p+=4
  ck(p+n<=len(data),'length');parts.append(data[p:p+n]);p+=n
 ck(p==len(data),'trailing data')
 return parts
def hash_(b):return hashlib.sha256(b).hexdigest()
def pairs(rows):return [json.loads(r) for r in rows.splitlines()]
def main(zpath,proof,experiment):
 ck(len(experiment)==40 and all(c in '0123456789abcdef' for c in experiment),'expected real harness commit SHA')
 ck(hash_(zpath.read_bytes())==OLDZIP,'wrong v264 artifact')
 worlds=normal=all_native=founders=nonzero=0
 with zipfile.ZipFile(zpath) as z:
  for sd in (17040001,17040002):
   for ss in (1,3):
    start=ss*96000;name=f'dev-{sd}-s{ss}';d=proof/name
    m=json.loads(z.read(name+'/compared-native-state-identity-sha256.json'))
    manifest={file:(size,digest) for file,size,digest in m}
    ck(len(m)==len(manifest)==520,'archive rows');seen=set()
    p=json.loads((d/'normal-world-parity.json').read_text())
    ck(len(p)==2 and [g['habitat'] for g in p]==['mixed','forest'],'habitats')
    for row in p:
     ck((row['seed'],row['season'],row['normal'],row['matches'],row['count'],row['firstDifference'],row['fields'])==(sd,ss,True,65,65,None,NAMES),row)
     normal+=65
    for habitat in ('mixed','forest'):
     fn='fungi-'+habitat+'.jsonl'
     old=pairs(z.read('control/'+name+'/'+fn));fresh=pairs((d/fn).read_bytes())
     ck(len(old)==len(fresh)==8,'founder count')
     for x,y in zip(old,fresh):
      ck(x.pop('sha')==OLD and y.pop('sha')==experiment,'provenance')
      ck(x==y and y['seed']==sd and y['season']==ss and y['habitat']==habitat
         and y['sharedBed'] and y['birthTick']==start,(name,habitat,y['id']))
      founders+=1
     for off in (False,True):
      group=[x for x in fresh if x['noExpiry'] is off]
      ck(len(group)==len(set(x['id'] for x in group))==4,'cohort')
      worlds+=1
      for tick in range(start,start+76801,1200):
       suffix=f'{habitat}-{str(off).lower()}-{tick:06}'
       raw='raw-'+suffix+'.bin';ids='id-'+suffix+'.json'
       data=(d/raw).read_bytes();identity=(d/ids).read_bytes()
       fields=parsed(data,14);grass=fields[-1];prefix=data[:len(data)-4-len(grass)]
       oldlen,oldhash=manifest[raw]
       ck(len(prefix)==oldlen and hash_(prefix)==oldhash,(name,raw,'v264 shared 13 fields'))
       ck((len(identity),hash_(identity))==manifest[ids],(name,ids,'native ID'))
       ck(len(grass)>=16 and len(grass)%4==0,'invalid grass words')
       w=struct.unpack('<'+'I'*(len(grass)//4),grass)
       first=max((start+4800)//9600,(tick+4800)//9600-27);last=(tick+4800)//9600
       ck(w[0]==start and list(w[1::3])==list(range(first,last+1)) and len(w)==1+3*(last-first+1),(name,raw,'grass schema'))
       if tick==start:ck(w==(start,first,0,0),'new native tuple not pristine')
       if any(w[2::3]) or any(w[3::3]):nonzero+=1
       seen.update((raw,ids));all_native+=1
    ck(seen==set(manifest),'archive coverage')
 ck((worlds,normal,all_native,founders)==(16,520,1040,64),'panel coverage')
 print(json.dumps(dict(worlds=worlds,normal14FieldWasmCheckpoints=normal,allNative13FieldAndIdArchiveChecks=all_native,originalFounders=founders,nativeNonzeroGrassSnapshots=nonzero,ageOffWasmParity=False)))
if __name__=='__main__':main(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3])
