//! Isolated native mechanism fixture. Not registered on production update, save, or render paths.
use super::super::{Universe,Cell,Species,Species::*,EMPTY_CELL,botany,lifecycle};
use super::super::scenarios::Scenario;
use super::Trial;
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Claim{cell:Cell,temp:i16,birth:u16,id:Option<usize>,parcel:Option<usize>}
#[derive(Default,Clone)]
pub(crate) struct Bank{slots:BTreeMap<usize,Claim>, events:[u32;5]}
fn pop(u:&mut Universe,i:usize)->Claim {
    let c=Claim{cell:u.cells[i],temp:u.temperatures[i],birth:u.birth[i],
        id:u.life_trial.as_mut().and_then(|t|t.positions[i].take()),parcel:super::super::litter_flux::park_tag(u,i)};
    u.cells[i]=EMPTY_CELL;u.birth[i]=0;c
}
fn put(u:&mut Universe,i:usize,c:Claim){
    assert_eq!(u.cells[i].species,Empty);
    if let Some(t)=&mut u.life_trial{assert!(t.positions[i].is_none());t.positions[i]=c.id;}
    u.cells[i]=c.cell;u.temperatures[i]=c.temp;u.birth[i]=c.birth;super::super::litter_flux::unpark_tag(u,i,c.parcel);
}
// Only a SINGLE low grass cell directly touching a real soil/litter bed, approached by
// one real grass seed directly above with at least one geometrically open air contact.
pub(super) fn low_bed(u:&Universe,src:usize)->Option<usize>{
    let h=u.height as usize;let y=src%h;
    if y+2>=h || u.cells[src].species!=Seed || u.cells[src+1].species!=Plant ||
        !matches!(u.cells[src+2].species,Soil|Organic){return None;}
    let open=(y>0&&u.cells[src-1].species==Empty)||(src>=h&&u.cells[src-h].species==Empty)||
        (src+h<u.cells.len()&&u.cells[src+h].species==Empty);
    open.then_some(src+1)
}
impl Bank{
    fn enter(&mut self,u:&mut Universe,src:usize)->bool{
        let Some(k)=low_bed(u,src)else{return false;};if self.slots.contains_key(&k){return false;}
        lifecycle::ensure(u,src);let q=pop(u,src);self.slots.insert(k,q);self.events[0]+=1;true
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
            if self.expose(u,k).is_some(){self.events[2]+=1;}else if self.slots.get(&k).is_some_and(|q|q.cell.species==Seed) {
                // With no bed or ejection space, mark real detachment and conserve dead matter once.
                let host=pop(u,k);let q=self.slots.remove(&k).unwrap();put(u,k,q);
                super::super::botany::detached_parked_seed(u,k);
                let dead=pop(u,k);put(u,k,host);self.slots.insert(k,dead);self.events[3]+=1;
            }return false;
        }
        let Some(q)=self.slots.get(&k).copied()else{return false;};
        let ns=[Some(k-1),Some(k+1),k.checked_sub(h),(k+h<u.cells.len()).then(||k+h)];
        let t=u.temperatures[k];let danger=t < -12||t>55||ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava));
        let expiry=!u.life_trial.as_ref().is_some_and(|v|v.no_expiry)&&matches!(lifecycle::stage(Seed,u.simulation_ticks,q.birth),lifecycle::Stage::Expired);
        if q.cell.species!=Seed {self.expose(u,k);return false;}
        if !danger&&!expiry&&u.cells[k-1].species!=Empty{return false;}
        let host=pop(u,k);
        let mut q=self.slots.remove(&k).unwrap();
        // Thermal exchange with the current bed occurs only after attachment; the transfer
        // itself retains the seed temperature. Standard lethal-temperature logic remains active.
        q.temp=t;put(u,k,q);
        botany::step_cell(u,k/h,y,0);
        let next=pop(u,k);put(u,k,host);
        let ready=u.cells[k-1].species==Empty;
        match next.cell.species{
            Plant=>{assert!(ready);put(u,k-1,next);self.events[1]+=1;true}
            Seed=>{self.slots.insert(k,next);false}
            Organic=>{self.events[3]+=1;if ready{put(u,k-1,next)}else{self.slots.insert(k,next);}false}
            other=>panic!("unexpected botanical response {other:?}")
        }
    }
    fn ledger(&self,u:&Universe)->[u32;2]{
        let s=u.ecology_stats();let r=self.resources();[s[25]+r[0],s[26]+r[1]] }
    pub(crate) fn resources(&self)->[u32;2]{let mut v=[0,0];for q in self.slots.values(){
            match q.cell.species{Seed=>{v[0]+=botany::water(q.cell.rb)as u32;v[1]+=1+botany::nutrient(q.cell.rb)as u32;},
            Organic=>{v[0]+=botany::water(q.cell.ra)as u32;v[1]+=botany::nutrient(q.cell.ra)as u32;},_=>unreachable!()}
        }v
    }
}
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
        let before=b.ledger(u);let grass=u.cells[host];let host_id=u.life_trial.as_ref().unwrap().positions[host];
        let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();let data=u.cells[i];let temp=u.temperatures[i];let birth=u.birth[i];
        let entered=b.enter(u,i);if kind==TreeSeed {tree+=u32::from(entered);assert!(!entered);continue;} assert!(entered);accepted+=1;
        let q=b.slots[&host];assert_eq!((q.cell,q.temp,q.birth,q.id),(data,temp,birth,Some(id)));
        assert_eq!(u.cells[i].species,Empty);assert_eq!(u.cells[host],grass);assert_eq!(before,b.ledger(u));
        let substrate=u.cells[host+1];for _ in 0..96{u.simulation_ticks+=8;u.marks.clear();if b.visit(u,host){break;}}
        assert!(b.slots.is_empty());assert_eq!(u.cells[host],grass);assert_eq!(u.cells[i].species,Plant);
        let trial=u.life_trial.as_ref().unwrap();let child=trial.positions[i].unwrap();
        assert_ne!(id,child);assert_eq!(trial.records[child].parent,Some(id));assert_eq!(trial.positions[host],host_id);
        assert_ne!(u.cells[host+1],substrate);assert_eq!(u.cells[i].rb,botany::pack(3,4));assert_eq!(before,b.ledger(u));
        trial.audit(u);emerged+=1;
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
        let before=b.ledger(&s.u);
        for _ in 0..64{s.u.simulation_ticks+=8;s.u.marks.clear();assert!(!b.visit(&mut s.u,k));}
        assert_eq!(s.u.cells[k].species,Plant);assert_eq!(b.slots[&k].cell.species,Seed);assert_eq!(before,b.ledger(&s.u));assert_eq!(h,7);
    }
}
#[test]
fn shared_bed_detach_burn_and_expiry_do_not_duplicate_or_immortalize(){
    for mode in 0..6{
        let(mut s,i)=fixture(31,Seed,Soil);let mut b=Bank::default();let k=i+1;
        let id=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();assert!(b.enter(&mut s.u,i));
        if mode==0||mode==1{ // brush detachment / expose for real adjacent feeding; only one consumer may take the seed.
            let before=b.ledger(&s.u);assert_eq!(b.expose(&mut s.u,k),Some(i));assert_eq!(b.expose(&mut s.u,k),None);
            assert_eq!(s.u.life_trial.as_ref().unwrap().positions[i],Some(id));assert_eq!(b.ledger(&s.u),before);
            if mode==1{s.set_with(1,1,Mite,10,0);super::super::fauna::shared_bed_fixture_meal(&mut s.u,i-s.h,i);
                assert!(s.u.life_trial.as_ref().unwrap().records[id].finish.is_some());}
        }else if mode==2{ // actual substrate loss releases, never overwrites grass
            s.set(2,3,Empty);assert!(!b.visit(&mut s.u,k));assert!(b.slots.is_empty());assert_eq!(s.u.cells[i].species,Seed);
        }else{
            if mode==3{s.set(1,2,Fire);s.set(2,1,Wall);} // pocket is full; retain born detritus separately until re-exposed
            if mode==4{s.u.temperatures[k]=60;}
            if mode==5{s.u.simulation_ticks=super::super::climate::DAY_TICKS*110;}
            let before=b.ledger(&s.u);s.u.marks.clear();assert!(!b.visit(&mut s.u,k));
            assert!(s.u.life_trial.as_ref().unwrap().records[id].finish.is_some());assert_eq!(b.ledger(&s.u),before);
            if mode==3{assert_eq!(b.slots[&k].cell.species,Organic);s.set(2,1,Empty);assert_eq!(b.expose(&mut s.u,k),Some(i));}
            assert_eq!(s.u.cells[i].species,Organic);assert_eq!(s.u.cells[k].species,Plant);
        }
    }
}

// Treatment is enabled only in the isolated native trial. All indices for active visits come
// from the ordered sparse layer; no full-board search even at 450 x 450.
pub(crate) fn try_park(u:&mut Universe,src:usize)->bool{
    if u.habitat.bank.is_none(){return false;}
    let mut b=u.habitat.bank.take().unwrap();let added=b.enter(u,src);u.habitat.bank=Some(b);added
}
pub(crate) fn step_parked(u:&mut Universe){
    if u.habitat.bank.as_ref().map_or(true,|b|b.slots.is_empty()){return;}
    let mut b=u.habitat.bank.take().unwrap();let keys:Vec<_>=b.slots.keys().copied().collect();
    for k in keys{b.visit(u,k);}u.habitat.bank=Some(b);
}
pub(crate) fn consume(u:&mut Universe,eater:usize,k:usize)->bool {
    if u.cells[eater].species!=Mite||u.cells[k].species!=Plant||!u.habitat.bank.as_ref().is_some_and(|b|b.slots.get(&k).is_some_and(|q|q.cell.species==Seed)){return false;}
    let mut b=u.habitat.bank.take().unwrap();let q=b.slots.remove(&k).unwrap();let host=pop(u,k);put(u,k,q);
    super::super::fauna::shared_bed_fixture_meal(u,eater,k);
    let left=pop(u,k);put(u,k,host);
    if left.cell.species==Organic{if k%u.height as usize>0&&u.cells[k-1].species==Empty{put(u,k-1,left);}else{b.slots.insert(k,left);}}
    else{assert_eq!(left.cell.species,Empty);}
    b.events[4]+=1;u.habitat.bank=Some(b);true
}
pub(crate) fn audit_life(u:&Universe,owned:&mut [[usize;3]]) {
    if let Some(b)=&u.habitat.bank{for q in b.slots.values(){
        if q.cell.species==Seed{let id=q.id.unwrap();assert_eq!(u.life_trial.as_ref().unwrap().records[id].species,Seed);owned[id][0]+=1;}
        else{assert_eq!(q.cell.species,Organic);assert!(q.id.is_none());}
    }}
}
pub(crate) fn audit_parcels(u:&Universe,seen:&mut [bool]) {
    if let Some(b)=&u.habitat.bank{for q in b.slots.values(){if q.cell.species==Organic{
        let id=q.parcel.unwrap();assert!(!seen[id]);seen[id]=true;
    }else{assert!(q.parcel.is_none());}}}
}
pub(crate) fn events(u:&Universe)->[u32;7] {
    let mut s=[0;7];if let Some(b)=&u.habitat.bank{s[..5].copy_from_slice(&b.events);
    s[5]=b.slots.values().filter(|q|q.cell.species==Seed).count()as u32;
    s[6]=b.slots.values().filter(|q|q.cell.species==Organic).count()as u32;}s
}

#[test] #[ignore]
fn shared_bed_cpu_pairs() {
    use std::time::Instant;
    fn one(size:usize,scene:usize,on:bool)->(u128,usize,usize) {
        let mut s=Scenario::new(size,size);
        s.u.seed_initial_simulation(137);
        if scene!=0 {for x in (3..size-3).step_by(4) {for y in (2..size-6).step_by(9){
            s.set_with(x,y,Seed,21,botany::pack(1,0));s.set_with(x,y+1,Plant,80,botany::pack(2,1));
            if scene==1 {s.set(x,y+2,Wall);}else{s.set_with(x,y+2,Soil,3,3);}
        }}}
        s.u.habitat.bank=if on{Some(Default::default())}else{None};
        let start=Instant::now();s.run(96);(start.elapsed().as_nanos(),s.count(Seed),s.count(Plant))
    }
    for size in [300,450]{for scene in 0..3 {
        let mut v=Vec::new();
        for p in 0..5{
            let (a,b)=if p%2==0 {let a=one(size,scene,false);(a,one(size,scene,true))}
                else {let b=one(size,scene,true);(one(size,scene,false),b)};
            if scene!=2 {assert_eq!((a.1,a.2),(b.1,b.2));}
            if p>0 {v.push((a.0 as u64,b.0 as u64));}
        }
        println!("SHARED_CPU {}",serde_json::json!({"size":size,"scene":scene,"pairs":v,"steps":96}));
    }}
}
