#!/usr/bin/env python3
"""Passive exact-source construction; no native execution; three production
paths (new opt-in) and two separate test-only paths."""
from pathlib import Path
import hashlib,json,difflib,copy
D=Path(__file__).parent; O=D/'original'
git=lambda b:hashlib.sha1(b'blob '+str(len(b)).encode()+bytes([0])+b).hexdigest()
sha=lambda b:hashlib.sha256(b).hexdigest()
bot=(O/'crate/src/botany.rs').read_bytes();cargo=(O/'crate/Cargo.toml').read_bytes();life=(O/'crate/src/lifetime.rs').read_bytes()
assert (git(bot),git(cargo),git(life))==('31fb7542bd415be46864545720be5a4d1ce141e9','a599530be8c133981bc3474c5673be41f62eb294','da3f318f7717edf11690fb30ae1b90594504962a')
old=b'        #[cfg(feature="established-root-secondary-mineral")] established_secondary_root_mineral(u,i,x,y,w,h);'
new=old+b' #[cfg(feature="grass-root-organic-mineral")] root_organic_mineral::draw(u,i,x,y,w,h);'
assert bot.count(old)==1
# Keep all original source line positions unchanged, so the previous source
# location-only OFF binary failure is not intentionally reproduced. Actual
# OFF bytes still require real build qualification, not a static assertion.
b=bot.replace(old,new)+b'\n#[cfg(any(test,feature="grass-root-organic-mineral"))]\n#[path="root_organic_mineral_research.rs"]\npub(super) mod root_organic_mineral;\n'
assert b[:len(bot)+len(new)-len(old)].replace(new,old)==bot
c=cargo.replace(b'mite-mild-sheltered-paid-brood = []\n',b'mite-mild-sheltered-paid-brood = []\n\n# Independent real warm wet Organic root mineral uptake; default OFF.\ngrass-root-organic-mineral = []\n')
assert c.count(b'grass-root-organic-mineral = []')==1
assert next(x for x in c.splitlines()if x.startswith(b'default ='))==next(x for x in cargo.splitlines()if x.startswith(b'default ='))
mod=(D/'root-organic-mineral.rs').read_bytes()
old_field=Path('sand-shared-bed-priority-native-mother-field-test-20261227.rs').read_bytes()
assert git(old_field)=='ea1e382d65362f867c982f9bc7c554ddbe43a612'
append=(D/'native-field-append.rs').read_bytes()
newlife=life+b'\n#[path="root_organic_mineral_field_research.rs"]\nmod root_organic_mineral_field;\n'
p={
 'crate/Cargo.toml':(cargo,c),
 'crate/src/botany.rs':(bot,b),
 'crate/src/root_organic_mineral_research.rs':(None,mod)}
t={'crate/src/lifetime.rs':(life,newlife),'crate/src/root_organic_mineral_field_research.rs':(None,old_field+append)}
def save_patch(files,name):
    patch=[]
    for path,(a,b)in files.items():
        patch.append(f'diff --git a/{path} b/{path}\n')
        if a is None:patch.append('new file mode 100644\n')
        patch.extend(difflib.unified_diff([] if a is None else a.decode().splitlines(keepends=True),b.decode().splitlines(keepends=True),fromfile='/dev/null' if a is None else 'a/'+path,tofile='b/'+path,n=3))
    f=D/name;f.write_text(''.join(patch));return dict(git=git(f.read_bytes()),sha256=sha(f.read_bytes()),bytes=f.stat().st_size)
def tree(entries):
    d=b''.join(e['mode'].lstrip('0').encode()+b' '+e['path'].encode()+bytes([0])+bytes.fromhex(e['sha']) for e in sorted(entries,key=lambda e:e['path']+('/' if e['type']=='tree' else '')))
    return hashlib.sha1(b'tree '+str(len(d)).encode()+bytes([0])+d).hexdigest()
trees=json.loads(Path('sand-canopy-formal-qualification-20261227/original-tree-entries.json').read_text())
for k,v in trees.items():assert tree(v['tree'])==v['sha']
def next_tree(files):
    x=copy.deepcopy(trees)
    for path,(a,b)in files.items():
        key='c' if path=='crate/Cargo.toml'else's';name=path.split('/')[-1];entries=x[key]['tree']
        same=[e for e in entries if e['path']==name]
        if a is None:
            assert not same
            entries.append(dict(path=name,type='blob',mode='100644',sha=git(b)))
        else:
            assert len(same)==1 and same[0]['sha']==git(a);same[0]['sha']=git(b)
    ts=tree(x['s']['tree']);next(e for e in x['c']['tree'] if e['path']=='src')['sha']=ts
    tc=tree(x['c']['tree']);next(e for e in x['r']['tree'] if e['path']=='crate')['sha']=tc
    return dict(src=ts,crate=tc,root=tree(x['r']['tree']))
def files_meta(files):return {p:dict(oldGit=None if a is None else git(a),newGit=git(b),newSHA256=sha(b),bytes=len(b))for p,(a,b)in files.items()}
r=dict(scope='passive static independent root organic mineral option; no execution or publication',
 oldPhysics='b72407973f07b6cbf9f27c7c98d2657ae0729b01',oldTree='97eb4c1a6122f6d29b3f6d3ec4472ee50c5881e9',
 originalTrees={k:v['sha']for k,v in trees.items()},candidate=files_meta(p),testOnly=files_meta(t),
 candidatePatch=save_patch(p,'candidate.patch'),testOnlyPatch=save_patch(t,'native-field-test.patch'),
 candidateTree=next_tree(p),testTree=next_tree({**p,**t}),defaultFeatureUnchanged=True,
 originalBotanyLineNumbersRetained=True,originalPhysicalBranchTextUnchangedApartFromFeatureOnlyCall=True,
 notActualNativeOrWasmBuild=True)
(D/'static-patchproof.json').write_text(json.dumps(r,indent=2)+'\n')
print(json.dumps(r,indent=2))
