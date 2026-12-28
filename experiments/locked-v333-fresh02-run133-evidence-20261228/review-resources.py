"""Read actual original GNU time and proc snapshots. No extrapolated hardware claims."""
import json,re,sys
from pathlib import Path
D=Path(sys.argv[1])
def seconds(x):
 r=0
 for v in x.split(':'):r=r*60+float(v)
 return r
def stats(t):
 z=t.splitlines();return list(map(int,next(l for l in z if l.startswith('cpu ')).split()[1:9]))
totals=[]
for arm in ('root','second'):
 f=(D/(arm+'.time')).read_text()
 def v(s):return re.search(re.escape(s)+r':\s*([^\n]+)',f).group(1)
 u=float(v('User time (seconds)'));sy=float(v('System time (seconds)'));ws=seconds(v('Elapsed (wall clock) time (h:mm:ss or m:ss)'));rss=int(v('Maximum resident set size (kbytes)'));rc=int(v('Exit status'))
 log=(D/(arm+'.log')).read_text()
 native=re.search(r'test result: ok\. 1 passed; 0 failed;.*?finished in ([0-9.]+)s',log)
 a=stats((D/('before-'+arm+'.txt')).read_text());b=stats((D/('after-'+arm+'.txt')).read_text())
 diff=[y-x for x,y in zip(a,b)];assert min(diff)>=0;total=sum(diff)
 assert rc==0 and native and total>0
 totals.append(dict(arm=arm,wallSecondsIncludingCargo=ws,actualNativeTestBodySeconds=float(native.group(1)),processUserCPUSeconds=u,processSystemCPUSeconds=sy,effectiveProcessCores=(u+sy)/ws,peakRSSKiB=rss,hostNonIdleNorIowaitPercent=100*(total-diff[3]-diff[4])/total,hostStealPercent=100*diff[7]/total,hostCountersAreNotDedicatedProcessUsage=True))
print(json.dumps(totals,indent=2))
