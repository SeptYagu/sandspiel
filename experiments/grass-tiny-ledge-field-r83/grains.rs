//! Experimental native-only reduced-volume dispersal. Never part of a release build.
use super::{Individual, Species, Outcome, Universe, Cell, botany, lifecycle};
use crate::{soil, EMPTY_CELL};
use rand::Rng;
use std::collections::BTreeMap;

type Pos=(usize,usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Grain { id:usize, owner:usize, born:u32, temp:i16, w:u8, e:u8 }
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Husks { q:u32,w:u32 }
#[derive(Clone,Debug,Default)]
pub(crate) struct Kernel {
    pub(crate) enabled:bool,
    pub(crate) compact_terminal:bool,
    pub(crate) tiny_ledge:bool,
    ledge_moves:Vec<(u32,usize,Pos,Pos,Pos)>,
    compact_blocks:Vec<(u32,usize)>,
    // Observer flags are not consulted when deciding which physics step to take.
    expected_drop:BTreeMap<usize,(u32,Pos)>,
    first_route_drop:BTreeMap<usize,(u32,Pos,Pos)>,
    grains:BTreeMap<Pos,Grain>,
    husks:BTreeMap<Pos,Husks>,
    pub(crate) born:Vec<(u32,usize,usize,usize,[usize;4])>,
    moves:Vec<(usize,Pos,Pos)>,
    moves_count:u64,
    settled:Vec<(usize,usize,u32,usize,usize,u8,u8,u8,u8)>,
    returned:Vec<(usize,u32,u32)>,
    eaten:Vec<usize>,
}
const GRAIN_E:u8=19;
const GRAINS:usize=4;
const MAX_BODIES:usize=4096;

impl Kernel {
    fn grid(u:&Universe,p:Pos)->usize {(p.0/2)*(u.height as usize)+p.1/2}
    fn within(u:&Universe,p:Pos)->bool {p.0<2*u.width as usize&&p.1<2*u.height as usize}
    fn air(u:&Universe,p:Pos)->bool {
        Self::within(u,p)&&matches!(u.cells[Self::grid(u,p)].species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud)
    }
    fn record_dead(&mut self,u:&mut Universe,g:Grain,p:Pos,when:Outcome,water:u32) {
        self.expected_drop.remove(&g.id);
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
        let q=self.grains.len() as u64+self.husks.values().map(|h|u64::from(h.q)).sum::<u64>();
        let w=self.grains.values().map(|g|u64::from(g.w)).sum::<u64>()+
            self.husks.values().map(|h|u64::from(h.w)).sum::<u64>();
        (w,q)
    }
    fn trace_move(&mut self,id:usize,a:Pos,b:Pos) {
        self.moves_count+=1;
        if self.moves.len()<16384 {self.moves.push((id,a,b));}
    }
    fn observe_actual_drop(&mut self,tick:u32,id:usize,from:Pos,to:Pos){
        if let Some((planned,aperture))=self.expected_drop.remove(&id) {
            if to==aperture&&tick.saturating_sub(planned)<=24 {
                self.first_route_drop.entry(id).or_insert((tick,from,to));
            }
        }
    }
    // Old directly legal downward and diagonal moves have already run. A
    // smaller body can roll sideways on living grass one actual subslot
    // only, along an unobstructed ledge towards a real neighbouring drop.
    // No progress through solid/coarse occupied slots or other grains.
    fn reachable_ledge(&self,u:&Universe,at:Pos,order:[usize;2])->Option<(Pos,Pos)>{
        if !self.tiny_ledge||at.1%2!=1||!Self::air(u,at){return None;}
        let i=Self::grid(u,at);let h=u.height as usize;
        if i%h+1>=h||u.cells[i+1].species!=Species::Plant {return None;}
        let mut best:Option<(usize,Pos,Pos)>=None;
        for face in order {
            let mut first=None;
            for step in 1usize..=3 {
                let x=if face==0 {at.0.checked_sub(step)}else{at.0.checked_add(step)};
                let Some(x)=x else{break;};
                let q=(x,at.1);
                if !Self::air(u,q)||self.grains.contains_key(&q){break;}
                let immediate=*first.get_or_insert(q);
                let below=(x,at.1+1);
                if Self::air(u,below)&&!self.grains.contains_key(&below){
                    // An immediate drop should be handled only by the legacy diagonal.
                    if step>=2&&best.map_or(true,|(b,_,_)|step<b){best=Some((step,immediate,below));}
                    break;
                }
            }
        }
        best.map(|(_,immediate,below)|(immediate,below))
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
            if Self::air(u,down)&&!self.grains.contains_key(&down) {
                self.grains.remove(&old).unwrap();
                assert!(self.grains.insert(down,g).is_none());
                self.trace_move(g.id,old,down);
                self.observe_actual_drop(u.simulation_ticks,g.id,old,down);continue;
            }
            if old.1%2==1&&self.settle(u,old,g) {continue;}
            // Detour only downward around real occupancy, never across a solid
            // coarse cell: 4 bodies can share a coarse air cell, not a subslot.
            let diag=[old.0.checked_sub(1),old.0.checked_add(1)];
            let order=if (g.id+(u.simulation_ticks/8) as usize)%2==0 {[0,1]}else{[1,0]};
            let next=order.iter().filter_map(|&j|diag[j]).map(|x|(x,old.1+1))
                 .find(|&p|Self::air(u,p)&&Self::air(u,(p.0,old.1))&&!self.grains.contains_key(&p));
            if let Some(p)=next {
                self.grains.remove(&old).unwrap();
                assert!(self.grains.insert(p,g).is_none());
                self.trace_move(g.id,old,p);
                self.observe_actual_drop(u.simulation_ticks,g.id,old,p);continue;
            }
            if let Some((step,drop))=self.reachable_ledge(u,old,order){
                let same=self.grains.remove(&old).unwrap();
                assert_eq!(g,same);
                assert!(self.grains.insert(step,same).is_none());
                self.trace_move(g.id,old,step);
                self.ledge_moves.push((u.simulation_ticks,g.id,old,step,drop));
                self.expected_drop.insert(g.id,(u.simulation_ticks,drop));
                continue;
            }
            // A full shoot needs the whole coarse tile. At a real soil ledge
            // two small bodies can roll apart instead of overwriting a sibling.
            if old.1%2==1&&y+1<h&&u.cells[i+1].species==Species::Soil&&
                u.temperatures[i+1]>0&&self.density(u,i)>1 {
                let outside=if old.0%2==0 {old.0.checked_sub(1)}else{old.0.checked_add(1)};
                if let Some(x)=outside {
                    let q=(x,old.1);
                    if Self::air(u,q)&&!self.grains.contains_key(&q) {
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
        if u.cells[i].species!=Species::Empty||y+1>=h||self.density(u,i)!=1 {return false;}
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
    // Optional mechanism test only: callers must present an actual adjacent
    // mite and exact chosen intact native grain. No duplicate/full Seed meal.
    fn bite(&mut self,u:&mut Universe,mite:usize,p:Pos)->bool {
        let i=Self::grid(u,p);let h=u.height as usize;
        if u.cells[mite].species!=Species::Mite||((i/h).abs_diff(mite/h)+(i%h).abs_diff(mite%h))!=1 {
            return false;
        }
        let Some(g)=self.grains.remove(&p) else {return false;};
        let a=&mut u.cells[mite];
        let dw=g.w.min(botany::MAX_WATER-botany::water(a.rb));
        a.rb=botany::pack(botany::water(a.rb)+dw,botany::nutrient(a.rb));
        a.ra=a.ra.saturating_add(7).min(100);
        self.record_dead(u,g,p,Outcome::Eaten,u32::from(g.w-dw));
        self.eaten.push(g.id);true
    }
}

pub(crate) fn offer(u:&mut Universe,i:usize,w:u8,n:u8,e:u8)->bool {
    if !u.test_grains.enabled||u.life_trial.is_none()||w<4||n!=0||e<4*GRAIN_E||
        u.test_grains.grains.len()+GRAINS>MAX_BODIES {return false;}
    let h=u.height as usize;let (x,y)=(i/h,i%h);
    let p=[(x*2,y*2),(x*2+1,y*2),(x*2,y*2+1),(x*2+1,y*2+1)];
    let k=&mut u.test_grains;
    if p.iter().any(|j|k.grains.contains_key(j)) {return false;}
    let tick=u.simulation_ticks;let temp=u.temperatures[i];
    let t=u.life_trial.as_mut().unwrap();
    let parent=t.positions[i].unwrap();
    if y+1>=h||t.positions[i+1]!=Some(parent)||u.cells[i+1].species!=Species::Plant {return false;}
    // Check before any physical or ledger write; roots may still die later.
    t.remove(i,u.cells[i],temp,tick,Outcome::SeedSet);
    let mut ids=[0;GRAINS];
    assert!(t.records[parent].finish.is_none());
    for (j,q) in p.iter().copied().enumerate() {
        let id=t.records.len();
        let mut r=Individual::new(Species::Seed,Some(parent),tick);r.parts=[1,0,0];
        t.records.push(r);ids[j]=id;
        assert!(k.grains.insert(q,Grain{id,owner:parent,born:tick,temp,w:1,e:GRAIN_E}).is_none());
        u.grass_seed_birth_observation.record(tick,false);
    }
    if w>4 {k.husks.entry(p[0]).or_default().w+=u32::from(w-4);}
    k.born.push((tick,i,parent,e as usize,ids));
    lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);
    true
}
// Every grain in this subcell layer is stationary throughout its original
// ecology pass. All four occupied actual subslots from this same pass have
// the physical area of the just-converted coarse seed head. Do not reserve
// space for any older compact group or a solitary/dispersed grain.
pub(crate) fn blocks_terminal_from_fresh_compact(u:&mut Universe,i:usize)->bool {
    if !u.test_grains.enabled||!u.test_grains.compact_terminal {return false;}
    let h=u.height as usize;let (x,y)=((i/h)*2,(i%h)*2);
    let tick=u.simulation_ticks;
    let packed=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)]
        .iter().all(|p|u.test_grains.grains.get(p).is_some_and(|g|g.born==tick));
    if packed {u.test_grains.compact_blocks.push((tick,i));}
    packed
}
pub(crate) fn blocks_whole(u:&Universe,i:usize)->bool {
    u.test_grains.enabled&&u.test_grains.density(u,i)>0
}
pub(crate) fn step(u:&mut Universe) {
    if !u.test_grains.enabled||u.test_grains.grains.is_empty()&&u.test_grains.husks.is_empty() {return;}
    let mut k=std::mem::take(&mut u.test_grains);k.phase(u);u.test_grains=k;
}
pub(crate) fn audit(u:&Universe,v:&mut [[usize;3]]) {
    for (&p,g) in &u.test_grains.grains {
        assert!(Kernel::within(u,p));
        v[g.id][0]+=1;
    }
}
#[cfg(test)]
mod guards;

pub(crate) fn autonomous_bite(u:&mut Universe,mite:usize,coarse:usize)->bool {
    if !u.test_grains.enabled||u.test_grains.grains.is_empty()||u.cells[mite].species!=Species::Mite {return false;}
    let h=u.height as usize;let (x,y)=((coarse/h)*2,(coarse%h)*2);
    let p=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().copied()
        .find(|p|u.test_grains.grains.contains_key(p));
    let Some(p)=p else{return false;};
    let mut k=std::mem::take(&mut u.test_grains);
    let in_fact=k.bite(u,mite,p);
    u.test_grains=k;in_fact
}
pub(crate) fn is_small_id(u:&Universe,id:usize)->bool {
    u.test_grains.born.iter().any(|b|b.4.contains(&id))
}
pub(crate) fn stock_plus_small(u:&Universe)->(u64,u64) {
    let stats=u.ecology_stats();let(a,b)=u.test_grains.totals();
    (u64::from(stats[25])+a,4*u64::from(stats[26])+b)
}
pub(crate) fn world_receipt(u:&Universe)->serde_json::Value {
    let k=&u.test_grains;
    let (_,q)=k.totals();
    serde_json::json!({"batch":k.born.len(),"realBirths":k.born.len()*4,
      "physicalInMotion":k.grains.len(),"moves":k.moves_count,"germination":k.settled.len(),
      "actualEaten":k.eaten.len(),"returnedQ":k.returned.iter().map(|v|u64::from(v.1)).sum::<u64>(),
      "quarterInLayer":q})
}


// R83 only joins already executed physical events. A predicted aperture
// is invalidated by the next vertical/diagonal move unless exactly used.
pub(crate) fn completed_route(u:&Universe,id:usize)->bool {
    u.test_grains.first_route_drop.contains_key(&id)
}
pub(crate) fn field_ledger(u:&Universe)->serde_json::Value {
    let k=&u.test_grains;
    let drops:Vec<_>=k.first_route_drop.iter().map(|(&id,&(tick,from,to))|(id,tick,from,to)).collect();
    let germs:Vec<_>=k.settled.iter().filter(|r|k.first_route_drop.contains_key(&r.0)).copied().collect();
    serde_json::json!({"lateral":k.ledge_moves,"firstActualDrop":drops,"paidGermsAfterRoute":germs})
}
pub(crate) fn fixed_packing_count(u:&Universe)->usize {
    u.test_grains.compact_blocks.len()
}
