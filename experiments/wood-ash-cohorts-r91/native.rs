//! Read-only experiment routing; included only in the native test build.
use super::super::{botany, lifecycle, mineral_ledger, scenarios::Scenario, soil, Cell, SandApi, Species};
use super::Trial;
use std::cell::{Cell as Flag, RefCell};

thread_local! {
    static ENABLED: Flag<bool> = Flag::new(false);
    static FIELD: Flag<bool> = Flag::new(false);
    static PAYMENTS: RefCell<Vec<[u32; 7]>> = RefCell::new(Vec::new());
}

// Only called by the original actual Wood -> Empty completion. Retains
// the Soil's species, W, clock, heat, and its position. The source write
// itself stays on the original particle path in both arms.
pub(super) fn field_active(active:Option<bool>) {
    FIELD.with(|x|x.set(active.is_some()));
    ENABLED.with(|x|x.set(active.unwrap_or(false)));
}

pub(crate) fn complete(api: &mut SandApi<'_>, wood: Cell) {
    let active=ENABLED.with(Flag::get);
    let field=FIELD.with(Flag::get);
    if !(active || field) { return; }
    debug_assert_eq!((wood.species, wood.rb), (Species::Wood, 1));
    let units = mineral_ledger::modeled_units(wood).1 as u8;
    let recipient = api.get(0, 1);
    let fitting=recipient.species == Species::Soil &&
        recipient.ra.checked_add(units).is_some_and(|n| n <= soil::MAX_FERTILITY);
    let at = api.universe.simulation_ticks();
    let paid=if active && fitting {units} else {0};
    if paid>0 {
        let i=api.universe.get_index(api.x, api.y + 1);
        api.universe.cells[i].ra += paid;
        if !field {
            PAYMENTS.with(|events| events.borrow_mut().push([
                at, api.x as u32, api.y as u32, paid as u32, recipient.ra as u32,
                (recipient.ra+paid) as u32, recipient.rb as u32
            ]));
        }
    }
    if field {
        super::wood_ash_field_r91::finished_burn([
            at, api.x as u32, api.y as u32, paid as u32, recipient.ra as u32,
            (recipient.ra+paid) as u32, recipient.rb as u32, recipient.species as u32
        ]);
    }
}

const X: usize = 8;
const MID: usize = 8;
const SIDE: usize = 17;
const LIMIT: u32 = 384;
const FOLLOW: u32 = 320;

fn scenario(y: usize, bed: Species, n: u8, water: u8, fire: bool, seed: u32) -> Scenario {
    let mut s = Scenario::new(SIDE, SIDE);
    s.u.seed_initial_simulation(seed);
    // Three sides of the ordinary flame/wood cavity are Walls. Flame
    // must still be sampled by normal Wood physics to ignite. Soil is
    // never pushed, and no other Soil can import or remove its minerals.
    for x in X - 1..=X + 1 { s.set(x, y - 2, Species::Wall); }
    for dy in -1i32..=2 {
        let yy = (y as i32 + dy) as usize;
        if yy < SIDE {
            s.set(X - 1, yy, Species::Wall);
            s.set(X + 1, yy, Species::Wall);
        }
    }
    if y + 1 < SIDE { s.set_with(X, y + 1, bed, n, water); }
    if y + 2 < SIDE { s.set(X, y + 2, Species::Wall); }
    s.set_with(X, y, Species::Wood, 91, 0);
    if fire { s.set_with(X, y - 1, Species::Fire, 200, 0); }
    s
}

fn tick_pair(stock: &mut Scenario, ash: &mut Scenario) {
    ENABLED.with(|e| e.set(false));
    stock.run(1);
    ENABLED.with(|e| e.set(true));
    ash.run(1);
    ENABLED.with(|e| e.set(false));
}

fn parity(stock: &Scenario, ash: &Scenario, difference: Option<(usize, u8)>) {
    let mut cells = stock.u.cells.clone();
    if let Some((i, n)) = difference { cells[i].ra += n; }
    assert_eq!(cells, ash.u.cells);
    assert_eq!(stock.u.temperatures, ash.u.temperatures);
    assert_eq!(stock.u.birth, ash.u.birth);
    assert_eq!(stock.u.winds, ash.u.winds);
    assert_eq!(stock.u.burns, ash.u.burns);
    assert_eq!(stock.u.fluid_source, ash.u.fluid_source);
    assert_eq!(stock.u.generation, ash.u.generation);
    assert_eq!(stock.u.simulation_ticks(), ash.u.simulation_ticks());
    assert_eq!(stock.u.weather_checkpoint(), ash.u.weather_checkpoint());
    assert_eq!(stock.u.simulation_random_state(), ash.u.simulation_random_state());
    assert_eq!(stock.u.shared_bed_checkpoint(), ash.u.shared_bed_checkpoint());
    assert_eq!(stock.u.grass_seed_birth_observation(), ash.u.grass_seed_birth_observation());
}

fn modeled(s: &Scenario) -> [u32; 2] {
    let a = s.u.ecology_stats();
    assert_eq!(a[26], s.u.ecology_mineral_ledger().iter().sum::<u32>());
    [a[25], a[26]]
}

fn sow(s: &mut Scenario, y: usize) -> usize {
    let i = s.idx(X, y);
    assert_eq!(s.u.cells[i].species, Species::Empty);
    s.set(X, y, Species::Seed);
    Trial::start(&mut s.u, false);
    lifecycle::born(&mut s.u, i);
    s.u.life_trial.as_ref().unwrap().positions[i].unwrap()
}

fn recover(stock: &mut Scenario, ash: &mut Scenario, y: usize, wet: bool, target: usize)
    -> [u32; 4]
{
    for _ in 0..256 {
        assert!(stock.u.simulation_ticks() < 960);
        if stock.count(Species::Fire) == 0 && ash.count(Species::Fire) == 0 { break; }
        tick_pair(stock, ash);
        parity(stock, ash, Some((target, 4)));
    }
    assert_eq!((stock.count(Species::Fire), ash.count(Species::Fire)), (0, 0));
    let s0 = modeled(stock);
    let a0 = modeled(ash);
    let supply = ash.u.cells[target].rb;
    assert_eq!(supply > 0, wet);
    let _original_stock_seed = sow(stock, y);
    let original_ash_seed = sow(ash, y);
    let focal = stock.idx(X,y);
    assert_eq!(modeled(stock), [s0[0], s0[1] + 1]);
    assert_eq!(modeled(ash), [a0[0], a0[1] + 1]);
    assert_eq!(stock.u.cells[focal], ash.u.cells[focal]);
    assert_eq!(stock.u.temperatures[focal], ash.u.temperatures[focal]);
    // Conditions use the existing direct-seed gate, not a proposed new one.
    let condition = |s: &Scenario| botany::visible_seed_condition_map(&s.u)[focal];
    assert_eq!((condition(stock), condition(ash)), if wet {(4, 1)} else {(3, 3)});
    let mut sprouted = None;
    for _ in 0..LIMIT {
        tick_pair(stock, ash);
        assert_eq!(stock.u.cells[focal].species, Species::Seed);
        if ash.u.cells[focal].species == Species::Plant {
            assert!(wet, "dry soil unexpectedly supported a grass seed");
            let t = ash.u.life_trial.as_ref().unwrap();
            let child = t.positions[focal].expect("no true seed descendant");
            assert_ne!(child, original_ash_seed);
            assert_eq!(t.records[child].parent, Some(original_ash_seed));
            assert_eq!(t.records[original_ash_seed].finish.unwrap().1, lifecycle::Outcome::Germinated);
            assert_eq!(ash.u.cells[target].ra, 3, "did not pay one true Soil N");
            assert_eq!(ash.u.cells[target].rb, supply - 1, "did not pay one true Soil W");
            assert_eq!(ash.u.cells[focal].rb, botany::pack(1, 1));
            assert_eq!(modeled(ash), [a0[0], a0[1]+1]);
            sprouted = Some((child, ash.u.simulation_ticks()));
            break;
        }
    }
    if !wet {
        assert!(sprouted.is_none());
        assert_eq!(ash.u.cells[focal].species, Species::Seed);
        assert_eq!(modeled(stock), [s0[0],s0[1]+1]);
        assert_eq!(modeled(ash), [a0[0],a0[1]+1]);
        parity(stock, ash, Some((target, 4)));
        return [0, 0, 0, 0];
    }
    let (child, at) = sprouted.expect("fertile native Soil did not actually germinate the placed Seed");
    for _ in 0..FOLLOW { tick_pair(stock, ash); }
    let t = ash.u.life_trial.as_ref().unwrap();
    t.audit(&ash.u);
    assert_eq!(t.records[child].parent, Some(original_ash_seed));
    assert!(t.records[child].finish.is_none());
    assert_eq!(t.positions[focal], Some(child));
    assert!(botany::grass_root_water(&ash.u, X, y) >= 0);
    assert_eq!(ash.u.cells[focal].species, Species::Plant);
    assert!(ash.u.cells[focal].ra >= 12);
    assert_eq!(stock.u.cells[focal].species, Species::Seed);
    assert_eq!(modeled(stock), [s0[0],s0[1]+1]);
    assert_eq!(modeled(ash), [a0[0],a0[1]+1]);
    assert_eq!(stock.u.life_trial.as_ref().unwrap().records.len(), 1);
    [at, ash.u.simulation_ticks(), child as u32, ash.u.cells[focal].ra as u32]
}

#[test]
fn r90_ordinary_wood_expiry_returns_real_mineral_to_soil() {
    use Species::{Empty, Fire, Soil, Stone, Water, Wood};
    for (name, seed, y, bed, n, water, fire, quenched, expect_payment) in [
        ("wet-depleted", 29071, MID, Soil, 0, 6, true, false, true),
        ("wet-depleted-repeat", 29077, MID, Soil, 0, 6, true, false, true),
        ("exact-capacity", 29083, MID, Soil, 11, 6, true, false, true),
        ("dry-does-not-recover", 29087, MID, Soil, 0, 0, true, false, true),
        ("not-enough-room", 29091, MID, Soil, 12, 6, true, false, false),
        ("stone-footing", 29093, MID, Stone, 0, 0, true, false, false),
        ("bottom-edge", 29099, SIDE - 1, Empty, 0, 0, true, false, false),
        ("no-ignition", 29101, MID, Soil, 0, 6, false, false, false),
        ("water-quenched", 29107, MID, Soil, 0, 6, true, true, false),
    ] {
        PAYMENTS.with(|v| v.borrow_mut().clear());
        let mut stock = scenario(y, bed, n, water, fire, seed);
        let mut ash = scenario(y, bed, n, water, fire, seed);
        parity(&stock, &ash, None);
        let src = stock.idx(X, y);
        let target = (y + 1 < SIDE).then_some(src + 1);
        let initial = modeled(&stock);
        assert_eq!(stock.u.cells[src].rb, 0);
        let mut ignition = 0;
        let mut completion = 0;
        let mut quenched_at = 0;
        let mut inserted_water = false;
        for _ in 0..LIMIT {
            tick_pair(&mut stock, &mut ash);
            let c = stock.u.cells[src];
            let complete = c.species == Empty;
            let diff = if complete && expect_payment {Some((target.unwrap(), 4))} else {None};
            parity(&stock, &ash, diff);
            if complete {
                assert_ne!(ignition, 0, "expiry without native ignition");
                assert!(!quenched);
                assert_eq!((c.ra, c.rb), (91, 90));
                completion = stock.u.simulation_ticks();
                assert_eq!(modeled(&stock), [initial[0], initial[1]-4]);
                assert_eq!(modeled(&ash), [initial[0], initial[1] - if expect_payment {0} else {4}]);
                break;
            }
            assert_eq!(c.species, Wood);
            if c.rb > 0 && ignition == 0 {
                ignition = stock.u.simulation_ticks();
                assert_eq!(c.rb, 90);
                if quenched {
                    assert_eq!(stock.u.cells[src - 1].species, Fire);
                    stock.set(X, y-1, Water);
                    ash.set(X, y-1, Water);
                    inserted_water = true;
                    assert_eq!(modeled(&stock), [initial[0]+1, initial[1]]);
                }
            }
            if c.rb == 0 && inserted_water {
                assert_eq!(c.ra,50, "no native Water quench register");
                quenched_at = stock.u.simulation_ticks();
                assert_eq!(modeled(&stock), [initial[0]+1,initial[1]]);
                assert_eq!(modeled(&ash), [initial[0]+1,initial[1]]);
                break;
            }
        }
        let paid = PAYMENTS.with(|v| v.borrow().clone());
        assert_eq!(paid.len(), usize::from(expect_payment));
        if fire && !quenched { assert!(completion > ignition && ignition > 0, "{name} no real completed burn"); }
        if !fire { assert_eq!((ignition, completion, modeled(&stock)), (0, 0, initial)); }
        if quenched { assert!(quenched_at > ignition && ignition > 0 && completion==0); }
        if expect_payment {
            assert_eq!(paid[0], [
                completion - 1, X as u32, y as u32, 4, n as u32, (n+4) as u32, water as u32
            ]);
        }
        let after = [modeled(&stock), modeled(&ash)];
        let rooted = if expect_payment && n == 0 {
            recover(&mut stock, &mut ash, y, water > 0, target.unwrap())
        } else { [0,0,0,0] };
        assert_eq!(PAYMENTS.with(|v| v.borrow().len()), paid.len());
        println!("R90_NATIVE {}", serde_json::json!({
            "case": name, "rng_fixture": seed, "ignition_tick": ignition,
            "completion_tick": completion, "quench_tick": quenched_at,
            "before_wn": initial, "after_stock_ash_wn": after,
            "payments": paid, "later_germ_end_id_energy": rooted,
            "exact_no_new_rng_or_heat_on_burn": true,
        }));
    }
}
