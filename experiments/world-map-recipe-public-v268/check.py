"""Read exact formal Git tree; GET public bytes; run three fresh cloud Chromium sessions."""
import concurrent.futures
import hashlib
import json
import mimetypes
import os
import subprocess
import re
import sys
from pathlib import Path, PurePosixPath
from urllib.parse import quote, unquote, urlparse, parse_qs

ORIGIN='https://sandspiel.yagu1.us.ci'
SOURCE='7a5c08d1ca8e882d48cd9461492ccd2e56eda900'
VERSION='v0.1.268'

def require(condition, label):
    if not condition:
        raise RuntimeError(label)

def fetch_file(entry):
    rel=entry['path']
    require(not rel.startswith('/') and '..' not in PurePosixPath(rel).parts,rel)
    body=canonical_get('/'+quote(rel,safe='/'),entry['size'])
    require(len(body)==entry['size'],'size '+rel)
    git=hashlib.sha1(('blob '+str(len(body))+'\x00').encode()+body).hexdigest()
    require(git==entry['sha'],'formal/public hash mismatch '+rel)
    return rel, body, hashlib.sha256(body).hexdigest()

def canonical_get(path, size):
    require(path.startswith('/') and not path.startswith('//'),'unexpected public path')
    # Ordinary stats-excluded Curl request, no redirects or proxy overrides.
    proc=subprocess.run(['curl','-fsS','--max-time','20','--max-filesize',str(size+1),'-w','%{http_code}',ORIGIN+path],
                        capture_output=True,check=True,timeout=25)
    require(proc.stdout[-3:]==b'200' and len(proc.stdout[:-3])==size,'HTTP status/size mismatch '+path)
    return proc.stdout[:-3]

def static(input_file):
    packet=json.loads(Path(input_file).read_text())
    require(packet['source']==SOURCE and packet['version']==VERSION,'Review packet source/version')
    tree=packet['tree']
    require(not tree['truncated'],'Formal git tree truncated')
    files=[e for e in tree['tree'] if e['type']=='blob']
    require(len(files)==55,'Asset count '+str(len(files)))
    require(len(set(e['path'] for e in files))==len(files),'Duplicate paths')
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        receipts=dict((n,(b,h)) for n,b,h in pool.map(fetch_file,files))
    for url,rel in [('/', 'index.html'), ('/?verify='+SOURCE,'index.html'),
                    ('/index.html?verify='+SOURCE,'index.html'),('/build-commit.txt?verify='+SOURCE,'build-commit.txt')]:
        expected=receipts[rel][0]
        require(canonical_get(url,len(expected))==expected,'live cached/entry mismatch '+url)
    marker=receipts['build-commit.txt'][0].decode().strip()
    require(marker==SOURCE,'public release marker')
    html=receipts['index.html'][0].decode()
    require(SOURCE in html and VERSION in html,'public version stamp')
    assets=re.findall(r'(?:src|href)=["\'](/[^"\']+?\.(?:js|css))["\']',html)
    require(assets and any(a.endswith('.css') for a in assets) and any(a.endswith('.js') for a in assets),'expected asset refs')
    require(all(a[1:] in receipts and re.search(r'\.[a-f0-9]{16,}\.\w+$',a) for a in assets),'entry fingerprints')
    print('WORLD_RECIPE_PUBLIC_STATIC',json.dumps({'source':marker,'version':VERSION,'dist':packet['dist'],
      'tree':tree['sha'],'files':len(receipts),'entry_checks':4,'index_sha256':receipts['index.html'][1],'assets':assets},sort_keys=True),flush=True)
    Path(input_file).with_name('public-asset-sha256.json').write_text(json.dumps({k:h for k,(_,h) in receipts.items()},sort_keys=True)+'\n')
    return {k:b for k,(b,_) in receipts.items()}

def browser_cases(live_bodies):
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p:
        args=['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']
        custom=os.environ.get('PLAYWRIGHT_CHROMIUM_EXECUTABLE')
        b=p.chromium.launch(args=args,**({'executable_path':custom} if custom else {}))
        try:
            for lang,side,w,h,env in [('en',450,1280,800,'wetland'),('zh',300,320,568,'grassland'),('zh',450,667,375,'mountain')]:
                c=b.new_context(viewport={'width':w,'height':h},locale=lang,has_touch=w<1000,
                    service_workers='block',permissions=['clipboard-read','clipboard-write'],accept_downloads=True)
                try:
                    c.set_offline(True)
                    c.route_web_socket('**/*',lambda w:w.close())
                    def locked_route(route):
                        req=route.request;url=urlparse(req.url);path=unquote(url.path).lstrip('/') or 'index.html'
                        if req.method!='GET' or url.scheme!='https' or url.netloc!=urlparse(ORIGIN).netloc or path not in live_bodies:
                            return route.abort()
                        content_type= 'application/wasm' if path.endswith('.wasm') else mimetypes.guess_type(path)[0] or 'application/octet-stream'
                        route.fulfill(status=200,body=live_bodies[path],content_type=content_type)
                    c.route('**/*',locked_route)
                    c.add_init_script('window.stopboot=true')
                    page=c.new_page()
                    errors=[]
                    page.on('pageerror',lambda e:errors.append(str(e)))
                    def ready():
                        page.wait_for_function('(side)=>window.UI?.state.worldStorage.ready&&window.u?.width()===side',arg=side, timeout=30000)
                    def open_worlds(): page.locator('.world-manager-button').click()
                    def world_id():return parse_qs(urlparse(page.url).query)['world'][0]
                    def wait_new(old):page.wait_for_url(lambda url:'world' in parse_qs(urlparse(url).query) and parse_qs(urlparse(url).query)['world'][0]!=old,timeout=12000)
                    def capture_backup():
                        with page.expect_download(timeout=15000) as r:
                            page.locator('.world-backup-export').click()
                        d=json.loads(r.value.path().read_text())
                        page.wait_for_function('()=>!document.querySelector(".world-backup-export")?.disabled')
                        return d
                    def assert_layout():
                        require(page.locator('#ui #build-version').inner_text().startswith(VERSION),'public control panel version')
                        require(not page.locator('#world-stage #build-version').count(),'version overlays the world')
                        ok=page.evaluate("""()=>{const a=document.querySelector('#world-stage').getBoundingClientRect(),b=document.querySelector('#ui').getBoundingClientRect();return innerWidth<innerHeight?a.bottom<=b.top+1:a.right<=b.left+1}""")
                        require(ok,'canvas and controls overlap or are reversed')
                    url=f'{ORIGIN}/?lang={lang}&size={side}'
                    page.goto(url,wait_until='domcontentloaded')
                    ready()
                    assert_layout()
                    open_worlds()
                    initial=world_id()
                    seed=f'公开验收 · {lang} {side}'
                    page.locator('.world-name').fill('Public source')
                    page.locator('.world-new-size').select_option(str(side))
                    page.locator('.world-terrain-options summary').click()
                    page.locator('.world-environment').select_option(env)
                    page.locator('.world-terrain-seed').fill(seed)
                    page.locator('.world-create-button').click()
                    wait_new(initial)
                    ready()
                    source=world_id()
                    open_worlds()
                    pristine=capture_backup()
                    pristine_mark=page.evaluate('()=>[u.species_at(17,16),u.simulation_ticks()]')
                    page.locator('.world-recipe-copy').click()
                    page.wait_for_function('t=>document.querySelector(".world-recipe-status")?.textContent===t',
                        arg='已复制开局地图配方。' if lang=='zh' else 'Opening map recipe copied.')
                    recipe_text=page.evaluate('()=>navigator.clipboard.readText()')
                    recipe=json.loads(recipe_text)
                    require(recipe['size']==side and recipe['environment']==env and recipe['seed']==seed and recipe['simulationSeed']==pristine['terrain']['simulationSeed'],'public copy mismatch')
                    page.locator('.world-menu-heading button').click()
                    page.evaluate('()=>{UI.pause();u.paint(17,16,1,species.Stone);u.restore_simulation_ticks(9388);}')
                    open_worlds()
                    page.locator('.world-save').click()
                    page.wait_for_function('()=>UI.state.worldStorage.status==="saved"&&!document.querySelector(".world-save")?.disabled')
                    page.locator('.world-recipe-options summary').click()
                    page.locator('.world-recipe-name').fill('Public rebuild')
                    page.locator('.world-recipe-input').fill(recipe_text)
                    rects_ok=page.evaluate("""()=>{const d=document.querySelector('.world-menu'),t=document.querySelector('.world-recipe-input').getBoundingClientRect(),i=document.querySelector('.world-recipe-name').getBoundingClientRect(),b=document.querySelector('.world-recipe-create').getBoundingClientRect();return d.scrollWidth<=d.clientWidth+1&&t.bottom<=i.top+1&&i.bottom<=b.top+1}""")
                    require(rects_ok,'world recipe controls overlap or overflow')
                    page.locator('.world-recipe-create').click()
                    wait_new(source)
                    ready()
                    assert_layout()
                    rebuilt=world_id()
                    open_worlds()
                    after=capture_backup()
                    require(after['name']=='Public rebuild','new world name')
                    require(after['terrain']==pristine['terrain'],'same opening recipe')
                    for field in ('format','size','cells','heat','ticks','random','birth','weather','sharedBed'):
                        require(after['snapshot'].get(field)==pristine['snapshot'].get(field),'public new-world checkpoint field: '+field)
                    require(page.evaluate('()=>[u.species_at(17,16),u.simulation_ticks()]')==pristine_mark,'rebuilt contained edits or time')
                    page.locator(f'.world-open[data-world-id="{source}"]').click()
                    wait_new(rebuilt)
                    ready()
                    require(world_id()==source and page.evaluate('()=>[u.species_at(17,16),u.simulation_ticks()]')==[13,9388],'original world edited checkpoint not retained')
                    require(not errors,'browser errors: '+str(errors))
                    print('WORLD_RECIPE_PUBLIC_BROWSER',json.dumps({'language':lang,'size':side,'viewport':[w,h],'browser':b.version,
                        'source':SOURCE,'version':VERSION,'menu_layout':True,'independent':True,'verified_live_bytes_offline':True,'physical_device':False},sort_keys=True),flush=True)
                finally:
                    c.close()
        finally:
            b.close()

if __name__=='__main__':
    live_bodies=static(sys.argv[1])
    if len(sys.argv)>2 and sys.argv[2]=='--browser':
        browser_cases(live_bodies)
