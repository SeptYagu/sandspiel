//! One sparse shared-bed layer for a grass seed, not a second world grid.
use super::{Universe,Cell,Species,Species::*,EMPTY_CELL,botany,lifecycle};
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Claim{cell:Cell,temp:i16,birth:u16,#[cfg(test)] id:Option<usize>}
// Bound save/journal size and dense-scene work. Further seeds move normally.
const MAX_SLOTS:usize=8192;
#[derive(Default,Clone)]
pub(crate) struct Bank{slots:BTreeMap<usize,Claim>}
fn pop(u:&mut Universe,i:usize)->Claim { #[cfg(feature="physical-plant-operation-links")] u.plant_links.invalidate(i); #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r373_invalidate_direct_vertical(i);}
    let c=Claim{cell:u.cells[i],temp:u.temperatures[i],birth:u.birth[i],
        #[cfg(test)] id:u.life_trial.as_mut().and_then(|t|t.positions[i].take())};
    u.cells[i]=EMPTY_CELL;u.birth[i]=0;c
}
fn put(u:&mut Universe,i:usize,c:Claim){ #[cfg(feature="physical-plant-operation-links")] u.plant_links.invalidate(i); #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r373_invalidate_direct_vertical(i);}
    assert_eq!(u.cells[i].species,Empty);
    #[cfg(test)]
    if let Some(t)=&mut u.life_trial{assert!(t.positions[i].is_none());t.positions[i]=c.id;}
    u.cells[i]=c.cell;u.temperatures[i]=c.temp;u.birth[i]=c.birth;
}
// Only a SINGLE low grass cell directly touching a real soil/litter bed, approached by
// one real grass seed directly above with at least one geometrically open air contact.
fn low_bed(u:&Universe,src:usize)->Option<usize>{
    let h=u.height as usize;let y=src%h;
    if y+2>=h || u.cells[src].species!=Seed || u.cells[src+1].species!=Plant ||
        !matches!(u.cells[src+2].species,Soil|Organic){return None;}
    let open=(y>0&&u.cells[src-1].species==Empty)||(src>=h&&u.cells[src-h].species==Empty)||
        (src+h<u.cells.len()&&u.cells[src+h].species==Empty);
    open.then_some(src+1)
}
impl Bank{
    pub(super) fn has_claim(&self,i:usize)->bool { self.slots.contains_key(&i) }
    pub(super) fn count_parked_grass_seeds(&self)->u32{self.slots.values().filter(|q|q.cell.species==Seed).count() as u32}
    fn enter(&mut self,u:&mut Universe,src:usize)->bool{
        if self.slots.len()>=MAX_SLOTS{return false;}
        let Some(k)=low_bed(u,src)else{return false;};if self.slots.contains_key(&k){return false;}
        lifecycle::ensure(u,src);let q=pop(u,src);self.slots.insert(k,q);true
    }
    // Single-owner explicit detachment (brush/erosion or expose for ordinary feeding).
    // Do not search past an obstacle. No empty legal cell => decline; caller must not erase the slot.
    fn expose(&mut self,u:&mut Universe,k:usize)->Option<usize>{
        let dst=if u.cells[k].species==Empty{k}else if k%u.height as usize>0&&u.cells[k-1].species==Empty{k-1}else{return None;};
        let q=self.slots.remove(&k)?;put(u,dst,q);Some(dst)
    }
    // Atomically project seed at host for exactly one ordinary botanical evaluation, then
    // restore host byte-for-byte; no loop step or rendering can ever see the projection.
    // A shoot is only committed into the *distinct* real emergence cell directly above.
    fn visit(&mut self,u:&mut Universe,k:usize)->bool {
        let h=u.height as usize;let y=k%h;
        if y==0||y+1>=h||u.cells[k].species!=Plant||!matches!(u.cells[k+1].species,Soil|Organic){
            if self.expose(u,k).is_none() && self.slots.get(&k).is_some_and(|q|q.cell.species==Seed) { #[cfg(feature="physical-plant-operation-links")] u.plant_links.begin_projection(k,0); #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r376_begin_projection(k,0);}
                // With no bed or ejection space, mark real detachment and conserve dead matter once.
                let host=pop(u,k);let q=self.slots.remove(&k).unwrap();put(u,k,q);
                botany::detached_parked_seed(u,k);
                let dead=pop(u,k);put(u,k,host); #[cfg(test)] super::lifetime::r376_end_projection(u,k,0); #[cfg(feature="physical-plant-operation-links")] u.plant_links.end_projection(k,0,&u.cells); self.slots.insert(k,dead);
            }return false;
        }
        let Some(q)=self.slots.get(&k).copied()else{return false;};
        let ns=[Some(k-1),Some(k+1),k.checked_sub(h),(k+h<u.cells.len()).then(||k+h)];
        let t=u.temperatures[k];let danger=t < -12||t>55||ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava));
        let expiry=matches!(lifecycle::stage(Seed,u.simulation_ticks,q.birth),lifecycle::Stage::Expired);
        #[cfg(test)] let expiry=expiry&&!u.life_trial.as_ref().is_some_and(|v|v.no_expiry);
        if q.cell.species!=Seed {self.expose(u,k);return false;}
        if !danger&&!expiry&&u.cells[k-1].species!=Empty{return false;} #[cfg(feature="physical-plant-operation-links")] u.plant_links.begin_projection(k,1); #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r376_begin_projection(k,1);}
        let host=pop(u,k);
        let mut q=self.slots.remove(&k).unwrap();
        // Thermal exchange with the current bed occurs only after attachment; the transfer
        // itself retains the seed temperature. Standard lethal-temperature logic remains active.
        q.temp=t;put(u,k,q);
        botany::step_parked_seed(u,k/h,y);
        let next=pop(u,k);put(u,k,host); #[cfg(test)] super::lifetime::r376_end_projection(u,k,1); #[cfg(feature="physical-plant-operation-links")] u.plant_links.end_projection(k,1,&u.cells);
        let ready=u.cells[k-1].species==Empty;
        match next.cell.species{
            Plant=>{assert!(ready);put(u,k-1,next);u.grass_observation.record(u.simulation_ticks,true);true}
            Seed=>{self.slots.insert(k,next);false}
            Organic=>{if ready{put(u,k-1,next)}else{self.slots.insert(k,next);}false}
            other=>panic!("unexpected botanical response {other:?}")
        }
    }
    pub(super) fn len_bytes(&self)->usize { self.slots.len()*96 }

    pub(super) fn count_into(&self,s:&mut [u32]) {
        for q in self.slots.values() {
            let c=q.cell;
            s[c.species as usize]+=1;
            let (water,mineral)=super::mineral_ledger::modeled_units(c);
            s[25]+=water;s[26]+=mineral;
        }
    }

    pub(super) fn mineral_storage(&self)->[u32;2] {
        let mut n=[0,0];
        for q in self.slots.values() {
            let (_,mineral)=super::mineral_ledger::modeled_units(q.cell);
            match q.cell.species {
                Seed=>n[0]+=mineral,
                Organic=>n[1]+=mineral,
                _=>unreachable!(),
            }
        }
        n
    }

    pub(super) fn water_into(&self,w:&mut [u32;8]){
        for q in self.slots.values() {
            if q.cell.species==Seed {w[6]+=botany::water(q.cell.rb) as u32;}
            else {w[7]+=botany::water(q.cell.ra) as u32;}
        }
    }

    pub(super) fn checkpoint(&self)->Vec<u32>{
        let mut v=Vec::with_capacity(self.slots.len()*3);
        for (&i,q) in &self.slots {
            v.extend_from_slice(&[i as u32,u32::from_le_bytes([q.cell.species as u8,q.cell.ra,q.cell.rb,q.cell.clock]),
                (q.temp as u16) as u32 | ((q.birth as u32)<<16)]);
        }
        v
    }

    pub(super) fn decode(words:&[u32],cells:usize,height:usize)->Option<Self>{
        if words.len()%3!=0 || words.len()/3>MAX_SLOTS{return None;}
        let mut out=Self::default();
        let mut last=None;
        for row in words.chunks_exact(3){
            let key=row[0] as usize;
            if height<3||key>=cells||key%height==0||key%height==height-1||last.is_some_and(|p|p>=key){return None;}
            last=Some(key);
            let [species,ra,rb,clock]=row[1].to_le_bytes();
            let temp=(row[2] as u16) as i16;
            let birth=(row[2]>>16) as u16;
            if !(-100..=1400).contains(&temp){return None;}
            let species=match species {
                v if v==Seed as u8 && birth!=0 && ra<=100 && botany::water(rb)<=6 && botany::nutrient(rb)<=14 => Seed,
                v if v==Organic as u8 && birth==0 && botany::water(ra)<=6 && rb<=96 => Organic,
                _=>return None,
            };
            out.slots.insert(key,Claim{cell:Cell{species,ra,rb,clock},temp,birth,#[cfg(test)] id:None});
        }
        Some(out)
    }
}

pub(super) fn try_park(u:&mut Universe,src:usize)->bool{
    // Take only after a cheap geometric screen; a crowded lawn may have
    // many ordinary seeds that cannot share any bed.
    if low_bed(u,src).is_none(){return false;}
    let mut bank=std::mem::take(&mut u.shared_bed);
    let accepted=bank.enter(u,src);u.shared_bed=bank;accepted
}

pub(super) fn step(u:&mut Universe){
    if u.shared_bed.slots.is_empty(){return;}
    let mut bank=std::mem::take(&mut u.shared_bed);
    let mut keys=std::mem::take(&mut u.shared_bed_keys);
    keys.extend(bank.slots.keys().copied());
    for k in keys.drain(..){bank.visit(u,k);}
    u.shared_bed=bank;
    u.shared_bed_keys=keys;
}

pub(super) fn consume(u:&mut Universe,eater:usize,k:usize)->bool {
    if u.cells[eater].species!=Mite||u.cells[k].species!=Plant||
        !u.shared_bed.slots.get(&k).is_some_and(|q|q.cell.species==Seed){return false;}
    let mut bank=std::mem::take(&mut u.shared_bed);
    let q=bank.slots.remove(&k).unwrap(); #[cfg(feature="physical-plant-operation-links")] u.plant_links.begin_projection(k,2); #[cfg(test)] if let Some(t)=&mut u.life_trial{t.r376_begin_projection(k,2);}
    let host=pop(u,k);put(u,k,q);
    super::fauna::eat(u,eater,k);
    let left=pop(u,k);put(u,k,host); #[cfg(test)] super::lifetime::r376_end_projection(u,k,2); #[cfg(feature="physical-plant-operation-links")] u.plant_links.end_projection(k,2,&u.cells);
    if left.cell.species==Organic {
        if k%u.height as usize>0&&u.cells[k-1].species==Empty {put(u,k-1,left);}
        else {bank.slots.insert(k,left);}
    }else{debug_assert_eq!(left.cell.species,Empty);}
    u.shared_bed=bank;true
}

// The optional native lifetime cohort tracker counts attached founders as
// physically alive while hidden. Shipping saves do not contain test IDs.
#[cfg(test)]
pub(super) fn audit_life(u:&Universe,owned:&mut [[usize;3]]){
    for q in u.shared_bed.slots.values(){
        if let Some(id)=q.id {
            assert_eq!(q.cell.species,Seed);
            assert_eq!(u.life_trial.as_ref().unwrap().records[id].species,Seed);
            owned[id][0]+=1;
        }
    }
}

#[cfg(test)]
mod tests {
use super::*;
use crate::{lifetime::Trial,scenarios::Scenario};
fn ledger(b:&Bank,u:&Universe)->[u32;2]{let mut a=u.ecology_stats();b.count_into(&mut a);[a[25],a[26]]}
fn fixture(seed:u32,kind:Species,bed:Species)->(Scenario,usize){
    let mut s=Scenario::new(5,7);s.u.seed_initial_simulation(seed);
    s.set_with(2,1,kind,29,botany::pack(2,3));s.set_with(2,2,Plant,57,botany::pack(1,1));
    if bed==Organic{s.set_with(2,3,Organic,botany::pack(5,6),12)}else{s.set_with(2,3,bed,6,5)}
    s.u.temperatures.fill(18);Trial::start(&mut s.u,false);let i=s.idx(2,1);
    s.u.birth[i]=lifecycle::stamp(0);(s,i)
}
#[test]
fn shared_bed_single_seed_ownership_and_real_emergence(){
    let(mut accepted,mut emerged,mut tree)=(0,0,0);
    for n in 0..32{for kind in [Seed,TreeSeed]{
        let (mut s,i)=fixture(115+n,kind,if n%2==0{Soil}else{Organic});
        let u=&mut s.u;let host=i+1;let mut b=Bank::default();
        let before=ledger(&b,u);let grass=u.cells[host];let host_id=u.life_trial.as_ref().unwrap().positions[host];
        let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();let data=u.cells[i];let temp=u.temperatures[i];let birth=u.birth[i];
        let entered=b.enter(u,i);if kind==TreeSeed {tree+=u32::from(entered);assert!(!entered);continue;} assert!(entered);accepted+=1;
        let q=b.slots[&host];assert_eq!((q.cell,q.temp,q.birth,q.id),(data,temp,birth,Some(id)));
        assert_eq!(u.cells[i].species,Empty);assert_eq!(u.cells[host],grass);assert_eq!(before,ledger(&b,u));
        let substrate=u.cells[host+1];for _ in 0..96{u.simulation_ticks+=8;u.marks.clear();if b.visit(u,host){break;}}
        assert!(b.slots.is_empty());assert_eq!(u.cells[host],grass);assert_eq!(u.cells[i].species,Plant);
        let trial=u.life_trial.as_ref().unwrap();let child=trial.positions[i].unwrap();
        assert_ne!(id,child);assert_eq!(trial.records[child].parent,Some(id));assert_eq!(trial.positions[host],host_id);
        assert_ne!(u.cells[host+1],substrate);assert_eq!(u.cells[i].rb,botany::pack(3,4));assert_eq!(before,ledger(&b,u));
        trial.audit(u);assert_eq!(u.grass_germination_observation(),vec![0,0,0,1]);emerged+=1;
    }}
    println!("SHARED_FIXTURE entered={accepted}/32 germinated={emerged}/32 tree_enter={tree}/32");
}
#[test]
fn shared_bed_declines_full_sealed_and_unsuitable(){
    for mode in 0..8 {
        let(mut s,i)=fixture(901,Seed,Soil);let mut b=Bank::default();
        let h=s.h;let k=i+1;
        if mode==0 {s.set(2,0,Wall);s.set(1,1,Wall);s.set(3,1,Wall);assert!(!b.enter(&mut s.u,i));continue;}
        if mode==1 {s.set(2,3,Stone);assert!(!b.enter(&mut s.u,i));continue;}
        assert!(b.enter(&mut s.u,i));
        if mode==2{s.set(2,1,Seed);assert!(!b.enter(&mut s.u,i));assert_eq!(b.slots.len(),1);continue;}
        if mode==3{s.u.cells[k+1].rb=0;}
        if mode==4{s.u.temperatures[k+1]=0;}
        if mode==5{s.set(2,1,Wall);}
        if mode==6{s.u.cells[k+1].ra=0;}
        if mode==7{s.u.temperatures[k]=1;}
        let before=ledger(&b,&s.u);
        for _ in 0..64{s.u.simulation_ticks+=8;s.u.marks.clear();assert!(!b.visit(&mut s.u,k));}
        assert_eq!(s.u.cells[k].species,Plant);assert_eq!(b.slots[&k].cell.species,Seed);assert_eq!(s.u.grass_germination_observation(),vec![0,0,0,0]);assert_eq!(before,ledger(&b,&s.u));assert_eq!(h,7);
    }
}
#[test]
fn shared_bed_detach_burn_and_expiry_do_not_duplicate_or_immortalize(){
    for mode in 0..6{
        let(mut s,i)=fixture(31,Seed,Soil);let mut b=Bank::default();let k=i+1;
        let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert!(b.enter(&mut s.u,i));
        if mode==0||mode==1{ // brush detachment / expose for real adjacent feeding; only one consumer may take the seed.
            let before=ledger(&b,&s.u);assert_eq!(b.expose(&mut s.u,k),Some(i));assert_eq!(b.expose(&mut s.u,k),None);
            assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(id));assert_eq!(ledger(&b,&s.u),before);
            if mode==1{s.set_with(1,1,Mite,10,0);super::super::fauna::eat(&mut s.u,i-s.h,i);
                assert!(s.u.life_trial.as_ref().unwrap().records[id].finish.is_some());}
        }else if mode==2{ // actual substrate loss releases, never overwrites grass
            s.set(2,3,Empty);assert!(!b.visit(&mut s.u,k));assert!(b.slots.is_empty());assert_eq!(s.u.cells[i].species,Seed);
        }else{
            if mode==3{s.set(1,2,Fire);s.set(2,1,Wall);} // pocket is full; retain born detritus separately until re-exposed
            if mode==4{s.u.temperatures[k]=60;}
            if mode==5{s.u.simulation_ticks=super::super::climate::DAY_TICKS*110;}
            let before=ledger(&b,&s.u);s.u.marks.clear();assert!(!b.visit(&mut s.u,k));
            assert!(s.u.life_trial.as_ref().unwrap().records[id].finish.is_some());assert_eq!(ledger(&b,&s.u),before);
            if mode==3{assert_eq!(b.slots[&k].cell.species,Organic);s.set(2,1,Empty);assert_eq!(b.expose(&mut s.u,k),Some(i));}
            assert_eq!(s.u.cells[i].species,Organic);assert_eq!(s.u.cells[k].species,Plant);
        }
    }
}


#[test]
fn shared_bed_checkpoint_round_trip_corruption_undo_and_reset(){
    let(mut s,i)=fixture(124,Seed,Soil);
    let u=&mut s.u; let k=i+1;
    u.life_trial=None;
    u.test_shared_bed=true;
    let counts=u.ecology_stats();
    let original_score=u.ecology_water_ledger();
    assert!(try_park(u,i));
    assert_eq!(&u.ecology_stats()[25..=26],&counts[25..=26]);
    assert_eq!(u.ecology_water_ledger(),original_score);
    let words=u.shared_bed_checkpoint();
    assert_eq!(words[0],k as u32);
    let mut other=Universe::new(5,7);
    other.seed_initial_simulation(124);
    other.cells.clone_from(&u.cells);
    other.birth.clone_from(&u.birth);
    other.temperatures.clone_from(&u.temperatures);
    other.test_shared_bed=true;
    assert!(other.restore_shared_bed_checkpoint(words.clone()));
    for bad in [
        vec![0,words[1],words[2]],
        vec![5*7,words[1],words[2]],
        vec![words[0],words[1],0],
        vec![words[0],99,words[2]],
        vec![words[0],words[1],words[2],words[0],words[1],words[2]],
        words[..2].to_vec()
    ]{
        assert!(!other.restore_shared_bed_checkpoint(bad));
        assert_eq!(other.shared_bed_checkpoint(),words);
    }
    other.push_undo();
    other.reset();
    assert!(other.shared_bed_checkpoint().is_empty());
    assert_ne!(other.undo_edit_checkpoint(),0);
    assert_eq!(other.shared_bed_checkpoint(),words);
    assert_ne!(other.redo_edit_checkpoint(),0);
    assert!(other.shared_bed_checkpoint().is_empty());
    assert_ne!(other.undo_edit_checkpoint(),0);
    for _ in 0..40 {
        s.u.tick();other.tick();
        assert_eq!(s.u.cells,other.cells);
        assert_eq!(s.u.shared_bed_checkpoint(),other.shared_bed_checkpoint());
    }
    assert!(s.u.restore_shared_bed_checkpoint(vec![]));
    assert!(s.u.shared_bed_checkpoint().is_empty());
}
#[test]
#[ignore]
fn shared_bed_native_cost(){
    use std::time::Instant;
    fn run(scene:usize,on:bool)->(u64,usize,usize){
        let size=450;
        let mut s=Scenario::new(size,size);
        for (x,y) in (3..size-3).step_by(if scene==2{2}else{6}).flat_map(|x|(3..size-4).step_by(if scene==2{6}else{21}).map(move |y|(x,y))){
            s.set_with(x,y+1,Plant,58,botany::pack(0,1));
            s.set_with(x,y+2,Soil,5,3);
            if scene==2 {s.set(x,y,Wall);}
            else {s.set_with(x,y,Seed,31,botany::pack(1,1));}
        }
        let u=&mut s.u;
        u.test_shared_bed=on;
        if scene==1 {u.winds.fill(crate::Wind{dx:111,dy:184,pressure:17,density:0});}
        if on&&scene==2 {
            let seed=u32::from_le_bytes([Seed as u8,29,botany::pack(2,3),0]);
            let words:Vec<u32>=u.cells.iter().enumerate().filter(|(_,c)|c.species==Plant)
                .take(MAX_SLOTS).flat_map(|(i,_)|[i as u32,seed,20|(u32::from(lifecycle::stamp(0))<<16)]).collect();
            assert_eq!(words.len(),MAX_SLOTS*3);
            assert!(u.restore_shared_bed_checkpoint(words));
        }
        let start=Instant::now();
        let mut max=0;
        for i in 0..96 {
            u.tick();
            if i%8==7 {max=max.max(u.shared_bed.slots.len());}
        }
        let ns=start.elapsed().as_nanos() as u64;
        (ns,max,u.shared_bed.slots.len())
    }
    for scene in 0..3{
        let mut pairs=Vec::new();
        for n in 0..5{let(a,b)=if n%2==0{(run(scene,false),run(scene,true))}else{let b=run(scene,true);(run(scene,false),b)};
            if n!=0 {pairs.push([a.0,b.0,b.1 as u64,b.2 as u64]);}
        }
        println!("SHARED_PRODUCTION_CPU {}",serde_json::json!({"scene":scene,"size":450,"steps":96,"pairs":pairs}));
    }
}
}

#[cfg(test)]
#[test]
fn r373_actual_shared_projection_prunes_conservative_edge_without_material_change(){
    use crate::{scenarios::Scenario,lifetime::Trial};
    let(mut controls,mut owner_preserved)=(0u32,0u32);
    for seed in 1..=32u32{
        let mut s=Scenario::new(9,9);let x=4usize;let y=4usize;let parent=s.idx(x,y);let head=s.idx(x,y-1);
        s.u.seed_initial_simulation(seed);s.set_with(x,y,Plant,60,botany::pack(2,1));s.set_with(x,y-1,Soil,4,3);
        s.set_with(x,y+1,Soil,4,3);s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,parent);s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);
        let ledger=s.u.ecology_stats()[25..=26].to_vec();let mut w=2;let mut n=1;let mut e=60;
        assert!(crate::sprout::extend(&mut s.u,parent,y,&mut w,&mut n,&mut e));s.u.cells[parent].ra=e;s.u.cells[parent].rb=botany::pack(w,n);
        assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
        let t=s.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(true));let owner=t.positions[parent];
        let cells=s.u.cells.clone();let temp=s.u.temperatures.clone();let birth=s.u.birth.clone();let rng=s.u.simulation_random_state();
        // Actual shared-bed projection primitives, restored byte-for-byte;
        // invalidating is conservative even when the same real owner returns.
        let host=pop(&mut s.u,parent);put(&mut s.u,parent,host);
        assert_eq!(s.u.cells,cells);assert_eq!(s.u.temperatures,temp);assert_eq!(s.u.birth,birth);assert_eq!(s.u.simulation_random_state(),rng);
        let t=s.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(false));assert_eq!(t.positions[parent],owner);assert_eq!(t.positions[head],owner);
        assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());t.audit(&s.u);
        controls+=1;owner_preserved+=1;
    }
    assert_eq!((controls,owner_preserved),(32,32));println!("R373_SHARED_PROJECTION actualProjectionPrimitivePairs={controls} sameOwnerPreservedButProofConservativelyCleared={owner_preserved}");
}

#[cfg(test)]
#[test]
fn r376_actual_atomic_host_roundtrips_and_true_neighbor_replacement(){
    use crate::{scenarios::Scenario,lifetime::Trial,SandApi};
    fn fixture(seed:u32,restore:bool)->(Scenario,usize,usize,usize){
        let mut s=Scenario::new(9,9);let x=4usize;let y=4usize;let k=s.idx(x,y);let head=k-1;let mite=s.idx(x+1,y);
        s.u.seed_initial_simulation(seed);s.u.test_shared_bed=true;
        s.set_with(x,y,Plant,60,botany::pack(2,1));s.set_with(x,y-1,Seed,29,botany::pack(2,1));
        s.set_with(x,y+1,Soil,4,3);s.set_with(x+1,y-1,Soil,4,3);s.set_with(x+1,y,Mite,30,0);
        s.u.temperatures.fill(18);Trial::start(&mut s.u,false);
        for i in [k,head,mite]{lifecycle::born(&mut s.u,i);}
        s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);
        if restore{s.u.life_trial.as_mut().unwrap().r376_enable_atomic_host_restore();}
        let before=s.u.ecology_stats()[25..=26].to_vec();assert!(try_park(&mut s.u,head));
        assert!(s.u.shared_bed.has_claim(k));assert_eq!(s.u.cells[head].species,Empty);
        let c=s.u.cells[head+s.h];SandApi{x:5,y:3,universe:&mut s.u}.move_to(-1,0,c,true);
        assert_eq!(s.u.cells[head].species,Soil);
        let(mut w,mut n,mut e)=(2,1,60);
        assert!(crate::sprout::extend(&mut s.u,k,y,&mut w,&mut n,&mut e));
        s.u.cells[k].ra=e;s.u.cells[k].rb=botany::pack(w,n);s.u.marks.clear();
        assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
        let t=s.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(true));assert_eq!(t.positions[k],t.positions[head]);t.audit(&s.u);
        (s,k,head,mite)
    }
    let(mut consumed,mut hazard,mut detached,mut changed)=(0u32,0u32,0u32,0u32);
    for seed in 1..=32u32{for mode in 0..4u8{
        let(mut a,k,head,mite)=fixture(seed,false);let(mut b,_,_,_)=fixture(seed,true);
        let before=a.u.ecology_stats()[25..=26].to_vec();let old=b.u.life_trial.as_ref().unwrap().positions[k];
        let seed_owner=b.u.shared_bed.slots[&k].id.unwrap();let mite_before=b.u.cells[mite].ra;
        for s in [&mut a,&mut b]{
            s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
            match mode{
                0=>assert!(consume(&mut s.u,mite,k)),
                1=>{s.u.temperatures[k]=60;s.u.marks.clear();step(&mut s.u);},
                2=>{let c=s.u.cells[k+1];SandApi{x:4,y:5,universe:&mut s.u}.move_to(1,0,c,true);assert_eq!(s.u.cells[k+1].species,Empty);step(&mut s.u);},
                _=>{
                    // Negative test-only intervening *real* operation: same
                    // kind/stamp brush replaces the other endpoint while
                    // the actual host Claim is held out of the array.
                    s.u.life_trial.as_mut().unwrap().r376_begin_projection(k,3);
                    let host=pop(&mut s.u,k);
                    s.u.paint(4,3,1,Empty);s.u.paint(4,3,1,Plant);
                    put(&mut s.u,k,host);super::lifetime::r376_end_projection(&mut s.u,k,3);
                }
            }
        }
        let ta=a.u.life_trial.as_ref().unwrap();let tb=b.u.life_trial.as_ref().unwrap();
        assert_eq!(ta.r373_direct_vertical_marked(head),Some(false));assert_eq!(tb.r373_direct_vertical_marked(head),Some(mode<3));
        assert_eq!(tb.positions[k],old);
        let cause=tb.records[seed_owner].finish.map(|(_,why)|why);
        assert_eq!(cause,match mode{0=>Some(lifecycle::Outcome::Eaten),1=>Some(lifecycle::Outcome::Temperature),2=>Some(lifecycle::Outcome::Detached),_=>None});
        if mode==0{assert!(b.u.cells[mite].ra>mite_before);}
        if mode<3{assert_eq!(tb.positions[head],old);assert!(tb.r376_mark_restored(head));assert_eq!(&b.u.ecology_stats()[25..=26],before.as_slice());}
        else{assert_ne!(tb.positions[head],old);assert!(!tb.r376_mark_restored(head));}
        assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint());
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(serde_json::to_vec(ta).unwrap(),serde_json::to_vec(tb).unwrap());ta.audit(&a.u);tb.audit(&b.u);
        let ev=super::lifetime::r376_projection_evidence(&b.u);assert_eq!(ev["actualAtomicProjectionTransactions"],1);let rows=ev["actualProjectionRowsWithPreviouslyMarkedEndpoints"].as_array().unwrap();assert_eq!(rows.len(),1);
        assert_eq!(rows[0][3],serde_json::json!([true,false]));assert_eq!(rows[0][4],serde_json::json!([mode==3,false]));assert_eq!(rows[0][5],serde_json::json!([mode<3,false]));
        match mode{0=>consumed+=1,1=>hazard+=1,2=>detached+=1,_=>changed+=1}
    }}
    assert_eq!((consumed,hazard,detached,changed),(32,32,32,32));
    println!("R376_ACTUAL_ATOMIC_HOST parkedMiteConsumption=32 actualHazardProjection=32 actualDetachmentProjection=32 trueNeighborReplacementRejected=32 identicalPhysicalIdentityAndRng=true");
}
