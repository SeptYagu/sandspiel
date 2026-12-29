//! Experimental physical four-grain Bank. The same physical operations run
//! with an independent witness in tests or explicitly enabled without it.
//! Default and existing saves remain unchanged; runtime feature is research only.
use super::{quarter_storage::{Bank,Grain,Pos},seed_packet_payment::{funded_quarter_packet_policy,funded_quarter_packet_upper_surplus,funded_quarter_packet_upper_wet_one},quarter_physical_dry_key::physical_local_key};
use super::*;
#[cfg(feature="physical-quarter-paid-wet-min-share")] use super::seed_packet_payment::funded_quarter_packet_upper_wet_one_finite_share;
#[cfg(feature="physical-quarter-paid-saturated-min-share")] use super::seed_packet_payment::funded_quarter_packet_upper_wet_one_saturated_share;
#[cfg(feature="physical-quarter-paid-dormant-dry-head")] use super::seed_packet_payment::funded_quarter_packet_dormant_dry_head;
use crate::{soil,EMPTY_CELL};
use rand::Rng;
use std::{collections::BTreeMap,mem};
#[cfg(feature="physical-quarter-bank-runtime")] use std::convert::TryFrom;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Identity { id:usize,parent:usize }
#[derive(Clone,Debug,Default)]
pub(crate) struct Kernel {
    pub(crate) mode:u8, // 0 disabled, 2 ordinary historical W2+; 1 also actual W1 allocation
    pub(crate) conserve_paid_head_energy:bool, // verified experiment only; original false default
    pub(crate) prefer_upper_paid_head_energy:bool, // verified test-only option; false default
    pub(crate) r374_require_operation_edge:bool, // independent actual proof option; false default
    pub(crate) r374_prefer_wet_upper_one:bool, // already-paid mixed upper E1; false default
    #[cfg(feature="physical-plant-operation-links")] pub(crate) independent_runtime_link_decisions:bool,
    #[cfg(feature="physical-plant-operation-links")] pub(crate) independent_runtime_link_checks:u64,
    // Explicit witness-free physics, never implicitly enabled by existing fixtures or default.
    // The validated graph + funded W1/W2 policy is mandatory; no identity records are fabricated.
    #[cfg(feature="physical-plant-operation-links")] pub(crate) observer_free_physics:bool,
    // Optional proof receipts only; defaults remain disabled in Trial.
    #[cfg(test)] r377_graph_attempts:Vec<Option<(u8,[usize;4],[Option<usize>;4])>>,
    #[cfg(test)] r377_graph_paid:Vec<(u32,usize,usize,u8)>,
    bank:Bank,
    #[cfg(test)] ids:BTreeMap<Pos,Identity>,
    pub(crate) packets:u64,
    pub(crate) moves:u64,
    pub(crate) genuine_germination:u64,
    pub(crate) genuine_eaten:u64,
    pub(crate) quarter_returned:u64,
    pub(crate) water_returned:u64,
    #[cfg(test)] packet_history:Vec<(u32,usize,usize,[usize;4],[u8;4],[u8;4],u8,u8,u8,u8,u8)>,
    #[cfg(all(test,feature="physical-quarter-paid-dormant-dry-head"))]
    dry_head_history:Vec<serde_json::Value>,
    #[cfg(all(test,feature="physical-quarter-reserve-branch-packet"))]
    reserve_branch_history:Vec<(u32,usize,usize,usize,[usize;4],Cell,[u8;3],Cell,bool,Option<(u8,[usize;4])>)>,
    #[cfg(all(test,feature="physical-quarter-rooted-reserve-source"))]
    rooted_reserve_history:Vec<(u32,usize,usize,usize,[usize;4],usize,Cell,i16)>,
    #[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
    self_funded_reserve_history:Vec<(u32,usize,usize,usize,[usize;4],bool,bool,Option<(u8,[usize;4])>)>,
    #[cfg(all(test,feature="physical-quarter-rooted-reserve-source"))]
    reserve_branch_attempts:Vec<(u32,usize,usize,usize,[u8;3],bool,bool,Option<(usize,Cell,i16)>,bool,Option<(u8,[usize;4])>,bool)>,
    #[cfg(test)] finish_history:Vec<(usize,usize,u32,Outcome,Pos,u8)>,
    #[cfg(all(test,feature="physical-quarter-supported-density-roll"))]
    supported_roll_history:Vec<serde_json::Value>,
    #[cfg(all(test,feature="physical-quarter-exposed-paid-husk-mineral"))]
    exposed_husk_mineral_history:Vec<serde_json::Value>,
    #[cfg(all(test,feature="physical-quarter-complete-paid-grain-mineral"))]
    complete_paid_grain_mineral_history:Vec<serde_json::Value>,
    #[cfg(test)] rooted_history:Vec<(usize,usize,u32,usize,usize,Cell,Cell)>,
    #[cfg(all(test,feature="physical-quarter-firm-organic-germination"))]
    organic_root_proofs:Vec<(usize,usize,u32,usize,usize,usize,Cell,i16,i16,i16)>,
    #[cfg(test)] meal_history:Vec<(usize,u32,usize,Cell,Cell,u8,u8)>,
    #[cfg(all(test,feature="physical-quarter-mite-paid-need"))] need_refusals:Vec<(usize,usize,usize,u32,usize,Cell,Pos,u8,u8,u32)>,
    #[cfg(all(test,feature="physical-quarter-mite-ready-plant-appetite"))]
    ready_plant_refusals:Vec<(usize,usize,u32,usize,usize,Cell,Cell)>,
    #[cfg(test)] pub(crate) first_packet:Option<serde_json::Value>,
    #[cfg(test)] pub(crate) first_germination:Option<serde_json::Value>,
    #[cfg(test)] pub(crate) first_meal:Option<serde_json::Value>,
}
fn slots(i:usize,h:usize)->[Pos;4]{let (x,y)=((i/h)*2,(i%h)*2);[(x,y),(x+1,y),(x,y+1),(x+1,y+1)]}
fn grid(p:Pos,h:usize)->usize{p.0/2*h+p.1/2}
fn within(u:&Universe,p:Pos)->bool{p.0<2*u.width as usize&&p.1<2*u.height as usize}
fn air(u:&Universe,p:Pos)->bool{within(u,p)&&matches!(u.cells[grid(p,u.height as usize)].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)}
impl Kernel{
    fn observer_free(&self)->bool{
        #[cfg(feature="physical-plant-operation-links")] {self.observer_free_physics}
        #[cfg(not(feature="physical-plant-operation-links"))] {false}
    }
    fn density(&self,i:usize,h:usize)->usize{slots(i,h).iter().filter(|p|self.bank.grains.contains_key(p)).count()}
    fn move_one(&mut self,u:&Universe,from:Pos,to:Pos){
        assert!(self.bank.move_grain(from,to,u.width as usize,u.height as usize));
        #[cfg(test)]
        if let Some(id)=self.ids.remove(&from){
            assert!(u.life_trial.is_some()&&!self.observer_free());
            assert!(self.ids.insert(to,id).is_none());
        }else{assert!(self.observer_free()&&u.life_trial.is_none()&&self.ids.is_empty(),"actual distinct moving seed identity");}
        #[cfg(not(test))] assert!(self.observer_free());
        self.moves+=1;
    }
    fn end(&mut self,u:&mut Universe,p:Pos,g:Grain,cause:Outcome,left_water:u8)->Option<Identity>{
        assert_eq!(self.bank.finish_grain(p,left_water),Some(g));
        #[cfg(test)] {
        let id=self.ids.remove(&p);
        if let Some(id)=id{
            assert!(u.life_trial.is_some()&&!self.observer_free());
            let i=grid(p,u.height as usize);
            let cell=Cell{species:Species::Seed,ra:g.energy,rb:pack(g.water,0),clock:u.generation};
            crate::lifetime::r361_finish_quarter(u,id.id,id.parent,i,cell,cause);
            self.finish_history.push((id.id,id.parent,u.simulation_ticks,cause,p,left_water));
        }else{assert!(self.observer_free()&&u.life_trial.is_none()&&self.ids.is_empty(),"actual physical seed identity");}
        id
        }
        #[cfg(not(test))] {let _=(u,cause);assert!(self.observer_free());None}
    }
    fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool{
        let h=u.height as usize;let i=grid(p,h);let y=i%h;
        if u.cells[i].species!=Species::Empty||y+1>=h||self.density(i,h)!=1{return false;}
        let j=i+1;let bed=u.cells[j];let t=u.temperatures[i];
        let soil_bed=bed.species==Species::Soil&&bed.ra>0&&bed.rb>0;
        // A genuinely paid seed can root on warm litter only if directly
        // supported by real Soil and a mineral remains after payment.
        // Do not change the single physical Grain admission, Soil route,
        // random chance, seed age, side motion, energy or quarter husks.
        #[cfg(feature="physical-quarter-firm-organic-germination")]
        let organic_bed=bed.species==Species::Organic&&water(bed.ra)>0&&nutrient(bed.ra)>1&&
            y+2<h&&u.cells[j+1].species==Species::Soil&&u.temperatures[j+1]>0&&!u.shared_bed.has_claim(j+1);
        #[cfg(not(feature="physical-quarter-firm-organic-germination"))]
        let organic_bed=false;
        if !(soil_bed||organic_bed)||u.temperatures[j]<=0||
            !(TEMP_MIN..=TEMP_MAX).contains(&t)||crate::sprout::cover_blocker(u,i,y)!=0||
            u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
        let chance=if u.generous_ecology(){2}else{4};if u.rng.gen_range(0..chance)!=0{return false;}
        if soil_bed{u.cells[j].ra-=1;u.cells[j].rb-=1;}
        else{u.cells[j].ra=pack(water(bed.ra)-1,nutrient(bed.ra)-1);}
        let id=self.end(u,p,g,Outcome::Germinated,0);
        #[cfg(test)] let child=id.map(|id|crate::lifetime::r361_rooted_from_quarter(u,id.id,i));
        #[cfg(not(test))] let _=id;
        lifecycle::born(u,i);u.marks.write(i);u.cells[i]=Cell{species:Species::Plant,ra:g.energy,rb:pack(g.water+1,0),clock:u.generation.wrapping_add(1)};
        u.grass_observation.record(u.simulation_ticks,false);
        self.genuine_germination+=1;
        #[cfg(test)]
        if let (Some(id),Some(child))=(id,child){
            self.rooted_history.push((id.id,child,u.simulation_ticks,i,j,bed,u.cells[j]));
            #[cfg(feature="physical-quarter-firm-organic-germination")]
            if organic_bed{
                self.organic_root_proofs.push((id.id,child,u.simulation_ticks,i,j,j+1,u.cells[j+1],t,u.temperatures[j],u.temperatures[j+1]));
            }
            if self.first_germination.is_none(){self.first_germination=Some(serde_json::json!({"tick":u.simulation_ticks,"seed":id.id,"child":child,"parent":id.parent,"physicalQuarterSlot":p,"paidBedIndex":j,"bedBefore":bed,"bedAfter":u.cells[j],"seedWater":g.water,"newPlant":u.cells[i]}));}
        }
        true
    }
    // A top-half grain resting on a real grain may spread horizontally
    // onto the top of a second real grain, only after ordinary downward
    // and diagonal motion have both failed. Transfer a single identity
    // between two true available fine slots, decreasing the local density
    // variation. This is level, supported motion, never a climb, new seed,
    // change in germination admission or additional random draw.
    #[cfg(feature="physical-quarter-supported-density-roll")]
    fn supported_density_roll(&mut self,u:&Universe,old:Pos)->bool{
        if old.1%2!=0||!air(u,old){return false;}
        let h=u.height as usize;
        let Some(x)=(if old.0%2==0{old.0.checked_sub(1)}else{old.0.checked_add(1)})else{return false;};
        let to=(x,old.1);if !air(u,to)||self.bank.grains.contains_key(&to){return false;}
        let i=grid(old,h);let j=grid(to,h);
        if u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
        let a=(old.0,old.1+1);let b=(to.0,to.1+1);
        let (Some(&g),Some(&sa),Some(&sb))=(self.bank.grains.get(&old),self.bank.grains.get(&a),self.bank.grains.get(&b))else{return false;};
        let (source,target)=(self.density(i,h),self.density(j,h));
        if source<target+2{return false;}
        #[cfg(not(test))] let _=(g,sa,sb);
        #[cfg(test)]
        let proof=self.ids.get(&old).copied().map(|id|{
            let support_a=self.ids[&a];let support_b=self.ids[&b];
            assert_ne!(id.id,support_a.id);assert_ne!(id.id,support_b.id);assert_ne!(support_a.id,support_b.id);
            let lane=|p:Pos|self.bank.grains.get(&p).map(|v|[v.born,u32::from(v.water),u32::from(v.energy)]);
            (id,support_a,support_b,slots(i,h).map(|p|lane(p)),slots(j,h).map(|p|lane(p)),self.bank.totals(),u.simulation_random_state(),u.cells[i],u.cells[j])
        });
        self.move_one(u,old,to);
        #[cfg(test)]
        if let Some((id,aid,bid,sl,tl,stock,rng,ca,cb))=proof{
            assert_eq!(self.bank.grains.get(&to),Some(&g));assert!(!self.bank.grains.contains_key(&old));
            assert_eq!(self.ids.get(&to),Some(&id));assert_eq!(self.ids.get(&a),Some(&aid));assert_eq!(self.ids.get(&b),Some(&bid));
            assert_eq!((self.bank.grains[&a],self.bank.grains[&b]),(sa,sb));
            assert_eq!((self.density(i,h),self.density(j,h)),(source-1,target+1));
            assert_eq!(self.bank.totals(),stock);assert_eq!(u.simulation_random_state(),rng);assert_eq!((u.cells[i],u.cells[j]),(ca,cb));
            self.supported_roll_history.push(serde_json::json!({"tick":u.simulation_ticks,"seed":id.id,"parent":id.parent,
                "from":old,"to":to,"grain":[g.born,u32::from(g.water),u32::from(g.energy)],
                "supportFrom":aid.id,"supportTo":bid.id,"supportFromGrain":[sa.born,u32::from(sa.water),u32::from(sa.energy)],
                "supportToGrain":[sb.born,u32::from(sb.water),u32::from(sb.energy)],
                "sourceLanes":sl,"targetLanes":tl,"sourceDensity":source,"targetDensity":target,
                "sourceCell":ca,"targetCell":cb,"physicalBankStock":stock}));
        }
        true
    }
    fn phase(&mut self,u:&mut Universe){
        let mut ps:Vec<_>=self.bank.grains.keys().copied().collect();
        ps.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
        let h=u.height as usize;let width=u.width as usize;
        for old in ps{
            let Some(g)=self.bank.grains.get(&old).copied()else{continue;};if g.born==u.simulation_ticks{continue;}
            let i=grid(old,h);let y=i%h;let x=i/h;let t=u.temperatures[i];
            let hazard=[if y+1<h{Some(i+1)}else{None},if y>0{Some(i-1)}else{None},i.checked_sub(h),if x+1<width{Some(i+h)}else{None}].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Fire|Species::Lava));
            let cause=if hazard{Some(Outcome::Hazard)}else if !(-12..=55).contains(&t){Some(Outcome::Temperature)}else if matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,lifecycle::stamp(g.born)),Stage::Expired){Some(Outcome::Expired)}else{None};
            if let Some(c)=cause{let _=self.end(u,old,g,c,g.water);continue;}
            let down=(old.0,old.1+1);
            if air(u,down)&&!self.bank.grains.contains_key(&down){self.move_one(u,old,down);continue;}
            if old.1%2==1&&self.settle(u,old,g){continue;}
            let diagonal=[old.0.checked_sub(1),old.0.checked_add(1)];
            // Deterministic physical key already retained in the current repository.
            // No test ID can alter direction. No new global RNG draw is consumed.
            let key=physical_local_key(u.rng.position,g.born,old.0,old.1,width,h,i,u.simulation_ticks).unwrap();
            let order=if key.count_ones()&1==0{[0,1]}else{[1,0]};
            if let Some(p)=order.iter().filter_map(|&j|diagonal[j]).map(|x|(x,old.1+1))
                .find(|&p|air(u,p)&&air(u,(p.0,old.1))&&!self.bank.grains.contains_key(&p)){
                self.move_one(u,old,p);continue;
            }
            #[cfg(feature="physical-quarter-supported-density-roll")]
            if self.supported_density_roll(u,old){continue;}
            if old.1%2==1&&y+1<h&&u.cells[i+1].species==Species::Soil&&u.temperatures[i+1]>0&&self.density(i,h)>1{
                let outside=if old.0%2==0{old.0.checked_sub(1)}else{old.0.checked_add(1)};
                if let Some(x)=outside{let p=(x,old.1);if air(u,p)&&!self.bank.grains.contains_key(&p){self.move_one(u,old,p);}}
            }
        }
        self.return_husks(u);
    }
    fn return_husks(&mut self,u:&mut Universe){
        let h=u.height as usize;
        let mut ps:Vec<_>=self.bank.husks.keys().copied().collect();ps.sort_by_key(|&(x,y)|(std::cmp::Reverse(y),x));
        for p in ps{
            let q=(p.0,p.1+1);if !within(u,q){continue;}
            let i=grid(p,h);let j=grid(q,h);if u.cells[i].species==Species::Soil{continue;}
            if !(air(u,q)||u.cells[j].species==Species::Plant){continue;}
            let Some(v)=self.bank.husks.remove(&p)else{continue;};let to=self.bank.husks.entry(q).or_default();
            to.quarter_mineral=to.quarter_mineral.checked_add(v.quarter_mineral).unwrap();
            to.water=to.water.checked_add(v.water).unwrap();
        }
        let mut beds=BTreeMap::<usize,Vec<Pos>>::new();
        for &p in self.bank.husks.keys(){
            let i=grid(p,h);let j=if u.cells[i].species==Species::Soil{i}else if i%h+1<h&&u.cells[i+1].species==Species::Soil{i+1}else{continue;};
            if u.temperatures[j]>0{beds.entry(j).or_default().push(p);}
        }
        for(j,ps)in beds{
            if u.cells[j].ra<soil::MAX_FERTILITY&&ps.iter().map(|p|u64::from(self.bank.husks[p].quarter_mineral)).sum::<u64>()>=4{
                let mut left=4;for p in &ps{let q=&mut self.bank.husks.get_mut(p).unwrap().quarter_mineral;let k=(*q).min(left);*q-=k;left-=k;}
                assert_eq!(left,0);u.cells[j].ra+=1;self.quarter_returned+=4;
            }
            if u.cells[j].rb<soil::CAPACITY{if let Some(p)=ps.iter().find(|p|self.bank.husks.get(*p).unwrap().water>0){
                self.bank.husks.get_mut(p).unwrap().water-=1;u.cells[j].rb+=1;self.water_returned+=1;
            }}
        }
        self.bank.husks.retain(|_,v|v.quarter_mineral!=0||v.water!=0);
    }
    // Use actual open local quarter-mineral remains, not living seed
    // stock, and keep the native warm-soil/plant recycling route intact.
    // This action only substitutes the actual first selected, reachable
    // fine seed when a warm mature Mite already has its usual brood E/W
    // but lacks mineral. Four actual structural quarter husks convert
    // to one stored mineral; no energy/water/RNG/age or extra action.
    #[cfg(feature="physical-quarter-exposed-paid-husk-mineral")]
    fn exposed_paid_husk_mineral(&mut self,u:&mut Universe,i:usize,p:Pos)->bool{
        let a=u.cells[i];let h=u.height as usize;let w=u.width as usize;
        if self.mode!=1||!u.generous_ecology()||a.species!=Species::Mite||!(72..=79).contains(&a.ra)||
            water(a.rb)==0||nutrient(a.rb)!=0||!matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature)||
            !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i]){return false;}
        let j=grid(p,h);if (i/h).abs_diff(j/h)+(i%h).abs_diff(j%h)!=1||!self.bank.grains.contains_key(&p){return false;}
        let (x,y)=(i/h,i%h);
        let adjacent=[Some(i),Some(j),i.checked_sub(h),if x+1<w{Some(i+h)}else{None},if y>0{Some(i-1)}else{None},if y+1<h{Some(i+1)}else{None}];
        let mut seen=Vec::with_capacity(5);let mut shares=Vec::with_capacity(4);let mut needed=4u32;
        for k in adjacent.iter().flatten().copied(){
            if seen.contains(&k){continue;}seen.push(k);
            let b=u.cells[k];if u.temperatures[k]<=0||u.shared_bed.has_claim(k)||
                !(k==i||matches!(b.species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)){continue;}
            // Leave direct real warm-bed recombination and real living
            // producer contact alone, regardless of current fertility.
            if k%h+1<h{
                let under=k+1;let bed=u.cells[under].species;
                if u.shared_bed.has_claim(under)||(bed==Species::Soil&&u.temperatures[under]>0)||
                    matches!(bed,Species::Plant|Species::Seed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf|Species::TreeSeed|Species::Fungus){continue;}
            }
            for q in slots(k,h){
                if let Some(husk)=self.bank.husks.get(&q){
                    let take=husk.quarter_mineral.min(needed);
                    if take>0{shares.push((q,take));needed-=take;if needed==0{break;}}
                }
            }
            if needed==0{break;}
        }
        if needed!=0{return false;}
        #[cfg(test)]
        let witness=self.ids.get(&p).copied().map(|id|{
            let trial=u.life_trial.as_ref().expect("true selected fine seed and grazer");let mite=trial.positions[i].expect("real Mite");
            (id,mite,self.bank.grains[&p],self.bank.totals(),u.simulation_random_state(),u.birth[i],u.cells[j])
        });
        #[cfg(test)] let mut donors=Vec::new();
        for (q,take) in shares{
            let v=self.bank.husks.get_mut(&q).unwrap();
            #[cfg(test)] let old=*v;
            v.quarter_mineral-=take;let empty=v.quarter_mineral==0&&v.water==0;
            #[cfg(test)]{
                let k=grid(q,h);let below=(k%h+1<h).then_some(k+1);
                donors.push(serde_json::json!({"slot":q,"site":k,"siteCell":u.cells[k],"siteTemperature":u.temperatures[k],
                    "belowSite":below,"belowCell":below.map(|b|u.cells[b]),"belowTemperature":below.map(|b|u.temperatures[b]),
                    "before":[old.quarter_mineral,old.water],"after":[v.quarter_mineral,v.water],"actualPaidQuarters":take}));
            }
            if empty{self.bank.husks.remove(&q);}
        }
        u.cells[i].rb=pack(water(a.rb),1);
        #[cfg(test)]
        if let Some((id,mite,g,stock,rng,birth,target))=witness{
            let trial=u.life_trial.as_ref().unwrap();
            assert_eq!(trial.positions[i],Some(mite));assert!(trial.records[mite].finish.is_none()&&trial.records[mite].species==Species::Mite);
            assert!(trial.records[id.id].finish.is_none()&&trial.records[id.id].species==Species::Seed);
            assert_eq!(self.ids.get(&p),Some(&id));assert_eq!(self.bank.grains.get(&p),Some(&g));assert_eq!(u.cells[j],target);
            assert_eq!(self.bank.totals(),(stock.0,stock.1-4));assert_eq!(u.simulation_random_state(),rng);assert_eq!(u.birth[i],birth);
            assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb,u.cells[i].clock),(a.species,a.ra,pack(water(a.rb),1),a.clock));
            self.exposed_husk_mineral_history.push(serde_json::json!({"tick":u.simulation_ticks,"mite":mite,"miteSite":i,"miteStamp":birth,
                "miteTemperature":u.temperatures[i],"before":a,"after":u.cells[i],"selectedSeed":id.id,"selectedParent":id.parent,
                "selectedSlot":p,"selectedGrain":[g.born,u32::from(g.water),u32::from(g.energy)],"selectedCoarseCell":target,
                "donors":donors,"bankStockBefore":stock,"bankStockAfter":self.bank.totals(),"actualWholeMineralPaid":1}));
        }
        true
    }
    // A genuinely hungry warm hydrated mature grazer can digest the
    // complete structural mineral of four actual densely available
    // quarter grains. One action, four original paid grain bites, no
    // fabricated nutrient, and at least one other exposed cardinal grain
    // stays alive. The original single bite remains the fallback.
    #[cfg(feature="physical-quarter-complete-paid-grain-mineral")]
    fn complete_paid_grain_mineral(&mut self,u:&mut Universe,i:usize,p:Pos)->bool{
        let a=u.cells[i];let h=u.height as usize;let w=u.width as usize;
        if self.mode!=1||!u.generous_ecology()||a.species!=Species::Mite||a.ra>=72||water(a.rb)==0||nutrient(a.rb)!=0||
            !matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature)||!(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i]){return false;}
        let j=grid(p,h);let ps=slots(j,h);
        if p!=ps[0]||!air(u,p)||u.shared_bed.has_claim(j){return false;}
        let mut grains=Vec::with_capacity(4);
        for q in ps{
            let Some(g)=self.bank.grains.get(&q).copied()else{return false;};
            if g.born>=u.simulation_ticks||matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,lifecycle::stamp(g.born)),lifecycle::Stage::Expired){return false;}
            grains.push(g);
        }
        let energy=grains.iter().map(|g|g.energy.min(7)).sum::<u8>();
        if a.ra+energy<72{return false;}
        let (x,y)=(i/h,i%h);
        let dirs=[i.checked_sub(h),if x+1<w{Some(i+h)}else{None},if y>0{Some(i-1)}else{None},if y+1<h{Some(i+1)}else{None}];
        let Some(backup)=dirs.iter().flatten().copied().filter(|&k|k!=j&&!u.shared_bed.has_claim(k))
            .flat_map(|k|IntoIterator::into_iter(slots(k,h)))
            .find(|&r|air(u,r)&&self.bank.grains.get(&r).is_some_and(|g|g.born<u.simulation_ticks&&
                !matches!(lifecycle::stage(Species::Seed,u.simulation_ticks,lifecycle::stamp(g.born)),lifecycle::Stage::Expired)))else{return false;};
        #[cfg(test)]
        let witness=self.ids.get(&p).map(|_|{
            let t=u.life_trial.as_ref().expect("actual full paid grain meal witness");
            let mite=t.positions[i].expect("actual true Mite");
            let ids=ps.map(|r|self.ids[&r]);let bid=self.ids[&backup];
            let shells=ps.map(|r|self.bank.husks.get(&r).copied().unwrap_or_default());
            (mite,ids,bid,self.bank.grains[&backup],shells,self.bank.totals(),u.simulation_random_state(),u.birth[i],u.cells[j],u.cells[grid(backup,h)])
        });
        for (q,g) in ps.iter().copied().zip(grains.iter().copied()){self.bite_single_paid_grain(u,i,q,g);}
        let paid=u.cells[i];
        assert_eq!((paid.ra,nutrient(paid.rb)),(a.ra+energy,0));
        // Each of these four just-created husk quarters is genuinely
        // ingested. Older co-located shell mineral and any water are
        // untouched. No fractional storage or rounding is introduced.
        for q in ps{
            let v=self.bank.husks.get_mut(&q).unwrap();
            v.quarter_mineral-=1;
            if v.quarter_mineral==0&&v.water==0{self.bank.husks.remove(&q);}
        }
        u.cells[i].rb=pack(water(paid.rb),1);
        #[cfg(test)]
        if let Some((mite,ids,bid,bg,shells,stock,rng,birth,target,backup_cell))=witness{
            let t=u.life_trial.as_ref().unwrap();
            assert_eq!(t.positions[i],Some(mite));assert!(t.records[mite].species==Species::Mite&&t.records[mite].finish.is_none());
            let mut receipts=Vec::new();
            for (n,q) in ps.iter().copied().enumerate(){
                let id=ids[n];
                assert!(t.records[id.id].species==Species::Seed&&matches!(t.records[id.id].finish,Some((_,Outcome::Eaten))));
                assert!(!self.bank.grains.contains_key(&q)&&!self.ids.contains_key(&q));
                let now=self.bank.husks.get(&q).copied().unwrap_or_default();assert_eq!(now.quarter_mineral,shells[n].quarter_mineral);
                receipts.push(serde_json::json!({"slot":q,"id":id.id,"parent":id.parent,"grain":[grains[n].born,u32::from(grains[n].water),u32::from(grains[n].energy)],
                    "olderHusk":[shells[n].quarter_mineral,shells[n].water],"remainingHusk":[now.quarter_mineral,now.water],"actualNewQuarterIngested":1}));
            }
            assert_eq!(self.ids.get(&backup),Some(&bid));assert_eq!(self.bank.grains.get(&backup),Some(&bg));assert!(t.records[bid.id].finish.is_none());
            assert_eq!(self.bank.totals(),(stock.0-u64::from(water(paid.rb)-water(a.rb)),stock.1-4));
            assert_eq!((u.cells[j],u.cells[grid(backup,h)],u.birth[i],u.simulation_random_state()),(target,backup_cell,birth,rng));
            self.complete_paid_grain_mineral_history.push(serde_json::json!({"tick":u.simulation_ticks,"mite":mite,"miteSite":i,"miteStamp":birth,
                "miteTemperature":u.temperatures[i],"before":a,"afterFourOrdinaryGrainMeals":paid,"after":u.cells[i],"targetCell":j,"targetCoarse":target,
                "grains":receipts,"backupSlot":backup,"backupSeed":bid.id,"backupParent":bid.parent,"backupGrain":[bg.born,u32::from(bg.water),u32::from(bg.energy)],
                "backupCoarse":backup_cell,"bankStockBefore":stock,"bankStockAfter":self.bank.totals(),"actualWholeMineralPaid":1}));
        }
        true
    }
    fn bite(&mut self,u:&mut Universe,i:usize,p:Pos)->bool{
        let h=u.height as usize;let j=grid(p,h);
        if u.cells[i].species!=Species::Mite||((i/h).abs_diff(j/h)+(i%h).abs_diff(j%h))!=1{return false;}
        let Some(g)=self.bank.grains.get(&p).copied()else{return false;};
        let before=u.cells[i];
        // Quarter meals transfer no mineral. A hydrated mite that already
        // meets the actual existing 72E brood energy reserve does not
        // consume a real grain merely to top up that energy. All mineral
        // needs, coarse foods, thirst handling, brood and other feeding
        // remain original. This option is OFF unless explicitly selected.
        #[cfg(feature="physical-quarter-mite-paid-need")]
        if before.ra>=72&&water(before.rb)>0{
            #[cfg(test)] if let Some(id)=self.ids.get(&p){
                let t=u.life_trial.as_ref().expect("actual optional refusal witness");
                let mite=t.positions[i].expect("actual neighboring mote");
                assert_eq!(t.records[mite].species,Species::Mite);
                assert_eq!(t.records[id.id].species,Species::Seed);
                assert!(t.records[id.id].finish.is_none());
                self.need_refusals.push((id.id,id.parent,mite,u.simulation_ticks,i,before,p,g.energy,g.water,g.born));
            }
            return false;
        }
        #[cfg(feature="physical-quarter-exposed-paid-husk-mineral")]
        if self.exposed_paid_husk_mineral(u,i,p){return true;}
        #[cfg(feature="physical-quarter-complete-paid-grain-mineral")]
        if self.complete_paid_grain_mineral(u,i,p){return true;}
        self.bite_single_paid_grain(u,i,p,g);
        true
    }
    fn bite_single_paid_grain(&mut self,u:&mut Universe,i:usize,p:Pos,g:Grain){
        let before=u.cells[i];
        let dw=g.water.min(MAX_WATER-water(before.rb));
        u.cells[i].rb=pack(water(before.rb)+dw,nutrient(before.rb));
        // Historical actual quarter meal was 7 energy, never a full 30E/1N meal.
        u.cells[i].ra=before.ra.saturating_add(g.energy.min(7)).min(100);
        let id=self.end(u,p,g,Outcome::Eaten,g.water-dw);
        self.genuine_eaten+=1;
        #[cfg(not(test))] let _=id;
        #[cfg(test)]
        if let Some(id)=id{
            self.meal_history.push((id.id,u.simulation_ticks,i,before,u.cells[i],dw,g.energy));
            if self.first_meal.is_none(){self.first_meal=Some(serde_json::json!({"tick":u.simulation_ticks,"seed":id.id,"position":p,"realMiteCell":i,"before":before,"after":u.cells[i],"realWaterTransfer":dw,"actualQuarterHusk":1}));}
        }
        // This is the identical ordinary individual-grain debit.
    }
}
#[cfg(all(test,feature="physical-quarter-mite-ready-plant-appetite"))]
pub(crate) fn record_ready_plant_refusal(u:&mut Universe,i:usize,j:usize){
    // Passive identity receipt only; it never controls feeding or movement.
    if let Some(t)=u.life_trial.as_ref(){
        let mite=t.positions[i].expect("real ready Mite owner");
        let producer=t.positions[j].expect("real unclaimed coarse Plant owner");
        assert_eq!((t.records[mite].species,t.records[producer].species),(Species::Mite,Species::Plant));
        assert!(t.records[mite].finish.is_none()&&t.records[producer].finish.is_none());
        let a=u.cells[i];let b=u.cells[j];
        assert!(a.species==Species::Mite&&b.species==Species::Plant&&(72..=79).contains(&a.ra)&&water(a.rb)>0&&nutrient(a.rb)>0);
        assert!(!u.shared_bed.has_claim(j));
        u.test_quarters.ready_plant_refusals.push((mite,producer,u.simulation_ticks,i,j,a,b));
    }
}
fn has_witness(u:&Universe)->bool{
    #[cfg(test)] {u.life_trial.is_some()}
    #[cfg(not(test))] {let _=u;false}
}
pub(crate) fn offer(u:&mut Universe,i:usize,w:u8,n:u8,e:u8)->bool{
    let mode=u.test_quarters.mode;let has_witness=has_witness(u);let free=u.test_quarters.observer_free();
    // This optional dry terminal path retains the existing independently
    // maintained operation proof, normal native stage and actual E/N/W
    // eligibility; every other prior mode keeps its original refusal.
    #[cfg(feature="physical-quarter-paid-dormant-dry-head")]
    let dry=mode==1&&w==0&&n==0&&e>=48&&e<=100&&i<u.cells.len()&&u.cells[i].species==Species::Plant&&u.birth[i]!=0&&
        u.test_quarters.r374_require_operation_edge&&u.test_quarters.r374_prefer_wet_upper_one&&u.test_quarters.independent_runtime_link_decisions&&
        (TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i])&&
        matches!(lifecycle::stage(Species::Plant,u.simulation_ticks,u.birth[i]),Stage::Mature|Stage::Old);
    #[cfg(not(feature="physical-quarter-paid-dormant-dry-head"))] let dry=false;
    if mode==0||(w<mode&&!dry)||(!has_witness&&!free){return false;}
    if free{
        assert!(!has_witness&&mode==1&&u.test_quarters.r374_require_operation_edge&&u.test_quarters.r374_prefer_wet_upper_one);
        #[cfg(feature="physical-plant-operation-links")] assert!(u.test_quarters.independent_runtime_link_decisions);
    }
    let h=u.height as usize;let y=i%h;
    if y+1>=h||u.cells[i].species!=Species::Plant||u.cells[i+1].species!=Species::Plant||
        u.shared_bed.has_claim(i)||u.shared_bed.has_claim(i+1){return false;}
    #[cfg(test)] let parent=if has_witness{crate::lifetime::r361_real_terminal_parent(u,i)}else{None};
    let choice=if u.test_quarters.r374_prefer_wet_upper_one{
        #[cfg(feature="physical-quarter-paid-saturated-min-share")] {funded_quarter_packet_upper_wet_one_saturated_share(w,n,e,u.simulation_ticks,i)}
        #[cfg(all(not(feature="physical-quarter-paid-saturated-min-share"),feature="physical-quarter-paid-wet-min-share"))] {funded_quarter_packet_upper_wet_one_finite_share(w,n,e,u.simulation_ticks,i)}
        #[cfg(not(any(feature="physical-quarter-paid-saturated-min-share",feature="physical-quarter-paid-wet-min-share")))] {funded_quarter_packet_upper_wet_one(w,n,e,u.simulation_ticks,i)}
    }else if u.test_quarters.prefer_upper_paid_head_energy{
        funded_quarter_packet_upper_surplus(w,n,e,u.simulation_ticks,i)
    }else{funded_quarter_packet_policy(w,n,e,u.simulation_ticks,i,u.test_quarters.conserve_paid_head_energy)};
    #[cfg(feature="physical-quarter-paid-dormant-dry-head")]
    let choice=choice.or_else(||if dry{funded_quarter_packet_dormant_dry_head(w,n,e,u.simulation_ticks,i)}else{None});
    let Some(f)=choice else{return false;};
    #[cfg(test)] let mark=u.life_trial.as_ref().and_then(|t|t.r373_direct_vertical_marked(i));
    #[cfg(test)] let graph=if mark==Some(true){None}else{u.life_trial.as_ref().and_then(|t|t.r377_graph_path(i))};
    #[cfg(not(test))] let (mark,graph):(Option<bool>,Option<(u8,[usize;4])>)=(None,None);
    #[cfg(feature="physical-plant-operation-links")]
    let (mark,graph)=if u.test_quarters.independent_runtime_link_decisions{
        // The independent physically populated links select the admission.
        // The old true lifetime graph remains an independent falsifier only.
        let m=Some(u.plant_links.direct(i));let g=if m==Some(true){None}else{u.plant_links.graph_path(i)};
        #[cfg(test)] if has_witness{assert_eq!((m,g),(mark,graph),"independent runtime vs original actual operation proof");}
        u.test_quarters.independent_runtime_link_checks+=1;
        (m,g)
    }else{(mark,graph)};

    #[cfg(test)] let audited_graph=if has_witness{graph.map(|(kind,path)|{
        let t=u.life_trial.as_ref().unwrap();let owners=path.map(|j|t.positions[j]);
        assert!(parent.is_some()&&owners.iter().all(|&o|o==parent),"actual operation graph falsely joined independent owner");
        (kind,path,owners)
    })}else{None};
    if u.test_quarters.r374_require_operation_edge{
        // Direct mark or a bounded operation-derived path; independent ID
        // audits the true owner of the paid packet, never admits a path.
        #[cfg(test)] if has_witness{u.test_quarters.r377_graph_attempts.push(audited_graph);}
        if mark!=Some(true)&&graph.is_none(){return false;}
        #[cfg(test)] if has_witness{assert!(parent.is_some(),"R374 operation proof falsely marked unrelated real owners");}
    }
    #[cfg(test)] if has_witness&&parent.is_none(){return false;}
    if !has_witness{assert!(free);}
    let ps=slots(i,h);let g=std::array::from_fn(|j|Grain{born:u.simulation_ticks,water:f.water[j],energy:f.energy[j]});
    #[cfg(all(test,feature="physical-quarter-paid-dormant-dry-head"))]
    let dry_before=if dry&&has_witness{Some((u.cells[i],u.cells[i+1],u.birth[i],u.temperatures[i],u.simulation_random_state()))}else{None};
    if !u.test_quarters.bank.insert_paid_packet(i,u.width as usize,h,g){return false;}
    #[cfg(test)] let ids=parent.map(|parent|crate::lifetime::r361_allocate_quarters(u,i,parent));
    #[cfg(test)] if let Some(parent)=parent{
        if u.test_quarters.r374_require_operation_edge{if let Some((kind,_))=graph{u.test_quarters.r377_graph_paid.push((u.simulation_ticks,i,parent,kind));}}
    }
    for(j,p)in ps.iter().copied().enumerate(){
        #[cfg(not(test))] let _=(j,p);
        #[cfg(test)] if let (Some(parent),Some(ids))=(parent,ids){assert!(u.test_quarters.ids.insert(p,Identity{id:ids[j],parent}).is_none());}
        u.grass_seed_birth_observation.record(u.simulation_ticks,false);
    }
    if f.residual_water>0{let v=&mut u.test_quarters.bank.husks.entry(ps[0]).or_default().water;*v=v.checked_add(u32::from(f.residual_water)).unwrap();}
    #[cfg(test)] let before=u.cells[i];
    lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);
    u.test_quarters.packets+=1;
    #[cfg(test)] if let (Some(parent),Some(ids))=(parent,ids){
        u.test_quarters.packet_history.push((u.simulation_ticks,i,parent,ids,f.water,f.energy,f.residual_water,f.unused_energy,w,n,e));
        #[cfg(feature="physical-quarter-paid-dormant-dry-head")]
        if let Some((head,lower,stamp,temp,rng))=dry_before{
            let t=u.life_trial.as_ref().unwrap();
            assert!(t.records[parent].finish.is_none()&&t.positions[i+1]==Some(parent));
            assert_eq!(u.cells[i+1],lower);
            let after_rng=u.simulation_random_state();assert_eq!(after_rng,rng);
            assert_eq!((f.water,f.residual_water,f.unused_energy,w,n),([0;4],0,0,0,0));
            let lower_after=u.cells[i+1];
            u.test_quarters.dry_head_history.push(serde_json::json!({
                "tick":u.simulation_ticks,"site":i,"parent":parent,"children":ids,"physicalSlots":ps,
                "oldHeadBefore":head,"lowerBefore":lower,"lowerAfter":lower_after,"headStamp":stamp,"temperature":temp,
                "actualPaidWater":w,"actualPaidReserveMineral":n,"actualPaidEnergy":e,"actualStructuralMineralQuarters":4,
                "actualEnergy":f.energy,"actualWater":f.water,"actualDirectMark":mark==Some(true),"actualGraphPath":graph,
                "actualParentSurvivedSameTrueLower":true,"rngBefore":rng,"rngAfter":after_rng
            }));
        }
        if u.test_quarters.first_packet.is_none(){u.test_quarters.first_packet=Some(serde_json::json!({"tick":u.simulation_ticks,"head":i,"parent":parent,"actualChildIDs":ids,"realHeadBefore":before,"headAfterMaintenanceEnergy":e,"headWater":w,"actualFourPhysicalSlots":ps,"water":f.water,"energy":f.energy,"unusedEnergy":f.unused_energy,"residualWater":f.residual_water,"wholeStructuralMineralToFourRealQuarters":true}));}
    }
    true
}
// Only called after the original mature branch RNG has selected Seed.
// Real coarse structural N stays in the mother; a single actual stored N
// changes into four quarter minerals, one of her available water units and
// finite E48 become the unchanged W1 four E12 allocations.
#[cfg(feature="physical-quarter-rooted-reserve-source")]
fn reserve_root_contact(u:&Universe,i:usize)->Option<(usize,Cell,i16)>{
    let h=u.height as usize;
    if i>=u.cells.len()||u.cells[i].species!=Species::Plant{return None;}
    // Identical actual bottom/side root-contact species as ordinary
    // plant transport, with a real warm and unclaimed bed at action.
    near(i/h,i%h,u.width as usize,h)[..3].iter().flatten().copied()
        .find(|&k|matches!(u.cells[k].species,Species::Soil|Species::Organic)&&u.temperatures[k]>0&&!u.shared_bed.has_claim(k))
        .map(|k|(k,u.cells[k],u.temperatures[k]))
}
#[cfg(feature="physical-quarter-reserve-branch-packet")]
pub(crate) fn offer_reserve_branch(u:&mut Universe,i:usize,j:usize,w:u8,n:u8,e:u8)->bool{
    #[cfg(all(test,feature="physical-quarter-rooted-reserve-source"))]
    let attempt=if has_witness(u)&&u.test_quarters.mode==1{
        let h=u.height as usize;
        let parent=crate::lifetime::r361_actual_reserve_source_parent(u,i).expect("actual existing branch decision owner");
        let direct=u.plant_links.direct(i);let graph=if direct{None}else{u.plant_links.graph_path(i)};
        let linked_below=i%h+1<h&&u.cells[i+1].species==Species::Plant&&!u.shared_bed.has_claim(i+1);
        Some((u.simulation_ticks,i,j,parent,[w,n,e],!u.shared_bed.has_claim(i)&&!u.shared_bed.has_claim(j),linked_below,reserve_root_contact(u,i),direct,graph))
    }else{None};
    let paid=offer_reserve_branch_inner(u,i,j,w,n,e);
    #[cfg(all(test,feature="physical-quarter-rooted-reserve-source"))]
    if let Some((tick,i,j,parent,wne,claims_clear,linked_below,support,direct,graph))=attempt{
        u.test_quarters.reserve_branch_attempts.push((tick,i,j,parent,wne,claims_clear,linked_below,support,direct,graph,paid));
    }
    paid
}
#[cfg(feature="physical-quarter-reserve-branch-packet")]
fn offer_reserve_branch_inner(u:&mut Universe,i:usize,j:usize,w:u8,n:u8,e:u8)->bool{
    let has_witness=has_witness(u);
    let k=&u.test_quarters;
    // The original branch decision already required E77 in generous ecology
    // (E85 otherwise). Permit that exact readiness for the real unchanged
    // E48 packet payment; do not weaken water, mineral or real owner guards.
    let readiness=if cfg!(feature="physical-quarter-reserve-native-energy")&&u.generous_ecology(){77}else{85};
    if k.mode!=1||!k.r374_require_operation_edge||!k.independent_runtime_link_decisions||(!has_witness&&!k.observer_free())||
        w<2||n==0||e<readiness{return false;}
    let h=u.height as usize;let width=u.width as usize;let y=i%h;
    if i>=u.cells.len()||j>=u.cells.len()||u.cells[i].species!=Species::Plant||u.cells[j].species!=Species::Empty||
        !(y>0&&j==i-1||i%h==j%h&&(i/h).abs_diff(j/h)==1)||
        !matches!(lifecycle::stage_at(u,i),Stage::Mature|Stage::Old)||
        u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
    let linked_below=y+1<h&&u.cells[i+1].species==Species::Plant&&!u.shared_bed.has_claim(i+1);
    #[cfg(feature="physical-quarter-rooted-reserve-source")]
    let contact=reserve_root_contact(u,i);
    #[cfg(not(feature="physical-quarter-rooted-reserve-source"))]
    let contact:Option<(usize,Cell,i16)>=None;
    // A separate optional self-funded native side decision spends only the
    // actual living source's own reserves. It removes no maternal tissue,
    // consumes no neighbour and does not create a graph edge/root.
    if !linked_below&&contact.is_none()&&!cfg!(feature="physical-quarter-self-funded-native-branch"){return false;}
    let direct=u.plant_links.direct(i);let graph=if direct{None}else{u.plant_links.graph_path(i)};
    u.test_quarters.independent_runtime_link_checks+=1;
    #[cfg(test)] if has_witness{
        let trial=u.life_trial.as_ref().unwrap();let mark=trial.r373_direct_vertical_marked(i);
        let expected=if mark==Some(true){None}else{trial.r377_graph_path(i)};
        assert_eq!((Some(direct),graph),(mark,expected),"actual reserve branch independent graph versus witness");
    }
    // Keep the previous real operation-link pathway first. A directly
    // rooted living reserve source need not have a second tissue cell.
    // The graph result remains actual (including false/None); do not infer
    // a connection or make up a parent for an unrelated neighbor.
    let own_source_alternative=!(linked_below&&(direct||graph.is_some()));
    let self_funded_alternative=own_source_alternative&&contact.is_none();
    if self_funded_alternative&&!cfg!(feature="physical-quarter-self-funded-native-branch"){return false;}
    #[cfg(test)] let parent=if has_witness{
        let parent=(if own_source_alternative{crate::lifetime::r361_actual_reserve_source_parent(u,i)}
            else{crate::lifetime::r361_real_terminal_parent(u,i)}).expect("actual reserve maternal tissue owner");
        if !own_source_alternative{if let Some((_,path))=graph{
            let t=u.life_trial.as_ref().unwrap();assert!(path.iter().all(|&k|t.positions[k]==Some(parent)));
        }}
        Some(parent)
    }else{None};
    let f=funded_quarter_packet_upper_wet_one(1,0,48,u.simulation_ticks,j).expect("existing actual W1 minimum payment");
    assert_eq!((f.water.iter().copied().sum::<u8>(),f.energy,f.residual_water,f.unused_energy),(1,[12;4],0,0));
    let ps=slots(j,h);let g=std::array::from_fn(|k|Grain{born:u.simulation_ticks,water:f.water[k],energy:f.energy[k]});
    if !u.test_quarters.bank.insert_paid_packet(j,width,h,g){return false;}
    #[cfg(test)] let before=u.cells[i];
    #[cfg(test)] let ids=parent.map(|p|crate::lifetime::r361_allocate_reserve_quarters(u,i,j,p,own_source_alternative));
    // Commit all true source debits, then record actual independent births.
    u.cells[i].ra=e-48;u.cells[i].rb=pack(w-1,n-1);
    lifecycle::clear(u,j);u.marks.write(j);
    for(k,p)in ps.iter().copied().enumerate(){
        #[cfg(not(test))] let _=(k,p);
        #[cfg(test)] if let (Some(parent),Some(ids))=(parent,ids){assert!(u.test_quarters.ids.insert(p,Identity{id:ids[k],parent}).is_none());}
        u.grass_seed_birth_observation.record(u.simulation_ticks,true);
    }
    u.test_quarters.packets+=1;
    #[cfg(test)] if let (Some(parent),Some(ids))=(parent,ids){
        // Unified packet funding row describes the actual placed W1/E48
        // and no retained nutrient reserve in the packet itself. Separate
        // source proof records the genuine source N1 reserve debit.
        u.test_quarters.packet_history.push((u.simulation_ticks,j,parent,ids,f.water,f.energy,0,0,1,0,48));
        u.test_quarters.reserve_branch_history.push((u.simulation_ticks,i,j,parent,ids,before,[w,n,e],u.cells[i],direct,graph));
        #[cfg(feature="physical-quarter-rooted-reserve-source")]
        if own_source_alternative&&!self_funded_alternative{
            let (bed,cell,temp)=contact.unwrap();
            assert_eq!((u.cells[bed],u.temperatures[bed]),(cell,temp));
            u.test_quarters.rooted_reserve_history.push((u.simulation_ticks,i,j,parent,ids,bed,cell,temp));
        }
        #[cfg(feature="physical-quarter-self-funded-native-branch")]
        if self_funded_alternative{
            assert!(contact.is_none()&&!(linked_below&&(direct||graph.is_some())));
            assert_eq!((u.plant_links.direct(i),if direct{None}else{u.plant_links.graph_path(i)}),(direct,graph));
            u.test_quarters.self_funded_reserve_history.push((u.simulation_ticks,i,j,parent,ids,linked_below,direct,graph));
        }
        if u.test_quarters.first_packet.is_none(){
            u.test_quarters.first_packet=Some(serde_json::json!({"tick":u.simulation_ticks,"route":"paid-maternal-reserve-branch","source":i,"target":j,"parent":parent,"actualChildIDs":ids,"sourceBefore":before,"actualPrePaymentWaterNAndEnergy":[w,n,e],"sourceAfter":u.cells[i],"actualFourPhysicalSlots":ps,"water":f.water,"energy":f.energy,"wholeReserveMineralToFourRealQuarters":true}));
        }
    }
    true
}
pub(crate) fn blocks_terminal(u:&Universe,i:usize)->bool{u.test_quarters.mode!=0&&u.test_quarters.density(i,u.height as usize)>0}
pub(crate) fn blocks_whole(u:&Universe,i:usize)->bool{blocks_terminal(u,i)}
pub(crate) fn step(u:&mut Universe){
    if u.test_quarters.mode==0||u.test_quarters.bank.grains.is_empty()&&u.test_quarters.bank.husks.is_empty(){return;}
    let mut k=mem::take(&mut u.test_quarters);k.phase(u);u.test_quarters=k;
}
pub(crate) fn autonomous_bite(u:&mut Universe,i:usize,j:usize)->bool{
    if u.test_quarters.mode==0||u.test_quarters.bank.grains.is_empty(){return false;}
    let Some(p)=slots(j,u.height as usize).iter().copied().find(|p|u.test_quarters.bank.grains.contains_key(p))else{return false;};
    let mut k=mem::take(&mut u.test_quarters);let paid=k.bite(u,i,p);u.test_quarters=k;paid
}

// Redirect only an actually selected, unclaimed coarse Plant bite to an
// already orthogonally reachable crowded paid fine grain, when the same
// animal has real stored mineral but lacks E or hydrated reserve. One
// ordinary individual grain pays its original E/W, never N. At least one
// other genuine living grain in that very cell remains; density cannot yet
// admit the native single-grain root settlement. No extra action/scent/RNG.
#[cfg(all(test,feature="physical-quarter-mite-needed-crowded-grain-instead-plant"))]
thread_local!{
    static NEEDED_FINE_PRODUCER_WITNESS:std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="physical-quarter-mite-needed-crowded-grain-instead-plant"))]
pub(crate) fn begin_needed_fine_producer_witness(){NEEDED_FINE_PRODUCER_WITNESS.with(|r|assert!(r.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="physical-quarter-mite-needed-crowded-grain-instead-plant"))]
pub(crate) fn take_needed_fine_producer_witness()->Vec<serde_json::Value>{NEEDED_FINE_PRODUCER_WITNESS.with(|r|r.borrow_mut().take().unwrap())}
#[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")]
pub(crate) fn paid_needed_crowded_grain_instead_plant(u:&mut Universe,i:usize,j:usize,k:usize,mature:bool)->bool{
    let a=u.cells[i];let producer=u.cells[j];let target=u.cells[k];let h=u.height as usize;
    let (x,y)=(i/h,i%h);
    if u.test_quarters.mode!=1||!u.generous_ecology()||a.species!=Species::Mite||a.ra==0||a.ra>79||nutrient(a.rb)==0||
        !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i])||matches!(lifecycle::stage(Species::Mite,u.simulation_ticks,u.birth[i]),Stage::Expired)||
        producer.species!=Species::Plant||u.shared_bed.has_claim(j)||u.shared_bed.has_claim(k)||
        (x.abs_diff(j/h).max(y.abs_diff(j%h)))!=1||x.abs_diff(k/h)+y.abs_diff(k%h)!=1||
        !matches!(target.species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas){return false;}
    let slots=slots(k,h);
    let mut live=slots.iter().copied().filter_map(|p|u.test_quarters.bank.grains.get(&p).copied().map(|g|(p,g)));
    let Some((p,g))=live.next()else{return false;};drop(live);
    let density=u.test_quarters.density(k,h);if density<2{return false;}
    let dw=g.water.min(MAX_WATER-water(a.rb));let de=g.energy.min(7);
    if !(a.ra<72&&de>0||water(a.rb)==0&&dw>0){return false;}
    #[cfg(test)]
    let witness=(
        u.birth[i],u.birth[j],u.temperatures[i],u.simulation_random_state(),u.test_quarters.bank.totals(),u.test_quarters.genuine_eaten,
        u.life_trial.as_ref().map(|t|{
            let actor=t.positions[i].expect("actual hungry Mite");let owner=t.positions[j].expect("actual selected living producer");
            assert!(t.records[actor].finish.is_none()&&t.records[owner].finish.is_none());
            let id=u.test_quarters.ids[&p];
            let remaining=slots.iter().copied().filter(|&q|q!=p&&u.test_quarters.bank.grains.contains_key(&q)).map(|q|{
                let g=u.test_quarters.bank.grains[&q];let seed=u.test_quarters.ids[&q];
                (q,seed,[g.born,u32::from(g.water),u32::from(g.energy)])
            }).collect::<Vec<_>>();
            (actor,owner,id,remaining)
        })
    );
    // The actual first fine slot and ordinary individual native debit.
    // Existing special husk/group diets require N0, so cannot intercept.
    if !autonomous_bite(u,i,k){return false;}
    #[cfg(test)]{
        let b=u.cells[i];
        assert_eq!((b.ra,b.rb,b.clock),(a.ra.saturating_add(de).min(100),pack(water(a.rb)+dw,nutrient(a.rb)),a.clock));
        assert_eq!((u.cells[j],u.cells[k],u.birth[i],u.birth[j]),(producer,target,witness.0,witness.1));
        assert_eq!(u.simulation_random_state(),witness.3);assert_eq!(u.test_quarters.genuine_eaten,witness.5+1);
        assert_eq!(u.test_quarters.bank.totals(),(witness.4.0-u64::from(dw),witness.4.1));
        assert_eq!(u.test_quarters.density(k,h),density-1);assert!(!u.test_quarters.bank.grains.contains_key(&p));
        if let Some((actor,owner,id,ref remaining))=witness.6{
            let t=u.life_trial.as_ref().unwrap();
            assert_eq!((t.positions[i],t.positions[j]),(Some(actor),Some(owner)));
            assert!(t.records[owner].finish.is_none()&&t.records[actor].finish.is_none());
            assert_eq!(t.records[id.id].finish,Some((u.simulation_ticks,Outcome::Eaten)));
            let mut kept=Vec::new();for &(q,s,g0) in remaining{
                assert_eq!(u.test_quarters.ids.get(&q),Some(&s));let g1=u.test_quarters.bank.grains[&q];
                assert_eq!([g1.born,u32::from(g1.water),u32::from(g1.energy)],g0);
                assert!(t.records[s.id].finish.is_none());
                kept.push(serde_json::json!({"slot":q,"seed":s.id,"parent":s.parent,"grain":g0}));
            }
            assert_eq!(kept.len(),density-1);
            NEEDED_FINE_PRODUCER_WITNESS.with(|r|if let Some(rows)=r.borrow_mut().as_mut(){rows.push(serde_json::json!({
                "tick":u.simulation_ticks,"mite":actor,"producer":owner,"seed":id.id,"seedParent":id.parent,
                "miteSite":i,"producerSite":j,"fineCell":k,"slot":p,"grain":[g.born,u32::from(g.water),u32::from(g.energy)],
                "miteBefore":a,"miteAfter":b,"producerBefore":producer,"producerAfter":u.cells[j],"fineCoarseBefore":target,
                "miteStamp":witness.0,"producerStamp":witness.1,"miteTemperature":witness.2,"matureAtUpdate":mature,
                "densityBefore":density,"densityAfter":u.test_quarters.density(k,h),"remainingGenuineGrains":kept,
                "waterPaid":dw,"energyPaid":de,"storedMineralPaid":0,"bankStockBefore":witness.4,"bankStockAfter":u.test_quarters.bank.totals(),
                "rngBefore":witness.3,"rngAfter":u.simulation_random_state()
            }));});
        }
    }
    #[cfg(not(test))] let _=(p,mature,producer,target);
    true
}

// Existing exact selected fine-grain identity, exposed only to the
// independent test observer. Runtime admission never uses an ID.
#[cfg(all(test,feature="physical-quarter-mite-spare-litter-instead-producer"))]
pub(crate) fn actual_first_selected_quarter_identity(u:&Universe,j:usize)->Option<serde_json::Value>{
    let p=slots(j,u.height as usize).iter().copied().find(|p|u.test_quarters.bank.grains.contains_key(p))?;
    let g=u.test_quarters.bank.grains[&p];let id=u.test_quarters.ids.get(&p)?;
    let t=u.life_trial.as_ref()?;
    assert_eq!(t.records[id.id].species,Species::Seed);assert_eq!(t.records[id.id].parent,Some(id.parent));
    assert!(t.records[id.id].finish.is_none());
    Some(serde_json::json!({"id":id.id,"parent":id.parent,"slot":p,"born":g.born,"water":g.water,"energy":g.energy}))
}
#[cfg(test)]
pub(crate) fn audit(u:&Universe,owned:&mut[[usize;3]]){
    let k=&u.test_quarters;
    assert_eq!(k.ids.len(),k.bank.grains.len());
    for(&p,g)in &k.bank.grains{
        assert!(within(u,p));let id=k.ids[&p];
        let r=&u.life_trial.as_ref().unwrap().records[id.id];
        assert_eq!(r.species,Species::Seed);assert_eq!(r.parent,Some(id.parent));assert_eq!(r.finish,None);
        assert_eq!(crate::lifetime::r361_birth_tick(r),g.born);owned[id.id][0]+=1;
    }
}
pub(crate) fn stock_plus_quarters(u:&Universe)->[u64;2]{
    let coarse=u.ecology_stats();let(w,q)=u.test_quarters.bank.totals();[u64::from(coarse[25])+w,4*u64::from(coarse[26])+q]
}
#[cfg(test)]
pub(crate) fn receipt(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;let(w,q)=k.bank.totals();let words=k.bank.checkpoint(u.width as usize,u.height as usize).unwrap();
    assert_eq!(Bank::decode(&words,u.width as usize,u.height as usize),Some(k.bank.clone()));
    use sha2::{Digest,Sha256};let owned=k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>();
    let physical=format!("{:x}",Sha256::digest(&serde_json::to_vec(&(words,&owned)).unwrap()));
    serde_json::json!({"actualQuarterPhysicalAndIdentitySHA":physical,"actualPaidPackets":k.packets,"actualIndependentPhysicalGrainBirths":k.packets*4,"actualLiveGrains":k.ids.len(),"actualGrainMoves":k.moves,"actualGerminations":k.genuine_germination,"actualMiteQuarterMeals":k.genuine_eaten,"actualQuarterMineralReturned":k.quarter_returned,"actualWaterReturned":k.water_returned,"actualWaterInLayer":w,"actualQuarterMineralInLayer":q,"actualFirstPaidPacket":k.first_packet,"actualFirstPaidGermination":k.first_germination,"actualFirstPaidMiteMeal":k.first_meal})
}

// Pure physical equality/checkpoint, deliberately excludes all optional identity rows.
#[cfg(feature="physical-plant-operation-links")]
pub(crate) fn physical_counters(u:&Universe)->[u64;7]{
    let k=&u.test_quarters;[k.packets,k.moves,k.genuine_germination,k.genuine_eaten,k.quarter_returned,k.water_returned,k.independent_runtime_link_checks]
}
#[cfg(feature="physical-plant-operation-links")]
#[cfg(test)]
pub(crate) fn assert_same_physical(a:&Universe,b:&Universe){
    let (x,y)=(&a.test_quarters,&b.test_quarters);
    assert!(a.life_trial.is_some()&&b.life_trial.is_none()&&!x.observer_free()&&y.observer_free());
    assert_eq!((x.mode,x.conserve_paid_head_energy,x.prefer_upper_paid_head_energy,x.r374_require_operation_edge,x.r374_prefer_wet_upper_one,x.independent_runtime_link_decisions),(y.mode,y.conserve_paid_head_energy,y.prefer_upper_paid_head_energy,y.r374_require_operation_edge,y.r374_prefer_wet_upper_one,y.independent_runtime_link_decisions));
    assert_eq!(x.bank,y.bank,"physical grain and husk bank differs without witness");
    assert_eq!(physical_counters(a),physical_counters(b));
    assert_eq!(x.ids.len(),x.bank.grains.len());
    assert!(y.ids.is_empty()&&y.packet_history.is_empty()&&y.finish_history.is_empty()&&y.rooted_history.is_empty()&&y.meal_history.is_empty()&&y.r377_graph_attempts.is_empty()&&y.r377_graph_paid.is_empty());
    #[cfg(all(test,feature="physical-quarter-paid-dormant-dry-head"))] assert!(y.dry_head_history.is_empty());
    assert!(y.first_packet.is_none()&&y.first_germination.is_none()&&y.first_meal.is_none());
    #[cfg(feature="physical-quarter-supported-density-roll")]
    assert!(y.supported_roll_history.is_empty());
    #[cfg(feature="physical-quarter-exposed-paid-husk-mineral")]
    assert!(y.exposed_husk_mineral_history.is_empty());
    #[cfg(feature="physical-quarter-complete-paid-grain-mineral")]
    assert!(y.complete_paid_grain_mineral_history.is_empty());
    #[cfg(feature="physical-quarter-mite-ready-plant-appetite")]
    assert!(y.ready_plant_refusals.is_empty());
    #[cfg(feature="physical-quarter-reserve-branch-packet")]
    assert!(y.reserve_branch_history.is_empty());
    #[cfg(feature="physical-quarter-rooted-reserve-source")]
    assert!(y.rooted_reserve_history.is_empty()&&y.reserve_branch_attempts.is_empty());
    #[cfg(feature="physical-quarter-self-funded-native-branch")]
    assert!(y.self_funded_reserve_history.is_empty());
}
#[cfg(feature="physical-plant-operation-links")]
#[cfg(test)]
pub(crate) fn physical_snapshot(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;let(w,q)=k.bank.totals();
    let words=k.bank.checkpoint(u.width as usize,u.height as usize).unwrap();
    assert_eq!(Bank::decode(&words,u.width as usize,u.height as usize),Some(k.bank.clone()));
    use sha2::{Digest,Sha256};
    let digest=format!("{:x}",Sha256::digest(&serde_json::to_vec(&words).unwrap()));
    serde_json::json!({"actualPhysicalOnlyBankSHA":digest,"actualBankCheckpointWords":words,"actualPhysicalCounters":physical_counters(u),"actualLiveGrains":k.bank.grains.len(),"actualWaterInLayer":w,"actualQuarterMineralInLayer":q})
}

// Stable exact physical-only Bank and operation-link checkpoint for the research harness.
// The ordinary world's coarse state must already be restored separately; this does not
// register a public save field or reset resources when an old save has no such field.
#[cfg(feature="physical-plant-operation-links")]
fn genuine_observerless_mode(u:&Universe)->bool{
    let k=&u.test_quarters;
    #[cfg(test)] let witness_empty=!has_witness(u)&&k.ids.is_empty()&&k.packet_history.is_empty()&&k.finish_history.is_empty()&&k.rooted_history.is_empty()&&k.meal_history.is_empty()&&k.r377_graph_attempts.is_empty()&&k.r377_graph_paid.is_empty()&&k.first_packet.is_none()&&k.first_germination.is_none()&&k.first_meal.is_none();
    #[cfg(all(test,feature="physical-quarter-supported-density-roll"))]
    let witness_empty=witness_empty&&k.supported_roll_history.is_empty();
    #[cfg(all(test,feature="physical-quarter-exposed-paid-husk-mineral"))]
    let witness_empty=witness_empty&&k.exposed_husk_mineral_history.is_empty();
    #[cfg(all(test,feature="physical-quarter-complete-paid-grain-mineral"))]
    let witness_empty=witness_empty&&k.complete_paid_grain_mineral_history.is_empty();
    #[cfg(all(test,feature="physical-quarter-reserve-branch-packet"))]
    let witness_empty=witness_empty&&k.reserve_branch_history.is_empty();
    #[cfg(all(test,feature="physical-quarter-rooted-reserve-source"))]
    let witness_empty=witness_empty&&k.rooted_reserve_history.is_empty()&&k.reserve_branch_attempts.is_empty();
    #[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
    let witness_empty=witness_empty&&k.self_funded_reserve_history.is_empty();
    #[cfg(all(test,feature="physical-quarter-paid-dormant-dry-head"))]
    let witness_empty=witness_empty&&k.dry_head_history.is_empty();
    #[cfg(not(test))] let witness_empty=true;
    witness_empty&&k.observer_free()&&k.mode==1&&k.independent_runtime_link_decisions&&k.r374_require_operation_edge&&k.r374_prefer_wet_upper_one&&!k.conserve_paid_head_energy&&!k.prefer_upper_paid_head_energy
}
#[cfg(feature="physical-plant-operation-links")]
#[cfg(test)]
pub(crate) fn assert_same_observerless_physical(a:&Universe,b:&Universe){
    assert!(genuine_observerless_mode(a)&&genuine_observerless_mode(b));
    let(x,y)=(&a.test_quarters,&b.test_quarters);
    assert_eq!((x.mode,x.conserve_paid_head_energy,x.prefer_upper_paid_head_energy,x.r374_require_operation_edge,x.r374_prefer_wet_upper_one,x.independent_runtime_link_decisions),(y.mode,y.conserve_paid_head_energy,y.prefer_upper_paid_head_energy,y.r374_require_operation_edge,y.r374_prefer_wet_upper_one,y.independent_runtime_link_decisions));
    assert_eq!(x.bank,y.bank);assert_eq!(physical_counters(a),physical_counters(b));
    assert_eq!(a.plant_links,b.plant_links);
}
#[cfg(feature="physical-plant-operation-links")]
pub(crate) fn stable_observerless_layers(u:&Universe)->Option<(Vec<u32>,Vec<u32>,[u64;7],[u64;2])>{
    if !genuine_observerless_mode(u){return None;}
    let bank=u.test_quarters.bank.checkpoint(u.width as usize,u.height as usize)?;
    let graph=u.plant_links.checkpoint(&u.cells)?;
    Some((bank,graph,physical_counters(u),stock_plus_quarters(u)))
}
#[cfg(feature="physical-plant-operation-links")]
pub(crate) fn restore_observerless_layers(u:&mut Universe,bank_words:&[u32],graph_words:&[u32],counters:[u64;7],expected_stock:[u64;2])->bool{
    if !genuine_observerless_mode(u){return false;}
    let Some(bank)=Bank::decode(bank_words,u.width as usize,u.height as usize)else{return false;};
    let Some(graph)=crate::plant_links::Links::decode_checkpoint(graph_words,u.width as usize,u.height as usize,&u.cells)else{return false;};
    if bank.grains.values().any(|g|g.born>u.simulation_ticks){return false;}
    let Some(births)=counters[0].checked_mul(4)else{return false;};
    let Some(nonliving)=births.checked_sub(bank.grains.len()as u64)else{return false;};
    let Some(known_finished)=counters[2].checked_add(counters[3])else{return false;};
    let(w,q)=bank.totals();
    if known_finished>nonliving||q.checked_add(counters[4])!=Some(births)||counters[6]<counters[0]{return false;}
    let coarse=u.ecology_stats();
    if [u64::from(coarse[25])+w,4*u64::from(coarse[26])+q]!=expected_stock{return false;}
    // All decoding, physical bounds and conserved amounts checked before either layer changes.
    let k=&mut u.test_quarters;k.bank=bank;
    k.packets=counters[0];k.moves=counters[1];k.genuine_germination=counters[2];k.genuine_eaten=counters[3];
    k.quarter_returned=counters[4];k.water_returned=counters[5];k.independent_runtime_link_checks=counters[6];
    u.plant_links=graph;true
}

// One explicit experimental runtime interface. Checkpoint has a separate
// version and exact lengths; does not change any existing browser save.
#[cfg(feature="physical-quarter-bank-runtime")]
pub(crate) fn activate_runtime(u:&mut Universe)->bool{
    if has_witness(u)||u.test_quarters.mode!=0||!u.test_quarters.bank.grains.is_empty()||!u.test_quarters.bank.husks.is_empty(){return false;}
    if u.plant_links.checkpoint(&u.cells).is_none(){return false;}
    let k=&mut u.test_quarters;
    k.mode=1;k.r374_require_operation_edge=true;k.r374_prefer_wet_upper_one=true;
    k.independent_runtime_link_decisions=true;k.observer_free_physics=true;
    true
}
#[cfg(feature="physical-quarter-bank-runtime")]
pub(crate) fn runtime_words(u:&Universe)->Option<Vec<u32>>{
    let (bank,graph,counters,stock)=stable_observerless_layers(u)?;
    let mut words=vec![0x51423101,u32::try_from(bank.len()).ok()?,u32::try_from(graph.len()).ok()?];
    for x in counters.iter().chain(stock.iter()){words.extend_from_slice(&[*x as u32,(*x>>32)as u32]);}
    words.extend_from_slice(&bank);words.extend_from_slice(&graph);
    Some(words)
}
#[cfg(feature="physical-quarter-bank-runtime")]
pub(crate) fn restore_runtime_words(u:&mut Universe,words:&[u32])->bool{
    const HEADER:usize=21;
    if words.len()<HEADER||words[0]!=0x51423101{return false;}
    let Some(bank_end)=HEADER.checked_add(words[1]as usize)else{return false;};
    if bank_end.checked_add(words[2]as usize)!=Some(words.len()){return false;}
    let val=|j|u64::from(words[3+j*2])|(u64::from(words[4+j*2])<<32);
    let counters=std::array::from_fn(|i|val(i));let stock=[val(7),val(8)];
    restore_observerless_layers(u,&words[HEADER..bank_end],&words[bank_end..],counters,stock)
}

#[cfg(test)]
pub(crate) fn final_evidence(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;assert_eq!(k.packet_history.len()as u64,k.packets);assert_eq!(k.rooted_history.len()as u64,k.genuine_germination);assert_eq!(k.meal_history.len()as u64,k.genuine_eaten);
    assert_eq!(k.finish_history.len()+k.ids.len(),k.packet_history.len()*4);
    #[allow(unused_mut)]
    let mut evidence=serde_json::json!({"actualAllPacketFundingRows":k.packet_history,"actualAllQuarterFinishRows":k.finish_history,"actualAllRootedChildReceipts":k.rooted_history,"actualAllActualQuarterMealReceipts":k.meal_history,"actualFinalPhysicalCheckpointWords":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"actualFinalIndependentPhysicalOwnerSlots":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>()});
    #[cfg(feature="physical-quarter-mite-paid-need")]
    {evidence["actualRealPaidNeedRefusals"]=serde_json::json!(&k.need_refusals);}
    #[cfg(feature="physical-quarter-mite-ready-plant-appetite")]
    {evidence["actualReadyPlantRefusalRows"]=serde_json::json!(&k.ready_plant_refusals);}
    #[cfg(feature="physical-quarter-firm-organic-germination")]
    {evidence["actualFirmOrganicRootSupportReceipts"]=serde_json::json!(&k.organic_root_proofs);}
    #[cfg(feature="physical-quarter-reserve-branch-packet")]
    {evidence["actualReserveBranchPacketFundingRows"]=serde_json::json!(&k.reserve_branch_history);}
    #[cfg(feature="physical-quarter-rooted-reserve-source")]
    {
        evidence["actualRootedReserveBranchProofRows"]=serde_json::json!(&k.rooted_reserve_history);
        evidence["actualReserveBranchNativeAttemptRows"]=serde_json::json!(&k.reserve_branch_attempts);
    }
    #[cfg(feature="physical-quarter-self-funded-native-branch")]
    {evidence["actualSelfFundedReserveBranchProofRows"]=serde_json::json!(&k.self_funded_reserve_history);}
    #[cfg(feature="physical-quarter-supported-density-roll")]
    {evidence["actualSupportedDensityRolls"]=serde_json::json!(&k.supported_roll_history);}
    #[cfg(feature="physical-quarter-exposed-paid-husk-mineral")]
    {evidence["actualExposedPaidHuskMineral"]=serde_json::json!(&k.exposed_husk_mineral_history);}
    #[cfg(feature="physical-quarter-complete-paid-grain-mineral")]
    {evidence["actualCompletePaidGrainMineralMeals"]=serde_json::json!(&k.complete_paid_grain_mineral_history);}
    #[cfg(feature="physical-quarter-paid-dormant-dry-head")]
    {evidence["actualDormantDryHeadPacketProofRows"]=serde_json::json!(&k.dry_head_history);}
    evidence
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{lifetime::{self,Trial},scenarios::Scenario};
    use Species::*;
    const DAY:u32=crate::climate::DAY_TICKS;
    fn fixture(seed:u32,w:u8,n:u8,e:u8,separate:bool)->(Scenario,usize,usize,usize){
        fixture_proof(seed,w,n,e,separate,false)
    }
    fn fixture_proof(seed:u32,w:u8,n:u8,e:u8,separate:bool,listen_before_growth:bool)->(Scenario,usize,usize,usize){
        let mut s=Scenario::new(10,9);let(x,y)=(4usize,2usize);let i=s.idx(x,y);let low=i+1;let m=s.idx(x-1,y);
        s.u.seed_initial_simulation(seed);s.set_with(x,y+1,Plant,55,pack(1,0));
        s.set_with(x,y+2,Soil,4,3);s.set_with(x-1,y,Mite,60,pack(1,1));
        s.set_with(7,5,Soil,4,4);s.u.temperatures.fill(18);
        if separate{s.set_with(x,y,Plant,e,pack(w,n));Trial::start(&mut s.u,false);
            if listen_before_growth{
                // Two truly independent known-age plants created at tick0.
                // Old unknown birth=0 is not a known same-age mature plant.
                lifecycle::born(&mut s.u,low);lifecycle::born(&mut s.u,i);
                s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);
            }
        }
        else{Trial::start(&mut s.u,false);
            if listen_before_growth{s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);}
            lifecycle::born(&mut s.u,low);lifetime::grow(&mut s.u,low,i,Plant,false);s.set_with(x,y,Plant,e,pack(w,n));s.u.birth[i]=s.u.birth[low];}
        s.u.temperatures.fill(18);
        let tick=(8*DAY..9*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
        s.u.restore_simulation_ticks(tick);s.u.marks.clear();s.u.generation=s.u.generation.wrapping_add(2);
        (s,i,low,m)
    }
    #[cfg(feature="physical-quarter-paid-wet-min-share")]
    #[test]
    fn actual_wet_minimum_share_real_terminal_ownership_and_paid_bank(){
        let(mut new,mut old,mut refused)=(0u32,0u32,0u32);
        for seed in 1..=16u32{for w in [2u8,3,4,6]{for e in [47u8,48,75,76]{
            let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
            let(x,y)=(4usize,4usize);let host=s.idx(x,y);let head=host-1;
            s.set_with(x,y,Plant,100,pack(3,1));
            s.set_with(x,y-1,Soil,1,w);s.set_with(x,y+1,Soil,4,4);
            s.set_with(x-1,y-1,Wall,0,0);s.set_with(x+1,y-1,Wall,0,0);s.u.temperatures.fill(18);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,host);
            let h=s.h;let t=s.u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
            let before=stock_plus_quarters(&s.u);
            let(mut a,mut n,mut e0)=(3,1,100);assert!(crate::sprout::extend(&mut s.u,host,y,&mut a,&mut n,&mut e0));
            s.u.cells[host].ra=e0;s.u.cells[host].rb=pack(a,n);
            assert_eq!((s.u.cells[head].ra,s.u.cells[head].rb),(36,pack(w,0)));
            // Isolated explicit head-energy fixture, conserving actual available
            // parent and child energy. Full field below uses normal photosynthesis.
            let transfer=e-36;assert!(s.u.cells[host].ra>=transfer);
            s.u.cells[host].ra-=transfer;s.u.cells[head].ra+=transfer;
            assert_eq!(s.u.cells[host].ra+s.u.cells[head].ra,100);
            assert_eq!(stock_plus_quarters(&s.u),before);
            assert!(s.u.plant_links.direct(head));crate::plant_links::audit(&s.u);
            s.u.test_quarters.mode=1;s.u.test_quarters.r374_prefer_wet_upper_one=true;s.u.test_quarters.r374_require_operation_edge=true;
            s.u.test_quarters.independent_runtime_link_decisions=true;
            let prior=s.u.cells.clone();let rng=s.u.simulation_random_state();
            let parent=s.u.life_trial.as_ref().unwrap().positions[host].unwrap();
            let admitted=offer(&mut s.u,head,w,0,e);
            assert_eq!(admitted,e>=48);
            if admitted{
                assert_eq!(s.u.cells[head],EMPTY_CELL);assert_eq!(s.u.cells[host],prior[host]);assert_eq!(s.u.test_quarters.ids.len(),4);
                let grains=slots(head,h).map(|p|s.u.test_quarters.bank.grains[&p]);assert_eq!(grains.iter().map(|x|u16::from(x.energy)).sum::<u16>(),u16::from(e));
                assert!(grains.iter().all(|x|x.energy>=12));
                assert!(s.u.test_quarters.ids.values().all(|id|id.parent==parent));
                assert_eq!(s.u.test_quarters.packets,1);
                if e<76{new+=1;}else{old+=1;}
            }else{
                assert_eq!(s.u.cells,prior);assert!(s.u.test_quarters.ids.is_empty());assert_eq!(s.u.test_quarters.packets,0);refused+=1;
            }
            assert_eq!(s.u.simulation_random_state(),rng);assert_eq!(stock_plus_quarters(&s.u),before);
            crate::plant_links::audit(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}}
        assert_eq!((new,old,refused),(128,64,64));
        println!("ACTUAL_WET_MIN_REAL_PAID newly_paid={} previous_paid={} refused={} real_owner=true material_closed=true",new,old,refused);
    }
    #[cfg(feature="physical-quarter-paid-saturated-min-share")]
    #[test]
    fn actual_saturated_minimum_share_real_terminal_ownership_and_paid_bank(){
        let(mut new,mut old,mut refused)=(0u32,0u32,0u32);
        for seed in 1..=16u32{for w in [2u8,3,4,6]{for e in [47u8,48,75,76]{
            let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
            let(x,y)=(4usize,4usize);let host=s.idx(x,y);let head=host-1;
            s.set_with(x,y,Plant,100,pack(3,1));
            s.set_with(x,y-1,Soil,1,w);s.set_with(x,y+1,Soil,4,4);
            s.set_with(x-1,y-1,Wall,0,0);s.set_with(x+1,y-1,Wall,0,0);s.u.temperatures.fill(18);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,host);
            let h=s.h;let t=s.u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
            let before=stock_plus_quarters(&s.u);
            let(mut a,mut n,mut e0)=(3,1,100);assert!(crate::sprout::extend(&mut s.u,host,y,&mut a,&mut n,&mut e0));
            s.u.cells[host].ra=e0;s.u.cells[host].rb=pack(a,n);
            assert_eq!((s.u.cells[head].ra,s.u.cells[head].rb),(36,pack(w,0)));
            // Isolated explicit head-energy fixture, conserving actual available
            // parent and child energy. Full field below uses normal photosynthesis.
            let transfer=e-36;assert!(s.u.cells[host].ra>=transfer);
            s.u.cells[host].ra-=transfer;s.u.cells[head].ra+=transfer;
            assert_eq!(s.u.cells[host].ra+s.u.cells[head].ra,100);
            assert_eq!(stock_plus_quarters(&s.u),before);
            assert!(s.u.plant_links.direct(head));crate::plant_links::audit(&s.u);
            s.u.test_quarters.mode=1;s.u.test_quarters.r374_prefer_wet_upper_one=true;s.u.test_quarters.r374_require_operation_edge=true;
            s.u.test_quarters.independent_runtime_link_decisions=true;
            let prior=s.u.cells.clone();let rng=s.u.simulation_random_state();
            let parent=s.u.life_trial.as_ref().unwrap().positions[host].unwrap();
            let admitted=offer(&mut s.u,head,w,0,e);
            assert_eq!(admitted,e>=76||(w>=4&&e>=48));
            if admitted{
                assert_eq!(s.u.cells[head],EMPTY_CELL);assert_eq!(s.u.cells[host],prior[host]);assert_eq!(s.u.test_quarters.ids.len(),4);
                let grains=slots(head,h).map(|p|s.u.test_quarters.bank.grains[&p]);assert_eq!(grains.iter().map(|x|u16::from(x.energy)).sum::<u16>(),u16::from(e));
                assert!(grains.iter().all(|x|x.energy>=12));
                assert!(s.u.test_quarters.ids.values().all(|id|id.parent==parent));
                assert_eq!(s.u.test_quarters.packets,1);
                if e<76{assert_eq!(grains.map(|g|g.water),[1;4]);new+=1;}else{old+=1;}
            }else{
                assert_eq!(s.u.cells,prior);assert!(s.u.test_quarters.ids.is_empty());assert_eq!(s.u.test_quarters.packets,0);refused+=1;
            }
            assert_eq!(s.u.simulation_random_state(),rng);assert_eq!(stock_plus_quarters(&s.u),before);
            crate::plant_links::audit(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}}
        assert_eq!((new,old,refused),(64,64,128));
        println!("ACTUAL_SAT_MIN_REAL_PAID newly_paid={} previous_paid={} refused={} real_owner=true material_closed=true",new,old,refused);
    }
    #[cfg(feature="physical-quarter-paid-saturated-min-share")]
    #[test]
    fn actual_dormant_dry_head_original_native_terminal_pairs(){
        use crate::SandApi;
        let enabled=cfg!(feature="physical-quarter-paid-dormant-dry-head");
        let mut rows=Vec::new();let(mut dry_paid,mut prior_paid)=(0,0);
        for seed in 1..=32u32{for mode in 0..17usize{
            let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
            let(x,y)=(4usize,4usize);let host=s.idx(x,y);let head=host-1;
            let separate=mode==10;
            let initial_water:u8=if mode==8{2}else{1};let initial_n:u8=if mode==9{1}else{0};
            s.set_with(x,y,Plant,if separate{64}else{100},pack(3,1));
            s.set_with(x,y-1,if separate{Plant}else{Soil},if separate{36}else{initial_n+1},if separate{pack(initial_water,initial_n)}else{initial_water});
            s.set_with(x,y+1,Soil,4,4);
            s.set_with(x-1,y-1,Wall,0,0);s.set_with(x+1,y-1,Wall,0,0);
            if mode==14{s.set_with(x,y-2,Wall,0,0);}
            s.u.temperatures.fill(18);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,host);
            if separate{lifecycle::born(&mut s.u,head);}
            let h=s.h;let t=s.u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
            let starting=stock_plus_quarters(&s.u);
            if !separate{
                let(mut a,mut n,mut e)=(3,1,100);assert!(crate::sprout::extend(&mut s.u,host,y,&mut a,&mut n,&mut e));s.u.cells[host].ra=e;s.u.cells[host].rb=pack(a,n);
                assert!(s.u.plant_links.direct(head));assert_eq!((s.u.cells[head].ra,s.u.cells[head].rb),(36,pack(initial_water,initial_n)));
            }
            assert_eq!(stock_plus_quarters(&s.u),starting);
            if mode==11{
                // Actual moving the vegetative head invalidates proof and
                // retains the independent true owner. No save reset or
                // invented identity/link.
                s.set_with(x-1,y-1,Empty,0,0);
                let owner=s.u.life_trial.as_ref().unwrap().positions[head];
                let c=s.u.cells[head];SandApi{x:x as i32,y:(y-1)as i32,universe:&mut s.u}.move_to(-1,0,c,false);
                let c=s.u.cells[head-h];SandApi{x:(x-1)as i32,y:(y-1)as i32,universe:&mut s.u}.move_to(1,0,c,false);
                assert_eq!(s.u.life_trial.as_ref().unwrap().positions[head],owner);
                assert!(!s.u.plant_links.direct(head)&&s.u.plant_links.graph_path(head).is_none());
            }
            // Establish actual dry tissue by the original native
            // photosynthetic vapor payment, while holding n and E real.
            if mode!=7&&mode!=8{
                let range=if mode==12{0..4*crate::lifecycle::TICKS_PER_PHASE}else{4*DAY..5*DAY};
                let prep=range.filter(|t|t%8==0).find(|t|{
                    let phase=(*t/8)as usize;
                    crate::botany::transpiration_window(head,phase)&&(phase+x*13)%96!=0
                }).expect("real pre-terminal vapor window");
                // Isolated age/energy fixture, not full-field time or
                // a save restore that would erase real operation links.
                s.u.simulation_ticks=prep;s.u.generation=2;s.u.marks.clear();
                let before=stock_plus_quarters(&s.u);let steam=s.u.cells.iter().filter(|c|c.species==Steam).count();
                crate::botany::step_cell(&mut s.u,x,y-1,100);
                assert_eq!((s.u.cells[head].species,water(s.u.cells[head].rb)),(Plant,0));
                assert_eq!(s.u.cells.iter().filter(|c|c.species==Steam).count(),steam+1);
                assert_eq!(stock_plus_quarters(&s.u),before);
            }
            let day:u32=if mode==5{28}else if mode==12{0}else{8};
            let first=if mode==12{s.u.simulation_ticks+8}else{day*DAY};
            let tick=if mode==13{lifecycle::assigned_limit_ticks(Plant,0)}else{(first..(day+1)*DAY).find(|t|t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap()};
            assert!(tick>=s.u.simulation_ticks);s.u.simulation_ticks=tick;s.u.marks.clear();s.u.generation=2;
            if mode==5{assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Old));}
            if mode==12{assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Young));}
            if mode==13{assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Expired));}
            if !matches!(mode,5|12|13){assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Mature));}
            let target:u8=match mode{0|5=>48,1=>49,2=>60,3=>76,4=>97,6=>47,_=>80};
            let pre=target+if mode==5{2}else{1};
            let total=u16::from(s.u.cells[head].ra)+u16::from(s.u.cells[host].ra);
            assert!(total>=u16::from(pre)&&total-u16::from(pre)<=100);
            // Explicit finite test-only energy distribution, conserved
            // across the two real fixture bodies before native action.
            s.u.cells[head].ra=pre;s.u.cells[host].ra=(total-u16::from(pre))as u8;
            assert_eq!(stock_plus_quarters(&s.u),starting);
            s.u.test_quarters.mode=if mode==15{2}else{1};
            s.u.test_quarters.r374_prefer_wet_upper_one=true;s.u.test_quarters.r374_require_operation_edge=true;
            s.u.test_quarters.independent_runtime_link_decisions=mode!=16;
            let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),
                "trial":u.life_trial,"graph":crate::plant_links::audit(u),"bank":physical_snapshot(u),"stock":stock_plus_quarters(u),"owners":u.test_quarters.ids.iter().map(|(p,v)|(p,v.id,v.parent)).collect::<Vec<_>>()});
            let before=snap(&s.u);
            crate::botany::step_cell(&mut s.u,x,y-1,100);
            let after=snap(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let old=mode==7||mode==8;let yes=enabled&&mode<=5;
            let admitted=old||yes;assert_eq!(s.u.test_quarters.packets,u64::from(admitted),"mode {} seed {}",mode,seed);
            if admitted{
                assert_eq!(s.u.cells[head],EMPTY_CELL);assert_eq!(s.u.test_quarters.ids.len(),4);
                let g=slots(head,h).map(|p|s.u.test_quarters.bank.grains[&p]);assert_eq!(g.iter().map(|v|u16::from(v.energy)).sum::<u16>(),u16::from(target));
                if yes{assert_eq!(g.map(|v|v.water),[0;4]);assert!(g.iter().all(|z|z.energy>=12));dry_paid+=1;}else{prior_paid+=1;}
            }else{
                assert_eq!(s.u.cells[head].species,if mode==13{Organic}else if mode==12||mode==14{Plant}else{Seed});
            }
            assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
            #[cfg(feature="physical-quarter-paid-dormant-dry-head")] let proof=s.u.test_quarters.dry_head_history.clone();
            #[cfg(not(feature="physical-quarter-paid-dormant-dry-head"))] let proof:Vec<serde_json::Value>=Vec::new();
            assert_eq!(proof.len(),usize::from(yes));
            rows.push(serde_json::json!({"seed":seed,"mode":mode,"head":head,"host":host,"targetEnergy":target,"eligible":mode<=5,"dryPaid":yes,"priorPaid":old,"before":before,"after":after,"proof":proof}));
        }}
        assert_eq!(rows.len(),544);assert_eq!((dry_paid,prior_paid),(if enabled{192}else{0},64));
        if let Ok(f)=std::env::var("SAND_DORMANT_DRY_HEAD_CONTROLS"){std::fs::write(f,serde_json::to_vec(&rows).unwrap()).unwrap();}
        println!("ACTUAL_DORMANT_DRY_HEAD enabled={} cases=544 newPaid={} priorPaid=64 nativeTerminal=true",enabled,dry_paid);
    }
    #[cfg(feature="physical-quarter-mite-paid-need")]
    #[test]
    fn actual_physical_quarter_mite_need_boundary_unchanged_payment(){
        let (mut refuse,mut pay)=(0u32,0u32);
        for seed in 1..=32u32{for en in [71u8,72,79]{for w in [0u8,1]{for n in [0u8,1]{
            let(mut s,head,_,mite)=fixture(seed,2,0,90,false);
            s.u.test_quarters.mode=2;s.u.test_quarters.r374_prefer_wet_upper_one=true;
            let stock=stock_plus_quarters(&s.u);
            assert!(offer(&mut s.u,head,2,0,90));assert_eq!(stock_plus_quarters(&s.u),stock);
            s.u.cells[mite].ra=en;s.u.cells[mite].rb=pack(w,n);
            // Explicit finite isolated fixture, not field extra food.
            let stock=stock_plus_quarters(&s.u);let rng=s.u.simulation_random_state();
            let prior=s.u.cells.clone();let bank=s.u.test_quarters.bank.clone();let ids=s.u.test_quarters.ids.clone();let p=slots(head,s.h)[0];
            let grain=bank.grains[&p];let id=ids[&p];
            let ate=autonomous_bite(&mut s.u,mite,head);
            if en>=72&&w>0{
                assert!(!ate);assert_eq!(s.u.cells,prior);assert_eq!(s.u.test_quarters.bank,bank);
                assert_eq!(s.u.test_quarters.ids,ids);assert_eq!(s.u.test_quarters.need_refusals.len(),1);
                assert_eq!(s.u.test_quarters.need_refusals[0].0,id.id);assert_eq!(s.u.test_quarters.genuine_eaten,0);refuse+=1;
            }else{
                assert!(ate);assert!(!s.u.test_quarters.bank.grains.contains_key(&p));assert_eq!(s.u.test_quarters.ids.len(),3);
                assert_eq!(s.u.test_quarters.genuine_eaten,1);assert!(s.u.test_quarters.need_refusals.is_empty());
                let after=s.u.cells[mite];assert_eq!(after.ra,en+grain.energy.min(7));assert_eq!(nutrient(after.rb),n);
                assert_eq!(water(after.rb),w+grain.water.min(MAX_WATER-w));pay+=1;
            }
            assert_eq!(stock_plus_quarters(&s.u),stock);assert_eq!(s.u.simulation_random_state(),rng);
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}}}
        assert_eq!((refuse,pay),(128,256));
        println!("ACTUAL_QUARTER_PAID_NEED refused_already_e72_wet=128 actual_paid_other=256 unchanged_nutrient_and_material=true");
    }
    #[test]
    fn r374_operation_proof_admits_real_paid_packet_or_true_coarse_fallback(){
        let(mut marked_paid,mut true_unmarked,mut distinct,mut fallback,mut unknown_young)=(0u32,0u32,0u32,0u32,0u32);
        for seed in 1..=32u32{
            // Retain the original unknown-age separate fixture as a real
            // negative, not an eligible mature fallback context.
            let (mut z,i,low,_)=fixture(seed,2,0,95,true);
            assert_eq!((z.u.birth[i],z.u.birth[low]),(0,0));
            assert!(matches!(lifecycle::stage_at(&z.u,i),Stage::Young));
            z.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(z.h);
            z.u.test_quarters.mode=2;z.u.test_quarters.r374_require_operation_edge=true;
            let stock=stock_plus_quarters(&z.u);let owner=z.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            step_cell(&mut z.u,4,2,100);
            assert_eq!(z.u.cells[i].species,Plant);assert_eq!(z.u.birth[i],lifecycle::stamp(z.u.simulation_ticks));
            assert!(matches!(lifecycle::stage_at(&z.u,i),Stage::Young));
            assert_eq!(z.u.life_trial.as_ref().unwrap().positions[i],Some(owner));assert_eq!(z.u.test_quarters.packets,0);
            assert_eq!(stock_plus_quarters(&z.u),stock);z.u.life_trial.as_ref().unwrap().audit(&z.u);unknown_young+=1;
            for k in 0..3u8{
            let separate=k==2;let listen=k!=1;
            let(mut a,i,low,_)=fixture_proof(seed,2,0,95,separate,listen);
            let(mut b,j,_,_)=fixture_proof(seed,2,0,95,separate,listen);assert_eq!(i,j);
            if !listen {for s in [&mut a,&mut b]{s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);}}
            for s in [&mut a,&mut b]{s.u.test_quarters.mode=2;s.u.test_quarters.prefer_upper_paid_head_energy=true;s.u.test_quarters.conserve_paid_head_energy=true;}
            b.u.test_quarters.r374_require_operation_edge=true;
            let ta=b.u.life_trial.as_ref().unwrap();assert_eq!(ta.r373_direct_vertical_marked(i),Some(k==0));
            assert_eq!(ta.positions[i]==ta.positions[low],!separate);assert_eq!(b.u.birth[i],b.u.birth[low]);
            assert_eq!(b.u.birth[i],lifecycle::stamp(0));assert!(matches!(lifecycle::stage_at(&b.u,i),Stage::Mature));
            assert!(matches!(lifecycle::stage_at(&a.u,i),Stage::Mature),"known-age mature input mode {k} seed {seed}");
            let stock=stock_plus_quarters(&a.u);assert_eq!(stock,stock_plus_quarters(&b.u));
            let before=b.u.cells.clone();let old_trial=b.u.life_trial.clone();let random=b.u.simulation_random_state();
            assert_eq!(offer(&mut a.u,i,2,0,95),!separate);
            assert_eq!(offer(&mut b.u,i,2,0,95),k==0);
            if k==0{
                assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.test_quarters.bank,b.u.test_quarters.bank);assert_eq!(a.u.test_quarters.ids,b.u.test_quarters.ids);
                assert_eq!(a.u.life_trial,b.u.life_trial);marked_paid+=1;
            }else{
                assert_eq!(b.u.cells,before);assert_eq!(b.u.life_trial,old_trial);assert_eq!(b.u.test_quarters.packets,0);
                assert_eq!(b.u.test_quarters.bank,Bank::default());if separate{distinct+=1;}else{true_unmarked+=1;}
                // Actual normal mature step, not an artificial seed put.
                let head_owner=b.u.life_trial.as_ref().unwrap().positions[i].unwrap();
                step_cell(&mut b.u,4,2,100);assert_eq!(b.u.cells[i].species,Seed);
                let child=b.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert_eq!(b.u.life_trial.as_ref().unwrap().records[child].parent,Some(head_owner));
                assert_eq!(b.u.test_quarters.packets,0);fallback+=1;
            }
            for s in [&a,&b]{assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);}
            assert_eq!(a.u.simulation_random_state(),random);
            if k==0{assert_eq!(b.u.simulation_random_state(),random);}
        }}
        assert_eq!((marked_paid,true_unmarked,distinct,fallback,unknown_young),(32,32,32,64,32));
        println!("R374_ACTUAL_PROOF_GATE paidMarked=32 unmarkedTrueDenied=32 independentSameStampDenied=32 actualCoarseFallback=64 actualUnknownAgeYoungNoSeed=32");
    }
    #[test]
    fn r374_actual_wet_upper_one_paid_root_and_meal(){
        let(mut changed,mut roots,mut meals)=(0usize,0usize,0usize);
        for seed in 1..=32u32{
            // Use actual paid W2, W3 and all upper-W neutral W4.
            for w in [2u8,3,4]{
                let(mut a,i,_,mite)=fixture(seed,w,0,90,false);let(mut b,_,_,_)=fixture(seed,w,0,90,false);
                for s in [&mut a,&mut b]{s.u.test_quarters.mode=2;s.u.test_quarters.conserve_paid_head_energy=true;s.u.test_quarters.prefer_upper_paid_head_energy=true;}
                b.u.test_quarters.r374_prefer_wet_upper_one=true;
                let stock=stock_plus_quarters(&a.u);assert_eq!(stock_plus_quarters(&b.u),stock);
                assert!(offer(&mut a.u,i,w,0,90)&&offer(&mut b.u,i,w,0,90));
                let ps=slots(i,a.h);assert_eq!(a.u.test_quarters.ids,b.u.test_quarters.ids);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
                let old=ps.map(|p|a.u.test_quarters.bank.grains[&p]);let new=ps.map(|p|b.u.test_quarters.bank.grains[&p]);
                assert_eq!(old.map(|g|(g.water,g.born)),new.map(|g|(g.water,g.born)));
                assert_eq!(old.iter().map(|g|g.energy).sum::<u8>(),90);assert_eq!(new.iter().map(|g|g.energy).sum::<u8>(),90);
                if old[0].water!=old[1].water {
                    let wet=if old[0].water==1{0}else{1};let dry=1-wet;
                    assert_eq!((new[wet].energy,new[dry].energy),(old[wet].energy+1,old[dry].energy-1));assert!(new[dry].energy>=19);changed+=1;
                    let q=(14,9);let land=grid(q,a.h);let bed=land+1;
                    let mut ka=mem::take(&mut a.u.test_quarters);let mut kb=mem::take(&mut b.u.test_quarters);
                    ka.move_one(&a.u,ps[wet],q);kb.move_one(&b.u,ps[wet],q);
                    let mut rooted=false;for _ in 0..128{
                        let x=ka.settle(&mut a.u,q,old[wet]);let y=kb.settle(&mut b.u,q,new[wet]);assert_eq!(x,y);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());if x{rooted=true;break;}
                    };assert!(rooted);assert_eq!(b.u.cells[land].ra,a.u.cells[land].ra+1);assert_eq!(a.u.cells[bed],b.u.cells[bed]);assert_eq!(a.u.cells[land].rb,b.u.cells[land].rb);roots+=1;
                    assert!(ka.bite(&mut a.u,mite,ps[dry])&&kb.bite(&mut b.u,mite,ps[dry]));assert_eq!(a.u.cells[mite],b.u.cells[mite]);meals+=1;
                    a.u.test_quarters=ka;b.u.test_quarters=kb;
                }else{assert_eq!(old,new);}
                for s in [&a,&b]{assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);}
            }
        }
        assert_eq!((changed,roots,meals),(32,32,32));
        println!("R374_ACTUAL_WET_ONE actualMixedPackets={changed} paidRootEplus1={roots} identicalActualMiteMeals={meals} totalPairs=96");
    }
    #[test]
    fn actual_paid_packet_current_terminal_bridge_and_neutrals(){
        let mut actual_paid=0;let mut actual_neutral=0;
        for seed in 1..=32u32{for kind in 0..13u8{
            let (w,n,e,mode,separate,paid)=match kind{
                0=>(2,0,76,2,false,true),1=>(3,0,80,2,false,true),2=>(6,0,90,2,false,true),
                3=>(1,0,48,1,false,true),4=>(1,0,91,1,false,true),5=>(0,0,100,1,false,false),
                6=>(1,0,99,2,false,false),7=>(2,1,99,2,false,false),8=>(2,0,75,2,false,false),
                9=>(1,0,47,1,false,false),10=>(2,0,95,2,true,false),11=>(2,0,95,0,false,false),_=>(3,0,95,1,false,true)};
            let (mut s,i,low,_)=fixture(seed,w,n,e,separate);s.u.test_quarters.mode=mode;
            let ledger=stock_plus_quarters(&s.u);let cells=s.u.cells.clone();let rng=s.u.simulation_random_state();let tick=s.u.simulation_ticks;
            let owner=s.u.life_trial.as_ref().unwrap().positions[low].unwrap();
            let prior=s.u.life_trial.clone();assert_eq!(offer(&mut s.u,i,w,n,e),paid);
            assert_eq!(stock_plus_quarters(&s.u),ledger);assert_eq!(s.u.simulation_random_state(),rng);
            if paid{actual_paid+=1;assert_eq!(s.u.cells[i],EMPTY_CELL);assert_eq!(s.u.test_quarters.ids.len(),4);
                let r=s.u.life_trial.as_ref().unwrap();assert_eq!(r.positions[low],Some(owner));assert!(r.records[owner].finish.is_none());
                assert!(s.u.test_quarters.ids.values().all(|id|r.records[id.id].parent==Some(owner)&&lifetime::r361_birth_tick(&r.records[id.id])==tick));
                assert!(blocks_terminal(&s.u,i)&&blocks_whole(&s.u,i));let same=receipt(&s.u);assert!(!offer(&mut s.u,i,w,n,e));assert_eq!(receipt(&s.u),same);
            }else{actual_neutral+=1;assert_eq!(s.u.cells,cells);assert_eq!(s.u.life_trial,prior);assert_eq!(s.u.test_quarters.bank,Bank::default());}
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}
        assert_eq!((actual_paid,actual_neutral),(192,224));
        // Same exact actual current mature terminal admission, no invented
        // source; disabled old arm makes one ordinary Seed, enabled four real
        // smaller paid bodies. Test mode cannot alter source-age gates.
        for seed in 1..=32u32{
            let(mut a,i,low,_)=fixture(seed,2,0,95,false);let(mut b,_,_,_)=fixture(seed,2,0,95,false);b.u.test_quarters.mode=2;
            let before=stock_plus_quarters(&a.u);let owner=a.u.life_trial.as_ref().unwrap().positions[low].unwrap();
            assert!(matches!(lifecycle::stage_at(&a.u,i),Stage::Mature));assert_eq!(before,stock_plus_quarters(&b.u));
            step_cell(&mut a.u,4,2,100);step_cell(&mut b.u,4,2,100);
            assert_eq!(a.u.cells[i].species,Seed);assert_eq!(b.u.cells[i],EMPTY_CELL);assert_eq!(b.u.test_quarters.packets,1);
            for u in [&a.u,&b.u]{assert_eq!(stock_plus_quarters(u),before);let t=u.life_trial.as_ref().unwrap();assert_eq!(t.positions[low],Some(owner));assert!(t.records[owner].finish.is_none());t.audit(u);}
        }
        println!("R361_CURRENT_PAID actualFundingPairs=416 paid=192 neutral=224 fullNativeCurrentTerminalPairs=32");
    }

    #[cfg(feature="physical-plant-operation-links")]
    #[test]
    fn actual_reserve_branch_packets_preserve_native_seed_decision_and_maternal_tissue(){
        fn pair(seed:u32,case:u8,quarter:bool)->(Scenario,usize,usize,usize){
            let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
            s.u.test_generous_ecology=case<6||case==8||case==10;
            let mode=match case{6=>2,7=>0,8=>4,9=>3,10=>5,_=>case};
            let(x,y)=(4usize,3usize);let head=s.idx(x,y);let target=head-1;let host=head+1;
            let w=if mode==1||case==10{1}else{3};let e=if case==8{78}else if mode==2{80}else{95};
            if mode>=4{
                // A real single rooted plant with no inferred connection.
                s.set_with(x,y,Plant,e,pack(w,1));s.set_with(x,y+1,Soil,4,4);
            }else{
                s.set_with(x,y+1,Plant,100,pack(3,1));
                if mode==3{s.set_with(x,y,Plant,e,pack(w,1));}
                else{s.set_with(x,y,Soil,2,w);}
            }
            s.set_with(x,y+2,Soil,4,4);s.set_with(x-1,y,Wall,0,0);s.set_with(x+1,y,Wall,0,0);
            s.u.temperatures.fill(18);if mode==5{s.u.temperatures[host]=0;}
            Trial::start(&mut s.u,false);
            if mode>=4{lifecycle::born(&mut s.u,head);}
            else{lifecycle::born(&mut s.u,host);if mode==3{lifecycle::born(&mut s.u,head);}}
            let h=s.h;let t=s.u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
            let stock=stock_plus_quarters(&s.u);
            if mode<3{
                let(mut a,mut n,mut en)=(3,1,100);assert!(crate::sprout::extend(&mut s.u,host,y+1,&mut a,&mut n,&mut en));
                s.u.cells[host].ra=en;s.u.cells[host].rb=pack(a,n);
                assert_eq!((s.u.cells[head].ra,s.u.cells[head].rb),(36,pack(w,1)));
                let transfer=e-36;assert!(s.u.cells[host].ra>=transfer);s.u.cells[host].ra-=transfer;s.u.cells[head].ra+=transfer;
                assert_eq!(s.u.cells[host].ra+s.u.cells[head].ra,100);
                assert!(s.u.plant_links.direct(head));
            }else{assert!(!s.u.plant_links.direct(head));}
            assert_eq!(stock_plus_quarters(&s.u),stock);
            // Isolated stage control, preserving actual sprout graph.
            let tick=9*DAY+8;s.u.simulation_ticks=tick;s.u.thermal_tick=tick as u8;
            s.u.marks.clear();s.u.generation=s.u.generation.wrapping_add(2);
            assert_eq!((x+(tick/DAY)as usize)%4,1);
            assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Mature));crate::plant_links::audit(&s.u);
            s.u.test_quarters.mode=if quarter{1}else{0};s.u.test_quarters.r374_prefer_wet_upper_one=true;s.u.test_quarters.r374_require_operation_edge=true;s.u.test_quarters.independent_runtime_link_decisions=true;
            (s,head,target,host)
        }
        let(mut paid,mut ordinary,mut non_seed,mut rooted_paid,mut native_energy_paid,mut self_paid)=(0u32,0u32,0u32,0u32,0u32,0u32);let mut native_seed_events=[0u32;11];
        for seed in 1..=256u32{for mode in 0..11u8{
            let(mut a,head,target,host)=pair(seed,mode,false);let(mut b,head2,target2,host2)=pair(seed,mode,true);
            assert_eq!((head,target,host),(head2,target2,host2));assert_eq!(a.u.cells,b.u.cells);
            let stock=stock_plus_quarters(&a.u);assert_eq!(stock_plus_quarters(&b.u),stock);
            let owner=b.u.life_trial.as_ref().unwrap().positions[head].unwrap();
            step_cell(&mut a.u,4,3,100);step_cell(&mut b.u,4,3,100);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            let old_seed=a.u.cells[target].species==Seed;
            if old_seed{native_seed_events[mode as usize]+=1;}
            let expect=old_seed&&((mode==0||mode==7)&&cfg!(feature="physical-quarter-reserve-branch-packet")||
                mode==4&&cfg!(feature="physical-quarter-rooted-reserve-source")||
                (mode==2||mode==8)&&cfg!(feature="physical-quarter-reserve-native-energy")||
                matches!(mode,3|5|9)&&cfg!(feature="physical-quarter-self-funded-native-branch"));
            let total=|u:&Universe|{let v=u.grass_seed_birth_observation();v[1..].chunks_exact(3).fold([0u32;2],|s,r|[s[0]+r[1],s[1]+r[2]])};
            if expect{
                assert_eq!(b.u.test_quarters.packets,1);assert_eq!(b.u.cells[target].species,Empty);
                assert_eq!(b.u.test_quarters.ids.len(),4);assert!(b.u.test_quarters.ids.values().all(|o|o.parent==owner));
                assert_eq!(b.u.cells[head].species,Plant);assert_eq!(b.u.cells[head].rb,a.u.cells[head].rb);
                assert_eq!(b.u.cells[head].ra+18,a.u.cells[head].ra);
                assert_eq!(total(&a.u),[0,1]);assert_eq!(total(&b.u),[0,4]);
                assert_eq!(b.u.life_trial.as_ref().unwrap().positions[head],Some(owner));
                #[cfg(feature="physical-quarter-reserve-branch-packet")]
                assert_eq!(b.u.test_quarters.reserve_branch_history.len(),1);
                if mode==2||mode==8{
                    native_energy_paid+=1;
                    let actual_energy=a.u.cells[head].ra+30;
                    assert_eq!(actual_energy,if mode==8{77}else{79});
                    assert_eq!(b.u.cells[head].ra,actual_energy-48);
                }
                if matches!(mode,3|5|9){
                    self_paid+=1;
                    #[cfg(feature="physical-quarter-self-funded-native-branch")]
                    {
                        assert_eq!(b.u.test_quarters.self_funded_reserve_history.len(),1);
                        assert!(!b.u.plant_links.direct(head)&&b.u.plant_links.graph_path(head).is_none());
                        assert!(reserve_root_contact(&b.u,head).is_none());
                        assert_eq!(a.u.cells[host],b.u.cells[host]);
                        if mode==3||mode==9{
                            let unrelated=b.u.life_trial.as_ref().unwrap().positions[host];
                            assert!(unrelated.is_some()&&unrelated!=Some(owner));
                        }
                    }
                }
                if mode==4||mode==8{
                    rooted_paid+=1;
                    #[cfg(feature="physical-quarter-rooted-reserve-source")]
                    {assert_eq!(b.u.test_quarters.rooted_reserve_history.len(),1);assert!(!b.u.plant_links.direct(head));}
                }
                paid+=1;
            }else{
                assert_eq!(b.u.test_quarters.packets,0);assert!(b.u.test_quarters.ids.is_empty());
                assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
                assert_eq!(total(&a.u),total(&b.u));if old_seed{ordinary+=1;}else{non_seed+=1;}
            }
            for u in [&a.u,&b.u]{assert_eq!(stock_plus_quarters(u),stock);crate::plant_links::audit(u);u.life_trial.as_ref().unwrap().audit(u);}
        }}
        assert!(native_seed_events[..6].iter().all(|&x|x>=8));
        assert_eq!(native_seed_events[6],0,"non-generous low-energy native decisions never select Seed");
        assert!(native_seed_events[7]>0&&native_seed_events[8]>0&&native_seed_events[9]>0&&native_seed_events[10]>0);
        let prior=native_seed_events.iter().sum::<u32>();
        assert_eq!(prior,paid+ordinary);assert_eq!(prior+non_seed,2816);
        let low=if cfg!(feature="physical-quarter-reserve-native-energy"){native_seed_events[2]+native_seed_events[8]}else{0};
        assert_eq!(native_energy_paid,low);
        assert_eq!(rooted_paid,(if cfg!(feature="physical-quarter-rooted-reserve-source"){native_seed_events[4]}else{0})+
            if cfg!(feature="physical-quarter-reserve-native-energy"){native_seed_events[8]}else{0});
        assert_eq!(self_paid,if cfg!(feature="physical-quarter-self-funded-native-branch"){native_seed_events[3]+native_seed_events[5]+native_seed_events[9]}else{0});
        assert_eq!(paid-rooted_paid-self_paid,(if cfg!(feature="physical-quarter-reserve-branch-packet"){native_seed_events[0]+native_seed_events[7]}else{0})+
            if cfg!(feature="physical-quarter-reserve-native-energy"){native_seed_events[2]}else{0});
        println!("ACTUAL_ROOTED_RESERVE_CONTROL native_seed_events={:?} paid={} rooted_paid={} ordinary={} non_seed={} native_energy_paid={} self_paid={} true_owner_and_material_closed=true",native_seed_events,paid,rooted_paid,ordinary,non_seed,native_energy_paid,self_paid);
    }
    #[cfg(feature="physical-plant-operation-links")]
    #[test]
    fn actual_quarter_strong_half_phase_paid_same_day_boundaries(){
        let(mut regular,mut extra,mut refuses)=(0u32,0u32,0u32);
        for seed in 1..=24u32{for mode in 0..7u8{
            let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
            let(x,y)=(4usize,3usize);let head=s.idx(x,y);let host=head+1;
            let w=if mode==2{1}else{3};let e=if mode==6{50}else{95};
            s.set_with(x,y+1,Plant,100,pack(3,1));
            if mode==4{s.set_with(x,y,Plant,e,pack(w,0));}
            else{s.set_with(x,y,Soil,1,w);}
            s.set_with(x,y+2,Soil,4,4);s.set_with(x-1,y,Wall,0,0);s.set_with(x+1,y,Wall,0,0);
            s.u.temperatures.fill(18);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,host);
            if mode==4{lifecycle::born(&mut s.u,head);}
            let h=s.h;let t=s.u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(h);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
            let stock=stock_plus_quarters(&s.u);
            if mode!=4{
                let(mut a,mut n,mut en)=(3,1,100);assert!(crate::sprout::extend(&mut s.u,host,y+1,&mut a,&mut n,&mut en));
                s.u.cells[host].ra=en;s.u.cells[host].rb=pack(a,n);
                assert_eq!((s.u.cells[head].ra,s.u.cells[head].rb),(36,pack(w,0)));
                let transfer=e-36;assert!(s.u.cells[host].ra>=transfer);
                s.u.cells[host].ra-=transfer;s.u.cells[head].ra+=transfer;
                assert_eq!(s.u.cells[host].ra+s.u.cells[head].ra,100);
                assert!(s.u.plant_links.direct(head));
            }else{assert!(!s.u.plant_links.direct(head));}
            assert_eq!(stock_plus_quarters(&s.u),stock);crate::plant_links::audit(&s.u);
            if mode==5{s.set(x,y-1,Stone);}
            let day=if mode==3{9}else{8};
            // The native Scenario does use generous ecology. Read the
            // actual period from the same existing condition as production;
            // do not assume this fixture is the slower non-generous arm.
            let interval=if s.u.generous_ecology(){96}else{192};
            let shift=if mode==1{0}else{interval/2};
            let tick=(day*DAY..(day+1)*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%interval==shift).unwrap();
            assert_eq!(((tick/8)as usize+x*13)%interval,shift);
            // This is an isolated stage-boundary fixture, not an old-save
            // restore or a natural field advance. The old coarse clock
            // restore intentionally resets the independent physical links;
            // preserve the real operation graph established just above.
            s.u.simulation_ticks=tick;s.u.thermal_tick=tick as u8;
            s.u.marks.clear();s.u.generation=s.u.generation.wrapping_add(2);
            assert_eq!(s.u.plant_links.direct(head),mode!=4);
            crate::plant_links::audit(&s.u);
            assert_eq!((x+(tick/DAY)as usize)%4,if mode==3{1}else{0});
            assert!(matches!(lifecycle::stage_at(&s.u,head),Stage::Mature));
            s.u.test_quarters.mode=1;s.u.test_quarters.r374_prefer_wet_upper_one=true;
            s.u.test_quarters.r374_require_operation_edge=true;s.u.test_quarters.independent_runtime_link_decisions=true;
            let stock=stock_plus_quarters(&s.u);let before=s.u.grass_seed_birth_observation();
            // The original observer has not been reset. Use the actual two
            // route totals across its native day buckets, not a single
            // first-day counter from an assumed restored observation.
            let totals=|v:&[u32]|{let mut result=[0u32;2];for row in v[1..].chunks_exact(3){result[0]+=row[1];result[1]+=row[2];}result};
            let owner=s.u.life_trial.as_ref().unwrap().positions[host].unwrap();let cap=s.u.cells[head-1];
            step_cell(&mut s.u,x,y,100);
            let paid=mode==1||(mode==0&&cfg!(feature="physical-quarter-strong-half-phase"));
            let after=s.u.grass_seed_birth_observation();
            if paid{
                assert_eq!(s.u.test_quarters.packets,1);assert_eq!(s.u.cells[head],EMPTY_CELL);
                assert_eq!(s.u.test_quarters.ids.len(),4);assert!(s.u.test_quarters.ids.values().all(|id|id.parent==owner));
                let old=totals(&before);assert_eq!(totals(&after),[old[0]+4,old[1]]);
                if mode==0{extra+=1;}else{regular+=1;}
            }else{
                assert_eq!(s.u.test_quarters.packets,0);assert!(s.u.test_quarters.ids.is_empty());
                assert_ne!(s.u.cells[head].species,Seed);assert_eq!(after,before);
                if mode==5{assert_eq!(s.u.cells[head-1],cap);}
                refuses+=1;
            }
            assert_eq!(stock_plus_quarters(&s.u),stock);crate::plant_links::audit(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}
        if cfg!(feature="physical-quarter-strong-half-phase"){assert_eq!((regular,extra,refuses),(24,24,120));}
        else{assert_eq!((regular,extra,refuses),(24,0,144));}
        println!("ACTUAL_STRONG_HALF_PHASE regular={} extra_paid={} refused={} exact_day=true material_closed=true",regular,extra,refuses);
    }
    #[test]
    fn actual_firm_organic_quarter_root_real_payment_boundaries(){
        let(mut soil_roots,mut organic_roots,mut refuses)=(0u32,0u32,0u32);
        for seed in 1..=24u32{for mode in 0..8u8{
            let(mut s,head,_,_)=fixture(seed,3,0,90,false);
            s.u.test_quarters.mode=2;
            // Explicit finite control terrain, not additional field food.
            let q=(14,9);let land=grid(q,s.h);let bed=land+1;let support=bed+1;
            s.set_with(7,6,Soil,4,4);
            if mode!=0{
                let(w,n)=match mode {2=>(0,2),3=>(2,1),_=>(2,2)};
                s.set_with(7,5,Organic,pack(w,n),0);
            }
            if mode==4{s.set(7,6,Empty);}
            if mode==5{s.u.temperatures[support]=0;}
            if mode==7{s.u.temperatures[bed]=0;}
            let stock=stock_plus_quarters(&s.u);
            assert!(offer(&mut s.u,head,3,0,90));
            assert_eq!(stock_plus_quarters(&s.u),stock);
            let mut k=mem::take(&mut s.u.test_quarters);
            let ps=slots(head,s.h);k.move_one(&s.u,ps[0],q);
            if mode==6{k.move_one(&s.u,ps[1],(15,9));assert_eq!(k.density(land,s.h),2);}
            let g=k.bank.grains[&q];let identity=k.ids[&q];
            let before=s.u.cells.clone();let before_rng=s.u.simulation_random_state();
            let bank=k.bank.clone();let ids=k.ids.clone();
            let expect=mode==0||(mode==1&&cfg!(feature="physical-quarter-firm-organic-germination"));
            if expect{
                assert!((0..128).any(|_|k.settle(&mut s.u,q,g)));
                assert_eq!(k.genuine_germination,1);assert!(!k.ids.contains_key(&q));
                let new=s.u.cells[land];assert_eq!((new.species,new.ra,new.rb),(Plant,g.energy,pack(g.water+1,0)));
                let r=k.rooted_history.last().unwrap();
                assert_eq!((r.0,r.2,r.3,r.4),(identity.id,s.u.simulation_ticks,land,bed));
                assert_eq!(r.5,before[bed]);assert_eq!(r.6,s.u.cells[bed]);
                assert_eq!(s.u.cells[support],before[support]);
                if mode==0{
                    assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(before[bed].ra-1,before[bed].rb-1));
                    soil_roots+=1;
                }else{
                    assert_eq!(s.u.cells[bed].ra,pack(water(before[bed].ra)-1,nutrient(before[bed].ra)-1));
                    assert_eq!(s.u.cells[bed].rb,before[bed].rb);organic_roots+=1;
                    #[cfg(feature="physical-quarter-firm-organic-germination")]
                    {assert_eq!(k.organic_root_proofs.len(),1);assert_eq!(k.organic_root_proofs[0].6,before[support]);}
                }
            }else{
                assert!(!k.settle(&mut s.u,q,g));
                assert_eq!(s.u.cells,before);assert_eq!(k.bank,bank);assert_eq!(k.ids,ids);
                assert_eq!(s.u.simulation_random_state(),before_rng);assert_eq!(k.genuine_germination,0);
                refuses+=1;
            }
            s.u.test_quarters=k;
            assert_eq!(stock_plus_quarters(&s.u),stock);
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }}
        if cfg!(feature="physical-quarter-firm-organic-germination"){
            assert_eq!((soil_roots,organic_roots,refuses),(24,24,144));
        }else{assert_eq!((soil_roots,organic_roots,refuses),(24,0,168));}
        println!("ACTUAL_FIRM_ORGANIC_QUARTER_ROOT soil={} paid_organic={} refused={} real_material_closed=true",soil_roots,organic_roots,refuses);
    }
    #[cfg(feature="physical-quarter-bank-runtime")]
    #[test]
    fn actual_supported_density_roll_paid_native_boundaries(){
        use sha2::{Digest,Sha256};
        let enabled=cfg!(feature="physical-quarter-supported-density-roll");
        let mut rows=Vec::new();let mut paid=0usize;
        let snapshot=|u:&Universe|{
            let k=&u.test_quarters;
            let physical=format!("{:x}",Sha256::digest(serde_json::to_vec(&(&u.cells,&u.birth,&u.temperatures,&u.life_trial)).unwrap()));
            serde_json::json!({"physical":physical,"rng":u.simulation_random_state(),"stock":stock_plus_quarters(u),
                "bank":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"owners":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>(),
                "counters":physical_counters(u)})
        };
        for seed in 1..=32u32{for mode in 0..20usize{
            let right=mode%2==1;let variant=mode/2;
            let mut s=Scenario::new(10,9);s.u.seed_initial_simulation(seed);
            let i=s.idx(4,2);let low=i+1;let tx=if right{5}else{3};let other=if right{3}else{5};
            s.set_with(4,3,Plant,55,pack(1,0));s.set_with(4,4,Soil,4,3);
            s.set_with(3,3,Wall,0,0);s.set_with(5,3,Wall,0,0);s.set_with(other,2,Wall,0,0);
            s.u.temperatures.fill(18);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,low);lifetime::grow(&mut s.u,low,i,Plant,false);
            s.set_with(4,2,Plant,95,pack(2,0));s.u.birth[i]=s.u.birth[low];
            let tick=8*DAY;s.u.restore_simulation_ticks(tick);s.u.test_quarters.mode=2;
            let stock=stock_plus_quarters(&s.u);assert!(offer(&mut s.u,i,2,0,95));
            let ps=slots(i,s.h);let from=ps[usize::from(right)];let far=ps[usize::from(!right)];
            let source_support=(from.0,from.1+1);let far_support=(far.0,far.1+1);
            let to=(if right{from.0+1}else{from.0-1},from.1);let support=(to.0,to.1+1);
            let outside=(if right{to.0+1}else{to.0-1},to.1);
            let mut k=mem::take(&mut s.u.test_quarters);let id=k.ids[&from];let grain=k.bank.grains[&from];
            // Set only the four genuinely paid grains into prescribed
            // packed test positions. These are fixture positions, not
            // claims about any particular field history.
            k.move_one(&s.u,far,support);
            match variant{
                1=>s.set_with(tx,2,Wall,0,0), // real blocked coarse destination
                2=>k.move_one(&s.u,far_support,outside), // 2 to 2, no gradient
                3=>k.move_one(&s.u,far_support,to), // occupied intended destination
                4=>k.move_one(&s.u,support,outside), // original diagonal route available
                5=>k.move_one(&s.u,source_support,outside), // original down available
                6=>s.set_with(other,2,Fire,0,0), // original hard hazard
                7=>s.u.temperatures[i]=-20, // original cold death
                8=>{}, // true original normal grain expiry (exact assigned age)
                9=>{}, // existing older but still viable forty-day grain
                _=>{}
            }
            // Same isolated fixture construction as the existing paid
            // collision/expiry tests: set the coarse fixture clock while
            // its exact paid physical Bank is still held locally, then
            // restore that Bank, not a public live-layer clock reset.
            let target_tick=match variant{
                8=>tick+lifecycle::assigned_limit_ticks(Seed,tick),
                9=>tick+40*DAY,
                _=>tick+8
            };
            for g in k.bank.grains.values(){
                assert_eq!(matches!(lifecycle::stage(Seed,target_tick,lifecycle::stamp(g.born)),Stage::Expired),variant==8,
                    "actual native assigned grain age, seed {} mode {}",seed,mode);
            }
            s.u.restore_simulation_ticks(target_tick);
            s.u.test_quarters=k;
            assert_eq!(stock_plus_quarters(&s.u),stock);
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let before=snapshot(&s.u);
            step(&mut s.u);
            assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let after=snapshot(&s.u);let expected=enabled&&(variant==0||variant==9);
            if variant==8{assert!(s.u.test_quarters.ids.is_empty());assert!(s.u.test_quarters.bank.grains.is_empty());}
            if expected{
                let k=&s.u.test_quarters;
                assert_eq!(k.ids.get(&to),Some(&id));assert_eq!(k.bank.grains.get(&to),Some(&grain));
                assert!(!k.bank.grains.contains_key(&from));assert_eq!((k.density(i,s.h),k.density(grid(to,s.h),s.h)),(2,2));
                assert_eq!(before["physical"],after["physical"]);assert_eq!(before["rng"],after["rng"]);
                assert_eq!(after["counters"][1].as_u64().unwrap(),before["counters"][1].as_u64().unwrap()+1);
                paid+=1;
            }
            #[cfg(feature="physical-quarter-supported-density-roll")]
            assert_eq!(s.u.test_quarters.supported_roll_history.len(),usize::from(expected),"seed {} mode {}",seed,mode);
            rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedNewRoll":expected,"from":from,"to":to,"movedId":id.id,"before":before,"after":after}));
        }}
        assert_eq!(paid,if enabled{128}else{0});assert_eq!(rows.len(),640);
        if let Ok(path)=std::env::var("SAND_SUPPORTED_ROLL_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
        println!("ACTUAL_SUPPORTED_DENSITY_ROLL enabled={} cases=640 paid={} fully_conserved=true",enabled,paid);
    }

    #[cfg(all(feature="physical-quarter-bank-runtime",not(feature="physical-quarter-mite-paid-need"),not(feature="physical-quarter-mite-spare-litter-instead-producer")))]
    #[test]
    fn actual_exposed_paid_husk_mineral_mite_boundaries(){
        let enabled=cfg!(feature="physical-quarter-exposed-paid-husk-mineral");
        let mut rows=Vec::new();let mut paid=0usize;
        for seed in 1..=32u32{for mode in 0..20usize{
            let mut s=Scenario::new(12,10);s.u.seed_initial_simulation(seed);
            let i=s.idx(5,4);let j=s.idx(6,4);let first=s.idx(2,2);let donor_xy=if mode==2{(5,3)}else if mode==17{(3,3)}else{(4,3)};
            let donor_mite=s.idx(donor_xy.0,donor_xy.1);
            let actor=if mode==16{Predator}else{Mite};
            let (e,w,n)=match mode{7=>(75,1,1),8=>(71,1,0),9=>(75,0,0),10=>(80,1,0),_=>(75,1,0)};
            if mode!=11{s.set_with(5,4,actor,e,pack(w,n));}
            s.set_with(donor_xy.0,donor_xy.1,Mite,24,pack(1,0));
            s.set_with(2,3,Plant,55,pack(1,0));s.set_with(6,5,Plant,55,pack(1,0));
            s.set_with(2,4,Soil,4,4);s.set_with(6,6,Soil,4,4);s.set_with(5,5,Wall,0,0);
            match mode{
                4=>s.set_with(4,5,Soil,4,4),
                5=>s.set_with(4,5,Plant,45,pack(1,0)),
                _=>s.set_with(4,5,Wall,0,0)
            }
            if mode==6{s.set_with(4,4,Wall,0,0);}
            s.u.temperatures.fill(18);s.u.test_generous_ecology=mode!=13;
            Trial::start(&mut s.u,false);
            if mode!=11{lifecycle::born(&mut s.u,i);}
            lifecycle::born(&mut s.u,donor_mite);
            if mode==5{let root=s.idx(4,5);lifecycle::born(&mut s.u,root);}
            for head in [first,j]{
                let host=head+1;lifecycle::born(&mut s.u,host);lifetime::grow(&mut s.u,host,head,Plant,false);
                let (x,y)=(head/s.h,head%s.h);s.set_with(x,y,Plant,95,pack(2,0));s.u.birth[head]=s.u.birth[host];
            }
            let tick=if mode==19{lifecycle::assigned_limit_ticks(Mite,0)-1}else{2*DAY};
            s.u.restore_simulation_ticks(tick);
            if mode==11{s.u.paint(5,4,1,Mite);let c=s.u.cells[i].clock;s.u.cells[i]=Cell{species:Mite,ra:e,rb:pack(w,n),clock:c};}
            if mode==12{s.u.temperatures[i]=-2;}
            if mode==18{let k=s.idx(4,4);s.u.temperatures[k]=-5;}
            if mode==11{assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Young));}
            if mode==19{assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Old));}
            s.u.test_quarters.mode=if mode==14{2}else{1};
            let stock=stock_plus_quarters(&s.u);assert!(offer(&mut s.u,first,2,0,95));assert!(offer(&mut s.u,j,2,0,95));
            let a=slots(first,s.h);let mut k=mem::take(&mut s.u.test_quarters);
            // Truly pay the first packet, then use the original low-E
            // donor Mite's four actual quarter bites to create actual
            // shell minerals. Explicit fixture positions only.
            let left=slots(s.idx(4,4),s.h);let up=slots(s.idx(5,3),s.h);let own=slots(i,s.h);let far=slots(s.idx(3,4),s.h);
            let b=if mode==1{[left[0],left[1],up[0],up[1]]}else if mode==2{own}else if mode==17{far}else{left};
            let count=if mode==3{3}else{4};
            for idx in 0..count{
                k.move_one(&s.u,a[idx],b[idx]);assert!(k.bite(&mut s.u,donor_mite,b[idx]));
            }
            s.u.test_quarters=k;assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let target=if mode==15{s.idx(5,5)}else{j};
            let selected=slots(j,s.h)[0];let id=s.u.test_quarters.ids[&selected];let ra=s.u.cells[i];
            let snap=|u:&Universe|{
                let k=&u.test_quarters;
                serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
                    "stock":stock_plus_quarters(u),"bank":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"bankStock":k.bank.totals(),
                    "owners":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>(),"counters":physical_counters(u)})
            };
            let before=snap(&s.u);
            assert_eq!(autonomous_bite(&mut s.u,i,target),mode!=15&&mode!=16,"ordinary selected fine meal action mode {}",mode);
            let after=snap(&s.u);assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let expected=enabled&&mode<=2;
            if expected{
                assert_eq!(s.u.cells[i],Cell{rb:pack(w,1),..ra});
                assert_eq!(s.u.test_quarters.ids.get(&selected),Some(&id));assert!(s.u.life_trial.as_ref().unwrap().records[id.id].finish.is_none());
                assert_eq!(before["rng"],after["rng"]);assert_eq!(before["owners"],after["owners"]);assert_eq!(before["counters"],after["counters"]);
                assert_eq!(before["bankStock"][0],after["bankStock"][0]);
                assert_eq!(before["bankStock"][1].as_u64().unwrap(),after["bankStock"][1].as_u64().unwrap()+4);
                paid+=1;
            }
            #[cfg(feature="physical-quarter-exposed-paid-husk-mineral")]
            assert_eq!(s.u.test_quarters.exposed_husk_mineral_history.len(),usize::from(expected),"seed {} mode {}",seed,mode);
            rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedHuskMineral":expected,"selected":id.id,"actorSite":i,"before":before,"after":after}));
        }}
        assert_eq!(rows.len(),640);assert_eq!(paid,if enabled{96}else{0});
        if let Ok(path)=std::env::var("SAND_EXPOSED_HUSK_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
        println!("ACTUAL_EXPOSED_PAID_HUSK_MINERAL enabled={} cases=640 actualPaid={} realMaterialIdentityRng=true",enabled,paid);
    }

    #[cfg(all(feature="physical-quarter-bank-runtime",not(feature="physical-quarter-mite-paid-need"),not(feature="physical-quarter-exposed-paid-husk-mineral")))]
    #[test]
    fn actual_complete_paid_grain_mineral_mite_boundaries(){
        let enabled=cfg!(feature="physical-quarter-complete-paid-grain-mineral");
        let mut rows=Vec::new();let mut paid=0usize;
        for seed in 1..=32u32{for mode in 0..21usize{
            let mut s=Scenario::new(12,10);s.u.seed_initial_simulation(seed);
            let i=s.idx(5,4);let j=s.idx(6,4);let backup_x=if mode==8{2}else{4};let back=s.idx(backup_x,4);
            let actor=if mode==17{Predator}else{Mite};
            let(e,w,n)=match mode{0=>(44,1,0),1=>(60,2,0),2=>(71,5,0),3=>(43,1,0),4=>(72,1,0),5=>(60,1,1),6=>(60,0,0),_=>(60,1,0)};
            if mode!=11&&mode!=20{s.set_with(5,4,actor,e,pack(w,n));}
            s.set_with(6,5,Plant,55,pack(1,0));s.set_with(backup_x,5,Plant,55,pack(1,0));
            s.set_with(6,6,Soil,4,4);s.set_with(backup_x,6,Soil,4,4);s.set_with(5,5,Wall,0,0);
            s.u.temperatures.fill(18);s.u.test_generous_ecology=mode!=13;
            Trial::start(&mut s.u,false);
            if mode!=11&&mode!=20{lifecycle::born(&mut s.u,i);}
            for head in [j,back]{
                let host=head+1;lifecycle::born(&mut s.u,host);lifetime::grow(&mut s.u,host,head,Plant,false);
                let(x,y)=(head/s.h,head%s.h);s.set_with(x,y,Plant,95,pack(2,0));s.u.birth[head]=s.u.birth[host];
            }
            let tick=if mode==16{lifecycle::assigned_limit_ticks(Mite,0)-9}else{2*DAY};
            s.u.restore_simulation_ticks(tick);
            if mode==11{s.u.paint(5,4,1,Mite);let clock=s.u.cells[i].clock;s.u.cells[i]=Cell{species:Mite,ra:e,rb:pack(w,n),clock};}
            if mode==12{s.u.temperatures[i]=-2;}
            s.u.test_quarters.mode=if mode==14{2}else{1};
            let paid_stock=stock_plus_quarters(&s.u);assert!(offer(&mut s.u,j,2,0,95));assert!(offer(&mut s.u,back,2,0,95));assert_eq!(stock_plus_quarters(&s.u),paid_stock);
            let ps=slots(j,s.h);let bs=slots(back,s.h);let mut k=mem::take(&mut s.u.test_quarters);
            if mode==7{let free=slots(s.idx(8,2),s.h)[0];k.move_one(&s.u,ps[3],free);}
            if mode==9{s.set_with(backup_x,4,Wall,0,0);}
            if mode==10{s.set_with(6,4,Wall,0,0);}
            if mode==19{let diagonal=slots(s.idx(4,3),s.h);for(a,b)in bs.iter().copied().zip(diagonal.iter().copied()){k.move_one(&s.u,a,b);}}
            if mode==20{
                // Preserve actual paid grain ages, while the actual Mite
                // is independently created two days before their normal
                // assigned expiry. Only standalone test time setup here.
                let expire=tick+lifecycle::assigned_limit_ticks(Seed,tick);
                s.u.restore_simulation_ticks(expire-2*DAY);
                s.u.paint(5,4,1,Mite);let clock=s.u.cells[i].clock;s.u.cells[i]=Cell{species:Mite,ra:e,rb:pack(w,n),clock};
                s.u.restore_simulation_ticks(expire);
                assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Mature));
                assert!(matches!(lifecycle::stage(Seed,s.u.simulation_ticks,lifecycle::stamp(k.bank.grains[&ps[0]].born)),lifecycle::Stage::Expired));
            }else if mode!=15{s.u.restore_simulation_ticks(tick+8);}
            if mode==16{assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Old));}
            if mode==11{assert!(matches!(lifecycle::stage_at(&s.u,i),lifecycle::Stage::Young));}
            let ids=ps.iter().filter_map(|q|k.ids.get(q).map(|d|d.id)).collect::<Vec<_>>();
            let prior_mite=s.u.cells[i];s.u.test_quarters=k;
            let stock=stock_plus_quarters(&s.u);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let target=if mode==18{s.idx(5,3)}else{j};
            let snap=|u:&Universe|{let k=&u.test_quarters;serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
                "stock":stock_plus_quarters(u),"bank":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"bankStock":k.bank.totals(),
                "owners":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>(),"counters":physical_counters(u)})};
            let before=snap(&s.u);
            assert_eq!(autonomous_bite(&mut s.u,i,target),mode!=17&&mode!=18);
            let after=snap(&s.u);assert_eq!(stock_plus_quarters(&s.u),stock);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            let expected=enabled&&mode<=2;
            if expected{
                assert_eq!(s.u.cells[i].ra,prior_mite.ra+28);assert_eq!(nutrient(s.u.cells[i].rb),1);
                assert_eq!(before["rng"],after["rng"]);assert_eq!(s.u.test_quarters.bank.grains.len(),4);
                assert_eq!(before["bankStock"][1].as_u64().unwrap(),after["bankStock"][1].as_u64().unwrap()+4);
                assert_eq!(after["counters"][3].as_u64().unwrap(),before["counters"][3].as_u64().unwrap()+4);
                for &id in &ids{assert!(matches!(s.u.life_trial.as_ref().unwrap().records[id].finish,Some((_,Outcome::Eaten))));}
                assert!(bs.iter().all(|p|s.u.test_quarters.ids.contains_key(p)));paid+=1;
            }
            #[cfg(feature="physical-quarter-complete-paid-grain-mineral")]
            assert_eq!(s.u.test_quarters.complete_paid_grain_mineral_history.len(),usize::from(expected),"seed {} mode {}",seed,mode);
            rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedCompleteMineralMeal":expected,"targetIDs":ids,"miteSite":i,"before":before,"after":after}));
        }}
        assert_eq!(rows.len(),672);assert_eq!(paid,if enabled{96}else{0});
        if let Ok(path)=std::env::var("SAND_COMPLETE_PAID_GRAIN_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
        println!("ACTUAL_COMPLETE_PAID_GRAIN_MINERAL enabled={} cases=672 actualPaid={} trueStructuralMineralConserved=true",enabled,paid);
    }

    #[cfg(feature="physical-quarter-self-funded-native-branch")]
    #[test]
    fn actual_needed_crowded_fine_seed_instead_plant_native(){
        use crate::{SandApi,EMPTY_CELL};
        let enabled=cfg!(feature="physical-quarter-mite-needed-crowded-grain-instead-plant");
        let mut rows=Vec::new();let mut paid=0usize;
        for seed in 1..=48u32{for mode in 0..21usize{
            let mut s=Scenario::new(12,10);s.u.seed_initial_simulation(seed);
            s.u.cells.fill(Cell{species:Wall,ra:0,rb:0,clock:0});s.u.temperatures.fill(20);
            let i=s.idx(5,4);let plant=s.idx(4,4);let j=s.idx(6,4);let host=j+1;let away=s.idx(7,6);let extra=s.idx(5,3);
            let(e,w,n)=match mode{0=>(60,2,1),1=>(71,5,2),2=>(75,0,1),3=>(44,0,1),4=>(60,2,1),5=>(60,2,1),6=>(63,2,1),7=>(60,2,0),8=>(72,2,1),9=>(75,0,1),17=>(80,2,1),_=>(60,2,1)};
            let actor=if mode==20{Predator}else{Mite};
            if mode==4{s.u.cells[i]=EMPTY_CELL;}else{s.set_with(5,4,actor,e,pack(w,n));}
            if mode==19{s.u.cells[plant]=EMPTY_CELL;}else if mode==13{s.set_with(4,4,Fungus,60,pack(2,1));}else{s.set_with(4,4,Plant,60,pack(2,1));}
            s.set_with(4,5,Soil,4,3);s.set_with(6,5,Plant,55,pack(1,0));s.set_with(6,6,Soil,5,4);
            s.u.cells[away]=EMPTY_CELL;let far=s.idx(9,2);let diagonal=s.idx(6,3);s.u.cells[far]=EMPTY_CELL;s.u.cells[diagonal]=EMPTY_CELL;
            if mode==6{s.set_with(5,3,Plant,64,pack(2,1));}
            if mode==14{s.set_with(4,3,Seed,30,pack(1,1));let vent=s.idx(3,3);s.u.cells[vent]=EMPTY_CELL;s.u.test_shared_bed=true;}
            s.u.test_generous_ecology=mode!=16;
            Trial::start(&mut s.u,false);
            for q in 0..s.u.cells.len(){if matches!(s.u.cells[q].species,Plant|Seed|Mite|Predator|Fungus){lifecycle::born(&mut s.u,q);}}
            lifetime::grow(&mut s.u,host,j,Plant,false);
            let fw=if mode==9{2}else{4};s.set_with(6,4,Plant,95,pack(fw,0));s.u.birth[j]=s.u.birth[host];
            let tick=if mode==5{lifecycle::assigned_limit_ticks(Mite,0)-1200+8}else{2*DAY};
            s.u.restore_simulation_ticks(tick);
            if mode==4{s.u.paint(5,4,1,Mite);assert_eq!(s.u.cells[i].species,Mite);let clock=s.u.cells[i].clock;s.u.cells[i]=Cell{species:Mite,ra:e,rb:pack(w,n),clock};assert!(matches!(lifecycle::stage_at(&s.u,i),Stage::Young));}
            if mode==5{assert!(matches!(lifecycle::stage_at(&s.u,i),Stage::Old));}
            if mode==14{assert!(crate::shared_bed::try_park(&mut s.u,plant-1));assert!(s.u.shared_bed.has_claim(plant));}
            s.u.test_quarters.mode=1;
            let stock=stock_plus_quarters(&s.u);assert!(offer(&mut s.u,j,fw,0,95));assert_eq!(stock_plus_quarters(&s.u),stock);
            // Real paid terminal parent remains the same identity, outside
            // the actor's local coarse food set after one native movement.
            let parent=s.u.cells[host];SandApi{x:6,y:5,universe:&mut s.u}.move_to(1,1,parent,false);
            assert_eq!(s.u.cells[host].species,Empty);
            let ps=slots(j,s.h);let distant=slots(s.idx(9,2),s.h);let diag=slots(s.idx(6,3),s.h);
            let mut k=mem::take(&mut s.u.test_quarters);
            match mode{
                9=>{let wet=ps.iter().copied().filter(|p|k.bank.grains[p].water>0).collect::<Vec<_>>();
                    assert!(!wet.is_empty());for(a,b)in wet.iter().copied().zip(distant.iter().copied()){k.move_one(&s.u,a,b);}
                    assert!(k.density(j,s.h)>=2);assert!(ps.iter().filter_map(|p|k.bank.grains.get(p)).all(|g|g.water==0));},
                10=>for(a,b)in ps[1..].iter().copied().zip(distant.iter().copied()){k.move_one(&s.u,a,b);},
                11=>for(a,b)in ps.iter().copied().zip(diag.iter().copied()){k.move_one(&s.u,a,b);},
                12=>s.set_with(6,4,Wall,0,0),
                15=>for(a,b)in ps.iter().copied().zip(distant.iter().copied()){k.move_one(&s.u,a,b);},
                _=>{}
            }
            if mode==2{assert!(k.bank.grains[&ps[0]].water>0);}
            if mode==18{s.u.temperatures[i]=2;}
            s.u.restore_simulation_ticks(tick+8);s.u.test_quarters=k;s.u.generation=2;s.u.marks.clear();
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            #[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")] begin_needed_fine_producer_witness();
            let snap=|u:&Universe|{let k=&u.test_quarters;serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
                "stock":stock_plus_quarters(u),"bank":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"bankStock":k.bank.totals(),
                "owners":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>(),"counters":physical_counters(u),"shared":u.shared_bed.checkpoint()})};
            let before=snap(&s.u);crate::fauna::step(&mut s.u);let after=snap(&s.u);
            assert_eq!(before["stock"],after["stock"]);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            #[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")] let witness=take_needed_fine_producer_witness();
            #[cfg(not(feature="physical-quarter-mite-needed-crowded-grain-instead-plant"))] let witness:Vec<serde_json::Value>=Vec::new();
            let expected=enabled&&mode<=6;assert_eq!(witness.len(),usize::from(expected),"true native selected Plant mode {} seed {}",mode,seed);
            if expected{
                let v=&witness[0];let p=v["producerSite"].as_u64().unwrap()as usize;
                assert!(p==plant||mode==6&&p==extra);assert_eq!(before["cells"][p],after["cells"][p]);
                assert_eq!(before["birth"][p],after["birth"][p]);assert_eq!(s.u.test_quarters.bank.grains.len(),3);
                assert_eq!(after["counters"][3].as_u64().unwrap(),before["counters"][3].as_u64().unwrap()+1);
                assert_eq!(nutrient(s.u.cells[i].rb),n);paid+=1;
            }
            rows.push(serde_json::json!({"seed":seed,"mode":mode,"miteSite":i,"ordinaryPlant":plant,"fineSite":j,"eligible":mode<=6,"applied":expected,"before":before,"after":after,"witness":witness}));
        }}
        assert_eq!(rows.len(),1008);assert_eq!(paid,if enabled{336}else{0});
        if let Ok(path)=std::env::var("SAND_NEEDED_CROWDED_FINE_PRODUCER_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
        println!("ACTUAL_NEEDED_CROWDED_FINE_PRODUCER enabled={} cases=1008 actualPaid={} originalSingleGrainAndLivingProducer=true",enabled,paid);
    }

    #[test]
    fn actual_paid_quarter_collision_food_root_and_husk_material(){
        let(mut roots,mut meals,mut returned)=(0u32,0u32,0u32);
        for seed in 1..=32u32{
            let(mut s,i,_,mite)=fixture(seed,3,0,90,false);s.u.test_quarters.mode=2;let ledger=stock_plus_quarters(&s.u);
            assert!(offer(&mut s.u,i,3,0,90));
            let ps=slots(i,s.h);let a=ps[0];let b=ps[1];let q=(14,9);let land=grid(q,s.h);let bed=land+1;
            assert!(air(&s.u,q));assert_eq!((s.u.cells[bed].species,s.u.cells[bed].ra,s.u.cells[bed].rb),(Soil,4,4));
            let mut k=mem::take(&mut s.u.test_quarters);
            // Full actual distinct quarter movement; no overwrite. A single
            // relocated body is placed at the real clear bed test geometry.
            assert!(!k.bank.move_grain(a,b,s.w,s.h));let old_id=k.ids[&a];k.move_one(&s.u,a,q);assert_eq!(k.ids[&q],old_id);
            let g=k.bank.grains[&q];let paid=(0..128).any(|_|k.settle(&mut s.u,q,g));assert!(paid);roots+=1;
            assert_eq!((s.u.cells[bed].ra,s.u.cells[bed].rb),(3,3));assert_eq!((s.u.cells[land].species,s.u.cells[land].rb),(Plant,pack(g.water+1,0)));
            let e=s.u.cells[mite].ra;let n=nutrient(s.u.cells[mite].rb);assert!(k.bite(&mut s.u,mite,b));meals+=1;
            assert_eq!((s.u.cells[mite].ra,nutrient(s.u.cells[mite].rb)),(e+7,n));assert_eq!(k.ids.len(),2);
            s.u.test_quarters=k;assert_eq!(stock_plus_quarters(&s.u),ledger);s.u.life_trial.as_ref().unwrap().audit(&s.u);
            // Independent genuine packet: 4 actual expired/cold whole
            // quarter identities and their local real husks recombine on a
            // warm neighboring real bed, exactly one full mineral, not four.
            let(mut z,j,_,_)=fixture(seed,2,0,90,false);z.u.test_quarters.mode=2;let ledger=stock_plus_quarters(&z.u);assert!(offer(&mut z.u,j,2,0,90));
            let ps=slots(j,z.h);let qs=slots(z.idx(7,4),z.h);let mut k=mem::take(&mut z.u.test_quarters);
            for(a,b)in ps.iter().copied().zip(qs.iter().copied()){assert!(air(&z.u,b));k.move_one(&z.u,a,b);}
            let soil=z.idx(7,5);let land=z.idx(7,4);z.u.temperatures[land]=-13;
            z.u.restore_simulation_ticks(z.u.simulation_ticks+8);k.phase(&mut z.u);
            assert_eq!(k.ids.len(),0);assert_eq!(k.quarter_returned,4);assert_eq!(z.u.cells[soil].ra,5);returned+=1;
            z.u.test_quarters=k;assert_eq!(stock_plus_quarters(&z.u),ledger);z.u.life_trial.as_ref().unwrap().audit(&z.u);
        }
        println!("R361_PHYSICAL actualPaidRoots={roots} actualQuarterMeals={meals} actualMineralRecombined={returned}");
        assert_eq!((roots,meals,returned),(32,32,32));
    }
    #[test]
    fn r370_same_real_quarter_root_and_meal_paid_energy_only(){
        let(mut packets,mut roots,mut meals)=(0usize,0usize,0usize);
        for seed in 1..=32u32{
            let(mut a,i,_,mite)=fixture(seed,3,0,90,false);let(mut b,j,_,mite_b)=fixture(seed,3,0,90,false);
            assert_eq!((i,mite),(j,mite_b));
            a.u.test_quarters.mode=2;b.u.test_quarters.mode=2;b.u.test_quarters.conserve_paid_head_energy=true;
            let ledger=stock_plus_quarters(&a.u);assert_eq!(stock_plus_quarters(&b.u),ledger);
            assert!(offer(&mut a.u,i,3,0,90)&&offer(&mut b.u,i,3,0,90));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            assert_eq!(a.u.test_quarters.ids,b.u.test_quarters.ids);
            let ps=slots(i,a.h);
            for p in ps{
                let x=a.u.test_quarters.bank.grains[&p];let y=b.u.test_quarters.bank.grains[&p];
                assert_eq!((x.born,x.water),(y.born,y.water));assert_eq!(x.energy,19);assert!((22..=23).contains(&y.energy));
            }
            assert_eq!(b.u.test_quarters.bank.grains.values().map(|g|g.energy).sum::<u8>(),90);
            packets+=1;
            let q=(14,9);let land=grid(q,a.h);let bed=land+1;let source=ps[0];let eaten=ps[1];
            let mut ka=mem::take(&mut a.u.test_quarters);let mut kb=mem::take(&mut b.u.test_quarters);
            ka.move_one(&a.u,source,q);kb.move_one(&b.u,source,q);assert_eq!(ka.ids[&q],kb.ids[&q]);
            let ga=ka.bank.grains[&q];let gb=kb.bank.grains[&q];
            let mut rooted=false;for _ in 0..128{
                let x=ka.settle(&mut a.u,q,ga);let y=kb.settle(&mut b.u,q,gb);assert_eq!(x,y);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
                if x{rooted=true;break;}
            }
            assert!(rooted);assert_eq!(a.u.cells[bed],b.u.cells[bed]);
            assert_eq!((a.u.cells[bed].ra,a.u.cells[bed].rb),(3,3));
            assert_eq!((a.u.cells[land].species,a.u.cells[land].ra,a.u.cells[land].rb),(Plant,ga.energy,pack(ga.water+1,0)));
            assert_eq!((b.u.cells[land].species,b.u.cells[land].ra,b.u.cells[land].rb),(Plant,gb.energy,pack(gb.water+1,0)));
            roots+=1;
            let pre=a.u.cells[mite];assert_eq!(pre,b.u.cells[mite]);
            assert!(ka.bite(&mut a.u,mite,eaten)&&kb.bite(&mut b.u,mite,eaten));
            assert_eq!(a.u.cells[mite],b.u.cells[mite]);assert_eq!(a.u.cells[mite].ra,pre.ra+7);meals+=1;
            a.u.test_quarters=ka;b.u.test_quarters=kb;
            for u in [&a.u,&b.u]{assert_eq!(stock_plus_quarters(u),ledger);u.life_trial.as_ref().unwrap().audit(u);}
        }
        assert_eq!((packets,roots,meals),(32,32,32));
        println!("R370_NATIVE_PAIRED_PAID_ENERGY actualPackets={packets} trueRootEnergyIncrease={roots} sameActualMiteMeal={meals} sameRngAndRealWaterMineral=true");
    }
    #[test]
    fn r372_actual_upper_and_lower_root_tradeoff_same_paid_packet(){
        let(mut packets,mut high,mut low,mut meals)=(0usize,0usize,0usize,0usize);
        for seed in 1..=32u32{for slot in [0usize,2usize]{
            let(mut a,i,_,mite)=fixture(seed,3,0,90,false);let(mut b,j,_,mite_b)=fixture(seed,3,0,90,false);
            assert_eq!((i,mite),(j,mite_b));
            a.u.test_quarters.mode=2;b.u.test_quarters.mode=2;
            a.u.test_quarters.conserve_paid_head_energy=true;b.u.test_quarters.conserve_paid_head_energy=true;b.u.test_quarters.prefer_upper_paid_head_energy=true;
            let ledger=stock_plus_quarters(&a.u);assert_eq!(stock_plus_quarters(&b.u),ledger);
            assert!(offer(&mut a.u,i,3,0,90)&&offer(&mut b.u,i,3,0,90));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            assert_eq!(a.u.test_quarters.ids,b.u.test_quarters.ids);let ps=slots(i,a.h);
            for (k,p) in ps.iter().copied().enumerate(){
                let x=a.u.test_quarters.bank.grains[&p];let y=b.u.test_quarters.bank.grains[&p];
                assert_eq!((x.born,x.water),(y.born,y.water));assert!((22..=23).contains(&x.energy));
                assert_eq!(y.energy,if k<2{26}else{19});
            }
            for u in [&a.u,&b.u]{assert_eq!(u.test_quarters.bank.grains.values().map(|g|g.energy).sum::<u8>(),90);}
            packets+=1;
            let q=(14,9);let land=grid(q,a.h);let bed=land+1;let source=ps[slot];let eaten=ps[1];
            let mut ka=mem::take(&mut a.u.test_quarters);let mut kb=mem::take(&mut b.u.test_quarters);
            ka.move_one(&a.u,source,q);kb.move_one(&b.u,source,q);assert_eq!(ka.ids[&q],kb.ids[&q]);
            let ga=ka.bank.grains[&q];let gb=kb.bank.grains[&q];
            let mut rooted=false;for _ in 0..128{
                let x=ka.settle(&mut a.u,q,ga);let y=kb.settle(&mut b.u,q,gb);assert_eq!(x,y);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
                if x{rooted=true;break;}
            }
            assert!(rooted);assert_eq!(a.u.cells[bed],b.u.cells[bed]);assert_eq!((a.u.cells[bed].ra,a.u.cells[bed].rb),(3,3));
            assert_eq!((a.u.cells[land].species,a.u.cells[land].ra,a.u.cells[land].rb),(Plant,ga.energy,pack(ga.water+1,0)));
            assert_eq!((b.u.cells[land].species,b.u.cells[land].ra,b.u.cells[land].rb),(Plant,gb.energy,pack(gb.water+1,0)));
            if slot<2{assert!(gb.energy>ga.energy);high+=1;}else{assert!(gb.energy<ga.energy&&gb.energy==19);low+=1;}
            let pre=a.u.cells[mite];assert_eq!(pre,b.u.cells[mite]);
            assert!(ka.bite(&mut a.u,mite,eaten)&&kb.bite(&mut b.u,mite,eaten));assert_eq!(a.u.cells[mite],b.u.cells[mite]);assert_eq!(a.u.cells[mite].ra,pre.ra+7);meals+=1;
            a.u.test_quarters=ka;b.u.test_quarters=kb;
            for u in [&a.u,&b.u]{assert_eq!(stock_plus_quarters(u),ledger);u.life_trial.as_ref().unwrap().audit(u);}
        }}
        assert_eq!((packets,high,low,meals),(64,32,32,64));
        println!("R372_PAIRED_PAID_UPPER packets={packets} actualUpperRootHigherThanEven={high} actualLowerRootLowerThanEvenButLegacy19={low} identicalActualMiteMeals={meals} sameRngWaterMineral=true");
    }
}
