"""Fail closed on missing records or an unexplained replay change."""
import json, re, sys
from pathlib import Path

def ck(ok,why):
 if not ok: raise ValueError(why)

def read(log):
 points={};events={};mode=None
 for line in log.read_text().splitlines():
  p=line.strip().split()
  if p and p[0]=='COLD_REPLAY_MODE':
   _,w,m=p;mode=(int(w),m);ck(mode not in points,'duplicate mode');points[mode]={};events[mode]=[]
  elif p and p[0]=='COLD_REPLAY_POINT':
   _,w,m,step,state,kills,ledger=p;i=int(step)
   ck((int(w),m)==mode and i not in points[mode] and all(re.fullmatch(r'[0-9a-f]{64}',x) for x in (state,ledger)),'bad checkpoint')
   points[mode][i]=(state,int(kills),ledger)
  elif p and p[0]=='COLD_REPLAY_DEBIT':
   e=list(map(int,p[1:]));ck(len(e)==7 and mode is not None and mode[0]==300,'bad debit')
   t,i,temp,wet,pre,cost,post=e
   ck((t//8+i)%64==32 and -12<=temp<3 and 0<=wet<=6 and post==min(100,pre)-min(cost,min(100,pre)),'bad debit accounting')
   events[mode].append(e)
 exp={(w,m) for w in (93,300,450) for m in ('pre-meal','pre-hydration','open')}|{(93,'closed')}
 ck(set(points)==exp,'canonical replay coverage')
 for (w,m),v in points.items():ck(list(v)==list(range(8,(512 if w==93 else 160)+1,8)),'lost replay point')
 return points,events

def readwasm(path):
 end={};cell={}
 for line in path.read_text().splitlines():
  p=line.split()
  if p and p[0]=='COLD_WASM_TERMINAL':
   _,w,t,old,new=p;w=int(w);ck(w not in end,'duplicate wasm terminal');end[w]=(int(t),old,new)
  elif p and p[0]=='COLD_WASM_CELL':
   _,side,step,t,j,*value=p
   key=(side,int(step),int(j));ck(key not in cell and len(value)==5,'bad raw cell');cell[key]=list(map(int,[t,*value]))
 ck(set(end)=={93,300,450} and len(cell)==8,'missing wasm coverage')
 return end,cell

def main(out):
 ap,ae=read(out/'A-native.log');bp,be=read(out/'B-native.log')
 aw,ac=readwasm(out/'A-wasm.log');bw,bc=readwasm(out/'B-wasm.log')
 results=[];keys=[]
 guard_path=out/'candidate-guards.status'
 guards=guard_path.is_file() and guard_path.read_text()=='PASS\n'
 # Preserve the exact failure from the failed official 50538386311;
 # publishing was skipped, and no alternate official result may be assumed.
 official300={'workflowRun':50538386311,'mode':'pre-hydration','step':160,'A':'234e273d09efcf66f056b5cbebf646762b6f15c9bf7b95d24ea0c1d31f8b6ceb','B':'58ac92d38aa34967ba4d58bd2fe947a6f8815bc1915f233e9d9ee481e2a4780f'}
 ck(ap[300,'pre-hydration'][160][0]==official300['A'] and bp[300,'pre-hydration'][160][0]==official300['B'],'isolated replay did not reproduce the exact reported official 300 pre-hydration failure')
 for w,m in ap:
  a,b=ap[w,m],bp[w,m];enda,endb=list(a)[-1],list(b)[-1]
  ck(enda==endb and all(a[i][1:]==b[i][1:] for i in a),'fauna counter or resource ledger changed, needs review')
  changed=[i for i in a if a[i][0]!=b[i][0]]
  if w!=300:ck(not changed,'unexpected 93/450 drift')
  first=None
  for x,y in zip(ae[w,m],be[w,m]):
   if x==y:continue
   ck(x[:5]==y[:5] and x[5:]==[1,min(100,x[4])-1] and y[5:]==[0,min(100,y[4])],'bad first debit difference')
   first={'A':x,'B':y};break
  if changed:
   ck(first is not None and changed[0]==first['A'][0]-288032+(16 if first['A'][0]>288096 else 0),'native first checkpoint change is not the witnessed debit')
  ck(a[32]==b[32], 'baseline 32-step prefix changed')
  if w==300 and m=='open':
   ck(first and first['A']==[288136,7343,-2,0,55,1,54] and first['B']==[288136,7343,-2,0,55,0,55] and changed[0]==120,'old exact paid cause not reproduced')
  if a[enda][0]!=b[endb][0]:keys.append(dict(width=w,mode=m,finalStep=enda,A=a[enda][0],B=b[endb][0]))
  results.append(dict(width=w,mode=m,firstChangedCheckpoint=changed[0] if changed else None,changedCount=len(changed),firstDebitedPoint=first))
 for w in aw:
  ck(aw[w][1]==aw[w][2]==ap[w,'open'][aw[w][0]][0] and bw[w][2]==bp[w,'open'][bw[w][0]][0],'old pinned hash or candidate wasm parity mismatch')
 ck(ac['before',120,7342]==bc['before',120,7342]==[288135,18,55,0,206,-2],'wrong incoming tissue')
 ck(ac['before',120,7343]==bc['before',120,7343]==[288135,0,0,0,206,-2],'wrong prior destination')
 ck(ac['after',120,7343]==[288136,18,54,0,208,-2] and bc['after',120,7343]==[288136,18,55,0,208,-2],'wasm causal trace mismatch')
 with (out/'receipt.json').open('x') as fd:json.dump(dict(modeReceipt=results,officialObservedPreHydrationFailure=official300,observedTerminalHashes=keys,changedTerminalPinsForReview=keys if guards else [],candidateGuards=guards,keepPrefixes=True,keepLedgers=True,keep93and450=True,officialGoldenFilesNotModified=True,public=False,physical=False),fd,indent=2)
 ck(guards,'one or more unmodified candidate boundary guards did not pass; preserve diagnostics but no golden update eligible')
if __name__=='__main__': main(Path(sys.argv[1]))
