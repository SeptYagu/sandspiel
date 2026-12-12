//! LIFE-120 diagnostics for closed consumer basins. Compiled only in tests.
//! A vector index identifies one animal independently of its cell and age stamp.
use super::{botany, climate::DAY_TICKS, fauna, lifecycle, scenarios::Scenario, Species, Universe};
use super::Species::{Mite, Predator};

#[derive(Debug, PartialEq, Eq)]
struct Animal {
    species: Species,
    parent: Option<usize>,
    birth: u32,
    death: Option<u32>,
    eaten: bool,
}

pub struct Trial {
    pub no_expiry: bool,
    positions: Vec<Option<usize>>,
    animals: Vec<Animal>,
}

impl Trial {
    fn start(u: &mut Universe, no_expiry: bool) {
        assert_eq!(u.simulation_ticks, 0, "founders must be followed from birth");
        let mut trial = Self {
            no_expiry, positions: vec![None; u.cells.len()], animals: Vec::new(),
        };
        for (i, cell) in u.cells.iter().enumerate() {
            if fauna::is_animal(cell.species) {
                trial.register(i, cell.species, 0, None);
            }
        }
        u.life_trial = Some(trial);
    }

    fn register(&mut self, i: usize, species: Species, birth: u32, parent: Option<usize>) {
        assert!(self.positions[i].is_none());
        self.positions[i] = Some(self.animals.len());
        self.animals.push(Animal { species, parent, birth, death: None, eaten: false });
    }

    pub fn offspring(&mut self, i: usize, j: usize, species: Species, tick: u32) {
        let parent = self.positions[i].expect("parent identity missing");
        assert_eq!(self.animals[parent].species, species);
        self.register(j, species, tick, Some(parent));
    }

    pub fn transfer(&mut self, src: usize, dst: usize, swap: bool) {
        assert!(swap || self.positions[dst].is_none(), "unrecorded animal overwrite");
        self.positions.swap(src, dst);
    }

    pub fn end(&mut self, i: usize, tick: u32, eaten: bool) {
        let id = self.positions[i].take().expect("death without live ID");
        let animal = &mut self.animals[id];
        assert!(animal.death.is_none() && tick >= animal.birth);
        animal.death = Some(tick);
        animal.eaten = eaten;
    }

    fn audit(&self, u: &Universe) {
        let mut seen = vec![false; self.animals.len()];
        for (pos, cell) in self.positions.iter().zip(&u.cells) {
            assert_eq!(pos.is_some(), fauna::is_animal(cell.species));
            if let Some(id) = *pos {
                assert_eq!(self.animals[id].species, cell.species);
                assert!(!seen[id], "duplicate live ID");
                seen[id] = true;
            }
        }
        for (animal, alive) in self.animals.iter().zip(seen) {
            assert_eq!(alive, animal.death.is_none(), "lost or resurrected animal");
        }
    }
}

#[derive(Default, Debug)]
struct Cohort {
    total_ticks: u128,
    count: u64,
    alive: u64,
    eaten: u64,
}

impl Cohort {
    fn include(&mut self, a: &Animal, now: u32) {
        self.count += 1;
        self.total_ticks += (a.death.unwrap_or(now) - a.birth) as u128;
        if a.death.is_none() { self.alive += 1; }
        if a.eaten { self.eaten += 1; }
    }

    fn verdict(&self, mean_ticks: u64) -> &'static str {
        if self.count == 0 { return "invalid"; }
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
        group.include(&Animal { species:Mite, parent:None, birth:8, death:Some(8+life), eaten:false }, 30);
    }
    assert_eq!(group.verdict(10), "pass");
    group.total_ticks -= 1;
    assert_eq!(group.verdict(10), "below-target");
    for (now, expected) in [(12,"pending"), (14,"lower-bound-pass")] {
        let mut observed = Cohort::default();
        for death in [Some(6),None,None,None] {
            observed.include(&Animal {species:Mite,parent:None,birth:0,death,eaten:false}, now);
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
        // Beyond the last expiry bin, on a maintenance boundary (56 * 8).
        s.u.restore_simulation_ticks(448 * 180);
        fauna::step(&mut s.u);
        if no_expiry {
            assert!(matches!(lifecycle::stage_at(&s.u,0),lifecycle::Stage::Old));
            assert_eq!(s.u.cells[0].ra,4, "must still pay old-age maintenance");
            s.u.restore_simulation_ticks(448 * 181);
            fauna::step(&mut s.u);
        }
        assert_eq!(s.u.cells[0].species, Species::Organic);
        let trial = s.u.life_trial.as_ref().unwrap();
        trial.audit(&s.u);
        assert_eq!(trial.animals[0].death, Some(s.u.simulation_ticks));
    }
}

fn basin(seed: u32, no_expiry: bool) -> Scenario {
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
    Trial::start(&mut s.u,no_expiry);
    s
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
                if trial.animals.iter().all(|a| a.death.is_some()) { break; }
            }
            let trial = s.u.life_trial.as_ref().unwrap();
            for a in &trial.animals {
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
