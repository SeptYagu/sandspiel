//! Exact native feasibility only. A rooted tiny shoot stays in its own
//! original real quarter slot. The optional R122 full cycle remains test-only.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Micro {
    pub(super) id: usize,
    pub(super) seed: usize,
    pub(super) born: u32,
    pub(super) water: u8,
    pub(super) energy: u8,
    pub(super) reserve_q: u8,
    pub(super) temperature: i16,
    pub(super) usable_water_q: u8,
    pub(super) vent_water_q: u8,
}

fn micro_interval(stage:&lifecycle::Stage)->u32{
    match stage {
        lifecycle::Stage::Young=>32*8,
        lifecycle::Stage::Old=>crate::climate::DAY_TICKS/5,
        _=>crate::climate::DAY_TICKS/4,
    }
}

impl Micro {
    pub(super) fn actual_edible_adult(self,tick:u32)->bool{
        self.energy>=19&&matches!(lifecycle::stage(Species::Plant,tick,lifecycle::stamp(self.born)),
            lifecycle::Stage::Mature|lifecycle::Stage::Old)
    }
}

impl Kernel {
    pub(super) fn occupied(&self,p:&Pos)->bool {
        self.grains.contains_key(p)||self.micro.contains_key(p)
    }

    fn can_continue_under(&self,s:Species)->bool {
        s==Species::Empty||(self.layered_slot_rules&&matches!(s,
             Species::Steam|Species::Gas|Species::Cloud|Species::Mite|Species::Predator|Species::Seed))
    }
    pub(super) fn warm_real_support(u:&Universe,i:usize)->bool {
        Self::direct_soil(u,i).is_some()&&!Self::unsafe_at(u,i)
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
        u.cells[j].rb-=1;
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
        assert!(self.micro.insert(p,Micro{id,seed:g.id,born:tick,water:g.w+1,energy:g.e,reserve_q:0,temperature:u.temperatures[i],usable_water_q:0,vent_water_q:0}).is_none());
        self.micro_roots.push([g.id as u32,id as u32,tick,i as u32,j as u32,
            water_before as u32,u.cells[j].rb as u32,u.cells[j].ra as u32]);
        // Real germination event at the actual anchored organism's birth,
        // not at promotion, and never a count of a new seed.
        u.grass_observation.record(tick,false);
        true
    }

    pub(super) fn lose_micro(&mut self,u:&mut Universe,p:Pos,m:Micro,why:Outcome) {
        let i=Self::grid(u,p);
        if self.continuous_adult {
            let h=u.height as usize;
            let below=(i%h+1<h).then(||(u.cells[i+1].species,u.temperatures[i+1],u.cells[i+1].ra,u.cells[i+1].rb));
            println!("R122C_LOSS {}",serde_json::json!({"id":m.id,"seed":m.seed,"now":u.simulation_ticks,
                "born":m.born,"actualCause":why,"location":p,"coarse":u.cells[i].species,"below":below,
                "currentTemp":u.temperatures[i],"lastTissueTemp":m.temperature,"energy":m.energy,"water":m.water,
                "ownedReserveQ":m.reserve_q,"stillWarmRealSoil":Self::direct_soil(u,i).is_some()}));
        }
        assert_eq!(self.micro.remove(&p),Some(m));
        let r=&mut u.life_trial.as_mut().unwrap().records[m.id];
        assert_eq!((r.parts,r.parent),([1,0,0],Some(m.seed)));
        assert!(r.finish.is_none());
        r.parts=[0;3];
        r.finish=Some((u.simulation_ticks,why));
        r.endpoint=Some((i,Cell{species:Species::Plant,ra:m.energy,rb:botany::pack(m.water,0),clock:u.generation},m.temperature));
        // Both compartments remain physically owned by this one micro
        // body until it really emits Steam. Whole-only seed and animal
        // transfers never change their sum modulo an actual whole unit.
        let q=m.usable_water_q+m.vent_water_q;assert_eq!(q%4,0);
        if q>0 {
            assert!(self.fractional_vapor_r143);
            self.actual_fused_husk_r143.push((u.simulation_ticks,m.id,i,m.usable_water_q,m.vent_water_q,q/4));
        }
        let h=self.husks.entry(p).or_default();
        h.q+=1+u32::from(m.reserve_q);h.w+=u32::from(m.water)+u32::from(q/4);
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
                else if !self.can_continue_under(u.cells[i].species)||Self::direct_soil(u,i).is_none(){Some(Outcome::Detached)}
                else{None};
            if let Some(d)=died {self.lose_micro(u,p,m,d);continue;}
            let j=i+1;
            let light=crate::climate::light_at(u,i/h,i%h);
            let good=light>=botany::LIGHT_MIN && (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&temp);
            if self.continuous_adult{
                self.small_adult_phase(u,p,m,j,temp,good);
                continue;
            }
            // Sample the model's existing physical light and use its
            // ordinary unit transpiration energy, only at a coarse weather
            // interval. An actual vent receives that one Water as vapor.
            if (u.simulation_ticks-m.born)%crate::weather::INTERVAL==0 {
                m.energy=m.energy.saturating_sub(1);
                if m.energy==0 {self.micro.insert(p,m);self.lose_micro(u,p,m,Outcome::Exhausted);continue;}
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
            m.temperature=temp;
            self.micro.insert(p,m);
            if good && m.energy>=botany::initial_ra(Species::Plant).unwrap() && u.cells[j].ra>0 && self.physical_count(u,i)==1 {
                let n=u.cells[j].ra;
                u.cells[j].ra-=1;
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
                u.cells[i]=Cell{species:Species::Plant,ra:m.energy,rb:botany::pack(m.water,0),clock:u.generation.wrapping_add(1)};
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

impl Kernel {
    // There is no new save field here: this is isolated native test geometry.
    // Each square belongs to an actual independent small adult from the
    // original R92 rooting transaction. Keep the original whole W unit.
    fn small_adult_phase(&mut self,u:&mut Universe,p:Pos,mut m:Micro,j:usize,temp:i16,good:bool){
        let i=Self::grid(u,p);let h=u.height as usize;
        let tick=u.simulation_ticks;
        let age=tick-m.born;
        if age%crate::weather::INTERVAL==0 {
            // Whole stock photosynthesis can sustain real oxygen-limited
            // damp tissue without venting a unit every time. Apply the same
            // class of exchange to a quarter-size small crop with +2 gain.
            // Match the established distinction between warm daylight
            // and low-light respiration. A wet rooted adult does not burn
            // daylight reserves throughout a long ordinary dark interval.
            let lifetime=lifecycle::stage(Species::Plant,tick,lifecycle::stamp(m.born));
            let charge=if temp<botany::TEMP_MIN {
                let old=micro_interval(&lifetime);
                u8::from(age/old!=(age-crate::weather::INTERVAL)/old)
            }else if temp>botany::TEMP_MAX {4}
            else if good {1}
            else{u8::from(age%(40*8)==0)};
            m.energy=m.energy.saturating_sub(charge);
            if m.energy==0{
                self.micro.insert(p,m);self.lose_micro(u,p,m,Outcome::Exhausted);return;
            }
            let sub=self.fractional_vapor_r143;
            let damp=if sub {m.water>0||m.usable_water_q>0}else{m.water>0};
            let avail_q=4*u32::from(m.water)+u32::from(m.usable_water_q);
            if good && (if sub {avail_q<=4}else{m.water<=1}) && u.cells[j].rb>0{
                u.cells[j].rb-=1;m.water+=1;
            }
            if good&&(damp||m.water>0)&&m.energy<=76{
                let ceiling=if (if sub {4*u32::from(m.water)+u32::from(m.usable_water_q)<=4}else{m.water==1}){56}else{100};
                let vent=botany::transpiration_window(i,(tick/8) as usize)
                    .then(||crate::climate::outlet(u,i,i%h)).flatten().filter(|&k|self.physical_count(u,k)==0);
                if let Some(k)=vent{
                    if sub {
                        self.account_quarter_vent_r143(u,&mut m,i,k,temp);
                    } else {
                    m.water-=1;m.energy=(m.energy+24).min(100);
                    u.cells[k]=Cell{species:Species::Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:u.generation};
                    u.temperatures[k]=temp;
                    self.micro_energy.push([m.id as u32,tick,i as u32,k as u32,u32::from(m.water)+1,u32::from(m.water),u32::from(m.energy)]);
                    }
                } else if m.energy<ceiling{
                    m.energy=(m.energy+2).min(ceiling);
                }
            }
        }
        m.temperature=temp;
        self.micro.insert(p,m);
        if self.windows_r141.is_some(){self.observe_window_r141(u,p,m,j,good);}
        if !good||m.water<2||m.energy<55||
           !matches!(lifecycle::stage(Species::Plant,tick,lifecycle::stamp(m.born)),lifecycle::Stage::Mature)||
           (i/h+(tick/crate::climate::DAY_TICKS) as usize)%4!=0 ||
           ((tick/8) as usize+(i/h)*13)%(if u.generous_ecology(){96}else{192})!=0 {
            return;
        }
        self.seed_adult(u,p,m,j);
    }
    fn seed_adult(&mut self,u:&mut Universe,p:Pos,mut m:Micro,j:usize){
        if self.grains.len()+self.micro.len()>=MAX_BODIES{return;}
        let h=u.height as usize;
        let i=Self::grid(u,p);
        let side=[p.0.checked_sub(1),p.0.checked_add(1)];
        let Some(q)=side.iter().flatten().copied().map(|x|(x,p.1)).find(|&q|{
            if !Self::within(u,q)||self.occupied(&q){return false;}
            let t=Self::grid(u,q);
            t%h+1<h && u.cells[t].species==Species::Empty &&
             Self::direct_soil(u,t).is_some() && !Self::unsafe_at(u,t)
        }) else{return;};
        let before_e=m.energy;let before_w=m.water;let before_q=m.reserve_q;let before_soil=u.cells[j].ra;
        if m.reserve_q==0{
            if u.cells[j].ra==0{self.adult_denied_n+=1;return;}
            assert_eq!(u.cells[j].species,Species::Soil);u.cells[j].ra-=1;m.reserve_q=4;
        }
        m.reserve_q-=1;m.water-=1;m.energy-=GRAIN_E;
        assert!(m.energy>0&&m.water>0&&m.reserve_q<=3);
        let tick=u.simulation_ticks;
        let t=u.life_trial.as_mut().unwrap();
        assert!(t.records[m.id].finish.is_none() && t.records[m.id].species==Species::Plant);
        let id=t.records.len();
        let mut r=Individual::new(Species::Seed,Some(m.id),tick);r.parts=[1,0,0];
        t.records.push(r);
        assert!(self.grains.insert(q,Grain{id,owner:m.id,born:tick,w:1,e:GRAIN_E,temp:m.temperature}).is_none());
        self.micro.insert(p,m);
        u.grass_seed_birth_observation.record(tick,true);
        self.reared_birth.push([tick,m.id as u32,id as u32,i as u32,j as u32,u32::from(before_e),
            u32::from(before_w),u32::from(before_soil),u32::from(before_q),u32::from(m.reserve_q)]);
    }
    pub(super) fn bite_adult(&mut self,u:&mut Universe,mite:usize,p:Pos)->bool{
        let i=Self::grid(u,p);let h=u.height as usize;
        if u.cells[mite].species!=Species::Mite||((i/h).abs_diff(mite/h)+(i%h).abs_diff(mite%h))!=1{return false;}
        let Some(mut m)=self.micro.get(&p).copied() else{return false;};
        if !m.actual_edible_adult(u.simulation_ticks)||!self.can_continue_under(u.cells[i].species)||
            Self::direct_soil(u,i).is_none()||Self::unsafe_at(u,i){return false;}
        let before_w=m.water;
        let a=&mut u.cells[mite];
        let dw=m.water.min(botany::MAX_WATER-botany::water(a.rb));
        a.rb=botany::pack(botany::water(a.rb)+dw,botany::nutrient(a.rb));
        let old_e=a.ra;a.ra=a.ra.saturating_add(7).min(100);
        let de=a.ra-old_e;
        m.water-=dw;
        self.micro.insert(p,m);
        self.lose_micro(u,p,m,Outcome::Eaten);
        self.adult_bites.push([u.simulation_ticks,m.id as u32,u32::from(de),u32::from(dw)]);
        assert_eq!(before_w,m.water+dw);
        true
    }
}
impl Kernel {
    fn observe_window_r141(&mut self,u:&Universe,p:Pos,m:Micro,soil_at:usize,good:bool){
        use Species::*;
        let i=Self::grid(u,p);let h=u.height as usize;let tick=u.simulation_ticks;
        let day=tick/crate::climate::DAY_TICKS;
        let mut k=[0u32;12]; k[0]=1;
        let stage=lifecycle::stage(Plant,tick,lifecycle::stamp(m.born));
        if matches!(stage,lifecycle::Stage::Mature) { k[1]=1; }
        if k[1]>0&&good&&m.water>=2&&m.energy>=55&&(m.reserve_q>0||u.cells[soil_at].ra>0)
            && self.grains.len()+self.micro.len()<MAX_BODIES{
            k[2]=1;
            let allowed_day=(i/h+day as usize)%4==0;
            let slot=((tick/8) as usize+(i/h)*13)%(if u.generous_ecology(){96}else{192})==0;
            if allowed_day{k[3]=1;} if slot{k[4]=1;} if allowed_day&&slot{k[5]=1;}
            let mut base=false; let mut soft=false; let mut ordinary_seed=false; let mut above=false;
            let real_husk=|q:&Pos|self.husks.get(q).is_some_and(|a|a.q>0||a.w>0);
            for x in [p.0.checked_sub(1),p.0.checked_add(1)].iter().flatten().copied(){
                let q=(x,p.1);
                if !Self::within(u,q)||self.occupied(&q){continue;}
                let pos=Self::grid(u,q);
                if Self::direct_soil(u,pos).is_none()||Self::unsafe_at(u,pos){continue;}
                let t=u.cells[pos].species;
                base|=t==Empty;
                soft|=matches!(t,Gas|Steam|Cloud)&&!real_husk(&q);
                ordinary_seed|=t==Seed&&!real_husk(&q);
            }
            // Never claim a route through a coarse Seed, hazard or an occupied
            // fine slot. Look only upward through two successive safe soft
            // physically empty fine positions, without pretending native
            // gravity will eventually land this hypothetical passenger.
            if let (Some(a),Some(b))=(p.1.checked_sub(1),p.1.checked_sub(2)){
                let aa=(p.0,a);let bb=(p.0,b);
                above=Self::air(u,aa)&&Self::air(u,bb)&&!self.occupied(&aa)&&!self.occupied(&bb)
                    && !real_husk(&aa)&&!real_husk(&bb)
                    && !Self::unsafe_at(u,Self::grid(u,aa))&&!Self::unsafe_at(u,Self::grid(u,bb));
            }
            if base{k[6]=1;} if !base&&soft{k[7]=1;} if !base&&ordinary_seed{k[8]=1;}
            if !base&&above{k[9]=1;}
            if k[5]>0&&!base&&soft{k[10]=1;} if k[5]>0&&!base&&above{k[11]=1;}
        }
        let out=self.windows_r141.as_mut().unwrap().entry((m.id,day)).or_default();
        for (a,b) in out.iter_mut().zip(k){*a+=b;}
    }
}


impl Kernel {
    fn account_quarter_vent_r143(&mut self,u:&mut Universe,m:&mut Micro,i:usize,k:usize,temp:i16){
        assert_eq!(u.cells[k].species,Species::Empty);
        assert!(m.usable_water_q<4&&m.vent_water_q<4);
        let avail=4*u32::from(m.water)+u32::from(m.usable_water_q);
        assert!(avail>0);
        let pending=m.vent_water_q;let e=m.energy;
        if m.usable_water_q==0{
            assert!(m.water>0);m.water-=1;m.usable_water_q=3;
        }else{m.usable_water_q-=1;}
        m.vent_water_q+=1;m.energy=(m.energy+6).min(100);
        let emitted=m.vent_water_q==4;
        if emitted{
            m.vent_water_q=0;
            u.cells[k]=Cell{species:Species::Steam,ra:110,rb:crate::climate::HUMID_VAPOR,clock:u.generation};
            u.temperatures[k]=temp;
        }
        self.real_quarters_r143.push([m.id as u32,u.simulation_ticks,i as u32,k as u32,avail,avail-1,
            u32::from(pending),u32::from(m.vent_water_q),u32::from(emitted),u32::from(e),u32::from(m.energy),
            u.cells[k].species as u32,u.cells[k].rb as u32]);
    }
}
