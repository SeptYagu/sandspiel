"""Passive readouts only; run after the archived exact reference harness is staged."""
from pathlib import Path as P
def rep(file,a,b):
 p=P(file);d=p.read_text();assert d.count(a)==1,(file,a,d.count(a));p.write_text(d.replace(a,b))
h='crate/src/lifetime.rs';sh='crate/src/shared_bed.rs'; pr='crate/src/lifetime/ordinary0804.rs'
rep(h,'    #[serde(default)] ordinary_site:usize,','''    #[serde(default)] route_pos:usize,
    #[serde(default)] route_masks:[u32;2],
    #[serde(default)] germ_mat:u8,
    #[serde(default)] ordinary_site:usize,''')
rep(h,'Self {ordinary_site:0,contact:0','Self {route_pos:0,route_masks:[0;2],germ_mat:0,ordinary_site:0,contact:0')
rep(h,'self.records[id].ordinary_site=i;', 'self.records[id].ordinary_site=i; self.records[id].route_pos=i;')
rep(h,'self.positions.swap(src, dst);','''self.positions.swap(src, dst);
        for j in [src,dst] {if let Some(id)=self.positions[j] {if self.records[id].species==Seed {self.records[id].route_pos=j;}}}''')
rep(sh,'t.positions[i]=c.id;}','t.positions[i]=c.id; if let Some(id)=c.id{if t.records[id].species==Seed{t.records[id].route_set(i);}}}')
rep(sh,'let q=pop(u,src);self.slots.insert(k,q);true','''let q=pop(u,src);
        #[cfg(test)] if let Some(id)=q.id{u.life_trial.as_mut().unwrap().records[id].route_set(k);}
        self.slots.insert(k,q);true''')
with P(sh).open('a') as f:f.write('''
#[cfg(test)] pub(super) fn route_park(u:&Universe,k:usize,id:usize)->bool {
  u.shared_bed.slots.get(&k).is_some_and(|s|s.cell.species==Species::Seed && s.id==Some(id))
}
''')
with P(h).open('a') as f:f.write('''
impl Individual {pub(super) fn route_set(&mut self,i:usize){self.route_pos=i;}}
''')
# Mark the actual material whose reserves funded a native seed -> grass transition.
rep(h,'let seed=t.positions[i].expect("missing seed identity");','''let seed=t.positions[i].expect("missing seed identity");
        if root.is_none() {t.records[seed].germ_mat=match u.cells[i+1].species {Species::Soil=>1,Species::Organic=>2,_=>panic!("emergence missing actual bed")};}''')
rep(h,'    if let Some(t)=&mut u.life_trial{let id=t.positions[i].expect("seed missing identity");','''    let c=u.cells[i+1]; let (water,nutr)=if k==1{(c.rb,c.ra)}else{(botany::water(c.ra),botany::nutrient(c.ra))};
    let bits=(u.temperatures[i]<botany::TEMP_MIN || u.temperatures[i]>botany::TEMP_MAX) as u8
        | (((super::sprout::cover_blocker(u,i,i%u.height as usize)!=0) as u8)<<1)
        | (((water==0) as u8)<<2) | (((nutr==0) as u8)<<3) | (((u.temperatures[i+1]<=0) as u8)<<4);
    assert!(!eligible||bits==0,"native pre-roll without qualifying conditions");
    if let Some(t)=&mut u.life_trial{let id=t.positions[i].expect("seed missing identity");
        if !eligible {t.records[id].route_masks[(k-1) as usize]|=1u32<<bits;}''')
rep(pr,'let mut days=vec![observations(&u)];','''let mut days=vec![observations(&u)];
    assert!(!buffer);let mut terrain:BTreeMap<usize,[u32;10]>=BTreeMap::new();''')
rep(pr,'}last=tr.records.len();','''}last=tr.records.len();
        for (&id,_) in &emitted {let a=&tr.records[id];
            let counts=terrain.entry(id).or_insert([0;10]);
            if a.finish.is_some(){continue}
            let i=a.route_pos;let grid=tr.positions[i]==Some(id) && u.cells[i].species==Seed;
            let parked=super::super::shared_bed::route_park(&u,i,id);
            assert_ne!(grid,parked,"living daughter identity not uniquely accounted");
            let ix=if parked && u.cells[i].species!=Plant {9}
                else if i%u.height as usize+1>=u.height as usize{8}
                else{match (u.cells[i+1].species,parked) {
                    (Soil,false)=>0,(Organic,false)=>1,(Soil,true)=>2,(Organic,true)=>3,
                    (Plant,_)=>4,(Seed,_)=>5,(Empty,_)=>6,(Water,_)=>7,_=>8}};
            counts[ix]+=1;
        }''')
rep(pr,'    let result=json!(','''    let routes:Vec<_>=emitted.keys().map(|&id| {let a=&tr.records[id];json!({
        "seed":id,"under":terrain[&id],"observed_masks":a.route_masks,"germ_mat":a.germ_mat,"seed_terminal":a.finish
    })}).collect();
    fs::write(env::var("ROUTES").unwrap(),serde_json::to_vec(&routes).unwrap()).unwrap();
    let result=json!(''')
