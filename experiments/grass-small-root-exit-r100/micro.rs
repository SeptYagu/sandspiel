//! Exact native feasibility only. A rooted tiny shoot stays in its own
//! original real quarter slot; no new source grain or adult square yet.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Micro {
    pub(super) id: usize,
    pub(super) seed: usize,
    pub(super) born: u32,
    pub(super) water: u8,
    pub(super) energy: u8,
    pub(super) defer:bool,
    temperature: i16,
}

impl Kernel {
    pub(super) fn occupied(&self,p:&Pos)->bool {
        self.grains.contains_key(p)||self.micro.contains_key(p)
    }

    fn direct_soil(u:&Universe,i:usize)->Option<usize> {
        let h=u.height as usize;
        if i%h+1>=h {return None;}
        let b=i+1;
        (u.cells[b].species==Species::Soil && u.temperatures[b]>0).then_some(b)
    }

    fn unsafe_at(u:&Universe,i:usize)->bool {
        let h=u.height as usize;
        let x=i/h; let y=i%h;
        let t=u.temperatures[i];
        !(-12..=55).contains(&t) ||
            [if y+1<h {Some(i+1)} else {None},if y>0 {Some(i-1)} else {None},
             i.checked_sub(h),if x+1<u.width as usize {Some(i+h)}else{None}].
                iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Fire|Species::Lava))
    }

    pub(super) fn begin_micro(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool {
        if !self.rooted_quarter {return false;}
        let i=Self::grid(u,p);let h=u.height as usize;
        let Some(j)=Self::direct_soil(u,i) else{return false;};
        if u.cells[i].species!=Species::Empty||u.cells[j].rb==0||
            !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])||
            Self::unsafe_at(u,i)||crate::sprout::cover_blocker(u,i,i%h)!=0||
            g.w>=botany::MAX_WATER {
            return false;
        }
        // Same ordinary emergence random chance in stock policy; rooted
        // quarters can coexist without an artificial whole-tile draw.
        let chance=if u.generous_ecology(){2}else{4};
        if u.rng.gen_range(0..chance)!=0{return false;}
        let water_before=u.cells[j].rb;
        // A seed already carrying its own W need not make a second
        // claim just to establish contact. Dry ground still blocks.
        let deferred=self.debit_on_use && g.w>0;
        let payment=u8::from(!deferred);
        u.cells[j].rb-=payment;
        assert_eq!(self.grains.remove(&p),Some(g));
        let tick=u.simulation_ticks;
        let t=u.life_trial.as_mut().expect("real lineage needed");
        let old=&mut t.records[g.id];
        assert_eq!(old.parts,[1,0,0]);assert_eq!(old.parent,Some(g.owner));assert!(old.finish.is_none());
        old.finish=Some((tick,Outcome::Germinated));
        old.parts=[0;3];
        old.endpoint=Some((i,Cell{species:Species::Seed,ra:g.e,rb:botany::pack(g.w,0),clock:u.generation},g.temp));
        let id=t.records.len();
        let mut new=Individual::new(Species::Plant,Some(g.id),tick);
        new.parts=[1,0,0];
        t.records.push(new);
        assert!(self.micro.insert(p,Micro{id,seed:g.id,born:tick,water:g.w+payment,energy:g.e,
            defer:deferred,temperature:u.temperatures[i]}).is_none());
        if deferred {
            self.actual_usec_roots.push([id as u32,g.id as u32,tick,i as u32,j as u32,
                g.w as u32,water_before as u32,u.cells[j].rb as u32]);
        }
        self.micro_roots.push([g.id as u32,id as u32,tick,i as u32,j as u32,
            water_before as u32,u.cells[j].rb as u32,u.cells[j].ra as u32]);
        // Real germination event at the actual anchored organism's birth,
        // not at promotion, and never a count of a new seed.
        u.grass_observation.record(tick,false);
        true
    }

    fn lose_micro(&mut self,u:&mut Universe,p:Pos,m:Micro,why:Outcome) {
        let i=Self::grid(u,p);
        if self.exit_watch {
            let h=u.height as usize;
            let src=(i%h+1<h).then(||i+1);
            let (ground,heat,sw,n)=src.map_or((-1,-32768,0,0),|j|
                (u.cells[j].species as i32,i32::from(u.temperatures[j]),i32::from(u.cells[j].rb),i32::from(u.cells[j].ra)));
            let body=u.cells[i];
            let kind=match why {Outcome::Exhausted=>0,Outcome::Detached=>1,Outcome::Hazard=>2,Outcome::Expired=>3,
                _=>panic!("unexpected original small-root result")};
            let same_anchor=ground==Species::Soil as i32 && heat>0;
            self.actual_exits.push([m.id as i32,m.seed as i32,u.simulation_ticks as i32,m.born as i32,i as i32,
                kind,body.species as i32,i32::from(body.rb),ground,heat,sw,n,i32::from(u.temperatures[i]),i32::from(m.energy)]);
            if kind==1 && same_anchor && body.species!=Species::Empty {
                self.exits_pending.push([m.id,i,u.simulation_ticks as usize,src.unwrap()]);
            }
        }
        assert_eq!(self.micro.remove(&p),Some(m));
        let r=&mut u.life_trial.as_mut().unwrap().records[m.id];
        assert_eq!((r.parts,r.parent),([1,0,0],Some(m.seed)));
        assert!(r.finish.is_none());
        r.parts=[0;3];
        r.finish=Some((u.simulation_ticks,why));
        r.endpoint=Some((i,Cell{species:Species::Plant,ra:m.energy,rb:botany::pack(m.water,0),clock:u.generation},m.temperature));
        let h=self.husks.entry(p).or_default();
        h.q+=1;h.w+=u32::from(m.water);
    }

    pub(super) fn grow_micro(&mut self,u:&mut Universe) {
        if !self.rooted_quarter||self.micro.is_empty() {return;}
        let h=u.height as usize;
        let mut slots:Vec<Pos>=self.micro.keys().copied().collect();
        slots.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
        for p in slots {
            let Some(mut m)=self.micro.get(&p).copied() else{continue;};
            if m.born==u.simulation_ticks {continue;}
            let i=Self::grid(u,p);
            let temp=u.temperatures[i];
            let died=if Self::unsafe_at(u,i) {Some(Outcome::Hazard)}
                else if !u.life_trial.as_ref().unwrap().no_expiry && matches!(lifecycle::stage(Species::Plant,u.simulation_ticks,lifecycle::stamp(m.born)),lifecycle::Stage::Expired) {Some(Outcome::Expired)}
                else if u.cells[i].species!=Species::Empty||Self::direct_soil(u,i).is_none(){Some(Outcome::Detached)}
                else{None};
            if let Some(d)=died {self.lose_micro(u,p,m,d);continue;}
            let j=i+1;
            let light=crate::climate::light_at(u,i/h,i%h);
            let good=light>=botany::LIGHT_MIN && (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&temp);
            // Sample the model's existing physical light and use its
            // ordinary unit transpiration energy, only at a coarse weather
            // interval. An actual vent receives that one Water as vapor.
            let age=u.simulation_ticks-m.born;
            if age%crate::weather::INTERVAL==0 {
                let unobstructed=crate::climate::daylight(u.simulation_ticks);
                // A warm true night gets stock Plant's ordinary one unit
                // per 40 native ecology steps, rather than the laboratory
                // quarter's one unit per 8. Daytime shade and winter/cold
                // are independently unchanged. No energy gain.
                let rest=self.ordinary_night_rest && unobstructed<botany::LIGHT_MIN &&
                    (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&temp) && age%(40*8)!=0;
                if rest {
                    self.actual_night_rest.push([m.id as u32,u.simulation_ticks,age,
                        m.energy as u32,unobstructed as u32,i as u32]);
                }else{
                    m.energy=m.energy.saturating_sub(1);
                }
                if m.energy==0 {self.micro.insert(p,m);self.lose_micro(u,p,m,Outcome::Exhausted);continue;}
                if m.defer {
                    if good && m.energy<botany::initial_ra(Species::Plant).unwrap() {
                        if let Some(k)=crate::climate::outlet(u,i,i%h).filter(|&k|self.physical_count(u,k)==0) {
                            let cw=m.water;
                            let sw=u.cells[j].rb;
                            if cw>0 || sw>0 {
                                if cw>0 {m.water-=1;}else{u.cells[j].rb-=1;}
                                m.energy=(m.energy+24).min(100);
                                u.cells[k]=Cell{species:Species::Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:u.generation};
                                u.temperatures[k]=temp;
                                let soil_debit=sw-u.cells[j].rb;
                                self.micro_energy.push([m.id as u32,u.simulation_ticks,i as u32,k as u32,
                                    u32::from(cw)+u32::from(soil_debit),m.water as u32,m.energy as u32]);
                                self.actual_usec_pulses.push([m.id as u32,u.simulation_ticks,i as u32,j as u32,k as u32,
                                    cw as u32,m.water as u32,sw as u32,u.cells[j].rb as u32,m.energy as u32]);
                            }
                        }
                    }
                }else{
                if good && m.water<=1 && u.cells[j].rb>0 {
                    m.water+=1;u.cells[j].rb-=1;
                }
                if good && m.water>0 && m.energy<botany::initial_ra(Species::Plant).unwrap() {
                    if let Some(k)=crate::climate::outlet(u,i,i%h).filter(|&k|self.physical_count(u,k)==0) {
                        let water=m.water;
                        m.water-=1;
                        m.energy=(m.energy+24).min(100);
                        u.cells[k]=Cell{species:Species::Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:u.generation};
                        u.temperatures[k]=temp;
                        self.micro_energy.push([m.id as u32,u.simulation_ticks,i as u32,k as u32,
                            water as u32,m.water as u32,m.energy as u32]);
                    }
                }
                }
            }
            m.temperature=temp;
            self.micro.insert(p,m);
            let init_water=u8::from(m.defer && m.water==0);
            if good && m.energy>=botany::initial_ra(Species::Plant).unwrap() && u.cells[j].ra>0 &&
                self.physical_count(u,i)==1 && u.cells[j].rb>=init_water {
                let n=u.cells[j].ra;
                let water=u.cells[j].rb;
                u.cells[j].ra-=1;
                u.cells[j].rb-=init_water;
                if m.defer {
                    self.actual_usec_adults.push([m.id as u32,u.simulation_ticks,i as u32,j as u32,
                        water as u32,u.cells[j].rb as u32,m.water as u32,(m.water+init_water) as u32]);
                }
                assert_eq!(self.micro.remove(&p),Some(m));
                // Pay 4Q from existing Soil. The organism's original
                // structural Q becomes a physical husk at this same site.
                self.husks.entry(p).or_default().q+=1;
                let t=u.life_trial.as_mut().unwrap();
                assert_eq!(t.records[m.id].parts,[1,0,0]);
                t.records[m.id].parts=[0;3];
                t.attach(m.id,i,Species::Plant);
                let stamp=lifecycle::stamp(m.born);
                u.birth[i]=stamp;
                u.marks.write(i);
                u.cells[i]=Cell{species:Species::Plant,ra:m.energy,rb:botany::pack(m.water+init_water,0),clock:u.generation.wrapping_add(1)};
                self.micro_adults.push([m.id as u32,m.seed as u32,m.born,u.simulation_ticks,
                    i as u32,j as u32,n as u32,u.cells[j].ra as u32,stamp as u32]);
            }
        }
    }

    pub(super) fn physical_count(&self,u:&Universe,i:usize)->usize {
        let h=u.height as usize;let x=(i/h)*2;let y=(i%h)*2;
        [(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().filter(|p|self.occupied(p)).count()
    }
}
