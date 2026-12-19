use super::{botany, lifecycle, Cell, Fungus, Outcome, Species, Trial, Universe};

const CENTER: usize = 2 * 5 + 2;

fn fungus(temp: i16, energy: u8, water: u8) -> Universe {
    let mut u = Universe::new(5, 5);
    u.cells[CENTER] = Cell {
        species: Fungus,
        ra: energy,
        rb: botany::pack(water, 2),
        clock: 0,
    };
    u.temperatures[CENTER] = temp;
    u
}

fn at_phase(u: &mut Universe, q: usize) {
    let tick = 8 * (q - CENTER) as u32;
    u.restore_simulation_ticks(tick);
    botany::step_cell(u, 2, 2, 100);
}

#[test]
fn unsuitable_cold_spares_the_half_period_but_still_exhausts() {
    // -12 is the last nonlethal cold temperature; 2 is only suitable with
    // accessible water AND usable substrate. This cell has no substrate.
    for temp in [-12, 0, 2] {
        for water in [0, 1] {
            let mut u = fungus(temp, 2, water);
            Trial::start(&mut u, true);
            let ledger = u.ecology_stats()[25..=26].to_vec();
            let rng = u.simulation_random_state();
            for q in CENTER + 1..=128 {
                at_phase(&mut u, q);
                assert_eq!(u.ecology_stats()[25..=26], ledger, "temp {temp}, phase {q}");
                assert_eq!(u.simulation_random_state(), rng);
                if q < 128 {
                    assert_eq!(u.cells[CENTER].species, Fungus, "temp {temp}, phase {q}");
                    assert_eq!(u.cells[CENTER].ra, if q < 64 { 2 } else { 1 },
                               "temp {temp}, water {water}, phase {q}");
                }
            }
            assert_eq!(u.cells[CENTER].species, Species::Organic);
            let trial = u.life_trial.as_ref().unwrap();
            trial.audit(&u);
            assert_eq!(trial.records[0].finish, Some((u.simulation_ticks, Outcome::Exhausted)));
        }
    }
}

#[test]
fn warm_active_water_uptake_and_dry_or_hot_maintenance_keep_existing_rules() {
    // At the suitable warm boundary, take a real whole unit from the
    // adjacent puddle. No nutrient source, transpiration or growth can
    // change the expected one-unit maintenance at this even phase.
    for temp in [3, 42] {
        let mut u = fungus(temp, 8, 0);
        u.cells[CENTER + 1].species = Species::Water;
        u.temperatures[CENTER + 1] = temp;
        let ledger = u.ecology_stats()[25..=26].to_vec();
        let rng = u.simulation_random_state();
        at_phase(&mut u, 32);
        assert_eq!(u.cells[CENTER].ra, 7);
        assert_eq!(botany::water(u.cells[CENTER].rb), 1);
        assert_eq!(u.cells[CENTER + 1].species, Species::Empty);
        assert_ne!(u.simulation_random_state(), rng);
        assert_eq!(u.ecology_stats()[25..=26], ledger);
    }

    for (generous, q, expected) in [(false, 24, 7), (true, 24, 8), (true, 48, 7)] {
        let mut u = fungus(3, 8, 0);
        u.test_generous_ecology = generous;
        let rng = u.simulation_random_state();
        at_phase(&mut u, q);
        assert_eq!(u.cells[CENTER].ra, expected);
        assert_eq!(u.simulation_random_state(), rng);
    }
    for temp in [43, 55] {
        let mut u = fungus(temp, 8, 1);
        let ledger = u.ecology_stats()[25..=26].to_vec();
        let rng = u.simulation_random_state();
        at_phase(&mut u, 32);
        assert_eq!(u.cells[CENTER].ra, 6);
        assert_eq!(u.ecology_stats()[25..=26], ledger);
        assert_eq!(u.simulation_random_state(), rng);
    }
}

#[test]
fn lethal_temperatures_fire_lava_and_age_do_not_use_cold_rest() {
    for (temp, neighbour, cause) in [
        (-13, Species::Empty, Outcome::Temperature),
        (56, Species::Empty, Outcome::Temperature),
        (0, Species::Fire, Outcome::Hazard),
        (0, Species::Lava, Outcome::Hazard),
    ] {
        let mut u = fungus(temp, 70, 1);
        u.cells[CENTER + 1].species = neighbour;
        Trial::start(&mut u, true);
        let ledger = u.ecology_stats()[25..=26].to_vec();
        at_phase(&mut u, 32);
        assert_eq!(u.cells[CENTER].species, Species::Organic);
        assert_eq!(u.ecology_stats()[25..=26], ledger);
        let trial = u.life_trial.as_ref().unwrap();
        trial.audit(&u);
        assert_eq!(trial.records[0].finish, Some((u.simulation_ticks, cause)));
    }

    for no_expiry in [false, true] {
        let mut u = fungus(0, 70, 1);
        Trial::start(&mut u, no_expiry);
        lifecycle::born(&mut u, CENTER);
        let limit = lifecycle::assigned_limit_ticks(Fungus, 0);
        u.restore_simulation_ticks(limit);
        botany::step_cell(&mut u, 2, 2, 100);
        let trial = u.life_trial.as_ref().unwrap();
        trial.audit(&u);
        assert_eq!(trial.records[0].finish, if no_expiry { None } else { Some((limit, Outcome::Expired)) });
        assert_eq!(u.cells[CENTER].species, if no_expiry { Fungus } else { Species::Organic });
    }
}
