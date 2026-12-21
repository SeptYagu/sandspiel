"""Verify all real public static bytes against the formally released Git tree."""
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
SOURCE=os.environ['SOURCE']
VERSION=os.environ['VERSION']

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
    print('WORLD_BACKUP_READ_ONLY_PUBLIC_STATIC',json.dumps({'source':marker,'version':VERSION,'dist':packet['dist'],
      'tree':tree['sha'],'files':len(receipts),'entry_checks':4,'index_sha256':receipts['index.html'][1],'assets':assets},sort_keys=True),flush=True)
    Path(input_file).with_name('public-asset-sha256.json').write_text(json.dumps({k:h for k,(_,h) in receipts.items()},sort_keys=True)+'\n')
    return {k:b for k,(b,_) in receipts.items()}


if __name__=='__main__':
    require(len(sys.argv)==3,'expected exact formal receipt and ephemeral browser root')
    assets=static(sys.argv[1])
    base=Path(sys.argv[2])
    require(not base.exists(),'refuse to overwrite browser destination')
    base.mkdir()
    for name,data in sorted(assets.items()):
        f=base/name
        f.parent.mkdir(parents=True,exist_ok=True)
        f.write_bytes(data)
