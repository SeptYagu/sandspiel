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
# Actual full-life stock payments and temporary shared-bed food projection.
ch(f,'pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {\n    let a=u.cells[i];let b=u.cells[j];',
 'pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {\n    let a=u.cells[i];let b=u.cells[j];\n    #[cfg(test)] let life_meal=mite_window_observation::life_meal_before(u,i,j);')
ch(f,'        u.cells[j].ra=b.ra-bite;\n        return;',
 '        u.cells[j].ra=b.ra-bite;\n        #[cfg(test)] mite_window_observation::life_meal_after(u,life_meal,i,j,true);\n        return;')
ch(f,'    if left==0 {u.temperatures[j]=super::thermal::AMBIENT;}','    if left==0 {u.temperatures[j]=super::thermal::AMBIENT;}\n    #[cfg(test)] mite_window_observation::life_meal_after(u,life_meal,i,j,false);')
ch(f,'    u.birth_observation.record(u.simulation_ticks, a.species);','    u.birth_observation.record(u.simulation_ticks, a.species);\n    #[cfg(test)] mite_window_observation::life_brood(u,i,j,a);')
ch(f,'    u.cells[i].ra=c.ra.min(100).saturating_sub(cost);','    u.cells[i].ra=c.ra.min(100).saturating_sub(cost);\n    #[cfg(test)] mite_window_observation::life_maintenance(u,i,c.ra);')
ch(f,'let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)+1,nutrient(a));break;',
   'let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)+1,nutrient(a));#[cfg(test)] mite_window_observation::life_drink(u,i);break;')
ch(f,'            let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)-1,nutrient(a));\n            u.cells[j]=cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation);u.temperatures[j]=t;',
   '            let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)-1,nutrient(a));\n            #[cfg(test)] mite_window_observation::life_vent(u,i);\n            u.cells[j]=cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation);u.temperatures[j]=t;')
# Existing exact production optional behavior as a test-only per-Universe
# matched-arm switch, not a new permanent product state.
ch(l,'    pub mite_window_observer:Option<super::fauna::mite_window_observation::Screen>,',
   '    pub mite_window_observer:Option<super::fauna::mite_window_observation::Screen>,\n    pub f0_crown:bool,\n    pub f0_wet:bool,')
ch(f,'    let food_target=if pursue {nearest(u,x,y,c.species,false)} else {None};',
   '    #[cfg(test)]\n    let pursue={\n        let suppress=u.habitat.f0_wet&&c.species==Species::Mite&&!hungry&&water(a.rb)>0&&pursue;\n        if suppress{let prior=nearest(u,x,y,c.species,false);mite_window_observation::wet_target(u,i,prior);}\n        pursue&&!suppress\n    };\n    let food_target=if pursue {nearest(u,x,y,c.species,false)} else {None};')
# Reuse the previously exact forty physical native fixtures under the
# test-only runtime switch; the original default source test remains unchanged.
s=f.read_text();start=s.index('    fn hydrated_sated_mite_opt_in_tracks_only_real_eligible_food() {');br=s.index('{',start);depth=1;end=br+1
while depth:
 if s[end]=='{':depth+=1
 elif s[end]=='}':depth-=1
 end+=1
 end=end
fixture=s[start:end].replace('fn hydrated_sated_mite_opt_in_tracks_only_real_eligible_food','fn actual_f0_runtime_wet_switch_matches_retained_option')
fixture=fixture.replace('let mut u=Universe::new(9,9);','let mut u=Universe::new(9,9);u.habitat.f0_wet=true;')
fixture=fixture.replace('let suppressed=cfg!(feature="mite-sated-wet-foraging")&&label=="wet-sated";','let suppressed=label=="wet-sated";')
assert fixture!=s[start:end]
s=s[:start]+fixture+'\n    #[test]\n'+s[start:];f.write_text(s)
b=src/'botany.rs'
# Same retained pure production helper; in a default native test binary this
# helper exists only so explicit post-opening matched arms can exercise it.
for name in ('ripe_head_chute','ripe_head_open'):
 ch(b,'#[cfg(feature="fertile-crown-seed")]\nfn '+name,'#[cfg(any(test,feature="fertile-crown-seed"))]\nfn '+name)
old='''                        matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas) &&
                        (x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0'''
new='''                        let schedule=(x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0;
                        #[cfg(test)] {
                            if u.habitat.f0_crown {
                                if !schedule{false}else{
                                    let cap=i-1;
                                    let old=if u.cells[cap].species==Species::Seed{u.life_trial.as_ref().and_then(|t|t.positions[cap])}else{None};
                                    let actual=ripe_head_open(u,i,x);
                                    if actual&&old.is_some(){super::fauna::mite_window_observation::crown_release(u,i,cap,old);}
                                    actual
                                }
                            }else{matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)&&schedule}
                        }
                        #[cfg(not(test))] {matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)&&schedule}'''
ch(b,old,new)
ch(b,'                u.grass_seed_birth_observation.record(u.simulation_ticks,false);',
 '                u.grass_seed_birth_observation.record(u.simulation_ticks,false);\n                #[cfg(test)] super::fauna::mite_window_observation::crown_new_seed(u,i);')
# Run the original retained feature-specific physical guard inside the
# default native binary, explicitly opt its existing fixture into the test arm.
ch(b,'#[cfg(all(test,feature="fertile-crown-seed"))]\nmod ripe_head_chute_tests {','#[cfg(test)]\nmod ripe_head_chute_tests {')
ch(b,'            let before=q.u.ecology_stats()[25..=26].to_vec();let births=q.u.grass_seed_birth_observation();step_cell(&mut q.u,x,y,100);',
   '            q.u.habitat.f0_crown=true;\n            let before=q.u.ecology_stats()[25..=26].to_vec();let births=q.u.grass_seed_birth_observation();step_cell(&mut q.u,x,y,100);')

# The original crown guard reads the existing true birth stamp accessor.
# In the matched native test binary that guard exists even without the
# product feature; expose the same read-only test accessor only here.
ch(l,'    #[cfg(feature="fertile-crown-seed")]\n    pub(super) fn birth_tick(&self)->u32 { self.birth }','    #[cfg(any(test,feature="fertile-crown-seed"))]\n    pub(super) fn birth_tick(&self)->u32 { self.birth }')
