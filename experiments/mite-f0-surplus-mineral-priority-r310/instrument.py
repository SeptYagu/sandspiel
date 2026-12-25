from pathlib import Path
import sys,subprocess
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);base=lab.parent/'mite-f0-mineral-priority-r308';old=lab.parent/'mite-f0-diet-producer-r307'
if len(sys.argv)>3:base=Path(sys.argv[3]);old=Path(sys.argv[4])
subprocess.run([sys.executable,str(base/'instrument.py'),str(src),str(base),str(old)],check=True)
f=src/'fauna.rs';l=src/'lifetime.rs';s=src/'shared_bed.rs';o=src/'fauna/mite_window_observation.rs';field=src/'lifetime/mite_founder_window_diagnosis.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(l,'    pub f0_mineral:bool,','    pub f0_mineral:bool,\n    pub f0_mineral_policy:u8,')
ch(l,'    pub(super) fn birth_tick(&self)->u32 { self.birth }','    pub(super) fn birth_tick(&self)->u32 { self.birth }\n    #[cfg(test)]\n    pub(super) fn actual_arrival(&self)->bool { self.arrival }')
ch(field,'!s.u.habitat.f0_mineral);','!s.u.habitat.f0_mineral && s.u.habitat.f0_mineral_policy==0);')
ch(field,'s.u.habitat.f0_mineral=true;},_=>panic!', 's.u.habitat.f0_mineral=true;},"surplus-foliage"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_mineral=true;s.u.habitat.f0_mineral_policy=1;},"surplus-cluster"=>{s.u.habitat.f0_crown=true;s.u.habitat.f0_wet=true;s.u.habitat.f0_mineral=true;s.u.habitat.f0_mineral_policy=2;},_=>panic!')
ch(f,'        let rank=if f0_partial(u,b){0}else if b.species==Species::Fungus{1}\n            else if b.species==Species::Seed&&seeds>=2{2}else{continue;};',
'''        let policy=u.habitat.f0_mineral_policy;
        let surplus=policy==0||(b.ra>=70&&nutrient(b.rb)>=2);
        let rank=if f0_partial(u,b)&&surplus{0}else if b.species==Species::Fungus{1}
            else if b.species==Species::Seed&&seeds>=2&&policy!=1{2}else{continue;};''')
with s.open('a')as q:q.write('''
#[cfg(test)]
pub(super) fn actual_f0_food_origin(u:&Universe,k:usize)->(u16,Option<usize>){
    if u.cells[k].species==Plant {
        if let Some(q)=u.shared_bed.slots.get(&k){
            if q.cell.species==Seed{return(q.birth,q.id);}
        }
    }
    (u.birth[k],u.life_trial.as_ref().and_then(|t|t.positions[k]))
}
''')
ch(o,'    let a=u.cells[i];let tick=u.simulation_ticks;\n    let screen=u.habitat.mite_window_observer.as_mut().unwrap();',
'''    let a=u.cells[i];let tick=u.simulation_ticks;let policy=u.habitat.f0_mineral_policy;
    let (food_stamp,food_id)=super::super::shared_bed::actual_f0_food_origin(u,j);
    let lineage=food_id.map(|id|{
        let t=u.life_trial.as_ref().unwrap();let r=&t.records[id];assert_eq!(r.species,if new.species==Species::TreeLeaf{Species::TreeStem}else{new.species});
        json!({"id":id,"actualBornTick":r.birth_tick(),"actualArrival":r.actual_arrival(),"actualParent":r.parent,
            "actualParentSpecies":r.parent.map(|p|t.records[p].species)})
    });
    let screen=u.habitat.mite_window_observer.as_mut().unwrap();''')
ch(o,'"before":res(a),"oldGain":prior,"expectedGain":gain,"rank":rank,"localActualSeeds":seeds}', '"before":res(a),"oldGain":prior,"expectedGain":gain,"rank":rank,"localActualSeeds":seeds,"policy":policy,"actualFoodBirthStamp":food_stamp,"actualFoodLineage":lineage}')
ch(o,'    row["actualFoodAfter"]=json!(u.cells[j]);','''    row["actualFoodAfter"]=json!(u.cells[j]);
    if row["policy"]!=0&&row["rank"]==0{
        let left=u.cells[j];assert!(partial&&left.species==b.species&&left.ra>=46&&nutrient(left.rb)>=1);
    }''')
with f.open('a')as q:q.write((lab/'guard.rs').read_text())
