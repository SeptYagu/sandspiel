from pathlib import Path
import hashlib,difflib,json,sys
P=Path(__file__).resolve().parent
R=Path(sys.argv[1])
old=R.read_bytes();h=lambda b:hashlib.sha1(('blob '+str(len(b))+'\0').encode()+b).hexdigest()
assert h(old)=='a6fe157613120cdcd3fbdb5987e61f150c8f26d5'
sel=b'    let Some(j)=donor else{return;};\n'
assert old.count(sel)==1
s=old.replace(sel,b'    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]\n    competition::attempt(u,i,x,y,w,h,n,donor);\n'+sel,1)
pay=b'    #[cfg(test)] census::paid(u,i,j,c,before);\n'
assert s.count(pay)==1
s=s.replace(pay,pay+b'    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]\n    competition::payment(u,i,j,c,before);\n',1)
added=b'\n'+(P/'competition-observer.rs').read_bytes()+b'\n'+(P/'competition-controls.rs').read_bytes()
s+=added
assert s.replace(b'    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]\n    competition::attempt(u,i,x,y,w,h,n,donor);\n',b'',1).replace(b'    #[cfg(all(test,feature="grass-root-organic-second-reserve"))]\n    competition::payment(u,i,j,c,before);\n',b'',1).removesuffix(added)==old
(P/'observed-root-source.rs').write_bytes(s)
name='crate/src/root_organic_mineral_research.rs'
patch=f'diff --git a/{name} b/{name}\n'+''.join(difflib.unified_diff(old.decode().splitlines(True),s.decode().splitlines(True),fromfile='a/'+name,tofile='b/'+name,n=3))
(P/'test-only-competition-observer.patch').write_text(patch)
print(json.dumps({'scope':'new inert test-only source observation; no actual native measurement yet','exactOld':h(old),'exactNew':h(s),'addedObserverOnly':True,'patchGit':h(patch.encode())}))
