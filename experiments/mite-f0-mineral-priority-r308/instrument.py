from pathlib import Path
import subprocess,sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);old=Path(sys.argv[3]) if len(sys.argv)>3 else lab.parent/'mite-f0-diet-producer-r307'
subprocess.run([sys.executable,str(old/'instrument.py'),str(src),str(old)],check=True)
f=src/'fauna.rs';l=src/'lifetime.rs';s=src/'shared_bed.rs'
o=src/'fauna/mite_window_observation.rs';field=src/'lifetime/mite_founder_window_diagnosis.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(l,'    pub f0_wet:bool,','    pub f0_wet:bool,\n    pub f0_mineral:bool,')
ch(field,'!s.u.habitat.f0_crown && !s.u.habitat.f0_wet);','!s.u.habitat.f0_crown && !s.u.habitat.f0_wet && !s.u.habitat.f0_mineral);')
ch(field,'s.u.habitat.f0_wet=true;},_=>panic!', 's.u.habitat.f0_wet=true;},"crown-wet-mineral"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_mineral=true;},_=>panic!')
ch(field,'"actualWetTargetsSuppressedNotMeals":screen.wet_targets_suppressed}', '"actualWetTargetsSuppressedNotMeals":screen.wet_targets_suppressed,"actualMineralChoices":fauna::mite_window_observation::mineral_report(screen)}')
ch(f,'        }\n        for (dx,dy) in adjacent() {\n            if let Some(j)=index(u,x+dx,y+dy) {\n                if food(c.species,u.cells[j].species) {',
'''        }
        #[cfg(test)] let mineral_choice=f0_mineral_select(u,i,x,y,offset);
        for (dx,dy) in adjacent() {
            if let Some(j)=index(u,x+dx,y+dy) {
                #[cfg(test)] if mineral_choice.is_some_and(|k|k!=j){continue;}
                if food(c.species,u.cells[j].species) {''')
for partial in ('true','false'):
 a=f'mite_window_observation::life_meal_after(u,life_meal,i,j,{partial});'
 ch(f,a,a+f'\n    #[cfg(test)] mite_window_observation::mineral_after(u,i,j,a,b,{partial});')
ch(o,'    pub(crate) wet_targets_suppressed:[u64;2],','    pub(crate) wet_targets_suppressed:[u64;2],\n    mineral_choices:Vec<Value>,\n    pending_mineral:Option<Value>,')
with s.open('a')as q:q.write('''
#[cfg(test)]
pub(super) fn actual_f0_food_cell(u:&Universe,k:usize)->Cell {
    if u.cells[k].species==Plant {
        if let Some(q)=u.shared_bed.slots.get(&k) {
            if q.cell.species==Seed{return q.cell;}
        }
    }
    u.cells[k]
}
''')
with f.open('a')as q:q.write((lab/'select.rs').read_text())
with o.open('a')as q:q.write((lab/'receipt.rs').read_text())
