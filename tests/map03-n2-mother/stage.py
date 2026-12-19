"""Stage passive diagnostics only after the unmodified native/route/gap/shedding stages."""
from pathlib import Path
def sub(path,old,new):
 p=Path(path);s=p.read_text();assert s.count(old)==1,(path,old,s.count(old));p.write_text(s.replace(old,new))
r='crate/src/lifetime/n2_route.rs';h='crate/src/lifetime/n2_native.rs';b='crate/src/botany.rs';s='crate/src/species.rs';k='crate/src/shared_bed.rs'
with Path(r).open('a') as f:f.write(Path('tests/map03-n2-mother/observer.rs').read_text())
with Path(h).open('a') as f:f.write(Path('tests/map03-n2-mother/pair.rs').read_text())
p='crate::lifetime::n2_route::'
old='if api.universe.test_n2_shed {api.move_to(dx,1,cell,true);return;}'
sub(s,old,'''let pre=api.universe.rng.position;
            if api.universe.test_n2_shed {api.move_to(dx,1,cell,true);'''+p+'''op(api.universe,src,dx,pre,true);return;}
            // Old route below a Plant: no other branch and no RNG draw.
            '''+p+'''op(api.universe,src,dx,pre,false);''')
old='            if e==0 {die(u,i,Outcome::Exhausted);return;}'
sub(b,old,'            '+p+'maternal_eval(u,i,light,maintenance,e,a,n);'+'\n'+old)
old='                        u.cells[j].rb-=dw;u.cells[j].ra-=dn;'
sub(b,old,'                        '+p+'draw(u,i,j,dw,dn,true);'+'\n'+old)
old='                        u.cells[j].ra=pack(water(p)-dw,nutrient(p)-dn);'
sub(b,old,'                        '+p+'draw(u,i,j,dw,dn,false);'+'\n'+old)
old='if a<MAX_WATER && u.cells[j].rb>0 {u.cells[j].rb-=1;a+=1;}'
sub(b,old,'if a<MAX_WATER && u.cells[j].rb>0 {'+p+'root_take(u,i,j,0);u.cells[j].rb-=1;a+=1;}')
old='if let Some(src)=available {u.cells[src].rb-=1;a+=1;}'
sub(b,old,'if let Some(src)=available {'+p+'root_take(u,i,src,1);u.cells[src].rb-=1;a+=1;}')
old='if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 {u.cells[j].ra-=1;b+=1;}'
sub(b,old,'if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 {'+p+'root_take(u,i,j,2);u.cells[j].ra-=1;b+=1;}')
old='        let host=pop(u,k);\n        let mut q=self.slots.remove(&k).unwrap();'
sub(k,old,'        '+p+'capture_host(u,k);\n'+old)
old='        let next=pop(u,k);put(u,k,host);'
sub(k,old,old+'\n        '+p+'clear_host();')
old='    fs::write("shed.json",'
sub(h,old,'    '+p+'flush_events();\n'+old)
