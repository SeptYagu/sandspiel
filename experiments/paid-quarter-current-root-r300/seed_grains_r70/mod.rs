//! Experimental native-only reduced-volume dispersal. Never part of a release build.
use super::{Individual, Species, Outcome, Universe, Cell, botany, lifecycle};
use crate::{soil, EMPTY_CELL};
use rand::Rng;
use std::collections::BTreeMap;
mod micro;

type Pos=(usize,usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Grain { id:usize, owner:usize, born:u32, temp:i16, w:u8, e:u8 }
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Husks { q:u32,w:u32 }
#[derive(Clone,Debug,Default)]
pub(crate) struct Kernel {
    r261_on:bool,r261_groups:Vec<(u32,usize,usize,u8,[usize;4],[u8;4],[u8;4])>,
    r258_watch:bool,r258_private:bool,r258_position:Option<u64>,r258_draws:Vec<[u64;12]>,
    r256_watch:bool,r256_active:bool,r256_ready:BTreeMap<usize,[u64;8]>,r256_paid:Vec<([u64;13],Vec<[usize;3]>)>,r256_bite:Vec<[i64;15]>,
    r252_mode:u8,r252_attempts:u64,r252_zero:u64,r252_first:Option<[u64;9]>,
    r251_active:bool,r251_watch:bool,r251_seen:BTreeMap<usize,[i64;11]>,r251_used:Vec<[i64;14]>,
    r243_watch:bool,r243_threshold:u8,r243_paid:Vec<(u32,usize,usize,u8,[usize;4],[u8;4])>,r243_settled:Vec<(usize,usize,u32,u8,u8,u8,u8,u8,u8)>,
    pub(crate) enabled:bool,
    rooted_quarter:bool,
    lateral_quarter:bool,
    lateral_adults:Vec<[u32;12]>,
    lateral_shadow:bool,
    lateral_opportunity:BTreeMap<usize,[u32;9]>,
    micro:BTreeMap<Pos,micro::Micro>,
    micro_roots:Vec<[u32;8]>,
    micro_energy:Vec<[u32;7]>,
    micro_adults:Vec<[u32;9]>,
    micro_shared:Vec<[u32;4]>,
    pub(crate) compact_terminal:bool,
    pub(crate) honor_existing_grain_above:bool,
    existing_live_above:Vec<(u32,usize,usize,u32,usize)>,
    pub(crate) one_sprout_per_crowded_bed:bool,
    genuine_crowded_paid:Vec<(u32,usize,usize,usize,usize)>,
    compact_blocks:Vec<(u32,usize)>,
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
        let q=(self.grains.len()+self.micro.len()) as u64+self.husks.values().map(|h|u64::from(h.q)).sum::<u64>();
        let w=self.grains.values().map(|g|u64::from(g.w)).sum::<u64>()+
            self.micro.values().map(|m|u64::from(m.water)).sum::<u64>()+
            self.husks.values().map(|h|u64::from(h.w)).sum::<u64>();
        (w,q)
    }
    fn trace_move(&mut self,id:usize,a:Pos,b:Pos) {
        self.moves_count+=1;
        if self.moves.len()<16384 {self.moves.push((id,a,b));}
    }
    fn phase(&mut self,u:&mut Universe) {
        self.grow_micro(u);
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
            if Self::air(u,down)&&!self.occupied(&down) {
                self.grains.remove(&old).unwrap();
                assert!(self.grains.insert(down,g).is_none());
                self.trace_move(g.id,old,down);continue;
            }
            if old.1%2==1 {
                let anchored=if self.rooted_quarter {self.begin_micro(u,old,g)} else {self.settle(u,old,g)};
                if anchored {continue;}
            }
            // Detour only downward around real occupancy, never across a solid
            // coarse cell: 4 bodies can share a coarse air cell, not a subslot.
            let diag=[old.0.checked_sub(1),old.0.checked_add(1)];
            let order=if (g.id+(u.simulation_ticks/8) as usize)%2==0 {[0,1]}else{[1,0]};
            let next=order.iter().filter_map(|&j|diag[j]).map(|x|(x,old.1+1))
                 .find(|&p|Self::air(u,p)&&Self::air(u,(p.0,old.1))&&!self.occupied(&p));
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
                    if Self::air(u,q)&&!self.occupied(&q) {
                        self.grains.remove(&old).unwrap();
                        assert!(self.grains.insert(q,g).is_none());
                        self.trace_move(g.id,old,q);
                    }
                }
            }
            if self.r256_watch {self.r256_after_transport(u,old,g);}
        }
        self.slide_husks(u);
        self.return_to_actual_soil(u);
    }
    // Actual target is a distinct ordinary Plant checkpoint. We never
    // insert a stock Seed as an interim carrier, nor reserve an occupied cell.
    fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool { self.settle_admitted(u,p,g,None) }
    fn settle_admitted(&mut self,u:&mut Universe,p:Pos,g:Grain,candidate_pre:Option<u64>)->bool {
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        if u.cells[i].species!=Species::Empty||y+1>=h {return false;}
        let present=self.density(u,i);
        if present==0||(present!=1&&!self.one_sprout_per_crowded_bed) {return false;}
        let j=i+1;let bed=u.cells[j];
        let tt=u.temperatures[i];
        if bed.species!=Species::Soil||bed.ra==0||u.temperatures[j]<=0||
            !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&tt)||
            crate::sprout::cover_blocker(u,i,y)!=0 {return false;}
        let dw=u8::from(bed.rb>0);
        if dw==0 {
            if g.w!=1 || present!=1 || y==0 || !matches!(u.cells[i-1].species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud){return false;}
            if self.r251_watch{self.r251_seen.entry(g.id).or_insert([u.simulation_ticks as i64,g.id as i64,g.owner as i64,i as i64,j as i64,
                g.w as i64,bed.ra as i64,bed.rb as i64,tt as i64,u.temperatures[j] as i64,u.cells[i-1].species as i64]);}
            if !self.r251_active{return false;}
        }
        let chance:i32=if u.generous_ecology(){2}else{4};
        if dw==0 && self.r252_mode!=0 {
            let before=u.rng.position;
            let roll=if self.r252_mode==3 {
                let key=before^(g.id as u64).rotate_left(17)^(i as u64).rotate_left(37)^u64::from(u.simulation_ticks).rotate_left(53);
                crate::SimulationRandom::new(key).gen_range(0..chance)
            } else {u.rng.gen_range(0..chance)};
            let after=u.rng.position;self.r252_attempts+=1;
            if roll==0{self.r252_zero+=1;}
            if self.r252_first.is_none(){self.r252_first=Some([u.simulation_ticks as u64,g.id as u64,g.owner as u64,i as u64,
              self.r252_mode as u64,chance as u64,roll as u64,before,after]);}
            if self.r252_mode==2 || roll!=0{return false;}
        } else if candidate_pre.is_none() {
            if u.rng.gen_range(0..chance)!=0{return false;}
        } else {
            assert!(self.r258_watch&&self.r258_private&&self.one_sprout_per_crowded_bed&&present>1&&bed.rb>0);
            assert_eq!(candidate_pre,Some(u.rng.position));
        }
        // So no second whole mineral allocation: the fully paid stock land
        // unit becomes the seedling structure, and the grain's own quarter
        // is an independent material husk, not silently destroyed/added.
        u.cells[j].ra-=1;u.cells[j].rb-=dw;
        self.grains.remove(&p).unwrap();
        self.record_dead(u,g,p,Outcome::Germinated,0);
        let trial=u.life_trial.as_mut().unwrap();
        let child=trial.records.len();
        trial.register(i,Species::Plant,u.simulation_ticks,Some(g.id));
        lifecycle::born(u,i);u.marks.write(i);
        u.cells[i]=Cell{species:Species::Plant,ra:g.e,rb:botany::pack(g.w+dw,0),clock:u.generation.wrapping_add(1)};
        u.grass_observation.record(u.simulation_ticks,false);
        if self.r243_watch{self.r243_settled.push((g.id,child,u.simulation_ticks,g.w,botany::water(u.cells[i].rb),bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb));}
        self.settled.push((g.id,child,u.simulation_ticks,i,j,bed.ra,u.cells[j].ra,bed.rb,u.cells[j].rb));
        if dw==0{self.r251_used.push([u.simulation_ticks as i64,g.id as i64,child as i64,g.owner as i64,i as i64,j as i64,
          g.w as i64,botany::water(u.cells[i].rb) as i64,bed.ra as i64,u.cells[j].ra as i64,bed.rb as i64,u.cells[j].rb as i64,
          u.cells[i].ra as i64,u.cells[i-1].species as i64]);}
        // Only the one elected grain became an organism. Other live
        // grains retain their actual existing smaller positions and are
        // still subject to original movement, consumption and aging.
        if present>1 {self.genuine_crowded_paid.push((u.simulation_ticks,i,g.id,child,present));}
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
        if self.r256_watch{if let Some(&before)=self.grains.get(&p){let row=self.r256_posture(u,p,before);self.r256_bite.push(row);}}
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
    // The conventional mature terminal rule already requires at least E12 for one real seed.
    // One-water heads may use their entire authentic energy, never four unfunded E19 grains.
    let one_share=u.test_grains.r261_on&&w==1&&e>=4*12;
    if !u.test_grains.enabled||u.life_trial.is_none()||(!one_share&&(w<r243_floor(&u.test_grains)||e<4*GRAIN_E))||n!=0||
        u.test_grains.grains.len()+u.test_grains.micro.len()+GRAINS>MAX_BODIES {return false;}
    let h=u.height as usize;let (x,y)=(i/h,i%h);
    let p=[(x*2,y*2),(x*2+1,y*2),(x*2,y*2+1),(x*2+1,y*2+1)];
    let k=&mut u.test_grains;
    if p.iter().any(|j|k.occupied(j)) {return false;}
    let tick=u.simulation_ticks;let temp=u.temperatures[i];
    let t=u.life_trial.as_mut().unwrap();
    let parent=t.positions[i].unwrap();
    if y+1>=h||t.positions[i+1]!=Some(parent)||u.cells[i+1].species!=Species::Plant {return false;}
    // Check before any physical or ledger write; roots may still die later.
    t.remove(i,u.cells[i],temp,tick,Outcome::SeedSet);
    let mut ids=[0;GRAINS];
    let funded_w=r243_water(w,(tick/8) as usize+i);
    let share:[u8;4]=std::array::from_fn(|j|if one_share{e/4 + u8::from((j+4-((tick/8) as usize+i)%4)%4<usize::from(e%4))}else{GRAIN_E});
    assert!(t.records[parent].finish.is_none());
    for (j,q) in p.iter().copied().enumerate() {
        let id=t.records.len();
        let mut r=Individual::new(Species::Seed,Some(parent),tick);r.parts=[1,0,0];
        t.records.push(r);ids[j]=id;
        assert!(k.grains.insert(q,Grain{id,owner:parent,born:tick,temp,w:funded_w[j],e:share[j]}).is_none());
        u.grass_seed_birth_observation.record(tick,false);
    }
    if w>4 {k.husks.entry(p[0]).or_default().w+=u32::from(w-4);}
    if k.r243_watch&&w<4{k.r243_paid.push((tick,i,parent,w,ids,funded_w));}
    if one_share{k.r261_groups.push((tick,i,parent,e,ids,funded_w,share));}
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
    if u.test_grains.rooted_quarter&&u.test_grains.micro.keys().any(|&p|Kernel::grid(u,p)==i) {return true;}
    let h=u.height as usize;let (x,y)=((i/h)*2,(i%h)*2);
    let tick=u.simulation_ticks;
    let packed=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)]
        .iter().all(|p|u.test_grains.grains.get(p).is_some_and(|g|g.born==tick));
    if packed {u.test_grains.compact_blocks.push((tick,i));}
    if packed {return true;}
    if !u.test_grains.honor_existing_grain_above {return false;}
    // Reproductive space only. An actual older independently edible grain
    // makes the overhead physically occupied for this terminal decision.
    // It does not gain coarse collision, cling, or reserve space after leaving.
    let grain=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)]
        .iter().filter_map(|p|u.test_grains.grains.get(p))
        .find(|g|g.born<tick).copied();
    if let Some(g)=grain {
        let count=u.test_grains.density(u,i);
        u.test_grains.existing_live_above.push((tick,i,g.id,g.born,count));
        return true;
    }
    false
}
pub(crate) fn blocks_whole(u:&Universe,i:usize)->bool {
    u.test_grains.enabled&&u.test_grains.physical_count(u,i)>0
}
pub(crate) fn step(u:&mut Universe) {
    if !u.test_grains.enabled||u.test_grains.grains.is_empty()&&u.test_grains.micro.is_empty()&&u.test_grains.husks.is_empty() {return;}
    let mut k=std::mem::take(&mut u.test_grains);k.phase(u);u.test_grains=k;
}
pub(crate) fn audit(u:&Universe,v:&mut [[usize;3]]) {
    for (&p,m) in &u.test_grains.micro {
        assert!(Kernel::within(u,p));
        assert!(!u.test_grains.grains.contains_key(&p));
        v[m.id][0]+=1;
    }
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
      "physicalInMotion":k.grains.len(),"moves":k.moves_count,"germination":k.settled.len()+k.micro_roots.len(),
      "microActive":k.micro.len(),"microEstablished":k.micro_roots.len(),"microPromoted":k.micro_adults.len(),
      "lateralPromoted":k.lateral_adults.len(),
      "actualEaten":k.eaten.len(),"returnedQ":k.returned.iter().map(|v|u64::from(v.1)).sum::<u64>(),
      "quarterInLayer":q})
}
pub(crate) fn enable_quarter_field(u:&mut Universe,lateral:bool) {
    assert!(u.test_grains.enabled && u.test_grains.compact_terminal && u.test_grains.honor_existing_grain_above);
    u.test_grains.rooted_quarter=true;
    u.test_grains.lateral_shadow=true;
    u.test_grains.lateral_quarter=lateral;
}
pub(crate) fn quarter_field_events(u:&Universe)->serde_json::Value {
    let k=&u.test_grains;
    serde_json::json!({"roots":k.micro_roots,"grownFull":k.micro_adults,"genuineCoexistence":k.micro_shared,
        "stockWholePayments":k.settled,"solarWater":k.micro_energy,
        "actualLateral":k.lateral_adults,"firstOpportunity":k.lateral_opportunity.values().copied().collect::<Vec<_>>()})
}
pub(crate) fn fixed_packing_count(u:&Universe)->usize { u.test_grains.compact_blocks.len() }

pub(crate) fn r239_live_digest(u:&Universe)->String {
 use sha2::{Digest,Sha256};
 let k=&u.test_grains;
 format!("{:x}",Sha256::digest(format!("{:?}",(&k.grains,&k.micro,&k.husks)).as_bytes()))
}

fn r243_floor(k:&Kernel)->u8{if k.r243_watch{k.r243_threshold}else{4}}
fn r243_water(w:u8,turn:usize)->[u8;4]{std::array::from_fn(|j|u8::from((j+4-turn%4)%4<usize::from(w.min(4))))}
pub(crate) fn r243_mode(u:&mut Universe,m:&str){u.test_grains.r243_threshold=match m{"crown"=>4,"three"=>3,"two"=>2,_=>panic!("unknown")};u.test_grains.r243_watch=true;}
pub(crate) fn r243_paid(u:&Universe)->&[(u32,usize,usize,u8,[usize;4],[u8;4])]{&u.test_grains.r243_paid}
pub(crate) fn r243_settled(u:&Universe)->&[(usize,usize,u32,u8,u8,u8,u8,u8,u8)]{&u.test_grains.r243_settled}

pub(crate) fn r251_begin(u:&mut Universe,m:&str){assert!(matches!(m,"two"|"own"));u.test_grains.r251_active=m=="own";u.test_grains.r251_watch=true;}
pub(crate) fn r251_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"firstReady":k.r251_seen.values().collect::<Vec<_>>(),"paid":k.r251_used})}

pub(crate) fn r252_begin(u:&mut Universe,m:&str){u.test_grains.r252_mode=match m{"two"=>0,"own"=>1,"shadow"=>2,"local"=>3,_=>panic!("unknown R252 mode")};}
pub(crate) fn r252_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"attempts":k.r252_attempts,"acceptedDraws":k.r252_zero,"first":k.r252_first})}

impl Kernel {
    // Called only at the end of normal movement for this particular actual old slot.
    // No observer ever moves a sibling or issues an uncommitted main-stream random draw.
    fn r256_after_transport(&mut self,u:&mut Universe,p:Pos,g:Grain) {
        if !self.r256_watch || p.1%2==0 || self.grains.get(&p)!=Some(&g) {return;}
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        if u.cells[i].species!=Species::Empty || y+1>=h {return;}
        let present=self.density(u,i);if present<2 {return;}
        let j=i+1;let bed=u.cells[j];
        if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||
           !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||
           crate::sprout::cover_blocker(u,i,y)!=0 {return;}
        // The original routine tries downward, diagonal and outward movement before this hook.
        // Independently require there is no remaining legal native move, including the same-level entrance to a diagonal.
        let below=(p.0,p.1+1);
        if Self::air(u,below)&&!self.occupied(&below){return;}
        let sides=[p.0.checked_sub(1),p.0.checked_add(1)];
        if sides.iter().flatten().any(|&x|{let v=(x,p.1+1);Self::air(u,v)&&Self::air(u,(x,p.1))&&!self.occupied(&v)}){return;}
        let side=sides[p.0%2];if let Some(x)=side {let v=(x,p.1);if Self::air(u,v)&&!self.occupied(&v){return;}}
        let t=u.simulation_ticks;let pre=u.rng.position;self.r256_ready.entry(g.id).or_insert([t as u64,g.id as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.rb as u64,bed.ra as u64]);
        if !self.r256_active{return;}
        let chance:i32=if u.generous_ecology(){2}else{4};
        let seed_stream=if self.r258_private{self.r258_position.unwrap_or(pre)}else{pre};
        let mut look=if self.r258_private{crate::SimulationRandom::new(seed_stream)}else{u.rng.clone()};
        let roll:i32=look.gen_range(0..chance);let next=look.position;assert_ne!(seed_stream,next);
        if self.r258_private{self.r258_position=Some(next);}
        if self.r258_watch {self.r258_draws.push([t as u64,g.id as u64,g.owner as u64,i as u64,j as u64,present as u64,pre,seed_stream,next,chance as u64,roll as u64,u.rng.position]);}
        if roll!=0{return;}
        let x=(i/h)*2;let y=(i%h)*2;let siblings:Vec<_>=[(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().filter(|&&pt|pt!=p)
            .filter_map(|pt|self.grains.get(pt).map(|k|(*pt,*k))).collect();
        assert_eq!(siblings.len()+1,present);
        let was=self.one_sprout_per_crowded_bed;self.one_sprout_per_crowded_bed=true;
        let paid=if self.r258_private{self.settle_admitted(u,p,g,Some(pre))}else{self.settle(u,p,g)};self.one_sprout_per_crowded_bed=was;
        assert!(paid);assert_eq!(u.rng.position,if self.r258_private{pre}else{look.position});
        if self.r258_watch{self.r258_draws.last_mut().unwrap()[11]=u.rng.position;}
        assert!(siblings.iter().all(|(pt,k)|self.grains.get(pt)==Some(k)));let pay=self.settled.last().unwrap();
        assert_eq!((pay.0,pay.2,pay.3,pay.4),(g.id,t,i,j));let ids=siblings.iter().map(|(pt,k)|[pt.0,pt.1,k.id]).collect();
        self.r256_paid.push(([t as u64,g.id as u64,pay.1 as u64,g.owner as u64,i as u64,j as u64,present as u64,bed.ra as u64,u.cells[j].ra as u64,bed.rb as u64,u.cells[j].rb as u64,pre,u.rng.position],ids));
    }

    fn r256_posture(&self,u:&Universe,p:Pos,g:Grain)->[i64;15] {
        let i=Self::grid(u,p);let h=u.height as usize;let y=i%h;
        let (s,a,b,t)=if y+1<h{let v=u.cells[i+1];(v.species as i64,v.ra as i64,v.rb as i64,u.temperatures[i+1] as i64)}else{(-1,-1,-1,-99)};
        let c=if y+1<h && u.cells[i].species==Species::Empty {crate::sprout::cover_blocker(u,i,y) as i64}else{-1};
        [u.simulation_ticks as i64,g.id as i64,g.owner as i64,g.born as i64,p.0 as i64,p.1 as i64,u.cells[i].species as i64,
           s,a,b,t,self.density(u,i) as i64,g.w as i64,u.temperatures[i] as i64,c]
    }
}
pub(crate) fn r256_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r256_watch=true;k.r256_active=match m{"normal"=>false,"stuck"=>true,_=>panic!("unknown policy")};}
pub(crate) fn r256_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"speciesCodes":{"Empty":Species::Empty as u8,"Soil":Species::Soil as u8,"Organic":Species::Organic as u8,"Plant":Species::Plant as u8,"Water":Species::Water as u8,"Wall":Species::Wall as u8},"firstReady":k.r256_ready.values().collect::<Vec<_>>(),"paid":k.r256_paid,"eaten":k.r256_bite,"endBank":k.grains.iter().map(|(&p,&g)|k.r256_posture(u,p,g)).collect::<Vec<_>>()})}

pub(crate) fn r258_begin(u:&mut Universe,m:&str){let k=&mut u.test_grains;k.r258_watch=true;k.r258_private=match m{"global"=>false,"local"=>true,_=>panic!("unknown R258 mode")};}
pub(crate) fn r258_facts(u:&Universe)->serde_json::Value{let k=&u.test_grains;serde_json::json!({"attempts":k.r258_draws,"lastPrivate":k.r258_position})}

pub(crate) fn r261_begin(u:&mut Universe,m:&str){u.test_grains.r261_on=match m{"standard"=>false,"share"=>true,_=>panic!("unknown R261 mode")};}
pub(crate) fn r261_facts(u:&Universe)->serde_json::Value{serde_json::json!({"groups":u.test_grains.r261_groups})}
