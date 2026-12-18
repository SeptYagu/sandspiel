//! Test-only LIFE-120 identities. A cell position and a coarse birth stamp
//! are both insufficient to tell a parent from an offspring.
use super::{botany, climate::DAY_TICKS, fauna, lifecycle, scenarios::Scenario, woodland, Species, Universe};
use super::Species::{Mite, Predator, Plant, Seed, TreeSeed, TreeRoot, TreeStem, Fungus};

use super::{Cell,lifecycle::Outcome};
use serde::{Serialize,Deserialize};
mod checkpoint;
mod satiety;

fn organism(role:Species)->Species {
    if woodland::tissue(role) {TreeStem} else {role}
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(Serialize,Deserialize)]
struct Individual {
    endpoint: Option<(usize,Cell,i16)>,
    species: Species,
    parent: Option<usize>,
    arrival: bool,
    birth: u32,
    finish: Option<(u32,Outcome)>,
    last_brood:Option<u32>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    fungal_landing:Option<[bool;2]>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    first_fungal_feed:Option<u32>,
    #[serde(default)]
    mineral_payments:u32,
    matured:bool,
    // Total fragments, functional roots and stems. A neighbouring tree
    // cannot substitute its own root for one lost by this individual.
    parts:[usize;3],
}

impl Individual {
    fn new(species:Species,parent:Option<usize>,birth:u32)->Self {
        Self {endpoint:None,species:organism(species),parent,arrival:false,birth,finish:None,last_brood:None,fungal_landing:None,first_fungal_feed:None,mineral_payments:0,matured:false,parts:[0;3]}
    }
    fn living(&self)->bool {
        self.parts[0]>0 && (self.species!=TreeStem || (self.parts[1]>0 && self.parts[2]>0))
    }
}

fn counts(role:Species)->[usize;3] {
    [1,usize::from(role==TreeRoot),usize::from(role==TreeStem)]
}

#[derive(Clone,Debug,PartialEq,Eq)]
#[derive(Serialize,Deserialize)]
pub struct Trial {
    pub no_expiry: bool,
    positions: Vec<Option<usize>>,
    records: Vec<Individual>,
    pub(super) moving: bool,
    pub(super) rest:bool,
    cooldown:u32,
}

impl Trial {
    pub(super) fn surviving_founders(&self,s:Species)->usize {
        self.records.iter().filter(|a|!a.arrival && a.parent.is_none() && a.species==s && a.finish.is_none()).count()
    }
    pub(super) fn start(u: &mut Universe, no_expiry: bool) {
        assert!(u.life_trial.is_none());
        assert!(u.simulation_ticks==0 || u.birth.iter().all(|&v|v==0),
            "seasonal founders must start on an unaged map");
        let mut trial = Self {
            no_expiry, positions: vec![None; u.cells.len()], records: Vec::new(), moving:false, rest:false, cooldown:0,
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
        assert!(swap || self.positions[dst].is_none(), "unrecorded organism overwrite");
        self.positions.swap(src, dst);
    }

    fn remove(&mut self,i:usize,cell:Cell,temp:i16,tick:u32,outcome:Outcome) {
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

    fn audit(&self,u:&Universe) {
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
        if independent {t.offspring(i,j,role,u.simulation_ticks);}
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}
    }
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

pub(super) fn fungal_landing(u:&mut Universe,i:usize,local:[bool;2]) {
    if let Some(t)=&mut u.life_trial {
        let id=t.positions[i].expect("missing fungal arrival ID");
        let a=&mut t.records[id];
        assert!(a.arrival && a.species==Fungus && a.fungal_landing.is_none());
        a.fungal_landing=Some(local);
    }
}

pub(super) fn fungal_mineral_debit(u:&mut Universe,i:usize) {
    u.habitat.fungal_mineral_debits+=1;
    if let Some(t)=&mut u.life_trial {
        let id=t.positions[i].expect("untracked active colony");
        assert_eq!(t.records[id].species,Fungus);
        t.records[id].mineral_payments+=1;
    }
}

pub(super) fn fungal_feed(u:&mut Universe,i:usize) {
    if u.habitat.fungal_arrival_trial.is_none() {return;}
    if let Some(t)=&mut u.life_trial {
        let id=t.positions[i].expect("missing feeding fungus ID");
        let a=&mut t.records[id];
        if a.fungal_landing.is_some() && a.first_fungal_feed.is_none() {
            a.first_fungal_feed=Some(u.simulation_ticks);
        }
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
    pub litter:Option<super::litter_flux::Tracker>,
    pub retain_litter:bool,
    pub fungal_mineral_uptake:bool,
    pub fungal_mineral_debits:u32,
    pub food_base_mode:u8,
    /// Some(0): original; Some(1): cluster signal only; Some(2): viable landing.
    pub fungal_arrival_trial:Option<u8>,
    /// [eligible anchor, accepted anchor, accepted nearby, no local site].
    pub fungal_arrival_counts:[u32;4],
    pub fertile_grass:bool,
    pub fertile_mites:bool,
    pub food_cluster_arrivals:bool,
    pub dense_prey_arrivals:bool,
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
#[ignore]
fn food_base_recovery_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    assert!(season<4);
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [431,569,587,719,823] {
      for mixed in [false,true] {
        let mut results=Vec::new();
        for mode in 0..=2 {
            let mut s=seasonal_basin_layout(seed,no_expiry,start,mixed);
            s.u.habitat.food_base_mode=mode;
            assert!(s.u.generous_ecology());
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new();
            for _ in 1..=12 {
                s.run(DAY_TICKS);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                daily.push([s.u.cells.iter().filter(|v|v.species==Plant&&v.ra>=46).count(),
                    s.count(Plant),s.count(Fungus),s.count(Mite),s.count(Predator),s.count(Seed)]);
            }
            let mut summary=[[0u64;4];5];
            let mut founders=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
            for r in &s.u.life_trial.as_ref().unwrap().records {
                if r.arrival {continue;}
                let k=match r.species {Predator=>0,Mite=>1,Fungus=>2,Plant=>3,Seed=>4,_=>continue};
                if r.parent.is_some(){summary[k][3]+=1;continue;}
                summary[k][0]+=1;
                let ticks=r.finish.map_or(s.u.simulation_ticks,|e|e.0)-r.birth;
                summary[k][1]+=u64::from(ticks);
                summary[k][2]+=u64::from(r.finish.is_none());
                if k<4{founders[k].push((ticks,r.finish.is_none(),format!("{:?}",r.finish.map(|v|v.1))));}
            }
            assert_eq!([summary[0][0],summary[1][0],summary[2][0],summary[3][0]],[1,4,4*u64::from(mixed),25]);
            results.push(serde_json::json!({"daily":daily,"summary":summary,"founders":founders}));
        }
        println!("FOOD_BASE_RECOVERY {}",serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"mixed":mixed,"arms":results}));
      }
    }
}


#[test]
#[ignore]
fn food_web_fertility_heldout() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    assert!(season<4);
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for mixed in [false,true] {
        let mut arms=Vec::new();
        for mode in 0..4 {
            let mut s=seasonal_basin_layout(seed,no_expiry,start,mixed);
            s.u.habitat.fertile_grass=mode&1!=0;
            s.u.habitat.fertile_mites=mode&2!=0;
            assert!(s.u.generous_ecology());
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut days=Vec::new();
            for day in 1..=12 {
                s.run(DAY_TICKS);
                let t=s.u.life_trial.as_ref().unwrap();
                t.audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let litter=t.records.iter().filter(|r|r.species==Seed&&r.parent.is_some()&&!r.arrival);
                let broods=t.records.iter().filter(|r|r.species==Mite&&r.parent.is_some()&&!r.arrival);
                days.push([day,litter.clone().count(),litter.filter(|r|matches!(r.finish,Some((_,Outcome::Germinated)))).count(),
                    broods.clone().count(),broods.filter(|r|r.finish.is_none()).count(),
                    s.u.cells.iter().filter(|r|r.species==Plant&&r.ra>=46).count(),
                    s.count(Plant),s.count(Mite),s.count(Predator),s.count(Seed)]);
            }
            let mut records=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
            let t=s.u.life_trial.as_ref().unwrap();
            for r in &t.records {
                if r.arrival||r.parent.is_some(){continue;}
                let k=match r.species {Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                records[k].push((r.finish.map_or(s.u.simulation_ticks,|x|x.0)-r.birth,r.finish.is_none()));
            }
            assert_eq!([records[0].len(),records[1].len(),records[2].len(),records[3].len()],[1,4,4*usize::from(mixed),25]);
            arms.push(serde_json::json!({"daily":days,"founders":records}));
        }
        println!("FOOD_FERTILITY_HELDOUT {}",serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"mixed":mixed,"arms":arms}));
      }
    }
}


#[test]
#[ignore]
fn layered_food_colonization_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for mixed in [false,true] {
        let mut arms=Vec::new();
        for layer in 0..3 {
            let mut s=seasonal_basin_layout(seed,no_expiry,start,mixed);
            s.u.habitat.food_cluster_arrivals=layer>=1;
            s.u.habitat.dense_prey_arrivals=layer>=2;
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut days=Vec::new();
            for day in 1..=12 {
                s.run(DAY_TICKS);
                let t=s.u.life_trial.as_ref().unwrap();
                t.audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let mut incoming=[0usize;5];
                let mut remaining=[0usize;5];
                let mut offspring=[0usize;5];
                for r in &t.records {
                    let k=match r.species {Seed=>0,TreeSeed=>1,Fungus=>2,Mite=>3,Predator=>4,_=>continue};
                    if r.arrival {
                        incoming[k]+=1;
                        remaining[k]+=usize::from(r.finish.is_none());
                    } else if r.parent.is_some(){offspring[k]+=1;}
                }
                days.push(serde_json::json!({"day":day,"incoming":incoming,"remaining":remaining,"offspring":offspring,
                    "stocks":[s.count(Plant),s.count(TreeStem),s.count(Fungus),s.count(Mite),s.count(Predator)]}));
            }
            let t=s.u.life_trial.as_ref().unwrap();
            let mut founders=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
            for r in &t.records {
                if r.arrival||r.parent.is_some(){continue;}
                let k=match r.species {Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                founders[k].push((r.finish.map_or(s.u.simulation_ticks,|v|v.0)-r.birth,r.finish.is_none()));
            }
            assert_eq!(founders[0].len(),1);
            assert_eq!(founders[1].len(),4);
            arms.push(serde_json::json!({"days":days,"founders":founders}));
        }
        println!("LAYERED_FOOD_ARRIVAL {}",serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"mixed":mixed,"arms":arms}));
      }
    }
}

#[test]
#[ignore]
fn fungal_landing_recruitment_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for mixed in [false,true] {
        let mut arms=Vec::new();
        for mode in 0..3 {
            let mut s=seasonal_basin_layout(seed,no_expiry,start,mixed);
            s.u.habitat.fungal_arrival_trial=Some(mode);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new();
            for _ in 1..=12 {
                s.run(DAY_TICKS);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                daily.push([s.count(Plant),s.count(TreeStem),s.count(Fungus),s.count(Mite),s.count(Predator)]);
            }
            let t=s.u.life_trial.as_ref().unwrap();
            let now=s.u.simulation_ticks;
            let mut founders=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
            let mut arrivals=Vec::new();
            let mut fungal_broods=0;
            let mut descendants=vec![(0,0);t.records.len()];
            for a in &t.records {
                if a.species==Fungus {
                    if let Some(parent)=a.parent {
                        assert_eq!(t.records[parent].species,Fungus);
                        fungal_broods+=1;
                        descendants[parent].0+=1;
                        descendants[parent].1+=usize::from(a.finish.is_none());
                    }
                }
            }
            for (i,a) in t.records.iter().enumerate() {
                let lived=a.finish.map_or(now,|v|v.0)-a.birth;
                if a.arrival && a.species==Fungus {
                    let local=a.fungal_landing.expect("unmeasured fungal arrival");
                    if mode==2 {assert_eq!(local,[true,true]);}
                    assert!(a.first_fungal_feed.map_or(true,|x| a.birth<=x && x<=a.birth+lived));
                    arrivals.push(serde_json::json!({
                        "landing":local,"born":a.birth-start,"observed":lived,
                        "firstFeed":a.first_fungal_feed.map(|x|x-a.birth),
                        "offspring":descendants[i].0,"offspringAlive":descendants[i].1,
                        "alive":a.finish.is_none(),
                        "outcome":a.finish.map(|e|format!("{:?}",e.1))
                    }));
                }
                if a.arrival || a.parent.is_some(){continue;}
                let k=match a.species{Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                founders[k].push((lived,a.finish.is_none()));
            }
            assert_eq!([founders[0].len(),founders[1].len(),founders[2].len(),founders[3].len()],[1,4,4*usize::from(mixed),25]);
            let decisions=s.u.habitat.fungal_arrival_counts;
            if mode!=0 {
                assert_eq!(decisions[0],decisions[1]+decisions[2]+decisions[3]);
                assert_eq!(arrivals.len(),(decisions[1]+decisions[2]) as usize);
            }
            arms.push(serde_json::json!({"ecology":daily,"founders":founders,"arrivals":arrivals,
                "choices":decisions,"fungalBroods":fungal_broods}));
        }
        println!("FUNGAL_LANDING {}",
            serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"mixed":mixed,"arms":arms}));
      }
    }
}

#[test]
#[ignore]
fn fungal_mineral_uptake_matched_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for scene in 0..3 {
        let mixed=scene!=0;
        let mut arms=Vec::new();
        for mode in 0..2 {
            let mut s=if scene<2 {seasonal_basin_layout(seed,no_expiry,start,mixed)} else {
                // Forest floor founders on finitely wet litter, young and initially without
                // mineral stores. Unfed four-season observation, not a release criterion.
                let mut s=Scenario::new(40,26);
                s.u.seed_initial_simulation(seed);
                s.soil(0,19,40,25,6,7);
                for x in 0..40 { s.set(x,25,Species::Wall); }
                for x in 3..36 {
                    if x%4==0 { s.set_with(x,18,Species::Organic,botany::pack(3,3),20); }
                    else if x%4==1 {s.set(x,18,Species::Wood);}
                    else if x%4==2 {s.set_with(x,18,Species::Plant,82,botany::pack(2,1));}
                }
                for x in [4,12,20,28] {s.set_with(x,17,Fungus,42,botany::pack(2,0));}
                for x in [13,19,25,31] {s.set(x,17,Mite);}
                s.set(37,18,Predator);
                s.u.restore_simulation_ticks(start);
                Trial::start(&mut s.u,no_expiry);
                s
            };
            s.u.habitat.fungal_arrival_trial=Some(0); // unchanged stock arrival in both arms
            s.u.habitat.fungal_mineral_uptake=mode==1;
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new();
            for _ in 1..=12 {
                s.run(DAY_TICKS);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                daily.push([s.count(Plant),s.count(TreeStem),s.count(Fungus),s.count(Mite),s.count(Predator)]);
            }
            let t=s.u.life_trial.as_ref().unwrap();
            let now=s.u.simulation_ticks;
            let mut founders=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
            let mut arrivals=Vec::new();
            let mut fungal_broods=0;
            let mut descendants=vec![(0,0);t.records.len()];
            for a in &t.records {
                if a.species==Fungus {
                    if let Some(parent)=a.parent {
                        assert_eq!(t.records[parent].species,Fungus);
                        fungal_broods+=1;
                        descendants[parent].0+=1;
                        descendants[parent].1+=usize::from(a.finish.is_none());
                    }
                }
            }
            for (i,a) in t.records.iter().enumerate() {
                let lived=a.finish.map_or(now,|v|v.0)-a.birth;
                if a.arrival && a.species==Fungus {
                    let local=a.fungal_landing.expect("unmeasured fungal arrival");

                    assert!(a.first_fungal_feed.map_or(true,|x| a.birth<=x && x<=a.birth+lived));
                    arrivals.push(serde_json::json!({
                        "landing":local,"born":a.birth-start,"observed":lived,
                        "firstFeed":a.first_fungal_feed.map(|x|x-a.birth),
                        "offspring":descendants[i].0,"offspringAlive":descendants[i].1,
                        "alive":a.finish.is_none(),
                        "outcome":a.finish.map(|e|format!("{:?}",e.1))
                    }));
                }
                if a.arrival || a.parent.is_some(){continue;}
                let k=match a.species{Predator=>0,Mite=>1,Fungus=>2,Plant=>3,_=>continue};
                founders[k].push((lived,a.finish.is_none()));
            }
            if scene<2 {assert_eq!([founders[0].len(),founders[1].len(),founders[2].len(),founders[3].len()],[1,4,4*usize::from(mixed),25]);}
            let decisions=s.u.habitat.fungal_arrival_counts;
            assert_eq!(decisions,[0;4]);
            let units=t.records.iter().map(|a|a.mineral_payments).sum::<u32>();
            assert_eq!(units,s.u.habitat.fungal_mineral_debits);
            if mode==0 {assert_eq!(units,0);}
            let paid:Vec<_>=t.records.iter().enumerate().filter(|(_,a)|a.mineral_payments>0).map(|(i,a)|
                (i,a.arrival,a.parent.is_some(),a.mineral_payments,descendants[i],a.finish.map_or(now,|v|v.0)-a.birth)).collect();
            let other_births:Vec<_>=[Predator,Mite,Fungus,Plant,TreeStem].iter().map(|&sp|t.records.iter()
                .filter(|a|a.species==sp&&a.parent.is_some()).count()).collect();
            arms.push(serde_json::json!({"ecology":daily,"founders":founders,"arrivals":arrivals,
                "mineralUnits":units,"paid":paid,"independentBirths":other_births,"choices":decisions,"fungalBroods":fungal_broods}));
        }
        println!("FUNGAL_MINERAL {}",
            serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"mixed":mixed,"scene":scene,"arms":arms}));
      }
    }
}

#[test]
#[ignore]
fn organic_substrate_source_sink_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for scene in 0..3 {
        let mixed=scene!=0;

            let mut s=if scene<2 {seasonal_basin_layout(seed,no_expiry,start,mixed)} else {
                // Forest floor founders on finitely wet litter, young and initially without
                // mineral stores. Unfed four-season observation, not a release criterion.
                let mut s=Scenario::new(40,26);
                s.u.seed_initial_simulation(seed);
                s.soil(0,19,40,25,6,7);
                for x in 0..40 { s.set(x,25,Species::Wall); }
                for x in 3..36 {
                    if x%4==0 { s.set_with(x,18,Species::Organic,botany::pack(3,3),20); }
                    else if x%4==1 {s.set(x,18,Species::Wood);}
                    else if x%4==2 {s.set_with(x,18,Species::Plant,82,botany::pack(2,1));}
                }
                for x in [4,12,20,28] {s.set_with(x,17,Fungus,42,botany::pack(2,0));}
                for x in [13,19,25,31] {s.set(x,17,Mite);}
                s.set(37,18,Predator);
                s.u.restore_simulation_ticks(start);
                Trial::start(&mut s.u,no_expiry);
                s
            };
            s.u.habitat.fungal_arrival_trial=Some(0); // unchanged stock arrival in both arms
            assert!(!s.u.habitat.fungal_mineral_uptake);
            super::litter_flux::start(&mut s.u);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new();
            for _ in 1..=12 {
                s.run(DAY_TICKS);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                super::litter_flux::audit(&s.u);
                daily.push([s.count(Plant),s.count(TreeStem),s.count(Fungus),s.count(Mite),s.count(Predator)]);
            }

            let t=s.u.life_trial.as_ref().unwrap();
            let now=s.u.simulation_ticks;
            let life:Vec<_>=[Predator,Mite,Fungus,Plant,TreeStem,Seed,TreeSeed].iter().map(|&sp| {
                let mut result=[0u64;6]; // founders, total observed founder ticks, live founders; genuinely born (excl immigrants), alive born, immigrants
                for a in t.records.iter().filter(|a|a.species==sp) {
                    if a.arrival { result[5]+=1;continue; }
                    if a.parent.is_some() {result[3]+=1;result[4]+=u64::from(a.finish.is_none());}
                    else {result[0]+=1;result[1]+=u64::from(a.finish.map_or(now,|v|v.0)-a.birth);result[2]+=u64::from(a.finish.is_none());}
                }
                result
            }).collect();
            println!("ORGANIC_FLOW {}",serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"scene":scene,"daily":daily,"life":life,"flow":super::litter_flux::summary(&s.u)}));
      }
    }
}

#[test]
#[ignore]
fn litter_retention_matched_screen() {
    let season:usize=std::env::var("FOOD_SEASON").unwrap().parse().unwrap();
    let no_expiry=std::env::var("FOOD_OFF").unwrap()=="1";
    let start=season as u32*10*DAY_TICKS;
    for seed in [269,317,443,509,607,733] {
      for scene in 0..3 {
        let mixed=scene!=0;
        let mut arms=Vec::new();
        for retained in [false,true] {

            let mut s=if scene<2 {seasonal_basin_layout(seed,no_expiry,start,mixed)} else {
                // Forest floor founders on finitely wet litter, young and initially without
                // mineral stores. Unfed four-season observation, not a release criterion.
                let mut s=Scenario::new(40,26);
                s.u.seed_initial_simulation(seed);
                s.soil(0,19,40,25,6,7);
                for x in 0..40 { s.set(x,25,Species::Wall); }
                for x in 3..36 {
                    if x%4==0 { s.set_with(x,18,Species::Organic,botany::pack(3,3),20); }
                    else if x%4==1 {s.set(x,18,Species::Wood);}
                    else if x%4==2 {s.set_with(x,18,Species::Plant,82,botany::pack(2,1));}
                }
                for x in [4,12,20,28] {s.set_with(x,17,Fungus,42,botany::pack(2,0));}
                for x in [13,19,25,31] {s.set(x,17,Mite);}
                s.set(37,18,Predator);
                s.u.restore_simulation_ticks(start);
                Trial::start(&mut s.u,no_expiry);
                s
            };
            s.u.habitat.fungal_arrival_trial=Some(0); // unchanged stock arrival in both arms
            assert!(!s.u.habitat.fungal_mineral_uptake);
            s.u.habitat.retain_litter=retained;
            super::litter_flux::start(&mut s.u);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let mut daily=Vec::new(); let mut beds=Vec::new();
            let mut founder_rows=vec![Vec::new();7];
            for _ in 1..=12 {
                s.run(DAY_TICKS);
                s.u.life_trial.as_ref().unwrap().audit(&s.u);
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                super::litter_flux::audit(&s.u);
                // Soil mineral stock can improve or regress independent of the number of tiles.
                let ground:Vec<_>=s.u.cells.iter().enumerate().filter(|(_,c)|c.species==Species::Soil).collect();
                let fertile=ground.iter().filter(|(i,c)|s.u.temperatures[*i]>0 && c.ra>0 && c.rb>0).count();
                let mineral:u64=ground.iter().map(|(_,c)|u64::from(c.ra)).sum();
                let accessible:u64=ground.iter().filter(|(i,c)|s.u.temperatures[*i]>0 && c.rb>0).map(|(_,c)|u64::from(c.ra)).sum();
                let organic=super::litter_flux::stock(&s.u);
                beds.push((ground.len(),fertile,mineral,accessible,organic.0,organic.1,organic.2,organic.3));
                daily.push([s.count(Plant),s.count(TreeStem),s.count(Fungus),s.count(Mite),s.count(Predator)]);
            }

            let t=s.u.life_trial.as_ref().unwrap();
            let now=s.u.simulation_ticks;
            let life:Vec<_>=[Predator,Mite,Fungus,Plant,TreeStem,Seed,TreeSeed].iter().map(|&sp| {
                let mut result=[0u64;6]; // founders, total observed founder ticks, live founders; genuinely born (excl immigrants), alive born, immigrants
                for a in t.records.iter().filter(|a|a.species==sp) {
                    if a.arrival { result[5]+=1;continue; }
                    if a.parent.is_some() {result[3]+=1;result[4]+=u64::from(a.finish.is_none());}
                    else {result[0]+=1;result[1]+=u64::from(a.finish.map_or(now,|v|v.0)-a.birth);result[2]+=u64::from(a.finish.is_none());}
                }
                result
            }).collect();
            for (k,sp) in [Predator,Mite,Fungus,Plant,TreeStem,Seed,TreeSeed].iter().enumerate(){
                for a in t.records.iter().filter(|a|a.species==*sp && !a.arrival && a.parent.is_none()){
                    founder_rows[k].push((a.finish.map_or(now,|v|v.0)-a.birth,a.finish.is_none()));
                }
            }
            arms.push(serde_json::json!({"daily":daily,"life":life,"flow":super::litter_flux::summary(&s.u),"bedStock":beds,"founders":founder_rows}));
        }
        println!("LITTER_RETAIN {}",serde_json::json!({"season":season,"noExpiry":no_expiry,"seed":seed,"scene":scene,"arms":arms}));
      }
    }
}
