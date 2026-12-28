//! Test-only LIFE-120 identities. A cell position and a coarse birth stamp
//! are both insufficient to tell a parent from an offspring.
use super::{botany, climate::DAY_TICKS, fauna, lifecycle, scenarios::Scenario, woodland, Species, Universe};
use super::Species::{Mite, Predator, Plant, Seed, TreeSeed, TreeRoot, TreeStem, Fungus};

use super::{Cell,lifecycle::Outcome};
use serde::{Serialize,Deserialize};
mod checkpoint;
mod satiety;
mod fungus_cold_rest;

fn organism(role:Species)->Species {
    if woodland::tissue(role) {TreeStem} else {role}
}

// A real residual woody organ can physically emit a seed after its
// own whole tree's last viable root/stem is gone. Keep its source separate
// from normal whole-parent offspring, founders, and natural arrivals.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct ResidualTreeOrigin {
    owner:usize,source:usize,destination:usize,source_cell:Cell,
    source_temperature:i16,source_birth_stamp:u16,whole_finish:(u32,Outcome),
    source_owner_parts:[usize;3],
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(Serialize,Deserialize)]
pub(super) struct Individual {
    endpoint: Option<(usize,Cell,i16)>,
    pub(super) species: Species,
    pub(super) parent: Option<usize>,
    arrival: bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    residual_tree_origin:Option<ResidualTreeOrigin>,
    birth: u32,
    pub(super) finish: Option<(u32,Outcome)>,
    last_brood:Option<u32>,
    matured:bool,
    // Total fragments, functional roots and stems. A neighbouring tree
    // cannot substitute its own root for one lost by this individual.
    parts:[usize;3],
}

impl Individual {
    pub(super) fn birth_tick(&self)->u32 { self.birth }
    fn new(species:Species,parent:Option<usize>,birth:u32)->Self {
        Self {endpoint:None,species:organism(species),parent,arrival:false,residual_tree_origin:None,birth,finish:None,last_brood:None,matured:false,parts:[0;3]}
    }
    fn ordinary_founder(&self)->bool { !self.arrival&&self.parent.is_none()&&self.residual_tree_origin.is_none() }
    fn living(&self)->bool {
        self.parts[0]>0 && (self.species!=TreeStem || (self.parts[1]>0 && self.parts[2]>0))
    }
}

fn counts(role:Species)->[usize;3] {
    [1,usize::from(role==TreeRoot),usize::from(role==TreeStem)]
}

// Pure test-only shadow of a conservative direct vertical vegetative edge.
// It sees only actual operation geometry and plant role, never identity IDs.
// Existing exact Trial serialization omits the independent observer.
#[derive(Clone,Debug,PartialEq,Eq)]
struct AtomicProjectionMark {
    host:usize,
    kind:u8,
    saved:[bool;2], // direct head above host, host itself as direct head
    neighbor_changed:[bool;2],
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct DirectVerticalProof {
    height:usize,
    heads:std::collections::BTreeSet<usize>,
    restore_atomic_host:bool,
    projection:Option<AtomicProjectionMark>,
    restored_heads:std::collections::BTreeSet<usize>,
    graph_enabled:bool,
    graph_edges:std::collections::BTreeSet<(usize,usize)>,
    graph_grown:u64,
    graph_invalidated:u64,
    actual_projection_transactions:u64,
    // Only transactions that really had a prior mark are recorded in detail.
    actual_projection_rows:Vec<(u32,usize,u8,[bool;2],[bool;2],[bool;2],[Option<usize>;2])>,
}
impl DirectVerticalProof {
    fn graph_has(&self,a:usize,b:usize)->bool{self.graph_edges.contains(&(a.min(b),a.max(b)))}
    fn graph_path(&self,head:usize,len:usize)->Option<(u8,[usize;4])>{
        if !self.graph_enabled||head>=len||head%self.height+1>=self.height||head+1>=len{return None;}
        let below=head+1;
        if self.graph_has(head,below){return Some((1,[head,below,head,below]));}
        // The only alternatives are the two length-three cardinal paths
        // around one 2x2 square. No identity stamp, traversal or long BFS.
        for (kind,side) in [(2,head.checked_sub(self.height)),(3,head.checked_add(self.height).filter(|&i|i<len))]{
            if let Some(side)=side{
                if side+1<len&&self.graph_has(head,side)&&self.graph_has(side,side+1)&&self.graph_has(side+1,below){
                    return Some((kind,[head,side,side+1,below]));
                }
            }
        }
        None
    }
    fn invalidate(&mut self,i:usize){
        if self.graph_enabled {
            for j in [i.checked_sub(self.height),i.checked_add(self.height),(i%self.height>0).then(||i-1),(i%self.height+1<self.height).then(||i+1)].iter().flatten().copied(){
                self.graph_invalidated+=u64::from(self.graph_edges.remove(&(i.min(j),i.max(j))));
            }
        }
        if let Some(p)=&mut self.projection {
            // A temporary projection mutates the host slot only. Every
            // actual owner-changing operation at either *other* endpoint
            // invalidates that saved relation, irrespective of same stamp.
            if i!=p.host {
                if p.host%self.height>0&&i==p.host-1{p.neighbor_changed[0]=true;}
                if p.host%self.height+1<self.height&&i==p.host+1{p.neighbor_changed[1]=true;}
            }
        }
        self.heads.remove(&i);self.restored_heads.remove(&i);
        if i%self.height>0{self.heads.remove(&(i-1));self.restored_heads.remove(&(i-1));}
    }
    fn grown(&mut self,source:usize,child:usize,source_role:Species,role:Species,independent:bool){
        if self.graph_enabled&&!independent&&source_role==Plant&&role==Plant{
            let d=source.abs_diff(child);
            if (d==1&&source/self.height==child/self.height)||d==self.height{
                self.graph_grown+=u64::from(self.graph_edges.insert((source.min(child),source.max(child))));
            }
        }
        if !independent&&source_role==Plant&&role==Plant&&source%self.height>0&&source==child+1 {
            self.heads.insert(child);self.restored_heads.remove(&child);
        }
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
#[derive(Serialize,Deserialize)]
pub struct Trial {
    pub no_expiry: bool,
    pub(super) positions: Vec<Option<usize>>,
    pub(super) records: Vec<Individual>,
    pub(super) moving: bool,
    pub(super) rest:bool,
    cooldown:u32,
    #[serde(skip)] r373_direct_vertical_proof:Option<DirectVerticalProof>,
}

impl Trial {
    pub(crate) fn r373_enable_direct_vertical_proof(&mut self,height:usize){assert!(height>1&&self.positions.len()%height==0&&self.r373_direct_vertical_proof.is_none());self.r373_direct_vertical_proof=Some(DirectVerticalProof{height,heads:Default::default(),restore_atomic_host:false,projection:None,restored_heads:Default::default(),graph_enabled:false,graph_edges:Default::default(),graph_grown:0,graph_invalidated:0,actual_projection_transactions:0,actual_projection_rows:Vec::new()});}
    pub(crate) fn r373_invalidate_direct_vertical(&mut self,i:usize){if let Some(p)=&mut self.r373_direct_vertical_proof{p.invalidate(i);}}
    pub(crate) fn r373_direct_vertical_marked(&self,i:usize)->Option<bool>{self.r373_direct_vertical_proof.as_ref().map(|p|p.heads.contains(&i))}
    pub(crate) fn r376_enable_atomic_host_restore(&mut self){let p=self.r373_direct_vertical_proof.as_mut().expect("operation observer");assert!(!p.restore_atomic_host&&p.projection.is_none());p.restore_atomic_host=true;}
    pub(crate) fn r376_mark_restored(&self,i:usize)->bool{self.r373_direct_vertical_proof.as_ref().is_some_and(|p|p.restored_heads.contains(&i))}
    pub(crate) fn r377_enable_operation_graph(&mut self){let p=self.r373_direct_vertical_proof.as_mut().expect("operation observer");assert!(!p.graph_enabled&&p.graph_edges.is_empty());p.graph_enabled=true;}
    pub(crate) fn r377_graph_path(&self,i:usize)->Option<(u8,[usize;4])>{self.r373_direct_vertical_proof.as_ref()?.graph_path(i,self.positions.len())}
    #[cfg(feature="physical-plant-operation-links")] pub(crate) fn r377_link_oracle_rows(&self)->(Vec<usize>,Vec<(usize,usize)>){
        let p=self.r373_direct_vertical_proof.as_ref().expect("independent graph observer enabled");assert!(p.projection.is_none()&&p.graph_enabled&&p.restore_atomic_host);
        (p.heads.iter().copied().collect(),p.graph_edges.iter().copied().collect())
    }
    pub(crate) fn r376_begin_projection(&mut self,host:usize,kind:u8){
        if let Some(p)=&mut self.r373_direct_vertical_proof{
            if !p.restore_atomic_host{return;}
            assert!(p.projection.is_none(),"atomic projection cannot nest");p.actual_projection_transactions+=1;
            let saved=[host%p.height>0&&p.heads.contains(&(host-1)),host%p.height+1<p.height&&p.heads.contains(&host)];
            p.projection=Some(AtomicProjectionMark{host,kind,saved,neighbor_changed:[false;2]});
        }
    }
    pub(super) fn surviving_founders(&self,s:Species)->usize {
        self.records.iter().filter(|a|a.ordinary_founder() && a.species==s && a.finish.is_none()).count()
    }
    pub(super) fn start(u: &mut Universe, no_expiry: bool) {
        assert!(u.life_trial.is_none());
        assert!(u.simulation_ticks==0 || u.birth.iter().all(|&v|v==0),
            "seasonal founders must start on an unaged map");
        let mut trial = Self {
            no_expiry, positions: vec![None; u.cells.len()], records: Vec::new(), moving:false, rest:false, cooldown:0, r373_direct_vertical_proof:None,
        };
        for (i, cell) in u.cells.iter().enumerate() {
            if lifecycle::tracks_life(cell.species) {
                assert!(!woodland::tissue(cell.species),"start woody cohorts from seeds");
                trial.register(i, cell.species, u.simulation_ticks, None);
            }
        }
        u.life_trial = Some(trial);
    }

    fn attach(&mut self,id:usize,i:usize,role:Species) {
        self.r373_invalidate_direct_vertical(i);
        assert!(self.positions[i].replace(id).is_none(),"unrecorded tissue overwrite");
        let record=&mut self.records[id];
        assert_eq!(record.species,organism(role));
        for (value,delta) in record.parts.iter_mut().zip(counts(role)) {*value+=delta;}
    }

    fn register(&mut self,i:usize,role:Species,tick:u32,parent:Option<usize>) {
        let id=self.records.len();
        self.records.push(Individual::new(role,parent,tick));
        self.attach(id,i,role);
    }

    pub fn offspring(&mut self, i: usize, j: usize, species: Species, tick: u32) {
        let parent = self.positions[i].expect("parent identity missing");
        self.records[parent].last_brood=Some(tick);
        self.register(j,species,tick,Some(parent));
    }

    pub(super) fn adult_ready(&mut self,i:usize,tick:u32)->bool {
        let id=self.positions[i].expect("missing adult identity");
        self.records[id].matured=true;
        self.records[id].last_brood.map_or(true,|last|tick-last>=self.cooldown)
    }

    pub fn transfer(&mut self, src: usize, dst: usize, swap: bool) {
        self.r373_invalidate_direct_vertical(src);self.r373_invalidate_direct_vertical(dst);
        assert!(swap || self.positions[dst].is_none(), "unrecorded organism overwrite");
        self.positions.swap(src, dst);
    }

    fn remove(&mut self,i:usize,cell:Cell,temp:i16,tick:u32,outcome:Outcome) {
        self.r373_invalidate_direct_vertical(i);
        let role=cell.species;
        let id=self.positions[i].take().expect("tissue removal without identity");
        let record=&mut self.records[id];
        assert_eq!(record.species,organism(role));
        for (value,delta) in record.parts.iter_mut().zip(counts(role)) {
            *value=value.checked_sub(delta).expect("removed organ twice");
        }
        if !record.living() && record.finish.is_none() {
            assert!(tick>=record.birth);
            record.finish=Some((tick,outcome));
            record.endpoint=Some((i,cell,temp));
        }
    }

    pub(super) fn replace(&mut self,i:usize,old:Cell,temp:i16,new:Species,tick:u32) {
        if self.moving {return;}
        if lifecycle::tracks_life(old.species){self.remove(i,old,temp,tick,Outcome::Overwritten);}
        if lifecycle::tracks_life(new){self.register(i,new,tick,None);}
    }

    pub(super) fn audit(&self,u:&Universe) {
        assert!(!self.moving);
        assert_eq!(self.positions.len(),u.cells.len());
        let mut owned=vec![[0usize;3];self.records.len()];
        for (pos,cell) in self.positions.iter().zip(&u.cells) {
            assert_eq!(pos.is_some(),lifecycle::tracks_life(cell.species),"untracked {:?}",cell.species);
            if let Some(id)=*pos {
                assert_eq!(self.records[id].species,organism(cell.species));
                for (n,delta) in owned[id].iter_mut().zip(counts(cell.species)){*n+=delta;}
            }
        }
        super::shared_bed::audit_life(u,&mut owned);
        super::botany::quarter_bridge::audit(u,&mut owned);
        for (id,(record,parts)) in self.records.iter().zip(owned).enumerate() {
            assert_eq!(parts,record.parts,"identity {id}");
            if fauna::is_animal(record.species)||matches!(record.species,Seed|TreeSeed){
                assert!(parts[0]<=1,"duplicate single-cell ID");
            }
            assert_eq!(record.living(),record.finish.is_none(),"lost or resurrected ID {id}");
            assert!(record.birth<=u.simulation_ticks);
            assert_eq!(record.finish.is_some(),record.endpoint.is_some());
            if let Some((tick,cause))=record.finish {
                assert!((record.birth..=u.simulation_ticks).contains(&tick));
                assert!(!self.no_expiry || cause!=Outcome::Expired);
            }
            if let Some(origin)=&record.residual_tree_origin {
                assert_eq!(record.species,TreeSeed);
                assert!(record.parent.is_none()&&!record.arrival&&!record.ordinary_founder());
                assert!(origin.owner<id&&origin.source<u.cells.len()&&origin.destination<u.cells.len());
                assert_eq!(origin.source_cell.species,Species::TreeLeaf);
                assert!(origin.source_owner_parts[0]>0&&(origin.source_owner_parts[1]==0||origin.source_owner_parts[2]==0));
                assert!(botany::water(origin.source_cell.rb)>=2&&botany::nutrient(origin.source_cell.rb)>=2);
                let whole=&self.records[origin.owner];
                assert_eq!(whole.species,TreeStem);
                assert_eq!(whole.finish,Some(origin.whole_finish));
                assert!(whole.birth<=record.birth&&origin.whole_finish.0<record.birth);
            }
            if let Some(parent)=record.parent {
                assert!(parent<id);
                let p=&self.records[parent];
                assert!(p.birth<=record.birth && p.finish.map_or(true,|end|end.0>=record.birth));
            }
        }
    }
}

pub(super) fn lost(u:&mut Universe,i:usize,outcome:Outcome) {
    if let Some(t)=&mut u.life_trial {
        t.remove(i,u.cells[i],u.temperatures[i],u.simulation_ticks,outcome);
    }
}

pub(super) fn grow(u:&mut Universe,i:usize,j:usize,role:Species,independent:bool) {
    if let Some(t)=&mut u.life_trial {
        if independent {
            let owner=t.positions[i].expect("missing tissue parent");
            let whole=&t.records[owner];let now=u.simulation_ticks;
            // Only the actual woody-leaf seed emission from a previously
            // ended whole tree gets this explicitly non-founder origin.
            // Ordinary parent links still face the exact old strict audit.
            let residual=if role==TreeSeed&&u.cells[i].species==Species::TreeLeaf&&whole.species==TreeStem {
                match whole.finish {
                    Some(finish) if finish.0<now=>Some(ResidualTreeOrigin{
                        owner,source:i,destination:j,source_cell:u.cells[i],source_temperature:u.temperatures[i],
                        source_birth_stamp:u.birth[i],whole_finish:finish,source_owner_parts:whole.parts,
                    }),
                    _=>None,
                }
            }else{None};
            if let Some(origin)=residual {
                assert!(origin.source_owner_parts[0]>0&&(origin.source_owner_parts[1]==0||origin.source_owner_parts[2]==0));
                assert_eq!(u.cells[j].species,Species::Empty);
                assert!(botany::water(origin.source_cell.rb)>=2&&botany::nutrient(origin.source_cell.rb)>=2);
                t.register(j,role,now,None);
                t.records.last_mut().unwrap().residual_tree_origin=Some(origin);
            }else{t.offspring(i,j,role,now);}
        }
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}
        if let Some(p)=&mut t.r373_direct_vertical_proof{p.grown(i,j,u.cells[i].species,role,independent);}
    }
}

// Called only immediately after the explicit original host Claim is put
// back by the same real atomically-scoped shared-bed operation. No owner ID
// selects a mark: the actual original host and no real neighbor mutation do.
pub(crate) fn r376_end_projection(u:&mut Universe,host:usize,kind:u8){
    if let Some(t)=&mut u.life_trial{
        if let Some(p)=&mut t.r373_direct_vertical_proof {
            if !p.restore_atomic_host{return;}
            let tx=p.projection.take().expect("missing atomic projection begin");assert_eq!((tx.host,tx.kind),(host,kind));
            let mut restored=[false;2];let mut owners=[None;2];
            let heads=[host.checked_sub(1).filter(|_|host%p.height>0),Some(host).filter(|_|host%p.height+1<p.height)];
            for j in 0..2{
                if tx.saved[j]&&!tx.neighbor_changed[j]{
                    let h=heads[j].expect("saved legal edge");
                    if u.cells[h].species==Plant&&u.cells[h+1].species==Plant{
                        p.heads.insert(h);p.restored_heads.insert(h);restored[j]=true;
                        // Actual independent observer falsifies an unsafe
                        // restoration after its operation-derived decision.
                        let a=t.positions[h];let b=t.positions[h+1];
                        assert!(a.is_some()&&a==b,"R376 restoration joined independent real owners");owners[j]=a;
                    }
                }
            }
            if tx.saved.iter().any(|&v|v){p.actual_projection_rows.push((u.simulation_ticks,host,kind,tx.saved,tx.neighbor_changed,restored,owners));}
        }
    }
}
pub(crate) fn r376_projection_evidence(u:&Universe)->serde_json::Value{
    let p=u.life_trial.as_ref().unwrap().r373_direct_vertical_proof.as_ref().unwrap();assert!(p.projection.is_none());
    serde_json::json!({"actualAtomicHostRestoreEnabled":p.restore_atomic_host,"actualAtomicProjectionTransactions":p.actual_projection_transactions,
      "actualProjectionRowsWithPreviouslyMarkedEndpoints":p.actual_projection_rows,
      "actualRestoredCurrentEdgeCount":p.restored_heads.len(),"actualProjectionRowsOrder":["tick","host","kind","savedBeforeProjection","actualNeighborMutation","restored","independentTrueRestoredOwnerAudit"],"trueOwnerAuditDoesNotSelectRestoration":true})
}
pub(crate) fn r377_graph_evidence(u:&Universe)->serde_json::Value{
    let t=u.life_trial.as_ref().unwrap();let p=t.r373_direct_vertical_proof.as_ref().unwrap();let mut invalid=Vec::new();
    for &(a,b) in &p.graph_edges{
        let x=t.positions[a];let y=t.positions[b];
        if x.is_none()||x!=y||u.cells[a].species!=Plant||u.cells[b].species!=Plant{invalid.push((a,b,x,y));}
    }
    serde_json::json!({"actualOperationGraphEnabled":p.graph_enabled,"actualCurrentVegetativeGraphEdges":p.graph_edges.len(),
       "actualNewGraphEdgesInserted":p.graph_grown,"actualGraphEdgesInvalidated":p.graph_invalidated,
       "actualInvalidTrueOwnerGraphRows":invalid,"graphOwnerAuditDoesNotChooseEdge":true,"atomicHostOnlyRestoresOriginalDirectMarkNotGraphEdges":true})
}
pub(crate) fn r373_actual_vertical_snapshot(u:&Universe)->serde_json::Value{
    let t=u.life_trial.as_ref().unwrap();let p=t.r373_direct_vertical_proof.as_ref().unwrap();let mut bad=Vec::new();
    for &i in &p.heads{
        let a=t.positions[i];let b=t.positions.get(i+1).copied().flatten();
        if i%p.height+1>=p.height||u.cells[i].species!=Plant||u.cells[i+1].species!=Plant||a.is_none()||a!=b{
            bad.push((i,a,b,u.cells[i].species as u8,u.cells.get(i+1).map(|c|c.species as u8)));
        }
    }
    serde_json::json!({"actualMarkedEdges":p.heads.len(),"actualInvalidTrueOwnerEdges":bad})
}

pub(super) fn seed_head(u:&mut Universe,i:usize) {
    if let Some(t)=&mut u.life_trial {
        let parent=t.positions[i].expect("seed head without plant");
        t.remove(i,u.cells[i],u.temperatures[i],u.simulation_ticks,Outcome::SeedSet);
        t.register(i,Seed,u.simulation_ticks,Some(parent));
    }
}

pub(super) fn arrive(u:&mut Universe,i:usize,s:Species) {
    if let Some(t)=&mut u.life_trial {
        assert_eq!(u.cells[i].species,Species::Empty);
        t.register(i,s,u.simulation_ticks,None);
        t.records.last_mut().unwrap().arrival=true;
    }
}

pub(super) fn germinate(u:&mut Universe,i:usize,root:Option<usize>) {
    if let Some(t)=&mut u.life_trial {
        let seed=t.positions[i].expect("missing seed identity");
        let new=if root.is_some(){TreeStem}else{Plant};
        t.remove(i,u.cells[i],u.temperatures[i],u.simulation_ticks,Outcome::Germinated);
        let arrival=t.records[seed].arrival;
        t.register(i,new,u.simulation_ticks,Some(seed));
        t.records.last_mut().unwrap().arrival=arrival;
        if let Some(j)=root {t.attach(t.positions[i].unwrap(),j,TreeRoot);}
    }
}

#[derive(Default, Debug)]
struct Cohort {
    total_ticks: u128,
    count: u64,
    alive: u64,
    eaten: u64,
    germinated: u64,
}

impl Cohort {
    fn include(&mut self, a: &Individual, now: u32) {
        self.count += 1;
        self.total_ticks += (a.finish.map_or(now,|v|v.0) - a.birth) as u128;
        match a.finish {
            None=>self.alive+=1,
            Some((_,Outcome::Eaten))=>self.eaten+=1,
            Some((_,Outcome::Germinated))=>self.germinated+=1,
            _=>{}
        }
    }

    fn verdict(&self, mean_ticks: u64) -> &'static str {
        if self.count == 0 || self.germinated>0 { return "invalid"; }
        if 5 * self.total_ticks >= 6 * self.count as u128 * mean_ticks as u128 {
            if self.alive == 0 { "pass" } else { "lower-bound-pass" }
        } else if self.alive == 0 { "below-target" } else { "pending" }
    }
}

#[test]
fn lifetime_mean_includes_early_deaths_and_censored_survivors() {
    for (s, target) in [
        (Mite,79920), (Predator,160560), (Species::Seed,1036080),
        (Species::Plant,390960), (Species::Fungus,39600), (Species::TreeSeed,2303280),
        (Species::TreeRoot,5068080), (Species::TreeStem,5068080), (Species::TreeLeaf,5068080),
    ] {
        assert_eq!(6 * lifecycle::design_mean_ticks(s), 5 * target);
    }
    let mut group = Cohort::default();
    assert_eq!(group.verdict(10), "invalid");
    for life in [6,10,14,18] {
        group.include(&Individual {finish:Some((8+life,Outcome::Exhausted)),..Individual::new(Mite,None,8)}, 30);
    }
    assert_eq!(group.verdict(10), "pass");
    group.total_ticks -= 1;
    assert_eq!(group.verdict(10), "below-target");
    for (now, expected) in [(12,"pending"), (14,"lower-bound-pass")] {
        let mut observed = Cohort::default();
        for death in [Some(6),None,None,None] {
            observed.include(&Individual {finish:death.map(|d|(d,Outcome::Exhausted)),..Individual::new(Mite,None,0)}, now);
        }
        assert_eq!(observed.verdict(10), expected);
    }
}

#[test]
fn expiry_switch_keeps_senescence_and_starvation() {
    for no_expiry in [false, true] {
        let mut s = Scenario::new(1,1);
        s.set_with(0,0,Mite,8,0);
        lifecycle::born(&mut s.u,0);
        Trial::start(&mut s.u,no_expiry);
        // Beyond the last expiry bin, on a maintenance boundary.
        let period=fauna::MAINTENANCE_STRIDE*8;
        s.u.restore_simulation_ticks(period*120);
        fauna::step(&mut s.u);
        if no_expiry {
            assert!(matches!(lifecycle::stage_at(&s.u,0),lifecycle::Stage::Old));
            assert_eq!(s.u.cells[0].ra,4, "must still pay old-age maintenance");
            s.u.restore_simulation_ticks(period*121);
            fauna::step(&mut s.u);
        }
        assert_eq!(s.u.cells[0].species, Species::Organic);
        let trial = s.u.life_trial.as_ref().unwrap();
        trial.audit(&s.u);
        assert_eq!(trial.records[0].finish.map(|v|v.0), Some(s.u.simulation_ticks));
    }
}

fn basin(seed: u32, no_expiry: bool) -> Scenario {
    seasonal_basin(seed,no_expiry,0)
}

fn seasonal_basin(seed:u32,no_expiry:bool,start:u32)->Scenario {
    seasonal_basin_layout(seed,no_expiry,start,false)
}

fn seasonal_basin_layout(seed:u32,no_expiry:bool,start:u32,fungi:bool)->Scenario {
    let mut s = Scenario::new(40,26);
    s.u.seed_initial_simulation(seed);
    s.soil(0,19,40,25,6,7);
    for x in 0..40 { s.set(x,25,Species::Wall); }
    for x in 3..36 {
        if x%4 == 0 { s.set(x,18,Species::Wood); }
        else {
            s.set_with(x,19,Species::Soil,5,4);
            s.set_with(x,18,Species::Plant,82,botany::pack(2,1));
        }
    }
    for x in [13,19,25,31] { s.set(x,17,Mite); }
    s.set(37,18,Predator);
    if fungi {
        for x in [4,12,20,28] {
            s.set_with(x,17,Fungus,52,botany::pack(2,1));
        }
    }
    s.u.restore_simulation_ticks(start);
    Trial::start(&mut s.u,no_expiry);
    s
}

#[test]
fn meadow_recruitment_in_daylight_and_darkness() {
    use super::scenarios::planting_bed;
    for profile in 0..3 {
        let mut s=planting_bed(15,8);
        s.u.test_root_contiguous_reach=profile==2;
        s.u.test_generous_ecology=profile==2;
        if profile==0 {s.u.habitat.transmission=Some(0);}
        Trial::start(&mut s.u,false);
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        for day in 1..=3 {
            s.run(DAY_TICKS);
            let trial=s.u.life_trial.as_ref().unwrap();
            trial.audit(&s.u);
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
            let seeds=trial.records.iter().filter(|r|r.species==Seed&&r.parent.is_some());
            let made=seeds.clone().count();
            let sprouted=seeds.filter(|r|matches!(r.finish,Some((_,Outcome::Germinated)))).count();
            println!("MEADOW_SEEDS profile={profile} day={day} made={made} sprouted={sprouted} bank={} grass={}",
                s.count(Seed),s.count(Plant));
        }
    }
}

#[test]
fn germination_starts_one_whole_plant() {
    for kind in [Seed,TreeSeed] {
        let mut s=Scenario::new(5,5);
        s.soil(0,3,5,5,5,6);
        s.set(2,2,kind);
        Trial::start(&mut s.u,true);
        let i=s.idx(2,2);
        for _ in 0..128 {
            s.run(8);
            if s.u.cells[i].species!=kind {break;}
        }
        let t=s.u.life_trial.as_ref().unwrap();
        t.audit(&s.u);
        assert_eq!(t.records.len(),2);
        let mut dormancy=Cohort::default();
        dormancy.include(&t.records[0],s.u.simulation_ticks);
        assert_eq!(dormancy.verdict(1),"invalid","sprouting invalidates a storage trial");
        assert_eq!(t.records[0].finish,Some((s.u.simulation_ticks,Outcome::Germinated)));
        assert_eq!(t.records[1].parent,Some(0));
        assert_eq!(t.records[1].birth,s.u.simulation_ticks);
        if kind==TreeSeed {
            assert_eq!(t.records[1].parts,[2,1,1]);
            assert_eq!(t.positions[i],t.positions[i+1]);
            s.u.paint(2,3,1,Species::Empty);
        } else {
            assert_eq!(t.records[1].parts,[1,0,0]);
            s.u.paint(2,2,1,Species::Empty);
        }
        let t=s.u.life_trial.as_ref().unwrap();
        t.audit(&s.u);
        assert_eq!(t.records[1].finish,Some((s.u.simulation_ticks,Outcome::Overwritten)));
    }
}

#[test]
fn fragments_share_a_colony_but_mature_fungi_reproduce() {
    let mut observed=[false;2];
    for age in 1..=2 {
        for seed in 0..96 {
            let mut s=Scenario::new(5,3);
            s.u.seed_initial_simulation(seed);
            for x in 0..5 {for y in [0,2] {s.set(x,y,Species::Wall);}}
            s.set_with(2,1,Fungus,100,botany::pack(3,4));
            lifecycle::born(&mut s.u,7);
            Trial::start(&mut s.u,true);
            // Only the boundary fixture sets an age. Survival runs use real ticks.
            s.u.restore_simulation_ticks(age*lifecycle::TICKS_PER_PHASE);
            botany::step_cell(&mut s.u,2,1,100);
            let t=s.u.life_trial.as_ref().unwrap();
            t.audit(&s.u);
            let Some(j)=[4usize,10].iter().copied().find(|&j|t.positions[j].is_some()) else {continue;};
            let child=t.positions[j].unwrap();
            assert_eq!(child,if age==1 {0} else {1});
            if age==2 {assert_eq!(t.records[child].parent,Some(0));}
            s.u.paint(2,1,1,Species::Empty);
            let t=s.u.life_trial.as_ref().unwrap();
            t.audit(&s.u);
            assert_eq!(t.records[0].finish.is_some(),age==2);
            assert!(t.records[child].finish.is_none());
            s.u.paint((j/3) as i32,1,1,Species::Empty);
            let t=s.u.life_trial.as_ref().unwrap();
            t.audit(&s.u);
            assert!(t.records.iter().all(|a|a.finish.is_some()));
            observed[age as usize-1]=true;
            break;
        }
    }
    assert_eq!(observed,[true,true]);
}

#[test]
fn resume_trial_branch_preserves_lineage_and_world() {
    let mut s=basin(73,true);
    s.run(256);
    s.u.push_undo();
    let identities=s.u.life_trial.clone();
    s.run(1536);
    let result=s.u.life_trial.clone();
    let grid=s.u.cells.clone();
    let rng=s.u.simulation_random_state();
    assert!(s.u.pop_undo());
    s.u.life_trial=identities;
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    s.run(1536);
    assert_eq!(s.u.life_trial,result);
    assert_eq!(s.u.cells,grid);
    assert_eq!(s.u.simulation_random_state(),rng);
}

#[test]
fn tracking_does_not_change_the_world_or_random_stream() {
    let mut control = basin(16,false);
    control.u.life_trial = None;
    let mut trial = basin(16,true);
    for _ in 0..64 {
        control.run(8);
        trial.run(8);
        trial.u.life_trial.as_ref().unwrap().audit(&trial.u);
        assert_eq!(control.u.cells, trial.u.cells);
        assert_eq!(control.u.temperatures, trial.u.temperatures);
        assert_eq!(control.u.birth, trial.u.birth);
        assert_eq!(control.u.simulation_random_state(),trial.u.simulation_random_state());
    }
}

// A destructive viability check on a copy. Use the real stored reserves
// and age on a lit, moist bed at 20 C without modifying the storage arm.
fn viable_on_bed(source:&Universe,i:usize)->bool {
    let mut bed=Scenario::new(3,4);
    bed.soil(0,2,3,4,5,7);
    let j=bed.idx(1,1);
    let kind=source.cells[i].species;
    bed.u.cells[j]=source.cells[i];
    bed.u.birth[j]=source.birth[i];
    Trial::start(&mut bed.u,source.life_trial.as_ref().unwrap().no_expiry);
    bed.u.restore_simulation_ticks(source.simulation_ticks);
    for _ in 0..128 {
        match kind {
            Seed=>botany::step_cell(&mut bed.u,1,1,100),
            TreeSeed=>woodland::step(&mut bed.u,1,1,100),
            _=>unreachable!()
        }
        if bed.u.cells[j].species!=kind {
            bed.u.life_trial.as_ref().unwrap().audit(&bed.u);
            return matches!(bed.u.cells[j].species,Plant|TreeStem);
        }
        bed.u.simulation_ticks+=8;
    }
    false
}

#[test]
#[ignore]
fn dormant_seed_lifetime_diagnostic() {
    // Predefined dry storage on rock. This narrow fixture is not a
    // substitute for sampling independent habitats and starting seasons.
    for no_expiry in [false,true] {
        let mut s=Scenario::new(4,5);
        s.u.seed_initial_simulation(73);
        for x in 0..4 {
            s.set(x,4,Species::Stone);
            s.set(x,3,if x%2==0 {Seed} else {TreeSeed});
            lifecycle::born(&mut s.u,x*5+3);
        }
        Trial::start(&mut s.u,no_expiry);
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        let mut samples=[0;2];
        let mut failures=[0;2];
        let mut groups:[Cohort;2]=Default::default();
        let targets=[1036080,2303280];
        for _ in 0..targets[1]/8 {
            s.run(8);
            let now=s.u.simulation_ticks;
            if now%(5*DAY_TICKS)!=0 && !targets.contains(&now){continue;}
            let t=s.u.life_trial.as_ref().unwrap();
            t.audit(&s.u);
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
            for (id,record) in t.records.iter().enumerate(){
                let k=id%2;
                if now>targets[k] {continue;}
                if record.finish.is_none() {
                    samples[k]+=1;
                    if !viable_on_bed(&s.u,id*5+3) {failures[k]+=1;}
                }
                if now==targets[k] {groups[k].include(record,now);}
            }
        }
        for (k,kind) in [Seed,TreeSeed].iter().copied().enumerate() {
            let g=&groups[k];
            assert_eq!(g.count,2);
            assert_eq!(g.germinated,0);
            let verdict=if failures[k]>0 {"failed-viability"} else if no_expiry {
                g.verdict(lifecycle::design_mean_ticks(kind))
            } else {"control"};
            println!("LIFE-SEED {:?} no_expiry={} {:?} probes={} failed={} status={}",kind,no_expiry,g,samples[k],failures[k],verdict);
            assert_eq!(failures[k],0);
            if !no_expiry {assert_eq!(g.alive,0,"natural lifespan was bypassed");}
        }
    }
}


#[derive(Default)]
pub(super) struct Habitat {
    pub transmission:Option<u32>,
    pub growth:bool,
    pub brood:bool,
    pub unpaced:bool,
    pub early_kill:bool,
    pub pause_pursuit:bool,
    pub measure_hunger:bool,
    pub retain_water:Option<[bool;2]>,
    pub winter:Option<[bool;2]>,
    pub closed:bool,
    // Per species: drinks, vapor releases, maintenance payments, dry payments.
    pub water_flux:[[u32;4];2],
    pub roam_grass:bool,
    pub prey_brood:bool,
    pub hunger_steps:[u32;5],
    pub deferred_broods:u32,
    pub roam_steps:u32,
    pub meals:Vec<(u32,u8,u8)>,
    pub last_routes:Vec<(u32,bool,bool)>,
    pub uptake:bool,
    pub absorbed:u32,
    pub part_grass:bool,
    pub budget:usize,
    pub routed:u32,
    pub parted:u32,
}

#[test]
fn canopy_light_and_interception_use_real_drops() {
    for transmission in [0,85,92] {
        let mut s=Scenario::new(1,33);
        for y in 0..32 {s.set(0,y,Species::Water);}
        s.u.habitat.transmission=Some(transmission);
        let field=s.u.light_field();
        assert_eq!(field[1],transmission as u8);
        assert!(field[32]<botany::LIGHT_MIN);
        for y in 0..=32 {assert_eq!(field[y],super::climate::light_at(&s.u,0,y));}
    }
    for (material,temp,amount,takes) in [
        (Plant,20,5,true),(Species::TreeLeaf,20,3,true),(Plant,20,6,false),
        (Plant,0,2,false),(Species::Wall,20,0,false),
    ] {
        let mut s=Scenario::new(1,2);
        s.set(0,0,Species::Water);
        s.set_with(0,1,material,90,botany::pack(amount,0));
        s.u.temperatures[1]=temp;
        s.u.habitat.uptake=true;
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        super::climate::step(&mut s.u);
        assert_eq!(s.u.habitat.absorbed,u32::from(takes));
        assert_eq!(s.u.cells[0].species==Species::Empty,takes);
        assert_eq!(s.u.ecology_stats()[25..=26],ledger);
    }
}

// Same starting minerals, including each removed animal's structural unit.
// Record exposure at 120-tick intervals, never infer daylight from noon alone.
#[test]
#[ignore]
fn canopy_factorial_screen() {
    for animals in [false,true] {
        for transmission in [0,85,92] {
            for uptake in [false,true] {
                let mut days=[[0usize;5];6];
                let (mut lit,mut exposed,mut absorbed,mut grown)=(0usize,0usize,0u32,0usize);
                for seed in 1..=6 {
                    let mut s=basin(seed,false);
                    let ledger=s.u.ecology_stats()[25..=26].to_vec();
                    if !animals {
                        s.u.life_trial=None;
                        for (x,y) in [(13,17),(19,17),(25,17),(31,17),(37,18)] {
                            let removed=s.idx(x,y);
                            s.u.cells[removed]=super::EMPTY_CELL;
                            let soil=s.idx(x,19);
                            s.u.cells[soil].ra+=1;
                        }
                        Trial::start(&mut s.u,false);
                    }
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    s.u.habitat.transmission=Some(transmission);
                    s.u.habitat.uptake=uptake;
                    for sample in 1..=480 {
                        s.run(120);
                        let stats=s.u.ecology_stats();
                        assert_eq!(stats[25..=26],ledger,"seed {seed} sample {sample}");
                        if s.u.daylight()>=botany::LIGHT_MIN {
                            let field=s.u.light_field();
                            for (i,c) in s.u.cells.iter().enumerate() {
                                if c.species!=Plant {continue;}
                                exposed+=1;
                                lit+=usize::from(field[i]>=botany::LIGHT_MIN);
                            }
                        }
                        if sample%80==0 {
                            s.u.life_trial.as_ref().unwrap().audit(&s.u);
                            for (n,sp) in [Plant,Seed,Mite,Predator,Species::Organic].iter().enumerate() {
                                days[sample/80-1][n]+=s.count(*sp);
                            }
                        }
                    }
                    absorbed+=s.u.habitat.absorbed;
                    grown+=s.u.life_trial.as_ref().unwrap().records.iter().filter(|r|
                        r.species==Plant && r.parent.is_some() &&
                        r.finish.map_or(s.u.simulation_ticks,|v|v.0)-r.birth>=DAY_TICKS/2).count();
                }
                println!("CANOPY animals={animals} light={transmission} uptake={uptake} absorbed={absorbed} lit={lit}/{exposed} new_adults={grown} days={days:?}");
            }
        }
    }
}

// A bounded screen of candidate rules in the deficient reference basin.
// Identical founders and resource budgets in every arm. An inconclusive
// lower bound at day 20 stays pending, never promoted to a pass.
#[test]
#[ignore]
fn lifetime_intervention_screen() {
    // Explicit intervals keep the reference and intervention arms stable.
    for (name,stride,bite,cooldown,rest,sight,budget,part) in [
        ("reference",56,false,0,false,7,0,false),
        ("bite",56,true,0,false,7,0,false),
        ("maintenance",84,false,0,false,7,0,false),
        ("unpaced",84,false,0,false,7,0,false),
        ("paced-bites",84,true,0,false,7,0,false),
        ("paced-bites-sight",84,true,0,false,9,48,false),
        ("growth",84,false,0,false,7,0,false),
        ("brood-fast",84,false,0,false,7,0,false),
        ("both-fast",84,false,0,false,7,0,false),
        ("brood",56,false,DAY_TICKS/8,false,7,0,false),
        ("rest",56,false,0,true,7,0,false),
        ("bite+brood",56,true,DAY_TICKS/8,false,7,0,false),
        ("combined",84,true,DAY_TICKS/8,true,7,0,false),
        ("sight9",84,false,0,false,9,48,false),
        ("brush7x24",84,false,0,false,7,24,true),
        ("brush7x48",84,false,0,false,7,48,true),
        ("brush9x24",84,false,0,false,9,24,true),
        ("brush9x48",84,false,0,false,9,48,true),
        ("brush+brood",84,true,DAY_TICKS/8,false,9,48,true),
        ("paced-canopy",84,true,0,false,9,48,true),
        ("paced-canopy-24",84,true,0,false,9,24,true),
    ] {
        let mut groups:[Cohort;4]=Default::default();
        let mut adults=[0;2];
        for seed in [16,73,191] {
            let mut s=basin(seed,true);
            s.u.test_animal_cost_stride=stride;
            s.u.test_partial_leaf_grazing=bite;
            s.u.test_predator_sight=sight;
            s.u.habitat.closed=true;
            s.u.habitat.early_kill=true; // Retain the historical intervention baseline.
            s.u.habitat.retain_water=Some([false;2]);
            s.u.habitat.winter=Some([false;2]);
            s.u.habitat.unpaced=name=="unpaced";
            s.u.habitat.growth=matches!(name,"growth"|"both-fast");
            s.u.habitat.brood=matches!(name,"brood-fast"|"both-fast");
            s.u.habitat.budget=budget;
            s.u.habitat.part_grass=part;
            let trial=s.u.life_trial.as_mut().unwrap();
            trial.cooldown=cooldown;
            trial.rest=rest;
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new();
            for quarter in 1..=80 {
                s.run(DAY_TICKS/4);
                let t=s.u.life_trial.as_ref().unwrap();
                t.audit(&s.u);
                let stats=s.u.ecology_stats();
                assert_eq!(stats[25..=26],ledger,"ledger drift {name} {seed}");
                let counts=[stats[Plant as usize],stats[Mite as usize],stats[Predator as usize]];
                let extinct=counts[1]+counts[2]==0;
                if quarter%4==0 || extinct {daily.push((quarter,counts));}
                if extinct {break;}
            }
            let t=s.u.life_trial.as_ref().unwrap();
            for r in t.records.iter().filter(|r|fauna::is_animal(r.species)) {
                let species=usize::from(r.species==Predator);
                let child=r.parent.is_some();
                groups[species+2*usize::from(child)].include(r,s.u.simulation_ticks);
                if child && r.matured {adults[species]+=1;}
            }
            println!("LIFE_TRAJECTORY {name} seed={seed} days={daily:?} events={:?} routed={} parted={}",s.u.test_fauna_tally,s.u.habitat.routed,s.u.habitat.parted);
        }
        assert_eq!((groups[0].count,groups[1].count),(12,3));
        for (i,g) in groups.iter().enumerate() {
            let species=if i%2==0 {Mite}else{Predator};
            let mean=lifecycle::design_mean_ticks(species);
            let days=if g.count==0 {None}else{Some(g.total_ticks as f64/g.count as f64/DAY_TICKS as f64)};
            println!("LIFE_SCREEN {name} {species:?} founders={} n={} alive={} eaten={} days={days:?} status={}",
                i<2,g.count,g.alive,g.eaten,g.verdict(mean));
        }
        println!("LIFE_MATURE {name} mites={} predators={}",adults[0],adults[1]);
    }
}

#[test]
#[ignore]
fn lifetime_basin_diagnostic() {
    // This is the known deficient reference habitat, not the acceptance run.
    // Each arm has exactly four founder mites and one founder predator per seed.
    for no_expiry in [false,true] {
        let mut groups: [Cohort;4] = Default::default();
        for seed in [16,73,191] {
            let mut s = basin(seed,no_expiry);
            let ledger = s.u.ecology_stats()[25..=26].to_vec();
            for _ in 0..(10 * DAY_TICKS / 120) {
                s.run(120);
                let trial = s.u.life_trial.as_ref().unwrap();
                trial.audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                if trial.records.iter().filter(|a|fauna::is_animal(a.species)).all(|a| a.finish.is_some()) { break; }
            }
            let trial = s.u.life_trial.as_ref().unwrap();
            for a in trial.records.iter().filter(|a|fauna::is_animal(a.species) && !a.arrival) {
                let group = usize::from(a.species == Predator) + 2 * usize::from(a.parent.is_some());
                groups[group].include(a,s.u.simulation_ticks);
            }
        }
        assert_eq!((groups[0].count,groups[1].count),(12,3));
        for (i,g) in groups.iter().enumerate() {
            let species = if i%2 == 0 { Mite } else { Predator };
            let mean = lifecycle::design_mean_ticks(species);
            let status = if no_expiry { g.verdict(mean) } else { "control" };
            println!("LIFE-120 diagnostic no_expiry={} species={:?} founders={} {:?} mean_ticks={} target_ticks={} status={}",
                no_expiry,species,i<2,g,mean,mean*6/5,status);
        }
    }
}


#[test]
#[ignore]
fn predator_mild_dormancy_holdout() {
    let shard:usize=std::env::var("HYDRATION_SHARD").unwrap().parse().unwrap();
    assert!(shard<4);
    let season=["spring","summer","autumn","winter"][shard];
    let start=shard as u32*10*DAY_TICKS;
    let mut improvements=0;
    for seed in [47,73,191,389,421,439,461,491,503,509,523,541] {
        for no_expiry in [false,true] {
            let mixed=seed>=500 || seed%3!=2;
            let run=|enabled| {
                let mut s=seasonal_basin_layout(seed,no_expiry,start,mixed);
                s.u.test_dry_cost_grace=enabled;
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                for day in 1..=15 {
                    s.run(DAY_TICKS);
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger,"resource drift {season} seed={seed} day={day}");
                }
                let t=s.u.life_trial.as_ref().unwrap();
                let mut cohort:[[u64;4];4]=[[0;4];4];
                let mut founder=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
                for a in &t.records {
                    if a.arrival {continue;}
                    let kind=match a.species {Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                    if a.parent.is_some(){cohort[kind][3]+=1;continue;}
                    let life=a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth;
                    founder[kind].push((life,a.finish.is_none()));
                    cohort[kind][0]+=1;
                    cohort[kind][1]+=u64::from(life);
                    cohort[kind][2]+=u64::from(a.finish.is_none());
                }
                assert_eq!(cohort[0][0],1);
                assert_eq!(cohort[1][0],4);
                assert_eq!(cohort[2][0],4*u64::from(mixed));
                (cohort,founder,s.u.test_dry_grace_payments,s.u.test_fauna_tally)
            };
            let (a,af,ar,at)=run(false);
            let (b,bf,br,bt)=run(true);
            assert_eq!(ar,0);
            if br==0 {assert_eq!((&a,&af,at),(&b,&bf,bt),"non-dormant path changed");}
            improvements+=u32::from(b[0][1]>a[0][1]);
            println!("HYDRATION_HOLDOUT {}",serde_json::json!({
                "season":season,"seed":seed,"mixed":mixed,"independentSeed":seed>=500,"noExpiry":no_expiry,
                "fields":["n","ticks","censored","offspring"],"kinds":["predator","mite","fungus","plant"],
                "before":a,"after":b,"beforeFounders":af,"afterFounders":bf,
                "gracePayments":br,"beforeFauna":at,"afterFauna":bt
            }));
        }
    }
    println!("HYDRATION_SHARD {} predator_improved_pairs={}",season,improvements);
}

#[test]
#[ignore]
fn predator_dormancy_target_enriched_worlds() {
    let shard:usize=std::env::var("HYDRATION_SHARD").unwrap().parse().unwrap();
    let profile=["mild-dry","warm-dry","mild-hydrated","mild-hard-floor"][shard];
    let start=if shard==1 {DAY_TICKS}else{31*DAY_TICKS};
    for (j,seed) in [607,613,617,619,631,641,643,647].iter().copied().enumerate(){
        for no_expiry in [false,true] {
            let run=|enabled| {
                let mut s=Scenario::new(31,16);
                s.u.seed_initial_simulation(seed);
                s.soil(0,11,31,15,0,6);
                s.soil(1,11,10,15,5,6);
                for x in 0..31 {s.set(x,15,Species::Wall);}
                for x in [2,4,6,8,10,12] {s.set_with(x,10,Plant,70,botany::pack(2,1));}
                for x in [1,7,13] {s.set_with(x,10,Fungus,52,botany::pack(2,1));}
                for x in [3,9,15] {s.set(x,10,Mite);}
                let x=if j%2==0 {22}else{24};
                if shard==3 {s.set(x,11,Species::Wall);}
                s.set_with(x,10,Predator,[4,6,8,10][j%4],botany::pack(u8::from(shard==2),0));
                s.u.restore_simulation_ticks(start);
                for (at,t) in s.u.temperatures.iter_mut().enumerate(){
                    *t=super::climate::ambient_at_time(at%16,16,start);
                }
                Trial::start(&mut s.u,no_expiry);
                s.u.test_dry_cost_grace=enabled;
                let ledger=s.u.ecology_stats()[25..=26].to_vec();
                let mut exposures=0u32;
                let mut applied_temperature=[i16::MAX,i16::MIN];
                for step in 1..=3*DAY_TICKS/8 {
                    let previous=s.u.test_dry_grace_payments;
                    s.run(8);
                    let allowed=|i:usize,c:&Cell| {
                        c.species==Predator && c.ra>0 && c.ra<=12
                            && botany::water(c.rb)==0 && (-4..=2).contains(&s.u.temperatures[i])
                            && i%16<15 && matches!(s.u.cells[i+1].species,Species::Soil|Species::Organic|Species::Wood|
                                Species::Plant|Species::Fungus|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf)
                    };
                    let present=s.u.cells.iter().enumerate().filter(|(i,c)|allowed(*i,c));
                    exposures+=present.clone().count() as u32;
                    if s.u.test_dry_grace_payments>previous {
                        let eligible=present.map(|(i,_)|s.u.temperatures[i]).collect::<Vec<_>>();
                        assert!(!eligible.is_empty(),"payment failed mild/dry/natural-bed exit check");
                        for temp in eligible {
                            applied_temperature[0]=applied_temperature[0].min(temp);
                            applied_temperature[1]=applied_temperature[1].max(temp);
                        }
                    }
                    if step%(DAY_TICKS/8)==0 {
                        s.u.life_trial.as_ref().unwrap().audit(&s.u);
                        assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    }
                }
                let t=s.u.life_trial.as_ref().unwrap();
                let mut cohort=[[0u64;4];4];
                let mut founder=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
                for a in &t.records {
                    if a.arrival {continue;}
                    let kind=match a.species {Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                    if a.parent.is_some(){cohort[kind][3]+=1;continue;}
                    let life=a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth;
                    founder[kind].push((life,a.finish.is_none()));
                    cohort[kind][0]+=1;
                    cohort[kind][1]+=u64::from(life);
                    cohort[kind][2]+=u64::from(a.finish.is_none());
                }
                (cohort,founder,s.u.test_dry_grace_payments,exposures,s.u.test_fauna_tally,
                    if applied_temperature[0]==i16::MAX {None}else{Some(applied_temperature)})
            };
            let (a,af,ar,ax,at,_)=run(false);
            let (b,bf,br,bx,bt,temps)=run(true);
            assert_eq!(ar,0);
            assert_eq!([a[0][0],a[1][0],a[2][0],a[3][0]],[1,3,3,6]);
            assert_eq!([b[0][0],b[1][0],b[2][0],b[3][0]],[1,3,3,6]);
            if br==0 {assert_eq!((&a,&af,ax,at),(&b,&bf,bx,bt),"different state without a spared payment");}
            if shard==1 {assert_eq!(br,0,"warm negative control activates");}
            println!("DORMANT_ENRICHED {}",serde_json::json!({
                "profile":profile,"seed":seed,"noExpiry":no_expiry,
                "fields":["n","ticks","censored","offspring"],"kinds":["predator","mite","fungus","plant"],
                "before":a,"after":b,"beforeFounders":af,"afterFounders":bf,
                "gracePayments":br,"eligibleCellSamples":[ax,bx],"appliedTemperatureRange":temps,
                "beforeFauna":at,"afterFauna":bt
            }));
        }
    }
}
#[test]
fn r272_actual_residual_leaf_seed_preserves_physics_and_strict_parent_identity(){
    use rand::Rng;
    for ended in [false,true] {
        let mut s=Scenario::new(7,7);
        s.soil(0,4,7,7,5,6);
        s.set(3,3,TreeSeed);
        Trial::start(&mut s.u,false);
        let stem=s.idx(3,3);let root=s.idx(3,4);let leaf=s.idx(3,2);let destination=s.idx(2,2);
        for _ in 0..128 {
            s.run(8);
            if s.u.cells[stem].species!=TreeSeed{break;}
        }
        assert_eq!(s.u.cells[stem].species,TreeStem);assert_eq!(s.u.cells[root].species,Species::TreeRoot);
        let owner=s.u.life_trial.as_ref().unwrap().positions[stem].unwrap();
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[root],Some(owner));
        assert_eq!(s.u.cells[leaf].species,Species::Empty);assert_eq!(s.u.cells[destination].species,Species::Empty);
        // Fixed controlled physical mature foliage fixture; subsequent
        // seed emission, root loss and resource payments are native rules.
        s.set_with(3,2,Species::TreeLeaf,90,botany::pack(3,3));
        s.u.temperatures[leaf]=15;s.u.birth[leaf]=s.u.birth[stem];
        s.u.life_trial.as_mut().unwrap().attach(owner,leaf,Species::TreeLeaf);
        s.u.restore_simulation_ticks(7*DAY_TICKS);
        if ended {
            s.u.cells[root].ra=0;s.u.cells[root].clock=s.u.generation;
            woodland::step(&mut s.u,3,4,0);
            assert_eq!(s.u.cells[root].species,Species::Organic);
        }
        let prior=s.u.life_trial.as_ref().unwrap().records[owner].finish;
        assert_eq!(prior,if ended{Some((7*DAY_TICKS,Outcome::Exhausted))}else{None});
        s.u.restore_simulation_ticks(7*DAY_TICKS+8);
        s.u.cells[leaf].clock=s.u.generation;
        assert!(matches!(lifecycle::stage_at(&s.u,leaf),lifecycle::Stage::Mature));
        let chance=if s.u.generous_ecology(){40}else{128};
        let seed=(0u64..10000).find(|p|crate::SimulationRandom::new(*p).gen_range(0..chance)==0).unwrap();
        s.u.rng=crate::SimulationRandom::new(seed);
        let before=s.u.ecology_stats()[25..=26].to_vec();
        let c=s.u.cells[leaf];
        woodland::step(&mut s.u,3,2,0);
        let after=s.u.cells[leaf];let child_cell=s.u.cells[destination];
        assert_eq!(child_cell.species,TreeSeed);assert_eq!(child_cell.ra,25);assert_eq!(child_cell.rb,botany::pack(1,0));
        assert_eq!((c.ra-after.ra,botany::water(c.rb)-botany::water(after.rb),botany::nutrient(c.rb)-botany::nutrient(after.rb)),(36,1,1));
        assert_eq!(s.u.ecology_stats()[25..=26],before);
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let id=t.positions[destination].unwrap();let seed=&t.records[id];
        assert!(!seed.ordinary_founder()&&!seed.arrival);assert_eq!(t.surviving_founders(TreeSeed),0);
        assert_eq!(t.records[owner].finish,prior);
        if ended {
            assert!(seed.parent.is_none());let origin=seed.residual_tree_origin.as_ref().unwrap();
            assert_eq!((origin.owner,origin.source,origin.destination,origin.whole_finish,origin.source_cell),(owner,leaf,destination,prior.unwrap(),c));
            let mut bad=t.clone();bad.records[id].residual_tree_origin=None;bad.records[id].parent=Some(owner);
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||bad.audit(&s.u))).is_err(),"ordinary posthumous parent must still fail strict audit");
            let mut bad=t.clone();bad.records[id].residual_tree_origin.as_mut().unwrap().source_cell.species=Species::Plant;
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||bad.audit(&s.u))).is_err(),"invalid residual physical source must fail audit");
        } else {
            assert_eq!(seed.parent,Some(owner));assert!(seed.residual_tree_origin.is_none());
        }
        let restored:Trial=serde_json::from_slice(&serde_json::to_vec(t).unwrap()).unwrap();assert_eq!(restored,*t);
    }
}

// Actual test-only identity attachment for an independently paid physical
// four-slot packet. The physical mechanism never queries observer IDs
// except to prove the same real owner survived the source debit.
pub(crate) fn r361_real_terminal_parent(u:&Universe,i:usize)->Option<usize>{
    let t=u.life_trial.as_ref()?;let a=t.positions[i]?;let b=t.positions[i+1]?;
    (a==b&&t.records[a].species==Plant&&t.records[a].finish.is_none()&&t.records[a].parts[0]>=2).then_some(a)
}
pub(crate) fn r361_allocate_quarters(u:&mut Universe,i:usize,parent:usize)->[usize;4]{
    assert_eq!(r361_real_terminal_parent(u,i),Some(parent));
    let t=u.life_trial.as_mut().unwrap();let tick=u.simulation_ticks;
    t.remove(i,u.cells[i],u.temperatures[i],tick,Outcome::SeedSet);
    assert!(t.records[parent].living()&&t.records[parent].finish.is_none());
    std::array::from_fn(|_|{let id=t.records.len();let mut r=Individual::new(Seed,Some(parent),tick);r.parts=[1,0,0];t.records.push(r);id})
}
// Actual independent test identity for a paid maternal reserve branch.
// Unlike terminal conversion the real living tissue is not removed.
#[cfg(feature="physical-quarter-reserve-branch-packet")]
pub(crate) fn r361_actual_reserve_source_parent(u:&Universe,i:usize)->Option<usize>{
    let t=u.life_trial.as_ref()?;let owner=t.positions[i]?;let r=&t.records[owner];
    (u.cells[i].species==Plant&&r.species==Plant&&r.living()&&r.finish.is_none()).then_some(owner)
}
#[cfg(feature="physical-quarter-reserve-branch-packet")]
pub(crate) fn r361_allocate_reserve_quarters(u:&mut Universe,i:usize,j:usize,parent:usize,rooted_alternative:bool)->[usize;4]{
    assert_eq!(if rooted_alternative{r361_actual_reserve_source_parent(u,i)}else{r361_real_terminal_parent(u,i)},Some(parent));
    assert_eq!(u.cells[j].species,Species::Empty);
    let tick=u.simulation_ticks;let t=u.life_trial.as_mut().unwrap();
    assert!(t.positions[j].is_none()&&t.records[parent].living()&&t.records[parent].finish.is_none());
    let before=t.records[parent].parts;
    let ids=std::array::from_fn(|_|{let id=t.records.len();let mut r=Individual::new(Seed,Some(parent),tick);r.parts=[1,0,0];t.records.push(r);id});
    assert_eq!(t.positions[i],Some(parent));assert_eq!(t.records[parent].parts,before);ids
}
pub(crate) fn r361_finish_quarter(u:&mut Universe,id:usize,parent:usize,i:usize,cell:Cell,cause:Outcome){
    let t=u.life_trial.as_mut().unwrap();let r=&mut t.records[id];
    assert_eq!((r.parts,r.species,r.parent,r.finish),([1,0,0],Seed,Some(parent),None));assert!(u.simulation_ticks>=r.birth);
    assert!(!t.no_expiry||cause!=Outcome::Expired);
    r.parts=[0;3];r.finish=Some((u.simulation_ticks,cause));r.endpoint=Some((i,cell,u.temperatures[i]));
}
pub(crate) fn r361_rooted_from_quarter(u:&mut Universe,id:usize,i:usize)->usize{
    let t=u.life_trial.as_mut().unwrap();assert_eq!(t.records[id].finish,Some((u.simulation_ticks,Outcome::Germinated)));
    assert!(t.positions[i].is_none()&&u.cells[i].species==Species::Empty);let child=t.records.len();
    t.register(i,Plant,u.simulation_ticks,Some(id));child
}
pub(crate) fn r361_birth_tick(r:&Individual)->u32{r.birth}


// Independent controlled observer-on/off physical parity. The edge is
// generated by the actual sprout::extend call, not by an observer identity.
#[test]
fn r373_actual_direct_vertical_growth_and_replacement_transfer(){
    use crate::{scenarios::Scenario,SandApi};
    let(mut grown,mut painted,mut swapped,mut blocked)=(0u32,0u32,0u32,0u32);
    fn fixture(seed:u32,observer:bool)->(Scenario,usize,usize){
        let mut s=Scenario::new(9,9);let x=4usize;let y=4usize;let parent=s.idx(x,y);let head=s.idx(x,y-1);
        s.u.seed_initial_simulation(seed);
        s.set_with(x,y,Plant,60,botany::pack(2,1));
        s.set_with(x,y-1,Species::Soil,4,3);
        s.set_with(x,y+1,Species::Soil,4,3);
        s.set_with(x+1,y-1,Plant,55,0); // actual distinct independent owner, same birth stamp
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);
        lifecycle::born(&mut s.u,parent);lifecycle::born(&mut s.u,head+s.h);
        if observer{s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);}
        let ledger=s.u.ecology_stats()[25..=26].to_vec();let mut w=2;let mut n=1;let mut e=60;
        assert!(crate::sprout::extend(&mut s.u,parent,y,&mut w,&mut n,&mut e));
        s.u.cells[parent].ra=e;s.u.cells[parent].rb=botany::pack(w,n);
        assert_eq!(s.u.cells[head].species,Plant);assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
        (s,parent,head)
    }
    for seed in 1..=32u32{for mode in 0..3u8{
        let(mut a,parent,head)=fixture(seed,false);let(mut b,_,_)=fixture(seed,true);
        let t=b.u.life_trial.as_ref().unwrap();
        assert_eq!(t.r373_direct_vertical_marked(head),Some(true));
        assert_eq!(t.positions[parent],t.positions[head]);
        assert_eq!(b.u.birth[parent],b.u.birth[head]);
        if mode==1{
            // Original occupied same-type brush is a genuine blocked no-op.
            for s in [&mut a,&mut b]{
                let cells=s.u.cells.clone();let birth=s.u.birth.clone();let temp=s.u.temperatures.clone();
                let rng=s.u.simulation_random_state();let identities=serde_json::to_vec(s.u.life_trial.as_ref().unwrap()).unwrap();
                s.u.paint(4,3,1,Plant);
                assert_eq!(s.u.cells,cells);assert_eq!(s.u.birth,birth);assert_eq!(s.u.temperatures,temp);
                assert_eq!(s.u.simulation_random_state(),rng);assert_eq!(serde_json::to_vec(s.u.life_trial.as_ref().unwrap()).unwrap(),identities);
            }
            let t=b.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(true));assert_eq!(t.positions[parent],t.positions[head]);blocked+=1;
            // The original user brush must erase the occupied cell before a real new Plant is painted.
            for s in [&mut a,&mut b]{
                s.u.paint(4,3,1,Species::Empty);assert_eq!(s.u.cells[head].species,Species::Empty);
                if let Some(marked)=s.u.life_trial.as_ref().unwrap().r373_direct_vertical_marked(head){assert!(!marked);}
                s.u.paint(4,3,1,Plant);
            }
            let t=b.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(false));assert_ne!(t.positions[parent],t.positions[head]);
            assert_eq!(b.u.birth[parent],b.u.birth[head]);painted+=1;
        }else if mode==2{
            for s in [&mut a,&mut b]{
                let ledger=s.u.ecology_stats()[25..=26].to_vec();let cell=s.u.cells[head];
                SandApi{x:4,y:3,universe:&mut s.u}.move_to(1,0,cell,true);
                assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
            }
            let t=b.u.life_trial.as_ref().unwrap();assert_eq!(t.r373_direct_vertical_marked(head),Some(false));assert_ne!(t.positions[parent],t.positions[head]);
            assert_eq!(b.u.birth[parent],b.u.birth[head]);swapped+=1;
        }else{grown+=1;}
        assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());
        a.u.life_trial.as_ref().unwrap().audit(&a.u);b.u.life_trial.as_ref().unwrap().audit(&b.u);
        assert!(r373_actual_vertical_snapshot(&b.u)["actualInvalidTrueOwnerEdges"].as_array().unwrap().is_empty());
    }}
    assert_eq!((grown,painted,swapped,blocked),(32,32,32,32));
    println!("R373_BLOCKED_BRUSH actualNoopPreserved={blocked}");
    println!("R373_ACTUAL_OPERATION_EDGE parityContexts=96 trueVertical={grown} sameStampIndependentBrushCleared={painted} sameSpeciesSameStampSwapCleared={swapped} noPhysicalOrRngChange=true");
}

#[test]
fn r377_actual_vegetative_graph_square_paths_and_neighbor_replacement(){
    use crate::{scenarios::Scenario,SandApi};
    fn advance(s:&mut Scenario,x:usize,y:usize,dst:usize){
        for _ in 0..256{
            if s.u.cells[dst].species==Plant{return;}
            // Real ordinary botanical updates; finite reserves, no inserted
            // shoot or free E/N/W. Vent steam is moved, never destroyed.
            if s.u.cells[dst].species==Species::Steam{
                let tx=dst/s.h;let ty=dst%s.h;
                for (dx,dy) in [(0i32,-1i32),(-1,0),(1,0),(0,1)]{
                    let nx=tx as i32+dx;let ny=ty as i32+dy;let j=s.u.get_index(nx,ny);
                    if s.u.cells[j].species==Species::Steam&&nx+dx>=0&&ny+dy>=0&&nx+dx<s.w as i32&&ny+dy<s.h as i32{
                        let dest=s.u.get_index(nx+dx,ny+dy);
                        if s.u.cells[dest].species==Species::Empty{let c=s.u.cells[j];SandApi{x:nx,y:ny,universe:&mut s.u}.move_to(dx,dy,c,true);}
                    }
                    if s.u.cells[j].species==Species::Empty{
                        let c=s.u.cells[dst];SandApi{x:tx as i32,y:ty as i32,universe:&mut s.u}.move_to(dx,dy,c,true);break;
                    }
                }
            }
            s.u.restore_simulation_ticks(s.u.simulation_ticks+8);s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
            botany::step_cell(&mut s.u,x,y,100);
        }
        assert_eq!(s.u.cells[dst].species,Plant,"actual bounded vegetative branch");
    }
    fn fixture(seed:u32,side:i32,observe:bool)->(Scenario,usize,usize,usize,usize){
        let mut s=Scenario::new(12,12);let x=5usize;let y=5usize;let sx=(x as i32+side)as usize;
        let p=s.idx(x,y);let head=p-1;let side_lower=s.idx(sx,y);let side_upper=side_lower-1;
        s.u.seed_initial_simulation(seed);s.set_with(x,y,Plant,100,botany::pack(6,5));
        s.set_with(x,y+1,Species::Soil,5,5);s.set_with(sx,y+1,Species::Soil,5,5);
        s.set_with(x,y-1,Species::Wall,0,0);s.set_with((x as i32-side)as usize,y,Species::Wall,0,0);
        s.set_with(sx,y-1,Species::Soil,6,6);s.set_with(sx,y-2,Species::Wall,0,0);s.set_with((sx as i32+side)as usize,y-1,Species::Wall,0,0);
        s.u.temperatures.fill(18);Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,p);
        s.u.life_trial.as_mut().unwrap().r373_enable_direct_vertical_proof(s.h);
        if observe{s.u.life_trial.as_mut().unwrap().r377_enable_operation_graph();}
        let stock=s.u.ecology_stats()[25..=26].to_vec();
        advance(&mut s,x,y,side_lower);assert_eq!(&s.u.ecology_stats()[25..=26],stock.as_slice());
        let c=s.u.cells[side_lower];let(mut w,mut n,mut e)=(botany::water(c.rb),botany::nutrient(c.rb),c.ra);
        assert!(crate::sprout::extend(&mut s.u,side_lower,y,&mut w,&mut n,&mut e));s.u.cells[side_lower].rb=botany::pack(w,n);s.u.cells[side_lower].ra=e;
        assert_eq!(&s.u.ecology_stats()[25..=26],stock.as_slice());assert_eq!(s.u.cells[side_upper].species,Plant);
        let wall=s.u.cells[head];assert_eq!(wall.species,Species::Wall);
        SandApi{x:x as i32,y:(y-1)as i32,universe:&mut s.u}.move_to(-side,0,wall,true);
        assert_eq!(s.u.cells[head].species,Species::Empty);
        advance(&mut s,sx,y-1,head);assert_eq!(&s.u.ecology_stats()[25..=26],stock.as_slice());
        assert!(s.u.simulation_ticks<lifecycle::TICKS_PER_PHASE,"real same-phase replacement fixture");
        let t=s.u.life_trial.as_ref().unwrap();let id=t.positions[p];assert!(id.is_some());
        for j in [head,side_lower,side_upper]{assert_eq!(t.positions[j],id);}
        assert_eq!(t.r373_direct_vertical_marked(head),Some(false));t.audit(&s.u);
        (s,p,head,side_lower,side_upper)
    }
    let(mut paths,mut broken,mut independent)=(0u32,0u32,0u32);
    for seed in 1..=16u32{for side in [-1i32,1]{for mode in 0..3u8{
        let(mut a,p,head,side_lower,side_upper)=fixture(seed,side,false);let(mut b,_,_,_,_)=fixture(seed,side,true);
        assert_eq!(a.u.life_trial.as_ref().unwrap().r377_graph_path(head),None);
        let kind=if side<0{2}else{3};assert_eq!(b.u.life_trial.as_ref().unwrap().r377_graph_path(head),Some((kind,[head,side_upper,side_lower,p])));
        if mode==1||mode==2{
            let j=if mode==1{side_upper}else{head};let x=j/b.h;let y=j%b.h;
            for s in [&mut a,&mut b]{
                s.u.paint(x as i32,y as i32,1,Species::Empty);s.u.paint(x as i32,y as i32,1,Plant);
            }
            let t=b.u.life_trial.as_ref().unwrap();assert!(t.r377_graph_path(head).is_none());
            assert_eq!(b.u.birth[head],b.u.birth[p],"same coarse stamp is not evidence");
            if mode==1{assert_eq!(t.positions[head],t.positions[p]);assert_ne!(t.positions[side_upper],t.positions[p]);broken+=1;}
            else{assert_ne!(t.positions[head],t.positions[p]);independent+=1;}
        }else{paths+=1;}
        assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());
        a.u.life_trial.as_ref().unwrap().audit(&a.u);b.u.life_trial.as_ref().unwrap().audit(&b.u);
        assert!(r377_graph_evidence(&b.u)["actualInvalidTrueOwnerGraphRows"].as_array().unwrap().is_empty());
    }}}
    assert_eq!((paths,broken,independent),(32,32,32));
    println!("R377_ACTUAL_VEGETATIVE_GRAPH squarePaths=32 realIntermediateReplacementNoProof=32 independentSameStampNoProof=32 samePhysicalIdentityAndRng=true");
}

#[path="root_organic_mineral_field_research.rs"]
mod root_organic_mineral_field;
