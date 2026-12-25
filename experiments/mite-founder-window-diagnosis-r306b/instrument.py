from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);f=src/'fauna.rs';l=src/'lifetime.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
# Existing public behavior is untouched. Each observation is test-only and only
# active for explicitly registered ordinary F0 Mites in an actual brood window.
ch(f,'    if matches!(stage,Stage::Expired) {die(u,i,Outcome::Expired);return;}',
 '    #[cfg(test)]\n    let f0=mite_window_observation::begin(u,i,x,y,&stage,mature);\n    if matches!(stage,Stage::Expired) {#[cfg(test)] mite_window_observation::terminate(u,f0,"normal-expiry");die(u,i,Outcome::Expired);return;}')
ch(f,'    if t<floor || t>55 {die(u,i,Outcome::Temperature);return;}',
 '    if t<floor || t>55 {#[cfg(test)] mite_window_observation::terminate(u,f0,"temperature");die(u,i,Outcome::Temperature);return;}')
ch(f,'    if ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))) {die(u,i,Outcome::Hazard);return;}',
 '    if ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))) {#[cfg(test)] mite_window_observation::terminate(u,f0,"hazard");die(u,i,Outcome::Hazard);return;}')
ch(f,'        die(u,i,Outcome::Exhausted);return;',
 '        #[cfg(test)] mite_window_observation::terminate(u,f0,"exhausted");\n        die(u,i,Outcome::Exhausted);return;')
ch(f,'    if resting {return;}',
 '    if resting {#[cfg(test)] mite_window_observation::terminate(u,f0,"winter-rest");return;}')
ch(f,'            if let Some(j)=best {move_to(u,i,j);return;}',
 '            if let Some(j)=best {#[cfg(test)] mite_window_observation::terminate(u,f0,"evaded");move_to(u,i,j);return;}')
ch(f,'                    if !super::shared_bed::consume(u,i,j){eat(u,i,j);}\n                    return;',
 '                    #[cfg(test)] mite_window_observation::meal_before(u,f0,i,j,x,y,mature);\n                    let shared=super::shared_bed::consume(u,i,j);if !shared{eat(u,i,j);}\n                    #[cfg(test)] mite_window_observation::meal_after(u,f0,i,shared);\n                    return;')
ch(f,'    let odds=if c.species==Species::Mite {2} else {3};',
 '    #[cfg(test)] mite_window_observation::brood_state(u,f0,i,x,y,mature,ready,scheduled);\n    let odds=if c.species==Species::Mite {2} else {3};')
ch(f,'            .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|u.cells[j].species==Species::Empty) {reproduce(u,i,j);return;}\n    }\n    if safe(u,x,y+1)',
 '            .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|u.cells[j].species==Species::Empty) {reproduce(u,i,j);#[cfg(test)] mite_window_observation::actual_birth(u,f0,i,j);return;}\n        #[cfg(test)] mite_window_observation::roll_no_birth(u,f0,"roll-passed-no-vacancy");\n    } else {#[cfg(test)] mite_window_observation::roll_no_birth(u,f0,"roll-declined");}\n    if safe(u,x,y+1)')
with f.open('a')as o:o.write('\n#[cfg(test)]\npub(crate) mod mite_window_observation;\n')
ch(l,'    pub early_kill:bool,','    pub early_kill:bool,\n    pub mite_window_observer:Option<super::fauna::mite_window_observation::Screen>,')
with l.open('a')as o:o.write('\nmod mite_founder_window_diagnosis;\n')
(src/'fauna/mite_window_observation.rs').parent.mkdir(exist_ok=True)
(src/'fauna/mite_window_observation.rs').write_bytes((lab/'observer.rs').read_bytes())
(src/'lifetime/mite_founder_window_diagnosis.rs').write_bytes((lab/'field.rs').read_bytes())
