from pathlib import Path
import os,subprocess as sp,shutil
r=Path.cwd();L='grass-wet-primary-root-energy-r282';X=r/'experiments'/L;P=r/'.prior274';O=r/'.origin';git=lambda *a,cwd=r:sp.check_output(['git',*a],cwd=cwd,text=True).strip();gh=lambda p:git('hash-object',str(p))
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+L
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']and git('rev-parse','HEAD^')=='9df391fffd208afb250a80f360b5e5330ecf6b10'and git('rev-parse','HEAD^^{tree}')=='9a63363c4f2b6de125135b6e8cca049255462abd'
assert git('rev-parse','HEAD',cwd=P)=='85c92bba3a6373ce297ad3c9f929e67a9bceb1c3'and git('rev-parse','HEAD^{tree}',cwd=P)=='1a571eeff09a97a31a2251dbeead0f772b3655fc';assert git('rev-parse','HEAD',cwd=O)=='2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'and gh(O/'crate/src/lifetime.rs')=='361297253d4f84ad3a357f67e83bb9c2f5370219'
files=['.github/workflows/'+L+'.yml']+['experiments/'+L+'/'+a for a in ['PREREG.md','root.rs','watch.rs','prepare.py','compare.py','build.sh','field.sh','old-lock.json','prior-lock.json']];assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+a for a in sorted(files)]
for f,h in {'crate/src/lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','crate/src/botany.rs':'80f19242f1df593c1ab6dee4c3e4494d9a40ad6d','crate/src/fauna.rs':'44763875895157f295fe289f690bdeb065484b89','crate/src/soil.rs':'a696b5b4fed72cf0a3914321f3e878316d02c4b6','crate/src/shared_bed.rs':'9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d','crate/src/lifetime.rs':'9d68925b858a6a3991485dc7b56d5455acd3f610','js/worldgen.mjs':'f8feedfafe529603e31d99b0ed96e5418f8b8136'}.items():assert gh(r/f)==h and gh(P/f)==h
lab=P/'experiments/map-fertile-hydration-r274';assert gh(lab/'native.rs')=='d5a323d63b10f880d358b538252a04390a8a642c' and gh(lab/'observer.patch')=='8dc43a376c5e655dc1ae6065352c8eb31f86d24b'and gh(lab/'prepare.mjs')=='0d2e069d7bcf409198584c22bb7b9de5aa39d0c6'
def edit(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
life=r/'crate/src/lifetime.rs';shutil.copyfile(O/'crate/src/lifetime.rs',life);sp.run(['git','apply','--check',str(lab/'observer.patch')],check=True);sp.run(['git','apply',str(lab/'observer.patch')],check=True)
shutil.copyfile(X/'watch.rs',r/'crate/src/lifetime/primary_root_r282.rs');edit(life,'mod fungus_cold_rest;','mod fungus_cold_rest;\npub(crate) mod primary_root_r282;')
sh=r/'crate/src/shared_bed.rs';edit(sh,'impl Bank{','impl Bank{\n    pub(super) fn has_claim(&self,i:usize)->bool {self.slots.contains_key(&i)}')
bot=r/'crate/src/botany.rs';edit(bot,'pub fn transport(u:&mut Universe) {',(X/'root.rs').read_text()+'\n\npub fn transport(u:&mut Universe) {');edit(bot,'''    let e=(d/4) as i16;
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;''','''    let normal=(d/4) as i16;
    #[cfg(not(test))]
    let e=normal;
    #[cfg(test)]
    let e=if normal>0&&vertical&&super::lifetime::primary_root_r282::enabled()&&sheltered_primary_root(u,a,b) {normal.min((18i16-u.cells[b].ra as i16).max(0))}else{normal};
    #[cfg(test)]
    let before=[u.cells[a].ra,u.cells[b].ra];
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;
    #[cfg(test)]
    if normal>e{super::lifetime::primary_root_r282::energy_transfer(u,a,b,before,normal,e);}
''');edit(bot,'                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));','''                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));
                #[cfg(test)]
                if observe_direct&&super::lifetime::primary_root_r282::enabled(){grow_paid_primary_root(u,i,y);}''')
n=r/'crate/src/lifetime/wet_bank_meadow_0123.rs';shutil.copyfile(lab/'native.rs',n);edit(n,'    for day in 0..=42 {','''    let mode=std::env::var("PRIMARY_ROOT_MODE").unwrap();assert!(matches!(mode.as_str(),"control"|"candidate"));
    crate::lifetime::primary_root_r282::begin(&s.u,mode=="candidate");
    for day in 0..=42 {''');edit(n,'let (food,rooted,edible)=rooted_food(&s);let trees=live_trees(&s);','let (food,rooted,edible)=rooted_food(&s);let trees=live_trees(&s);\n        crate::lifetime::primary_root_r282::day(u,&rooted,&edible);');edit(n,'    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));','    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));\n    println!("WET_BANK_PRIMARY_ROOT_ENERGY {}",crate::lifetime::primary_root_r282::snapshot());')
assert git('diff','--name-only').splitlines()==['crate/src/botany.rs','crate/src/fauna.rs','crate/src/lifetime.rs','crate/src/shared_bed.rs'];Path('proof').mkdir(exist_ok=True);Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^')])+'\n');Path('proof/observer-source').write_text(git('rev-parse','HEAD',cwd=P)+'\n'+git('rev-parse','HEAD',cwd=O)+'\n');Path('proof/observed.diff').write_text(git('diff','--','crate/src')+'\n')
