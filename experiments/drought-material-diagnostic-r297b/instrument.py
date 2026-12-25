from pathlib import Path
import sys
root=Path(sys.argv[1]);lab=Path(sys.argv[2]);b=root/'crate/src/botany.rs';s=root/'crate/src/scenarios.rs'
a=b.read_text();before='                let paid_litter=dw==1&&dn==1&&u.cells[j].species==Species::Organic;';assert a.count(before)==1;a=a.replace(before,before+'\n                #[cfg(all(test,feature="firm-visible-root-seat"))]\n                let drought_pre_bed=u.cells[j];')
old='if paid_litter {seat_paid_visible_seedling(u,i,y);}';assert a.count(old)==1;a=a.replace(old,'''if paid_litter {
                        #[cfg(test)] let before=r297b_drought_before(u,i,y,c,drought_pre_bed,dw,dn);
                        let moved=seat_paid_visible_seedling(u,i,y);
                        #[cfg(test)] r297b_drought_after(u,before,moved);
                    }''');b.write_text(a+(lab/'botany-observer.rs').read_text())
src=s.read_bytes();assert b'fn drought_kills_the_meadow_without_losing_resources()'in src;s.write_bytes(src+(lab/'scenario.rs').read_bytes());assert s.read_bytes().startswith(src)
