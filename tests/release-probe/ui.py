#!/usr/bin/env python3
"""Run one original qualified browser interaction at a time. No compilation, no credentials."""
import argparse, os, pathlib, subprocess, json, re, tempfile
p=argparse.ArgumentParser()
for k in ('repo','base','source','manifest'):p.add_argument('--'+k,required=True)
p.add_argument('--stage',type=int,choices=range(1,6),required=True)
p.add_argument('--baseline-rehearsal',action='store_true')
p.add_argument('--prepare-only',action='store_true')
a=p.parse_args()
versions=['bbc2915cba0352db5eca21be1ba0c001f3d6d919','eddc2670d5ad7c0c881530bc1374ed9b15067360','045c330529564074a740c497200d2e0da6187445','a28c74f5621bf91ab2a431c9adac3f710dcaad72','2312b582c28ca5ee7554c00e101c5dfe5e79d56d']
src,path=[
 (versions[0],'ecology-csv.cjs'),
 ('6abd4ed221eb7c72641593398d9bdf582d602ddd','backup-import-status.cjs'),
 ('88400944297bd7aca37f7fd5285c8c4c61b56878','recovery-undo-1219.cjs'),
 ('f50365e02243ff7ea0b85bec4a21dd6f93f1a5af','thermal-contour-1234.cjs'),
 ('500ac3c7e5a63c1d389d4661a0e22b330a5c6343','history-axis-1304.cjs')][a.stage-1]
base=a.base.rstrip('/')
local=re.fullmatch(r'http://127\.0\.0\.1:[0-9]+',base)
assert local or (base=='https://sandspiel.yagu1.us.ci' and os.environ.get('SAND_APPROVED_SMOKE_UA'))
assert (not a.baseline_rehearsal and a.source==versions[a.stage-1]) or (a.baseline_rehearsal and local and a.stage in (1,2,3,4,5) and a.source=='f37829912585c0b737ce0f62fd0c9e63bdd4b584')
code=subprocess.check_output(['git','-C',a.repo,'show',src+':tests/'+path],text=True)
def sub(old,new):
 global code
 assert code.count(old)==1,(path,old)
 code=code.replace(old,new)
if a.stage==2:
 sub('[["v264",8130],["candidate",8131]]','[["'+('v264' if a.baseline_rehearsal else 'candidate')+'",0]]')
 sub('const origin="http://127.0.0.1:"+port','const origin=process.env.SAND_BASE')
elif a.stage in (3,4,5):
 sub("'http://127.0.0.1:8080/?size='","process.env.SAND_BASE+'/?size='")
if a.stage==1:
 if a.baseline_rehearsal:
  sub('   const germ=()=>', '''   a.equal(await p.evaluate(()=>typeof u.grass_germination_observation),'undefined');
   a.equal(await p.locator('.ecology-germinations summary').count(),0);
   console.log('PASS archived control: no germination API or UI section',tag,lang);continue;
   const germ=()=>''')
 code+="\n;(async()=>{const b=await require('playwright').chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});try{await module.exports(b,process.env.SAND_BASE+'/')}finally{await b.close()}})().catch(e=>{console.error(e);process.exitCode=1});\n"
lines=code.splitlines()
idx=[i for i,x in enumerate(lines) if '.route(' in x];assert len(idx)==1
i=idx[0]; match=re.search(r"await (c|ctx)\.route\([^;]+;",lines[i]);assert match,lines[i]
lines[i]=lines[i][:match.start()]+'await lockedRoutes('+match[1]+');'+lines[i][match.end():]
guard="""
async function lockedRoutes(ctx){
 const manifest=JSON.parse(require('fs').readFileSync(process.env.SAND_MANIFEST,'utf8'));
 await ctx.routeWebSocket('**/*',s=>s.close());
 await ctx.route('**/*',async route=>{
  const req=route.request(),url=new URL(req.url());
  const path=url.pathname==='/'?'/index.html':decodeURIComponent(url.pathname);
  if(req.method()!=='GET'||url.origin!==process.env.SAND_BASE||!Object.hasOwn(manifest,path))return route.abort();
  const headers=await req.allHeaders();delete headers.cookie;delete headers.authorization;
  headers['accept-encoding']='identity';
  headers['user-agent']=process.env.SAND_APPROVED_SMOKE_UA||'offline-synthetic-smoke';
  try{
   const result=await route.fetch({headers,maxRedirects:0});
   const bytes=await result.body();
   if(result.status()!==200||require('crypto').createHash('sha256').update(bytes).digest('hex')!==manifest[path])throw Error('Wrong bytes/status: '+path);
   const served={...result.headers()}; for(const k of ['content-encoding','transfer-encoding','set-cookie','connection'])delete served[k];
   served['content-length']=String(bytes.length); await route.fulfill({status:200,headers:served,body:bytes});
  }catch(e){process.exitCode=1;console.error('Asset verification failed',path,String(e));await route.abort().catch(()=>{});}
 });
}
"""
with tempfile.TemporaryDirectory() as td:
 f=pathlib.Path(td)/path;f.write_text(guard+'\n'+'\n'.join(lines)+'\n')
 subprocess.run(['node','--check',str(f)],check=True)
 if a.prepare_only:
  print('Prepared one syntax-checked exact fixture:',path);raise SystemExit(0)
 subprocess.run(['node',str(f)],env={**os.environ,'SAND_BASE':base,'SAND_MANIFEST':str(pathlib.Path(a.manifest).resolve()),'EXPECTED_SHA':a.source,'BASE':'1' if a.baseline_rehearsal else '0'},check=True)
