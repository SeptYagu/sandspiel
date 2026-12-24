from pathlib import Path
import os,subprocess as sp,shutil
r=Path.cwd();L='grass-wet-primary-root-energy-floor-r285';X=r/'experiments'/L;P=r/'.prior274';git=lambda *a,cwd=r:sp.check_output(['git',*a],cwd=cwd,text=True).strip();gh=lambda p:git('hash-object',str(p))
assert os.environ['GITHUB_REPOSITORY']=='SeptYagu/sandspiel' and os.environ['GITHUB_REF']=='refs/heads/dot/test-'+L
assert git('rev-parse','HEAD')==os.environ['GITHUB_SHA']and git('rev-parse','HEAD^')=='8d82235f24ff8fc1169010b9e5c86921f14d6c5f'and git('rev-parse','HEAD^^{tree}')=='1d2bcd8e97a4e9d842aa66829ebd8bda7f60f2a5'
assert git('rev-parse','HEAD',cwd=P)=='85c92bba3a6373ce297ad3c9f929e67a9bceb1c3'and git('rev-parse','HEAD^{tree}',cwd=P)=='1a571eeff09a97a31a2251dbeead0f772b3655fc'
files=['.github/workflows/'+L+'.yml']+['experiments/'+L+'/'+a for a in ['PREREG.md','primary_root.rs','watch.rs','prepare.py','compare.py','build.sh','field.sh','old-lock.json','prior-lock.json','actual-r282-lock.json','Cargo.lock','packet/source-check.sh','packet/source-tree.json','packet/seed_packet_payment.rs','packet/seed_packet_receipts.json']];assert git('diff','--name-status','HEAD^','HEAD').splitlines()==['A\t'+a for a in sorted(files)]
for f,h in {'crate/src/lib.rs':'28eb8e2a7c4b2f9fff2b55ad94d6393591e25407','crate/src/fauna.rs':'44763875895157f295fe289f690bdeb065484b89','crate/src/soil.rs':'a696b5b4fed72cf0a3914321f3e878316d02c4b6','js/worldgen.mjs':'f8feedfafe529603e31d99b0ed96e5418f8b8136'}.items():assert gh(r/f)==h and gh(P/f)==h
for f,h in {'crate/src/botany.rs':'991399db64286dd862f5f46d791ca3d63d5cea10','crate/src/shared_bed.rs':'42a6e3e1c1093708a7b7bac5e0a485023cbd2f82','crate/src/lifetime.rs':'361297253d4f84ad3a357f67e83bb9c2f5370219','crate/src/botany/primary_root.rs':'e7500f27e63714b6dc87703870b5268ffd356413','crate/src/botany/primary_root_receipts.json':'621af1fe41c50787c2be98dea85b1a586416f73a'}.items():assert gh(r/f)==h

lab=P/'experiments/map-fertile-hydration-r274';assert gh(lab/'native.rs')=='d5a323d63b10f880d358b538252a04390a8a642c' and gh(lab/'observer.patch')=='8dc43a376c5e655dc1ae6065352c8eb31f86d24b'and gh(lab/'prepare.mjs')=='0d2e069d7bcf409198584c22bb7b9de5aa39d0c6'
def edit(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
life=r/'crate/src/lifetime.rs';sp.run(['git','apply','--check',str(lab/'observer.patch')],check=True);sp.run(['git','apply',str(lab/'observer.patch')],check=True)
shutil.copyfile(X/'watch.rs',r/'crate/src/lifetime/primary_root_r285.rs');edit(life,'mod fungus_cold_rest;','mod fungus_cold_rest;\npub(crate) mod primary_root_r285;')
shutil.copyfile(X/'primary_root.rs',r/'crate/src/botany/primary_root.rs')
bot=r/'crate/src/botany.rs';edit(bot,'''    let e=(d/4) as i16;
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;''','''    let normal=(d/4) as i16;
    #[cfg(not(test))]
    let e=normal;
    #[cfg(test)]
    let observed=super::lifetime::primary_root_r285::enabled()&&primary_root::sheltered_bond(u,a,b,vertical,normal);
    #[cfg(test)]
    let e=if observed {primary_root::bounded_downward_share(normal,u.cells[b].ra,46)}else{normal};
    #[cfg(test)]
    let before=[u.cells[a].ra,u.cells[b].ra];
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;
    #[cfg(test)]
    if observed{super::lifetime::primary_root_r285::energy_transfer(u,a,b,before,normal,e);}
''');edit(bot,'                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));','''                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));
                #[cfg(test)]
                if observe_direct&&super::lifetime::primary_root_r285::enabled(){
                    let parent=u.cells[i];let bed=u.cells[j];
                    if primary_root::grow_paid_wet_primary_root(u,i,y){super::lifetime::primary_root_r285::record(u,i,j,parent,bed);}
                }''')
n=r/'crate/src/lifetime/wet_bank_meadow_0123.rs';shutil.copyfile(lab/'native.rs',n);edit(n,'    for day in 0..=42 {','''    let mode=std::env::var("PRIMARY_ROOT_MODE").unwrap();assert!(matches!(mode.as_str(),"control"|"candidate"));
    crate::lifetime::primary_root_r285::begin(&s.u,mode=="candidate");
    for day in 0..=42 {''');edit(n,'let (food,rooted,edible)=rooted_food(&s);let trees=live_trees(&s);','let (food,rooted,edible)=rooted_food(&s);let trees=live_trees(&s);\n        crate::lifetime::primary_root_r285::day(u,&rooted,&edible);');edit(n,'    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));','    println!("WET_BANK_NATIVE_RESIDUAL {}",json!(residual));\n    println!("WET_BANK_PRIMARY_ROOT_ENERGY {}",crate::lifetime::primary_root_r285::snapshot());')
assert git('diff','--name-only').splitlines()==['crate/src/botany.rs','crate/src/botany/primary_root.rs','crate/src/fauna.rs','crate/src/lifetime.rs'];Path('proof').mkdir(exist_ok=True);Path('proof/source').write_text('\n'.join([git('rev-parse','HEAD'),git('rev-parse','HEAD^')])+'\n');Path('proof/observer-source').write_text(git('rev-parse','HEAD',cwd=P)+'\n'+git('rev-parse','HEAD^')+'\n');Path('proof/observed.diff').write_text(git('diff','--','crate/src')+'\n')
