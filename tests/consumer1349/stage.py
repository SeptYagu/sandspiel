"""Apply to the runner's throwaway cargo tree only. Raw sampler is common to both builds."""
import sys
from pathlib import Path as P
def rep(p,o,n):
 p=P(p);s=p.read_text();assert s.count(o)==1,(str(p),o,s.count(o));p.write_text(s.replace(o,n))
pr='crate/src/lifetime/ordinary0804.rs';l='crate/src/lib.rs';h='crate/src/lifetime.rs';c='crate/src/colonization.rs';a='crate/src/fauna.rs';b='crate/src/botany.rs'
if sys.argv[1]=='sample':
 rep(pr,'fn observations(u:&Universe)->Value{', '''fn sample(u:&Universe){
    let mut raw=Vec::with_capacity(8*u.cells.len());let now=u.simulation_ticks;
    for (i,c) in u.cells.iter().enumerate(){
      raw.extend_from_slice(&[c.species as u8,c.ra,c.rb,c.clock]);
      raw.extend_from_slice(&u.temperatures[i].to_le_bytes());
      raw.extend_from_slice(&u.birth[i].to_le_bytes());
    }
    let t=u.life_trial.as_ref().unwrap();
    let meta=serde_json::to_vec(&(u.width,u.height,now,u.thermal_tick,u.generation,u.simulation_random_state(),u.weather_checkpoint(),u.shared_bed_checkpoint(),u.animal_birth_observation(),u.animal_death_observation(),t)).unwrap();
    raw.extend_from_slice(&meta);
    let dir=env::var("RAW_SAMPLES").unwrap();
    fs::write(format!("{dir}/{now}.bin"),raw).unwrap();
}
fn observations(u:&Universe)->Value{sample(u);''')
 sys.exit()
assert sys.argv[1]=='ledger'
rep(l,'#[cfg(test)] o1_radius:u8,','#[cfg(test)] o1_radius:u8,\n    #[cfg(test)] corridor_visits:[u64;12],')
rep(l,'#[cfg(test)] o1_radius:0,','#[cfg(test)] o1_radius:0,\n            #[cfg(test)] corridor_visits:[0;12],')
rep(h,'#[serde(skip)] o1_events:[u32;6],','#[serde(skip)] o1_events:[u32;6],\n    #[serde(skip)] corridor_food:[u32;12],')
rep(h,'Self {o1_events:[0;6],','Self {corridor_food:[0;12],o1_events:[0;6],')
with P(h).open('a') as f:f.write('''
pub(super) fn corridor_count(u:&mut Universe,i:usize,col:usize){
    let t=u.life_trial.as_mut().expect("diagnostic requires tracked case");
    let id=t.positions[i].expect("consumer needs current ID");assert!(matches!(t.records[id].species,Predator|Fungus));
    t.records[id].corridor_food[col]+=1;
}
''')
# Count only the sampled draw channel that could select a predator in fixed O1.
rep(c,'    if y==0 || u.cells[i-1].species!=Empty', '''    let channel=roll%4==3;
    if channel {u.corridor_visits[0]+=1;}
    if y==0 || u.cells[i-1].species!=Empty''')
rep(c,'    let base=u.cells[i].species;','    if channel {u.corridor_visits[1]+=1;}\n    let base=u.cells[i].species;')
rep(c,'    let ground=matches!(base,Organic|Soil);','''    if channel {
        u.corridor_visits[2]+=1;
        if p.mites>=3 {u.corridor_visits[3]+=1;}
        if p.leaves>=3 && p.stems>0 {
            u.corridor_visits[4]+=1;
            if p.predators==0 {u.corridor_visits[5]+=1;}
        }
    }
    let ground=matches!(base,Organic|Soil);''')
rep(c,'    if !pay(u,i,s) &&', '    if s==Predator {u.corridor_visits[6]+=1;}\n    if !pay(u,i,s) &&')
rep(c,'    let (energy,reserve)=match s {','    if s==Predator {u.corridor_visits[7]+=1;if p.mites>0{u.corridor_visits[8]+=1;}}\n    let (energy,reserve)=match s {')
rep(a,'    let hungry=u.cells[i].ra<=meal_limit;','''    let hungry=u.cells[i].ra<=meal_limit;
    if hungry && c.species==Species::Predator {
        super::lifetime::corridor_count(u,i,0);
        let adj=ADJ.iter().any(|&(dx,dy)|species(u,x+dx,y+dy)==Species::Mite);
        if adj {super::lifetime::corridor_count(u,i,1);}
        else if nearest(u,x,y,c.species,false).is_some() {
          super::lifetime::corridor_count(u,i,2);
          if hunt_step(u,x,y,offset).is_some(){super::lifetime::corridor_count(u,i,3);}
        }
    }''')
rep(a,'    let bw=water(b.rb);let bn=nutrient(b.rb)+1;', '''    if a.species==Species::Predator {
        assert_eq!(b.species,Species::Mite);super::lifetime::corridor_count(u,i,4);
    }
    let bw=water(b.rb);let bn=nutrient(b.rb)+1;''')
rep(b,'            let active=suitable&&wt>0;', '''            let active=suitable&&wt>0;
            super::lifetime::corridor_count(u,i,5);
            if active{
              super::lifetime::corridor_count(u,i,6);
              if ns.iter().flatten().copied().any(|j|fungus_can_digest_litter(u,j)){
                super::lifetime::corridor_count(u,i,7);
              }
              if ns.iter().flatten().copied().any(|j|u.cells[j].species==Species::Wood){
                super::lifetime::corridor_count(u,i,8);
              }
            }''')
rep(b,'                        u.temperatures[j]=t;e=(e+26).min(100);','                        super::lifetime::corridor_count(u,i,9);\n                        u.temperatures[j]=t;e=(e+26).min(100);')
rep(b,'                        e=(e+8).min(100);','                        super::lifetime::corridor_count(u,i,10);\n                        e=(e+8).min(100);')
rep(pr,'    let o1:Vec<_>=emitted.keys()', '''    let consumers:Vec<_>=tr.records.iter().enumerate().filter(|(_,r)|matches!(r.species,Predator|Fungus)).map(|(id,r)|{
      let at=|site:usize|[site/(u.height as usize),site%(u.height as usize)];
      json!({"id":id,"species":format!("{:?}",r.species),"from":if r.arrival{"arrival"}else if r.parent.is_some(){"offspring"}else{"founder"},
       "parent":r.parent,"birth":r.birth-start,"site":at(r.ordinary_site),"end":r.finish.map(|(tt,why)|(tt-start,why)),
       "endpoint":r.endpoint.map(|(j,cell,temp)|json!([at(j),cell.ra,cell.rb,temp])),
       "food":r.corridor_food})
    }).collect();
    fs::write(env::var("DIAG").unwrap(),serde_json::to_vec_pretty(&json!({"world":envname,"season":season,"arm":u.o1_radius,"visits":u.corridor_visits,"units":consumers})).unwrap()).unwrap();
    let o1:Vec<_>=emitted.keys()''')
