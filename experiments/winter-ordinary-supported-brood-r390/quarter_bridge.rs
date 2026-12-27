//! R361 research-only bridge of the already retained physical four-grain Bank.
//! Bank physical storage is independent of observer identities. No change to
//! default runtime, saves, or ordinary cell physics when this witness is absent.
use super::{quarter_storage::{Bank,Grain,Pos},seed_packet_payment::{funded_quarter_packet_policy,funded_quarter_packet_upper_surplus,funded_quarter_packet_upper_wet_one},quarter_physical_dry_key::physical_local_key};
use super::*;
use crate::{soil,EMPTY_CELL};
use rand::Rng;
use std::{collections::BTreeMap,mem};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Identity { id:usize,parent:usize }
#[derive(Clone,Debug,Default)]
pub(crate) struct Kernel {
    pub(crate) mode:u8, // 0 disabled, 2 ordinary historical W2+; 1 also actual W1 allocation
    pub(crate) r388_mild_sheltered_mite_brood:bool,
    pub(crate) r390_ordinary_support_fallback:bool,
    r388_cold_brood_window_rows:Vec<(u32,usize,usize,Cell,i16,(u8,u8,u8,u8,u8),bool,bool,u16)>,
    r388_cold_paid_birth_rows:Vec<(u32,usize,usize,Cell,Cell,Cell,i16,i16,bool,u16,u16,(usize,usize,Species))>,
    pub(crate) r385_mite_ready_seed_wait:bool,
    pub(crate) r385_measure_seed_appetite:bool,
    r385_wait_events:u64,
    r385_wait_by_pair:BTreeMap<(usize,usize),(u64,u32,u32,Cell,Cell,i16,bool)>,
    r385_seed_eaten:BTreeMap<usize,(usize,u32,Cell,Cell,Cell,i16,u16,bool)>,
    pub(crate) conserve_paid_head_energy:bool, // verified experiment only; original false default
    pub(crate) prefer_upper_paid_head_energy:bool, // verified test-only option; false default
    pub(crate) r374_require_operation_edge:bool, // independent actual proof option; false default
    pub(crate) r374_prefer_wet_upper_one:bool, // already-paid mixed upper E1; false default
    // Optional proof receipts only; defaults remain disabled in Trial.
    r377_graph_attempts:Vec<Option<(u8,[usize;4],[Option<usize>;4])>>,
    r377_graph_paid:Vec<(u32,usize,usize,u8)>,
    bank:Bank,
    ids:BTreeMap<Pos,Identity>,
    pub(crate) packets:u64,
    pub(crate) moves:u64,
    pub(crate) genuine_germination:u64,
    pub(crate) genuine_eaten:u64,
    pub(crate) quarter_returned:u64,
    pub(crate) water_returned:u64,
    packet_history:Vec<(u32,usize,usize,[usize;4],[u8;4],[u8;4],u8,u8,u8,u8,u8)>,
    finish_history:Vec<(usize,usize,u32,Outcome,Pos,u8)>,
    rooted_history:Vec<(usize,usize,u32,usize,usize,Cell,Cell)>,
    meal_history:Vec<(usize,u32,usize,Cell,Cell,u8,u8)>,
    pub(crate) first_packet:Option<serde_json::Value>,
    pub(crate) first_germination:Option<serde_json::Value>,
    pub(crate) first_meal:Option<serde_json::Value>,
}
fn slots(i:usize,h:usize)->[Pos;4]{let (x,y)=((i/h)*2,(i%h)*2);[(x,y),(x+1,y),(x,y+1),(x+1,y+1)]}
fn grid(p:Pos,h:usize)->usize{p.0/2*h+p.1/2}
fn within(u:&Universe,p:Pos)->bool{p.0<2*u.width as usize&&p.1<2*u.height as usize}
fn air(u:&Universe,p:Pos)->bool{within(u,p)&&matches!(u.cells[grid(p,u.height as usize)].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)}
impl Kernel{
    fn density(&self,i:usize,h:usize)->usize{slots(i,h).iter().filter(|p|self.bank.grains.contains_key(p)).count()}
    fn move_one(&mut self,u:&Universe,from:Pos,to:Pos){
        assert!(self.bank.move_grain(from,to,u.width as usize,u.height as usize));
        let id=self.ids.remove(&from).expect("actual distinct moving seed identity");
        assert!(self.ids.insert(to,id).is_none());self.moves+=1;
    }
    fn end(&mut self,u:&mut Universe,p:Pos,g:Grain,cause:Outcome,left_water:u8)->Identity{
        assert_eq!(self.bank.finish_grain(p,left_water),Some(g));
        let id=self.ids.remove(&p).expect("actual physical seed identity");
        let i=grid(p,u.height as usize);
        let cell=Cell{species:Species::Seed,ra:g.energy,rb:pack(g.water,0),clock:u.generation};
        crate::lifetime::r361_finish_quarter(u,id.id,id.parent,i,cell,cause);
        self.finish_history.push((id.id,id.parent,u.simulation_ticks,cause,p,left_water));
        id
    }
    fn settle(&mut self,u:&mut Universe,p:Pos,g:Grain)->bool{
        let h=u.height as usize;let i=grid(p,h);let y=i%h;
        if u.cells[i].species!=Species::Empty||y+1>=h||self.density(i,h)!=1{return false;}
        let j=i+1;let bed=u.cells[j];let t=u.temperatures[i];
        if bed.species!=Species::Soil||bed.ra==0||bed.rb==0||u.temperatures[j]<=0||
            !(TEMP_MIN..=TEMP_MAX).contains(&t)||crate::sprout::cover_blocker(u,i,y)!=0||
            u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
        let chance=if u.generous_ecology(){2}else{4};if u.rng.gen_range(0..chance)!=0{return false;}
        u.cells[j].ra-=1;u.cells[j].rb-=1;
        let id=self.end(u,p,g,Outcome::Germinated,0);
        let child=crate::lifetime::r361_rooted_from_quarter(u,id.id,i);
        lifecycle::born(u,i);u.marks.write(i);u.cells[i]=Cell{species:Species::Plant,ra:g.energy,rb:pack(g.water+1,0),clock:u.generation.wrapping_add(1)};
        u.grass_observation.record(u.simulation_ticks,false);
        self.genuine_germination+=1;self.rooted_history.push((id.id,child,u.simulation_ticks,i,j,bed,u.cells[j]));
        if self.first_germination.is_none(){self.first_germination=Some(serde_json::json!({"tick":u.simulation_ticks,"seed":id.id,"child":child,"parent":id.parent,"physicalQuarterSlot":p,"paidBedIndex":j,"bedBefore":bed,"bedAfter":u.cells[j],"seedWater":g.water,"newPlant":u.cells[i]}));}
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
            if let Some(c)=cause{self.end(u,old,g,c,g.water);continue;}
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
    fn bite(&mut self,u:&mut Universe,i:usize,p:Pos)->bool{
        let h=u.height as usize;let j=grid(p,h);
        if u.cells[i].species!=Species::Mite||((i/h).abs_diff(j/h)+(i%h).abs_diff(j%h))!=1{return false;}
        let Some(g)=self.bank.grains.get(&p).copied()else{return false;};
        let before=u.cells[i];let dw=g.water.min(MAX_WATER-water(before.rb));
        u.cells[i].rb=pack(water(before.rb)+dw,nutrient(before.rb));
        // Historical actual quarter meal was 7 energy, never a full 30E/1N meal.
        u.cells[i].ra=before.ra.saturating_add(g.energy.min(7)).min(100);
        let id=self.end(u,p,g,Outcome::Eaten,g.water-dw);
        self.genuine_eaten+=1;self.meal_history.push((id.id,u.simulation_ticks,i,before,u.cells[i],dw,g.energy));
        if self.first_meal.is_none(){self.first_meal=Some(serde_json::json!({"tick":u.simulation_ticks,"seed":id.id,"position":p,"realMiteCell":i,"before":before,"after":u.cells[i],"realWaterTransfer":dw,"actualQuarterHusk":1}));}
        true
    }
}
pub(crate) fn offer(u:&mut Universe,i:usize,w:u8,n:u8,e:u8)->bool{
    let mode=u.test_quarters.mode;if mode==0||w<mode||u.life_trial.is_none(){return false;}
    let h=u.height as usize;let y=i%h;
    if y+1>=h||u.cells[i].species!=Species::Plant||u.cells[i+1].species!=Species::Plant||
        u.shared_bed.has_claim(i)||u.shared_bed.has_claim(i+1){return false;}
    let parent=crate::lifetime::r361_real_terminal_parent(u,i);
    let choice=if u.test_quarters.r374_prefer_wet_upper_one{
        funded_quarter_packet_upper_wet_one(w,n,e,u.simulation_ticks,i)
    }else if u.test_quarters.prefer_upper_paid_head_energy{
        funded_quarter_packet_upper_surplus(w,n,e,u.simulation_ticks,i)
    }else{funded_quarter_packet_policy(w,n,e,u.simulation_ticks,i,u.test_quarters.conserve_paid_head_energy)};
    let Some(f)=choice else{return false;};
    let mark=u.life_trial.as_ref().unwrap().r373_direct_vertical_marked(i);
    let graph=if mark==Some(true){None}else{u.life_trial.as_ref().unwrap().r377_graph_path(i)};
    let audited_graph=graph.map(|(kind,path)|{
        let t=u.life_trial.as_ref().unwrap();let owners=path.map(|j|t.positions[j]);
        assert!(parent.is_some()&&owners.iter().all(|&o|o==parent),"actual operation graph falsely joined independent owner");
        (kind,path,owners)
    });
    if u.test_quarters.r374_require_operation_edge{
        // Direct mark or a bounded operation-derived path; independent ID
        // audits the true owner of the paid packet, never admits a path.
        u.test_quarters.r377_graph_attempts.push(audited_graph);
        if mark!=Some(true)&&graph.is_none(){return false;}
        assert!(parent.is_some(),"R374 operation proof falsely marked unrelated real owners");
    }
    let Some(parent)=parent else{return false;};
    let ps=slots(i,h);let g=std::array::from_fn(|j|Grain{born:u.simulation_ticks,water:f.water[j],energy:f.energy[j]});
    if !u.test_quarters.bank.insert_paid_packet(i,u.width as usize,h,g){return false;}
    let ids=crate::lifetime::r361_allocate_quarters(u,i,parent);
    if u.test_quarters.r374_require_operation_edge{if let Some((kind,_))=graph{u.test_quarters.r377_graph_paid.push((u.simulation_ticks,i,parent,kind));}}
    for(j,p)in ps.iter().copied().enumerate(){
        assert!(u.test_quarters.ids.insert(p,Identity{id:ids[j],parent}).is_none());
        u.grass_seed_birth_observation.record(u.simulation_ticks,false);
    }
    if f.residual_water>0{let v=&mut u.test_quarters.bank.husks.entry(ps[0]).or_default().water;*v=v.checked_add(u32::from(f.residual_water)).unwrap();}
    let before=u.cells[i];lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);
    u.test_quarters.packets+=1;u.test_quarters.packet_history.push((u.simulation_ticks,i,parent,ids,f.water,f.energy,f.residual_water,f.unused_energy,w,n,e));
    if u.test_quarters.first_packet.is_none(){u.test_quarters.first_packet=Some(serde_json::json!({"tick":u.simulation_ticks,"head":i,"parent":parent,"actualChildIDs":ids,"realHeadBefore":before,"headAfterMaintenanceEnergy":e,"headWater":w,"actualFourPhysicalSlots":ps,"water":f.water,"energy":f.energy,"unusedEnergy":f.unused_energy,"residualWater":f.residual_water,"wholeStructuralMineralToFourRealQuarters":true}));}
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
pub(crate) fn receipt(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;let(w,q)=k.bank.totals();let words=k.bank.checkpoint(u.width as usize,u.height as usize).unwrap();
    assert_eq!(Bank::decode(&words,u.width as usize,u.height as usize),Some(k.bank.clone()));
    use sha2::{Digest,Sha256};let owned=k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>();
    let physical=format!("{:x}",Sha256::digest(&serde_json::to_vec(&(words,&owned)).unwrap()));
    serde_json::json!({"actualQuarterPhysicalAndIdentitySHA":physical,"actualPaidPackets":k.packets,"actualIndependentPhysicalGrainBirths":k.packets*4,"actualLiveGrains":k.ids.len(),"actualGrainMoves":k.moves,"actualGerminations":k.genuine_germination,"actualMiteQuarterMeals":k.genuine_eaten,"actualQuarterMineralReturned":k.quarter_returned,"actualWaterReturned":k.water_returned,"actualWaterInLayer":w,"actualQuarterMineralInLayer":q,"actualFirstPaidPacket":k.first_packet,"actualFirstPaidGermination":k.first_germination,"actualFirstPaidMiteMeal":k.first_meal})
}

pub(crate) fn final_evidence(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;assert_eq!(k.packet_history.len()as u64,k.packets);assert_eq!(k.rooted_history.len()as u64,k.genuine_germination);assert_eq!(k.meal_history.len()as u64,k.genuine_eaten);
    assert_eq!(k.finish_history.len()+k.ids.len(),k.packet_history.len()*4);
    serde_json::json!({"actualAllPacketFundingRows":k.packet_history,"actualAllQuarterFinishRows":k.finish_history,"actualAllRootedChildReceipts":k.rooted_history,"actualAllActualQuarterMealReceipts":k.meal_history,"actualFinalPhysicalCheckpointWords":k.bank.checkpoint(u.width as usize,u.height as usize).unwrap(),"actualFinalIndependentPhysicalOwnerSlots":k.ids.iter().map(|(&p,id)|(p,id.id,id.parent)).collect::<Vec<_>>()})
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

#[cfg(test)]
pub(crate) fn r385_record_ready_seed_wait(u:&mut Universe,i:usize,seed:Cell,seed_owner:Option<usize>,parked:bool){
    let a=u.cells[i];assert_eq!(a.species,Species::Mite);assert_eq!(seed.species,Species::Seed);
    assert!((72..=79).contains(&a.ra)&&water(a.rb)>0&&nutrient(a.rb)>0);
    assert!((TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i]));
    let trial=u.life_trial.as_ref().unwrap();let eater=trial.positions[i].unwrap();let id=seed_owner.unwrap();
    assert_eq!(trial.records[eater].species,Species::Mite);assert_eq!(trial.records[id].species,Species::Seed);
    assert!(trial.records[eater].finish.is_none()&&trial.records[id].finish.is_none());
    let k=&mut u.test_quarters;k.r385_wait_events+=1;
    let e=k.r385_wait_by_pair.entry((eater,id)).or_insert((0,u.simulation_ticks,u.simulation_ticks,a,seed,u.temperatures[i],parked));
    e.0+=1;e.2=u.simulation_ticks;
}

#[cfg(test)]
pub(crate) fn r385_actual_seed_meal_before(u:&Universe,i:usize,j:usize)->Option<(usize,usize,Cell,Cell,i16,u16,bool)>{
    let a=u.cells[i];let b=u.cells[j];
    if !u.test_quarters.r385_measure_seed_appetite||a.species!=Species::Mite||b.species!=Species::Seed{return None;}
    let trial=u.life_trial.as_ref().unwrap();
    let eater=trial.positions[i].unwrap();let id=trial.positions[j].unwrap();
    assert_eq!(trial.records[eater].species,Species::Mite);assert_eq!(trial.records[id].species,Species::Seed);
    assert!(trial.records[id].finish.is_none());
    Some((eater,id,a,b,u.temperatures[i],u.birth[i],matches!(lifecycle::stage_at(u,i),Stage::Mature)))
}

#[cfg(test)]
pub(crate) fn r385_actual_seed_meal_after(u:&mut Universe,i:usize,receipt:(usize,usize,Cell,Cell,i16,u16,bool)){
    let (eater,id,a,b,temp,birth,mature)=receipt;let after=u.cells[i];assert_eq!(after.species,Species::Mite);
    let trial=u.life_trial.as_ref().unwrap();assert_eq!(trial.positions[i],Some(eater));
    assert_eq!(trial.records[id].finish,Some((u.simulation_ticks,crate::lifecycle::Outcome::Eaten)));
    assert_eq!(after.ra,a.ra.saturating_add(30).min(100));
    assert_eq!(water(after.rb),water(a.rb)+water(b.rb).min(MAX_WATER-water(a.rb)));
    assert_eq!(nutrient(after.rb),nutrient(a.rb)+(nutrient(b.rb)+1).min(MAX_RESERVE-nutrient(a.rb)));
    assert!(u.test_quarters.r385_seed_eaten.insert(id,(eater,u.simulation_ticks,a,b,after,temp,birth,mature)).is_none());
}

#[cfg(test)]
pub(crate) fn r385_seed_appetite_receipts(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;let t=u.life_trial.as_ref().unwrap();
    let mut total=0u64;
    let wait=k.r385_wait_by_pair.iter().map(|(&(mite,seed),&(n,first,last,a,b,temp,parked))|{
        total+=n;
        serde_json::json!({"actualMite":mite,"actualSeed":seed,"actualWaitEvents":n,"actualFirstTick":first,"actualLastTick":last,"actualFirstMiteBefore":a,"actualFirstSeedBefore":b,"actualMiteTemp":temp,"actualFirstWasRealParkedSeed":parked,"actualSeedBirth":crate::lifetime::r361_birth_tick(&t.records[seed]),"actualSeedParent":t.records[seed].parent,"actualSeedFinish":t.records[seed].finish})
    }).collect::<Vec<_>>();
    assert_eq!(total,k.r385_wait_events);
    let meals=k.r385_seed_eaten.iter().map(|(&seed,&(mite,tick,a,b,c,temp,birth,mature))|serde_json::json!({"actualMite":mite,"actualSeed":seed,"tick":tick,"actualMiteBefore":a,"actualSeedBefore":b,"actualMiteAfter":c,"actualMiteTemperature":temp,"actualMiteBirthStamp":birth,"actualMiteMatureBefore":mature,"actualSeedBirth":crate::lifetime::r361_birth_tick(&t.records[seed]),"actualSeedParent":t.records[seed].parent})).collect::<Vec<_>>();
    serde_json::json!({"actualSeedWaitEnabled":k.r385_mite_ready_seed_wait,"actualPassiveMealMeasurement":k.r385_measure_seed_appetite,"actualWaitEventCount":k.r385_wait_events,"actualWaitPairs":wait,"actualUniqueConsumedSeeds":meals,"waitEventsNotDistinctSeedOrProofItWasSaved":true})
}

#[cfg(test)]
pub(crate) fn r388_actual_cold_brood_window(u:&mut Universe,i:usize,counts:(usize,usize,usize,usize,usize),resting:bool,ready:bool){
    let (natural,ordinary,empty,mild_safe,selected)=counts;
    let a=u.cells[i];assert_eq!(a.species,Species::Mite);assert!(natural+ordinary<=mild_safe&&mild_safe<=empty&&empty<=8&&selected<=8&&(-4..=2).contains(&u.temperatures[i]));
    assert_eq!(selected,if natural>0{natural}else if u.test_quarters.r390_ordinary_support_fallback{ordinary}else{0});
    let trial=u.life_trial.as_ref().unwrap();let id=trial.positions[i].unwrap();assert_eq!(trial.records[id].species,Species::Mite);
    assert!(trial.records[id].finish.is_none());
    u.test_quarters.r388_cold_brood_window_rows.push((u.simulation_ticks,id,i,a,u.temperatures[i],(natural as u8,ordinary as u8,empty as u8,mild_safe as u8,selected as u8),resting,ready,u.birth[i]));
}
#[cfg(test)]
pub(crate) fn r388_cold_birth_before(u:&Universe,i:usize,j:usize,resting:bool)->(usize,Cell,i16,i16,bool,u16,Species){
    let t=u.life_trial.as_ref().unwrap();let parent=t.positions[i].unwrap();let a=u.cells[i];assert_eq!(a.species,Species::Mite);
    assert_eq!(u.cells[j].species,Species::Empty);assert!(t.positions[j].is_none());assert!(a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0);
    assert!((-4..=2).contains(&u.temperatures[i])&&(-4..=45).contains(&u.temperatures[j]));
    let h=u.height as usize;assert_ne!(i,j);assert!((i/h).abs_diff(j/h)<=1&&(i%h).abs_diff(j%h)<=1&&j%h+1<h);
    let bed=u.cells[j+1].species;let natural=matches!(bed,Species::Soil|Species::Organic|Species::Wood|Species::Plant|Species::Fungus|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf);
    assert!(natural||(u.test_quarters.r390_ordinary_support_fallback&&!matches!(bed,Species::Empty|Species::Water|Species::Steam|Species::Cloud|Species::Gas|Species::Oil|Species::Acid)));
    (parent,a,u.temperatures[i],u.temperatures[j],resting,u.birth[i],bed)
}
#[cfg(test)]
pub(crate) fn r388_cold_birth_after(u:&mut Universe,i:usize,j:usize,receipt:(usize,Cell,i16,i16,bool,u16,Species)){
    let (parent,a,parent_t,target_t,resting,birth,bed)=receipt;let p=u.cells[i];let c=u.cells[j];let t=u.life_trial.as_ref().unwrap();
    let child=t.positions[j].unwrap();assert_eq!(t.positions[i],Some(parent));
    assert_eq!(t.records[child].species,Species::Mite);assert_eq!(t.records[child].parent,Some(parent));
    assert_eq!(crate::lifetime::r361_birth_tick(&t.records[child]),u.simulation_ticks);
    assert_eq!(p.species,Species::Mite);assert_eq!(c.species,Species::Mite);assert_eq!(u.birth[i],birth);assert_eq!(u.birth[j],lifecycle::stamp(u.simulation_ticks));
    let share=u8::from(water(a.rb)>=2);
    assert_eq!((p.ra,p.rb,c.ra,c.rb),(a.ra-36,pack(water(a.rb)-share,nutrient(a.rb)-1),35,pack(share,0)));
    assert_eq!(u.temperatures[i],parent_t);assert_eq!(u.temperatures[j],parent_t);assert_eq!(u.cells[j+1].species,bed);
    u.test_quarters.r388_cold_paid_birth_rows.push((u.simulation_ticks,parent,child,a,p,c,parent_t,target_t,resting,birth,u.birth[j],(i,j,bed)));
}
#[cfg(test)]
pub(crate) fn r388_cold_brood_receipts(u:&Universe)->serde_json::Value{
    let k=&u.test_quarters;let t=u.life_trial.as_ref().unwrap();
    let windows=k.r388_cold_brood_window_rows.iter().map(|&(tick,id,coordinate,a,temp,(natural,ordinary,empty,mild_safe,selected),resting,ready,birth_stamp)|serde_json::json!({
        "tick":tick,"actualParent":id,"actualParentCoordinate":coordinate,"actualMiteBefore":a,"actualParentTemp":temp,"actualShelteredEmptyTargets":natural,"actualOrdinaryNonNaturalSupportedTargets":ordinary,"actualEmptyAdjacentTargets":empty,"actualMildHazardSafeEmptyTargets":mild_safe,"actualSelectedEligibleTargets":selected,"actualWasResting":resting,"actualResourceReady":ready,"actualStoredBirthStamp":birth_stamp,"actualParentNormalBirth":crate::lifetime::r361_birth_tick(&t.records[id]),"actualParentParent":t.records[id].parent
    })).collect::<Vec<_>>();
    let paid=k.r388_cold_paid_birth_rows.iter().map(|&(tick,parent,child,a,p,c,temp,target_t,resting,parent_stamp,child_stamp,(i,j,bed))|serde_json::json!({
        "tick":tick,"actualParent":parent,"actualChild":child,"actualParentCoordinate":i,"actualChildCoordinate":j,"actualRealDestinationNaturalBed":bed,"actualParentBefore":a,"actualParentAfter":p,"actualChildAtBirth":c,"actualParentTemperature":temp,"actualDestinationBeforeTemperature":target_t,"actualWasResting":resting,
        "actualParentBirthStampUnchanged":parent_stamp,"actualChildBirthStamp":child_stamp,"actualParentNormalBirth":crate::lifetime::r361_birth_tick(&t.records[parent]),"actualParentParent":t.records[parent].parent,"actualChildFinish":t.records[child].finish
    })).collect::<Vec<_>>();
    serde_json::json!({"actualMildShelteredPaidBroodEnabled":k.r388_mild_sheltered_mite_brood,"actualOrdinarySupportFallbackEnabled":k.r390_ordinary_support_fallback,"actualReachedRealColdBroodWindowObservations":windows,"actualColdPaidBirths":paid,"actualEveryBirthPaysExisting36EOneMineralAndRealWaterShare":true,"windowObservationNotProofAnyOtherOpportunityOrSurvivingOffspring":true})
}
