#!/usr/bin/env python3
"""Materialize only authorized original #126 actual ordinary standalone reference."""
from pathlib import Path
import base64,io,json,hashlib,re,sys,zipfile
R=Path(sys.argv[1]);scene=sys.argv[2];D=Path(sys.argv[3])
sha=lambda b:hashlib.sha256(b).hexdigest()
meta={'grass-300':(17993893189,126619,'24d96d522dde9084e79296028e4d387399a28e10285bfb61f5add9e6a2d7e585',20),'wet-300':(17993419769,116397,'abe67be5c2eac9da9e5ee943015ba7fc3d69382c23511edbcec21d4dff5110f8',29)}[scene]
b=base64.b64decode((R/f'r126-{scene}.zip.b64').read_bytes());assert (len(b),sha(b))==meta[1:3]
with zipfile.ZipFile(io.BytesIO(b))as z:
 seals=dict((l[68:],l[:64])for l in z.read('evidence.sha256').decode().splitlines())
 assert len(seals)==23 and set(z.namelist())==set(seals)|{'evidence.sha256'}
 assert all(sha(z.read(n))==h for n,h in seals.items())
 assert z.read('status.txt').decode().splitlines()==['actual-native-root-prefix=0','actual-prefix-compare=0','actual-native-second-field=0','actual-field-comparison=0']
 assert 'candidateTree=4b880c6688b60e2bc7978a9e19c02879269ebaaa' in z.read('provenance.txt').decode()
 D.mkdir(parents=True,exist_ok=True)
 names=['actual-native-lineage.ndjson','actual-organic-payment-days.ndjson','actual-terminal-trial.json']
 for n in names:(D/n).write_bytes(z.read('actual-field/'+n))
 days=[json.loads(l)for l in (D/names[0]).read_text().splitlines()if json.loads(l)['kind']in ('actual-native-D0','actual-native-day')]
 pays=[json.loads(l)for l in (D/names[1]).read_text().splitlines()]
 assert len(days)==40 and len(pays)==39
 target=meta[3];assert [x['physical']['tick']for x in days[:target+1]]==[1199+i*9600 for i in range(target+1)]
 total=sum(x['secondReservePaid']for x in pays[:target]);assert total>0
 print(json.dumps(dict(scope='exact previous actual #126 source reference only, no new world',scene=scene,actualPriorArtifact=meta[0],actualZIPBytes=meta[1],actualZIPSH=meta[2],actualTargetDay=target,actualPriorTargetPrefixSecondPayments=total,files={n:dict(bytes=(D/n).stat().st_size,sha256=sha((D/n).read_bytes()))for n in names}),indent=2))
