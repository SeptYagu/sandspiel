"""Actual native cargo process and host counters; no simulated or hardware performance inference."""
from pathlib import Path
import sys,re,json
def seconds(s):
 a=0
 for x in s.split(':'):a=a*60+float(x)
 return a
def proc(path):
 line=next(x for x in path.read_text().splitlines() if x.startswith('cpu '))
 return [int(z) for z in line.split()[1:9]]
def one(root,p):
 data=(root/(p+'.time')).read_text()
 def val(s):return re.search(re.escape(s)+r':\s*([^\n]+)',data).group(1)
 u=float(val('User time (seconds)'));sy=float(val('System time (seconds)'));wall=seconds(val('Elapsed (wall clock) time (h:mm:ss or m:ss)'));rss=int(val('Maximum resident set size (kbytes)'))
 z=re.search(r'test result: ok\. 1 passed; 0 failed;[^\n]+finished in ([0-9.]+)s',(root/(p+'.log')).read_text())
 assert int(val('Exit status'))==0 and z and wall>0
 before=proc(root/('before-'+p+'.txt'));after=proc(root/('after-'+p+'.txt'));diff=[a-b for a,b in zip(after,before)];assert min(diff)>=0 and sum(diff)>0
 return dict(includingCargoWallSeconds=wall,actualTestSeconds=float(z.group(1)),userCPUSeconds=u,systemCPUSeconds=sy,effectiveCores=(u+sy)/wall,peakRSSKiB=rss,hostNonIdleNorIOWaitPercent=100*(sum(diff)-diff[3]-diff[4])/sum(diff),hostStealPercent=100*diff[7]/sum(diff),hostCountersNotProcessOnly=True)
base=Path(sys.argv[1]);print(json.dumps({s:one(base/s,'controls'if s=='controls'else'actual-field') for s in ('controls','grass-300','wet-300')},indent=2))
