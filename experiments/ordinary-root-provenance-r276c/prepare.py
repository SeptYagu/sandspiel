from pathlib import Path
import os,subprocess as sp,shutil,hashlib
r=Path.cwd();L='ordinary-root-provenance-r276c';X=r/'experiments'/L;P=r/'.prior274';O=r/'.origin';git=lambda *a,cwd=r:sp.check_output(['git',*a],cwd=cwd,text=True).strip(); gh=lambda p:git('hash-object',str(p));
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+L
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA'] and git('rev-parse','HEAD^')=='3704d79955030cc188ad031eafab149bd6c24a2c'and git('rev-parse','HEAD^^{tree}')=='821aec965286f0ee05b1a4d58a6aa2dd995d4aad'
assert git('rev-parse','HEAD',cwd=P)=='85c92bba3a6373ce297ad3c9f929e67a9bceb1c3'and git('rev-parse','HEAD^{tree}',cwd=P)=='1a571eeff09a97a31a2251dbeead0f772b3655fc'
assert git('rev-parse','HEAD',cwd=O)=='2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'and gh(O/'crate/src/lifetime.rs')=='361297253d4f84ad3a357f67e83bb9c2f5370219'
files=['.github/workflows/'+L+'.yml']+['experiments/'+L+'/'+a for a in ['PREREG.md','watch.rs','prepare.py','compare.py','run.sh','old-lock.json']];assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+a for a in sorted(files)]
for f,h in {'crate/src/lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','crate/src/botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','crate/src/fauna.rs':'44763875895157f295fe289f690bdeb065484b89','crate/src/soil.rs':'a696b5b4fed72cf0a3914321f3e878316d02c4b6','crate/src/lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','js/worldgen.mjs':'f8feedfafe529603e31d99b0ed96e5418f8b8136'}.items():assert gh(r/f)==h and gh(P/f)==h
lab=P/'experiments/map-fertile-hydration-r274';assert gh(lab/'native.rs')=='d5a323d63b10f880d358b538252a04390a8a642c'and gh(lab/'observer.patch')=='8dc43a376c5e655dc1ae6065352c8eb31f86d24b'and gh(lab/'prepare.mjs')=='0d2e069d7bcf409198584c22bb7b9de5aa39d0c6'
def edit(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
# All edits below disposable official runner test tree; original product is untouched.
life=r/'crate/src/lifetime.rs';shutil.copyfile(O/'crate/src/lifetime.rs',life);sp.run(['git','apply','--check',str(lab/'observer.patch')],check=True);sp.run(['git','apply',str(lab/'observer.patch')],check=True)
shutil.copyfile(X/'watch.rs',r/'crate/src/lifetime/root_origin_r276.rs');edit(life,'mod fungus_cold_rest;','mod fungus_cold_rest;\npub(crate) mod root_origin_r276;');edit(life,'pub(super) fn lost(u:&mut Universe,i:usize,outcome:Outcome) {','pub(super) fn lost(u:&mut Universe,i:usize,outcome:Outcome) {\n    root_origin_r276::lost(u,i,outcome);')
lib=r/'crate/src/lib.rs';edit(lib,'        let mut old = self.universe.cells[dst];\n        let mut cell=cell;','''        let mut old = self.universe.cells[dst];
        #[cfg(test)]
        let r276_pending = if matches!(self.universe.cells[src].species,Species::Soil|Species::Organic)||swap&&matches!(old.species,Species::Soil|Species::Organic) {lifetime::root_origin_r276::before_move(self.universe,src,dst,swap)}else{Vec::new()};
        let mut cell=cell;''');edit(lib,'        if lifecycle::tracks_life(cell.species){self.universe.birth[dst]=birth_src;}','''        if lifecycle::tracks_life(cell.species){self.universe.birth[dst]=birth_src;}
        #[cfg(test)]
        lifetime::root_origin_r276::after_move(self.universe,r276_pending);''')
bot=r/'crate/src/botany.rs';edit(bot,'    if queue.len()!=plants.len() {','    #[cfg(test)]\n    super::lifetime::root_origin_r276::transport(u,plants,&rooted);\n    if queue.len()!=plants.len() {');edit(bot,'                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));','''                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));
                #[cfg(test)]
                super::lifetime::root_origin_r276::germinated(u,i);''')
n=r/'crate/src/lifetime/wet_bank_meadow_0123.rs';shutil.copyfile(lab/'native.rs',n);edit(n,'    for day in 0..=42 {','    crate::lifetime::root_origin_r276::begin(&s.u);\n    for day in 0..=12 {');edit(n,'    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));','    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));\n    println!("WET_BANK_SUPPORT_TRACE {}",crate::lifetime::root_origin_r276::snapshot());')
assert git('diff','--name-only').splitlines()==['crate/src/botany.rs','crate/src/fauna.rs','crate/src/lib.rs','crate/src/lifetime.rs'];assert gh(r/'crate/src/soil.rs')=='a696b5b4fed72cf0a3914321f3e878316d02c4b6'
Path('proof').mkdir(exist_ok=True);Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^'),os.environ['CASE']])+'\n');Path('proof/observer-source').write_text(git('rev-parse','HEAD',cwd=P)+'\n'+git('rev-parse','HEAD',cwd=O)+'\n');Path('proof/observed.diff').write_text(git('diff','--','crate/src')+'\n')
