"""Reuse the exact previous crown observer, then add passive actual paid visible seat receipts only in test checkout."""
from pathlib import Path
import runpy

def change(p,a,b):
 s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))

def instrument(botany:Path,native:Path,observer:Path):
 prior=Path('experiments/whole-seed-saturated-cap-r295')
 runpy.run_path(str(prior/'instrument.py'))['instrument'](botany,native,prior/'observer.rs')
 change(botany,'                let paid_litter=dw==1&&dn==1&&u.cells[j].species==Species::Organic;','''                let paid_litter=dw==1&&dn==1&&u.cells[j].species==Species::Organic;
                #[cfg(all(test,feature="firm-visible-root-seat"))]
                let original_paid_bed=u.cells[j];''')
 change(botany,'if paid_litter {seat_paid_visible_seedling(u,i,y);}','''if paid_litter {
                        #[cfg(test)] let before=crate::lifetime::stock_hundred_planted_r210::r297_before(u,i,y,c,original_paid_bed,dw,dn);
                        let moved=seat_paid_visible_seedling(u,i,y);
                        #[cfg(test)] crate::lifetime::stock_hundred_planted_r210::r297_after(u,before,moved);
                    }''')
 change(native,'    let start=s.u.simulation_ticks;','    r297_begin();\n    let start=s.u.simulation_ticks;')
 change(native,'"r293FounderAge7":owner_age7,','"r293FounderAge7":owner_age7,"r297":r297_finished(&s.u),')
 with native.open('a')as f:f.write('\n'+observer.read_text())
