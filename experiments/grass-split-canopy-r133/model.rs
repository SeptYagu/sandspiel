//! Experimental native-only split live canopy. Never part of a release build.
use super::{Individual, Species, Outcome, Universe, Cell, botany, lifecycle};
use crate::{soil, EMPTY_CELL};
use rand::Rng;
use std::collections::BTreeMap;
use super::Trial;
use crate::scenarios::Scenario;
use serde_json::json;
use std::{env,fs};

type Pos=(usize,usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Grain { id:usize, owner:usize, born:u32, temp:i16, w:u8, e:u8 }
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Husks { q:u32,w:u32 }
#[derive(Clone,Copy,Debug)]
struct Remnant {owner:usize,stamp:u16,w:u8,e:u8,last:u32}
#[derive(Clone,Debug,Default)]
pub(crate) struct Kernel {
    pub(crate) enabled:bool,
    grains:BTreeMap<Pos,Grain>,
    husks:BTreeMap<Pos,Husks>,
    remnants:BTreeMap<usize,Remnant>,
    born:Vec<(u32,usize,usize,u8,u8,[usize;2])>,
    ended:Vec<(usize,usize,u32,Outcome)>,
    real_imports:u32,
    actual_vapor:u32,
    moves:Vec<(usize,Pos,Pos)>,
    moves_count:u64,
    settled:Vec<(usize,usize,u32,usize,usize,u8,u8,u8,u8)>,
    returned:Vec<(usize,u32,u32)>,
}
const GRAIN_E:u8=19;
const MAX_BODIES:usize=4096;

impl Kernel {
    fn grid(u:&Universe,p:Pos)->usize {(p.0/2)*(u.height as usize)+p.1/2}
    fn within(u:&Universe,p:Pos)->bool {p.0<2*u.width as usize&&p.1<2*u.height as usize}
    fn air(u:&Universe,p:Pos)->bool {
        Self::within(u,p)&&matches!(u.cells[Self::grid(u,p)].species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud)
    }
    fn record_dead(&mut self,u:&mut Universe,g:Grain,p:Pos,when:Outcome,water:u32) {
        let idx=Self::grid(u,p);
        let t=u.life_trial.as_mut().expect("test identity required for small bodies");
        let r=&mut t.records[g.id];
        assert_eq!(r.parts,[1,0,0]);assert!(r.finish.is_none());assert_eq!(r.parent,Some(g.owner));
        r.parts=[0;3];r.finish=Some((u.simulation_ticks,when));
        // Endpoint is test audit metadata, not an ordinary physical Seed cell.
        let c=Cell{species:Species::Seed,ra:g.e,rb:botany::pack(g.w,0),clock:u.generation};
        r.endpoint=Some((idx,c,g.temp));
        let h=self.husks.entry(p).or_default();
        h.q+=1;h.w+=water;
    }
    fn density(&self,u:&Universe,i:usize)->usize {
        let h=u.height as usize;let x=(i/h)*2;let y=(i%h)*2;
        [(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter()
            .filter(|p|self.grains.contains_key(*p)).count()
    }
    fn totals(&self)->(u64,u64) {
        let q=self.grains.len() as u64+2*self.remnants.len() as u64+self.husks.values().map(|h|u64::from(h.q)).sum::<u64>();
        let w=self.grains.values().map(|g|u64::from(g.w)).sum::<u64>()+
            self.remnants.values().map(|r|u64::from(r.w)).sum::<u64>()+
            self.husks.values().map(|h|u64::from(h.w)).sum::<u64>();
        (w,q)
    }
    fn trace_move(&mut self,id:usize,a:Pos,b:Pos) {
        self.moves_count+=1;
        if self.moves.len()<16384 {self.moves.push((id,a,b));}
    }
    fn phase(&mut self,u:&mut Universe) {
        let mut slots:Vec<Pos>=self.grains.keys().copied().collect();
        // Stable bottom-to-top sweep. Read each original body's live slot once.
        slots.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
        let h=u.height as usize;
        for old in slots {
            let Some(g)=self.grains.get(&old).copied() else {continue;};
            if g.born==u.simulation_ticks {continue;}
            let i=Self::grid(u,old);
            let y=i%h;let x=i/h;
            let t=u.temperatures[i];
            let hazard=[if y+1<h {Some(i+1)}else{None},
                    if y>0 {Some(i-1)}else{None},i.checked_sub(h),
                    if x+1<(u.width as usize) {Some(i+h)}else{None}]
                .iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Fire|Species::Lava));
            let die=if hazard {Some(Outcome::Hazard)}
                 else if t < -12||t>55 {Some(Outcome::Temperature)}
                 else if matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,lifecycle::stamp(g.born)),lifecycle::Stage::Expired) {Some(Outcome::Expired)}
                 else {None};
            if let Some(cause)=die {
                self.grains.remove(&old).unwrap();
                self.record_dead(u,g,old,cause,u32::from(g.w));continue;
            }
            let down=(old.0,old.1+1);
            if Self::air(u,down)&&!self.occupied_slot(u,down) {
                self.grains.remove(&old).unwrap();
                assert!(self.grains.insert(down,g).is_none());
                self.trace_move(g.id,old,down);continue;
            }
            if old.1%2==1&&self.settle(u,old,g) {continue;}
            // Detour only downward around real occupancy, never across a solid
            // coarse cell: 4 bodies can share a coarse air cell, not a subslot.
            let diag=[old.0.checked_sub(1),old.0.checked_add(1)];
            let order=if (g.id+(u.simulation_ticks/8) as usize)%2==0 {[0,1]}else{[1,0]};
            let next=order.iter().filter_map(|&j|diag[j]).map(|x|(x,old.1+1))
                 .find(|&p|Self::air(u,p)&&Self::air(u,(p.0,old.1))&&!self.occupied_slot(u,p)&&!self.occupied_slot(u,(p.0,old.1)));
            if let Some(p)=next {
                self.grains.remove(&old).unwrap();
                assert!(self.grains.insert(p,g).is_none());
                self.trace_move(g.id,old,p);continue;
            }
            // A full shoot needs the whole coarse tile. At a real soil ledge
            // two small bodies can roll apart instead of overwriting a sibling.
            if old.1%2==1&&y+1<h&&u.cells[i+1].species==Species::Soil&&
                u.temperatures[i+1]>0&&self.density(u,i)>1 {
                let outside=if old.0%2==0 {old.0.checked_sub(1)}else{old.0.checked_add(1)};
                if let Some(x)=outside {
                    let q=(x,old.1);
                    if Self::air(u,q)&&!self.occupied_slot(u,q) {
                        self.grains.remove(&old).unwrap();
                        assert!(self.grains.insert(q,g).is_none());
                        self.trace_move(g.id,old,q);
                    }
                }
            }
        }
        self.slide_husks(u);
        self.return_to_actual_soil(u);
    }
    // Actual target is a distinct ordinary Plant checkpoint. We never
    // insert a stock Seed as an interim carrier, nor reserve an occupied cell.
    fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool {
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        if u.cells[i].species!=Species::Empty||y+1>=h||self.remnants.contains_key(&i)||self.density(u,i)!=1 {return false;}
        let j=i+1;let bed=u.cells[j];
        let tt=u.temperatures[i];
        if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||
            !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&tt)||
            crate::sprout::cover_blocker(u,i,y)!=0 {return false;}
        let chance=if u.generous_ecology(){2}else{4};
        if u.rng.gen_range(0..chance)!=0 {return false;}
        // So no second whole mineral allocation: the fully paid stock land
        // unit becomes the seedling structure, and the grain's own quarter
        // is an independent material husk, not silently destroyed/added.
        u.cells[j].ra-=1;u.cells[j].rb-=1;
        self.grains.remove(&p).unwrap();
        self.record_dead(u,g,p,Outcome::Germinated,0);
        let trial=u.life_trial.as_mut().unwrap();
        let child=trial.records.len();
        trial.register(i,Species::Plant,u.simulation_ticks,Some(g.id));
        lifecycle::born(u,i);u.marks.write(i);
        u.cells[i]=Cell{species:Species::Plant,ra:g.e,rb:botany::pack(g.w+1,0),clock:u.generation.wrapping_add(1)};
        u.grass_observation.record(u.simulation_ticks,false);
        self.settled.push((g.id,child,u.simulation_ticks,i,j,bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb));
        true
    }
    fn slide_husks(&mut self,u:&Universe) {
        let mut positions:Vec<_>=self.husks.keys().copied().collect();
        positions.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
        for p in positions {
            let q=(p.0,p.1+1);
            if !Self::within(u,q) {continue;}
            let i=Self::grid(u,p);
            let j=Self::grid(u,q);
            if u.cells[i].species==Species::Soil {continue;}
            // Dry hulls are finer than a whole grain. They can slip through
            // ordinary stem cover but not hard walls, water or sealed soil.
            if !(Self::air(u,q)||u.cells[j].species==Species::Plant) {continue;}
            let Some(v)=self.husks.remove(&p) else {continue;};
            let y=self.husks.entry(q).or_default();y.q+=v.q;y.w+=v.w;
        }
    }
    // The shell layer is a location-bearing loose aggregate. Adjacent shells
    // can recombine only at a currently real warm accepting soil pixel.
    fn return_to_actual_soil(&mut self,u:&mut Universe) {
        let mut beds=BTreeMap::<usize,Vec<Pos>>::new();
        let h=u.height as usize;
        for &p in self.husks.keys() {
            let i=Self::grid(u,p);
            let j=if u.cells[i].species==Species::Soil {i}
                  else if i%h+1<h&&u.cells[i+1].species==Species::Soil {i+1}
                  else {continue;};
            if u.temperatures[j]>0 {beds.entry(j).or_default().push(p);}
        }
        for (j,ps) in beds {
            if u.cells[j].ra<soil::MAX_FERTILITY&&ps.iter().map(|p|self.husks[p].q).sum::<u32>()>=4 {
                let mut left=4;
                for p in &ps {
                    let q=&mut self.husks.get_mut(p).unwrap().q;
                    let k=(*q).min(left);*q-=k;left-=k;
                }
                assert_eq!(left,0);u.cells[j].ra+=1;self.returned.push((j,4,0));
            }
            if u.cells[j].rb<soil::CAPACITY {
                if let Some(p)=ps.iter().find(|p|self.husks.get(*p).unwrap().w>0) {
                    self.husks.get_mut(p).unwrap().w-=1;
                    u.cells[j].rb+=1;self.returned.push((j,0,1));
                }
            }
        }
        self.husks.retain(|_,h|h.q!=0||h.w!=0);
    }
}
impl Kernel {
    fn occupied_slot(&self,u:&Universe,p:Pos)->bool {
        self.grains.contains_key(&p)||(p.1%2==1&&self.remnants.contains_key(&Self::grid(u,p)))
    }
    fn retire_remnant(&mut self,u:&mut Universe,i:usize,m:Remnant,why:Outcome){
        let h=u.height as usize;let t=u.life_trial.as_mut().unwrap();
        let r=&mut t.records[m.owner];
        assert!(r.finish.is_none()&&r.parts[0]>0);r.parts[0]-=1;
        if r.parts[0]==0{
           r.finish=Some((u.simulation_ticks,why));
           r.endpoint=Some((i,Cell{species:Species::Plant,ra:m.e,rb:botany::pack(m.w,0),clock:u.generation},u.temperatures[i]));
        }
        let p=((i/h)*2,(i%h)*2+1);
        let q=self.husks.entry(p).or_default();q.q+=2;q.w+=u32::from(m.w);
        self.ended.push((i,m.owner,u.simulation_ticks,why));
    }
    fn turn_remnants(&mut self,u:&mut Universe){
        use Species::*;
        use lifecycle::Stage;
        let h=u.height as usize;let w=u.width as usize;let now=u.simulation_ticks;let phase=(now/8) as usize;
        let occupied_before:std::collections::BTreeSet<_>=self.remnants.keys().copied().collect();
        let taken=std::mem::take(&mut self.remnants);
        for (i,mut m) in taken{
          if m.last==now {self.remnants.insert(i,m);continue;}
          let (x,y)=(i/h,i%h);let temp=u.temperatures[i];
          let stage=lifecycle::stage(Plant,now,m.stamp);
          let expired=matches!(stage,Stage::Expired)&&!u.life_trial.as_ref().unwrap().no_expiry;
          let pos=&u.life_trial.as_ref().unwrap().positions;
          let attached=y+1<h&&u.cells[i+1].species==Plant&&pos[i+1]==Some(m.owner)&&
              u.rooted_plants.get(i+1).copied().unwrap_or(false);
          let faces=[i.checked_sub(h),(x+1<w).then_some(i+h),(y>0).then(||i-1),(y+1<h).then_some(i+1)];
          let hazard=faces.iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava)) || matches!(u.cells[i].species,Fire|Lava);
          let why=if expired{Some(Outcome::Expired)}else if hazard{Some(Outcome::Hazard)}
             else if !(-12..=55).contains(&temp){Some(Outcome::Temperature)}
             else if !attached||!Self::air(u,((i/h)*2,(i%h)*2)){Some(Outcome::Detached)}else{None};
          if let Some(o)=why{self.retire_remnant(u,i,m,o);continue;}
          let below=i+1;let old=u.cells[below];
          let lw=botany::water(old.rb);
          // Only actual existing water from the same connected rooted body.
          if lw>=2&&m.w<2 {
             m.w+=1;u.cells[below].rb=botany::pack(lw-1,botany::nutrient(old.rb));
             self.real_imports+=1;
          }
          // One ordinary same-body energy equalization; both sides pay.
          let e=(i16::from(old.ra)-i16::from(m.e))/4;
          m.e=(i16::from(m.e)+e) as u8;
          u.cells[below].ra=(i16::from(old.ra)-e) as u8;
          let suitable=(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&temp);
          let lit=crate::climate::light_at(u,x,y)>=botany::LIGHT_MIN;
          let cost=if temp>botany::TEMP_MAX{2}
                   else if temp<botany::TEMP_MIN{u8::from(phase%240==0)}
                   else if lit{u8::from(phase%2==0)}else{u8::from(phase%80==0)};
          m.e=m.e.saturating_sub(cost);
          if m.e==0 {self.retire_remnant(u,i,m,Outcome::Exhausted);continue;}
          if suitable&&lit&&m.w>0&&m.e<=76 {
             if botany::transpiration_window(i,phase) {
                if let Some(j)=crate::climate::outlet(u,i,y).filter(|&k|!occupied_before.contains(&k)&&!occupied_in_layer(self,u,k)) {
                    m.w-=1;m.e=(m.e+12).min(100);
                    u.cells[j]=Cell{species:Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:u.generation.wrapping_add(1)};
                    u.temperatures[j]=temp;self.actual_vapor+=1;
                }
             }else{
                let ceiling=if m.w==1{56}else{100};
                if m.e<ceiling{m.e=(m.e+4).min(ceiling);}
             }
          }
          m.last=now;self.remnants.insert(i,m);
        }
    }
}
fn occupied_in_layer(k:&Kernel,u:&Universe,i:usize)->bool{k.remnants.contains_key(&i)||k.density(u,i)>0}
pub(crate) fn occupied(u:&Universe,i:usize)->bool{
    let k=&u.test_split_canopy;k.enabled&&occupied_in_layer(k,u,i)
}
pub(crate) fn offer(u:&mut Universe,i:usize,w:u8,n:u8,e:u8)->bool{
    use Species::*;
    let k=&u.test_split_canopy;
    if !k.enabled||u.life_trial.is_none()||w<3||n!=0||e<62||k.grains.len()+k.remnants.len()+3>MAX_BODIES
       ||occupied_in_layer(k,u,i){return false;}
    let h=u.height as usize;let (x,y)=(i/h,i%h);
    if x==0||x+1>=u.width as usize||y+1>=h||u.cells[i-h].species!=Empty||u.cells[i+h].species!=Empty
       ||u.cells[i+1].species!=Plant||!u.rooted_plants.get(i+1).copied().unwrap_or(false){return false;}
    let p=[(x*2,y*2),(x*2+1,y*2)];
    let tick=u.simulation_ticks;let temp=u.temperatures[i];let stamp=u.birth[i];if stamp==0{return false;}
    let t=u.life_trial.as_mut().unwrap();
    let parent=t.positions[i].unwrap();if t.positions[i+1]!=Some(parent)||t.records[parent].finish.is_some(){return false;}
    assert_eq!(t.positions[i].take(),Some(parent));assert!(t.records[parent].parts[0]>=2);
    let k=&mut u.test_split_canopy;
    let mut ids=[0;2];
    for (j,q) in p.iter().copied().enumerate(){
        let id=t.records.len();let mut r=Individual::new(Seed,Some(parent),tick);
        r.parts=[1,0,0];t.records.push(r);ids[j]=id;
        assert!(k.grains.insert(q,Grain{id,owner:parent,born:tick,temp,w:1,e:GRAIN_E}).is_none());
        u.grass_seed_birth_observation.record(tick,false);
    }
    assert!(k.remnants.insert(i,Remnant{owner:parent,stamp,e:e-2*GRAIN_E,w:w-2,last:tick}).is_none());
    k.born.push((tick,i,parent,e,w,ids));
    lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);
    true
}
pub(crate) fn step(u:&mut Universe){
    let k=&u.test_split_canopy;
    if !k.enabled||(k.grains.is_empty()&&k.husks.is_empty()&&k.remnants.is_empty()){return;}
    let mut k=std::mem::take(&mut u.test_split_canopy);
    k.turn_remnants(u);k.phase(u);u.test_split_canopy=k;
}
pub(crate) fn audit(u:&Universe,owned:&mut [[usize;3]]){
    let k=&u.test_split_canopy;
    for (&p,g) in &k.grains{
        assert!(Kernel::within(u,p));assert!(p.1%2==0||!k.remnants.contains_key(&Kernel::grid(u,p)));owned[g.id][0]+=1;
    }
    for (&i,m) in &k.remnants{
        assert!(i<u.cells.len());owned[m.owner][0]+=1;
    }
}
fn material(u:&Universe)->(u64,u64){
    let b=u.ecology_stats();let (w,q)=u.test_split_canopy.totals();
    (u64::from(b[25])+w,4*u64::from(b[26])+q)
}

fn authored(enabled:bool,case:&str)->(Scenario,usize,usize,usize){
    use Species::*;
    let mut s=Scenario::new(22,16);
    s.u.seed_initial_simulation(73712931u32);s.u.test_shared_bed=true;
    let (x,y)=(8,6);
    for k in 0..22{s.set(k,15,Wall);}
    let dry=case=="dry";
    s.soil(0,8,22,15,if dry{0}else{5},8);
    for k in [x-1,x+1]{s.set_with(k,y+1,Soil,8,if dry{0}else{6});}
    s.set_with(x,y+1,Plant,84,botany::pack(if dry{0}else{3},0));
    s.u.temperatures.fill(18);
    let (head,root)=(s.idx(x,y),s.idx(x,y+1));
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,root);
    // Authored starting tissue, not a measured birth. Real test tracker has
    // two physical connected tissues on the same initial plant owner.
    super::grow(&mut s.u,root,head,Plant,false);
    s.set_with(x,y,Plant,82,botany::pack(if dry{2}else{4},if case=="reserve"{1}else{0}));
    s.u.temperatures[head]=18;s.u.birth[head]=s.u.birth[root];
    if case=="blocked"{let j=s.idx(x-1,y);s.set(x-1,y,Stone);s.u.temperatures[j]=18;}
    let parent=s.u.life_trial.as_ref().unwrap().positions[root].unwrap();
    let interval=if s.u.generous_ecology(){96}else{192};
    let tick=(DAY/2..5*DAY).step_by(8).find(|&t|{
        (x+(t/DAY) as usize)%4==0 && ((t/8) as usize+x*13)%interval==0 &&
        crate::climate::daylight(t)>=70 &&
        matches!(lifecycle::stage(Plant,t,s.u.birth[head]),lifecycle::Stage::Mature)
    }).unwrap();
    s.u.simulation_ticks=tick;
    s.u.test_split_canopy.enabled=enabled;
    botany::transport(&mut s.u);
    assert!(s.u.rooted_plants[root]);
    (s,head,root,parent)
}
const DAY:u32=crate::climate::DAY_TICKS;
fn trigger(s:&mut Scenario,i:usize){
    let (x,y)=(i/s.h,i%s.h);let light=crate::climate::light_at(&s.u,x,y);
    assert!(light>=botany::LIGHT_MIN);
    botany::step_cell(&mut s.u,x,y,light);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
fn seed_ids(s:&Scenario,p:usize)->Vec<usize>{
    s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
         (r.species==Species::Seed&&!r.arrival&&r.parent==Some(p)).then_some(i)).collect()
}
#[test]
#[ignore]
fn r133_real_split_canopy_and_rooted_children(){
    use Species::*;
    let(mut a,ha,_,pa)=authored(false,"ordinary");
    let(mut b,h,r,p)=authored(true,"ordinary");
    let mat=material(&b.u);let tick=b.u.simulation_ticks;
    assert_eq!(material(&a.u),mat);
    let stamp=b.u.birth[h];assert_eq!(stamp,b.u.birth[r]);assert!(stamp>0);
    let mut neg=Vec::new();
    for key in ["blocked","dry","reserve"]{
        let(mut v,h1,_,p1)=authored(false,key);
        let(mut w,h2,_,p2)=authored(true,key);
        let base=material(&v.u);
        trigger(&mut v,h1);trigger(&mut w,h2);
        assert_eq!((material(&w.u),material(&v.u)),(base,base));
        assert_eq!(seed_ids(&v,p1).len(),1);assert_eq!(seed_ids(&w,p2).len(),1);
        assert!(w.u.test_split_canopy.remnants.is_empty());
        assert_eq!(v.u.cells,w.u.cells);assert_eq!(v.u.birth,w.u.birth);
        assert_eq!(v.u.simulation_random_state(),w.u.simulation_random_state());
        neg.push(key);
    }
    trigger(&mut a,ha);trigger(&mut b,h);
    assert_eq!(material(&a.u),mat);assert_eq!(material(&b.u),mat);
    assert_eq!(a.u.cells[ha].species,Seed);assert_eq!(seed_ids(&a,pa).len(),1);
    let k=&b.u.test_split_canopy;
    let actual=k.born[0];let m=k.remnants[&h];
    assert_eq!((actual.0,actual.1,actual.2),(tick,h,p));
    assert_eq!(m.owner,p);assert_eq!(m.stamp,stamp);
    assert_eq!(m.e+2*GRAIN_E,actual.3);assert_eq!(m.w+2,actual.4);
    assert_eq!(b.u.life_trial.as_ref().unwrap().records[p].parts[0],2);
    assert_eq!(seed_ids(&b,p),actual.5);assert_eq!(actual.5.len(),2);
    assert_ne!(actual.5[0],actual.5[1]);
    let occupied_slots=vec![((h/b.h)*2,(h%b.h)*2+1),((h/b.h)*2+1,(h%b.h)*2+1)];
    assert!(occupied_slots.iter().all(|&j|k.occupied_slot(&b.u,j)));
    assert!(!k.grains.keys().any(|j|occupied_slots.contains(j)));
    let summary=json!({"normalStockSeed":seed_ids(&a,pa),"sameParent":p,"stamp":stamp,"trueSeedIds":actual.5,
       "halfSlots":occupied_slots,"openingPhysical":mat,"startE":actual.3,"startW":actual.4,"halfE":m.e,"halfW":m.w,
       "quarterNIntoEachSeed":1,"physicalHalfN":2,"negativeExact":neg});
    let mut at_germ=BTreeMap::new();let mut milestones=Vec::new();
    let cutoff=tick+7*DAY;
    while b.u.simulation_ticks<cutoff {
       b.run(8);
       assert_eq!(material(&b.u),mat);
       b.u.life_trial.as_ref().unwrap().audit(&b.u);
       let v=&b.u.test_split_canopy;
       for z in &v.settled{if actual.5.contains(&z.0){at_germ.entry(z.0).or_insert(*z);}}
       if (b.u.simulation_ticks-tick)%DAY==0 {
          let t=b.u.life_trial.as_ref().unwrap();
          milestones.push(json!({"since":b.u.simulation_ticks-tick,
            "actualChildren":at_germ.len(),"sameLivingOriginal":t.records[p].finish.is_none(),
            "remnant":v.remnants.get(&h).map(|m|[u32::from(m.e),u32::from(m.w),u32::from(m.stamp)]),
            "actualSoilWaterTransferred":v.real_imports,"actualSteamUnits":v.actual_vapor}));
       }
    }
    let at_seven=b.u.test_split_canopy.remnants.get(&h).copied();
    let latest=at_germ.values().map(|z|z.2+7*DAY).max().unwrap_or(cutoff);
    if b.u.simulation_ticks<latest {
        b.run(latest-b.u.simulation_ticks);assert_eq!(material(&b.u),mat);
        b.u.life_trial.as_ref().unwrap().audit(&b.u);
    }
    let t=b.u.life_trial.as_ref().unwrap();let v=&b.u.test_split_canopy;
    let roots:Vec<_>=at_germ.values().map(|z|{
       assert_eq!((t.records[z.1].parent,t.records[z.1].birth),(Some(z.0),z.2));
       assert_eq!(t.records[z.0].finish,Some((z.2,Outcome::Germinated)));
       assert_eq!(z.5-z.6,1);assert_eq!(z.7-z.8,1);
       let rooted=b.u.cells.iter().enumerate().any(|(i,a)|a.species==Plant&&t.positions[i]==Some(z.1)
         &&b.u.rooted_plants[i]&&a.ra>=46);
       let age=b.u.simulation_ticks-z.2;
       json!({"actualSeed":z.0,"child":z.1,"birth":z.2,"site":z.3,"bed":z.4,"paidActualSoil":[1,1],
          "actualAge":age,"rootedEdibleAge7":rooted&&(7*DAY..8*DAY).contains(&age)})
    }).collect();
    let paid_movements:Vec<_>=v.moves.iter().filter(|z|actual.5.contains(&z.0)).collect();
    let proof=json!({"birth":summary,"sameParentDay7":at_seven.is_some_and(|m|m.owner==p&&m.stamp==stamp&&m.e>0),
       "actualOriginalStillAlive":t.records[p].finish.is_none(),"actualPaidChildren":roots,"physicalMoves":paid_movements,
       "days":milestones,"actualSoilWaterViaOriginalBody":v.real_imports,"actualSteam":v.actual_vapor,"ended":v.ended,"notFoodOrFieldAcceptance":true});
    fs::write(env::var("R133_RESULT").unwrap(),serde_json::to_vec(&proof).unwrap()).unwrap();
    assert_eq!(at_germ.len(),2,"two original physically distinct seeds must each actually germinate on stock Soil");
    assert_ne!(at_germ[&actual.5[0]].1,at_germ[&actual.5[1]].1,"independent seedlings cannot share identity");
    assert!(at_seven.is_some_and(|m|m.owner==p&&m.stamp==stamp&&m.e>0),"same attached Half-canopy must remain physical seven days");
    assert!(t.records[p].finish.is_none()&&v.actual_vapor>0&&v.real_imports>0);
    assert!(roots.iter().any(|x|x["rootedEdibleAge7"]==true),"at least one independently rooted vigorous plant follows");
}

