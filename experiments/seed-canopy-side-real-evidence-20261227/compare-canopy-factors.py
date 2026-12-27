from pathlib import Path
import hashlib,json,sys,subprocess
root=Path(sys.argv[1])
base=json.loads((Path(__file__).parent/'sand-seed-canopy-actual-baseline-summary-20261227.json').read_text())
baseline={(x['depth'],x['flip']):x for x in base['groups']}
summary={'scope':'research-only actual native build and physical cases, not field/lifetime gain or release','factor':{},'missingOrFailed':[]}
def check(c,msg):
 if not c:summary['missingOrFailed'].append(msg)
 return bool(c)
def mode_sha(a):
 return hashlib.sha256(json.dumps(a,sort_keys=True,separators=(',',':')).encode()).hexdigest()
all_groups={}
for factor in ('off','canopy','both'):
 p=root/('canopy-side-factor-'+factor);r={'status':{},'groups':[]};summary['factor'][factor]=r
 if not check(p.is_dir(),factor+' no artifact'):continue
 if not check((p/'evidence.sha256').is_file(),factor+' missing checksum manifest'):continue
 verify=subprocess.run(['sha256sum','--strict','--check','evidence.sha256'],cwd=p,capture_output=True,text=True)
 if not check(verify.returncode==0,factor+' artifact digest mismatch'):continue
 if not check((p/'status.txt').is_file(),factor+' absent status'):continue
 for line in (p/'status.txt').read_text().splitlines():
  key,val=line.split('=',1);r['status'][key]=int(val)
 for key in ('native-suite','native-replay','wasm-pack','paired-replay','mineral-ledger','grass-stage','straight-material','forest-native-wasm','actual-physical'):
  check(r['status'].get(key)==0,factor+' failed/missing '+key)
 if factor=='off':
  for key in ('native-history','historical-replay'):
   check(r['status'].get(key)==0,factor+' original historical drift '+key)
 else:r['historicalReplayExit']=r['status'].get('historical-replay')
 try:
  raw=[json.loads(line) for line in (p/'actual-physical.log').read_text().splitlines() if line.startswith('{')]
 except Exception:
  check(False,factor+' unreadable physical raw');continue
 if not check(len(raw)==8,factor+' group count'):continue
 all_groups[factor]={}
 for a in raw:
  key=(a['depth'],a['flip']);old=baseline[key];all_groups[factor][key]=a['stateRngSeal']
  check(a['stock']==old['stock'],factor+' stock mismatch '+str(key))
  check(len(a['completeActualRows'])==256,factor+' missing full records '+str(key))
  check(set(a['counts'])==set(old['mode']),factor+' control mode set '+str(key))
  rec={'depth':key[0],'flip':key[1],'stateRngSeal':a['stateRngSeal'],'mode':{}}
  if factor=='off':check(a['stateRngSeal']==old['stateRngSeal'],'OFF prior native physical seal drift '+str(key))
  for name in old['mode']:
   rows=[x for x in a['completeActualRows'] if x['mode']==name];current=a['counts'][name]
   check(len(rows)==64,factor+' seed coverage '+str(key)+' '+name)
   check(current['actualNaturalArrivalUnexpected']==0,factor+' actual unrelated arrival in controlled fixture '+str(key)+' '+name)
   digest=mode_sha(rows)
   rec['mode'][name]={'actualCounts':current,'previousActualCounts':old['mode'][name]['counts'],'actualRowsCanonicalSHA256':digest,'oldActualRowsCanonicalSHA256':old['mode'][name]['actualRowsCanonicalSHA256']}
   if name=='canopy-open' and key[0]>1 and factor!='off':
    side=sum(x['diag'] in x['snaps'][1]['visible'] and x['original'] not in x['snaps'][1]['visible'] for x in rows)
    rec['mode'][name]['actualOneStepSideDeparture']=side
    check(side==64,factor+' genuine one-step side release incomplete '+str(key))
    check(current['seedRemainedAtOriginal']==0 and current['actualGerm']>0,factor+' no genuine wet path germination gain '+str(key))
   else:
    check(digest==old['mode'][name]['actualRowsCanonicalSHA256'],factor+' unmodified control actual row drift '+str(key)+' '+name)
  r['groups'].append(rec)
if 'canopy' in all_groups and 'both' in all_groups:
 check(all_groups['canopy']==all_groups['both'],'Mite-only combination changes no-arrival physical controls')
summary['qualification']='HOLD: actual build and physical controls only; full normal-cycle field and original formal/hardware/browser release gates separate; retain all positives and negatives.'
print(json.dumps(summary,indent=2))
if summary['missingOrFailed']:sys.exit(1)
