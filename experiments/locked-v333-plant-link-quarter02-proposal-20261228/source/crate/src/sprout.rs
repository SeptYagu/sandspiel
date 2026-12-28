//! Germination and emergence use seed reserves even in darkness.
//! A shoot can incorporate one thawed cover cell at a time. Its structural
//! mineral and all its reserves come from the cover and parent together.
use super::{botany::{water,nutrient,pack,MAX_WATER,MAX_RESERVE}, Species, Universe};
use super::Species::*;

const MAX_DEPTH:usize=3;
fn cover(s:Species)->bool { matches!(s, Soil|Organic|Water) }

pub fn cover_blocker(u:&Universe,i:usize,y:usize)->u8 {
    for depth in 1..=y.min(MAX_DEPTH+1) {
        if !cover(u.cells[i-depth].species) {break;}
        if depth>MAX_DEPTH {return 7;}
        if u.temperatures[i-depth]<=0 {return 4;}
    }
    0
}

pub fn extend(u:&mut Universe,i:usize,y:usize,a:&mut u8,n:&mut u8,e:&mut u8)->bool {
    if y==0 || *e<12 || !cover(u.cells[i-1].species) || cover_blocker(u,i,y)!=0 {return false;}
    let j=i-1;
    let c=u.cells[j];
    // Push aside intact grains when the parent can build the shoot.
    // Inside a compact bed a grid cell represents mixed tissue and bed,
    // retaining all pore water and unspent minerals in the growing tip.
    let h=u.height as usize;
    let x=i/h;
    let left=x.checked_sub(1).map(|_|j-h);
    let right=(x+1<u.width as usize).then(||j+h);
    let sides=if x%2==0 {[left,right]}else{[right,left]};
    if u.cells[i].species==TreeStem {
        // A passing drop on an open bud isn't burial. Rain must never
        // restart emergence above the crown or bypass the trunk height.
        if y+MAX_DEPTH<h && (1..=MAX_DEPTH).all(|d|u.cells[i+d].species==TreeStem) {
            return false;
        }
        if c.species==Water && (y==1 || !cover(u.cells[j-1].species)) &&
            sides.iter().flatten().any(|&k|matches!(u.cells[k].species,Empty|Steam|Cloud|Gas)) {
            return false;
        }
    }
    let space=sides.iter().flatten().copied().find(|&k|u.cells[k].species==Empty);
    let (mut w,mut m)=if let Some(k)=space.filter(|_|*a>0 && *n>0) {
        u.cells[k]=c;
        u.temperatures[k]=u.temperatures[j];
        (0,0)
    } else {match c.species {
        Soil=>(c.rb,c.ra),
        Organic=>(water(c.ra),nutrient(c.ra)),
        Water=>(1,0),
        _=>return false,
    }};
    if w>MAX_WATER || m>MAX_RESERVE+1 || (w==0 && *a==0) || (m==0 && *n==0) {return false;}
    let from_cover=m!=0;
    if m==0 {*n-=1;} else {m-=1;}
    if w==0 {*a-=1;w=1;}
    let role=if u.cells[i].species==Plant {Plant}
        else if (y>1 && cover(u.cells[j-1].species)) || space.is_some() {TreeStem}
        else {TreeLeaf};
    #[cfg(test)]
    super::lifetime::grow(u,i,j,role,false);
    #[cfg(feature="physical-plant-operation-links")] if role==Plant {u.plant_links.grown(i,j);}
    // Transfer reserves, age and energy. No new founder or extra growth
    // during this ecology pass. Keep the temperature of the cover in place.
    let energy=(*e).saturating_sub(5).min(36);
    *e-=energy;
    u.marks.write(j);
    u.cells[j]=super::Cell{species:role,ra:energy,rb:pack(w,m),clock:u.generation.wrapping_add(1)};
    u.birth[j]=u.birth[i];
    if role==Plant {
        use super::grass_mineral_flow::Event;
        u.grass_mineral_flow.record(if from_cover {Event::CoverToTissue}else{Event::ReserveToTissue});
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{scenarios::Scenario,botany,climate,woodland};

    fn bed(kind:Species,material:Species,depth:usize)->Scenario {
        let mut s=Scenario::new(1,10);
        s.u.seed_initial_simulation(73);
        s.soil(0,6,1,10,5,8);
        s.set(0,5,kind);
        for y in 5-depth..5 {
            match material {
                Soil=>s.set_with(0,y,Soil,5,4),
                Organic=>s.set_with(0,y,Organic,pack(3,4),0),
                _=>s.set(0,y,material),
            }
        }
        s
    }
    // Isolate the plant pass so even free water stays over the shoot.
    fn grow(s:&mut Scenario) {
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        for _ in 0..48 {
            s.u.simulation_ticks+=8;
            botany::transport(&mut s.u);
            woodland::transport(&mut s.u);
            s.u.marks.clear();
            for y in 0..10 {
                let light=climate::light_at(&s.u,0,y);
                match s.u.cells[y].species {
                    Plant|Seed=>botany::step_cell(&mut s.u,0,y,light),
                    TreeSeed|TreeRoot|TreeStem|TreeLeaf=>woodland::step(&mut s.u,0,y,light),
                    _=>{}
                }
            }
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
            if matches!(s.u.cells[2].species,Plant|TreeLeaf) {break;}
        }
    }
    #[test]
    fn shallow_shoots_reach_surface_with_real_reserves() {
        for kind in [Seed,TreeSeed] {
            for material in [Soil,Organic,Water] {
                let mut s=bed(kind,material,3);
                assert_eq!(s.u.spot_report(0,5)[8],0);
                grow(&mut s);
                assert_eq!(s.u.cells[2].species,if kind==Seed {Plant}else{TreeLeaf},
                    "failed to emerge: {kind:?} {material:?} {:?}",s.u.cells);
                assert_eq!(s.u.birth[5],s.u.birth[2]);
            }
            let mut s=bed(kind,Soil,3);
            s.set(0,3,Water);
            s.set_with(0,4,Organic,pack(1,4),0);
            grow(&mut s);
            assert!(matches!(s.u.cells[2].species,Plant|TreeLeaf));
        }
    }
    #[test]
    fn dark_seeds_sprout_and_push_loose_cover_aside() {
        for kind in [Seed,TreeSeed] {
            let mut s=bed(kind,Wall,1);
            s.u.restore_simulation_ticks(climate::DAY_TICKS/2);
            assert_eq!(s.u.spot_report(0,5)[1],0);
            assert_eq!(s.u.spot_report(0,5)[8],0);
            grow(&mut s);
            assert_ne!(s.u.cells[5].species,kind);
            assert_eq!(s.u.cells[4].species,Wall);
        }
        let mut s=Scenario::new(3,4);
        s.set_with(1,1,Soil,7,3);
        s.set_with(1,2,Plant,55,pack(2,1));
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        botany::step_cell(&mut s.u,1,2,0);
        assert_eq!(s.u.cells[5].species,Plant);
        assert_eq!(s.count(Soil),1);
        assert_eq!(s.u.ecology_stats()[25..=26],ledger);
    }
    #[test]
    fn a_warm_winter_bed_can_sprout_before_a_killing_frost() {
        for (seed,shoot,frost) in [(Seed,Plant,-13),(TreeSeed,TreeStem,-24)] {
            let mut s=bed(seed,Soil,0);
            let winter=30*climate::DAY_TICKS+climate::DAY_TICKS/2;
            s.u.restore_simulation_ticks(winter);
            s.u.temperatures.fill(20);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            assert_eq!(s.u.spot_report(0,5)[1],0);
            assert_eq!(s.u.spot_report(0,5)[8],0);
            for _ in 0..128 {
                s.u.simulation_ticks+=8;
                if seed==Seed {botany::step_cell(&mut s.u,0,5,0);}
                else {woodland::step(&mut s.u,0,5,0);}
                if s.u.cells[5].species==shoot {break;}
            }
            assert_eq!(s.u.cells[5].species,shoot);
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
            s.u.marks.clear();
            s.u.simulation_ticks+=8;
            s.u.temperatures.fill(frost);
            if seed==Seed {botany::step_cell(&mut s.u,0,5,0);}
            else {
                woodland::step(&mut s.u,0,5,0);
                woodland::step(&mut s.u,0,6,0);
                assert_eq!(s.u.cells[6].species,Organic);
            }
            assert_eq!(s.u.cells[5].species,Organic);
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
        }
    }

    #[test]
    fn established_tissues_pay_for_a_full_winter_without_rejuvenation() {
        use super::super::lifecycle;
        let start=climate::DAY_TICKS*30-climate::DAY_TICKS/2;
        let end=start+climate::DAYS_PER_SEASON*climate::DAY_TICKS;
        // The conservative profile and every established tree tissue keep
        // the original four reserves per cold day. Hydrated mature grass in
        // the opt-in generous profile pays one reserve per real cold day.
        // With the shipping option OFF every tissue keeps the original cost.
        assert_eq!(climate::DAYS_PER_SEASON,10);
        for generous in [false,true] {
            for role in [Plant,TreeRoot,TreeStem,TreeLeaf] {
                let mut s=Scenario::new(1,1);
                s.u.test_generous_ecology=generous;
                s.set_with(0,0,role,80,pack(2,1));
                s.u.temperatures[0]=-5;
                let birth=lifecycle::stamp(start-6*climate::DAY_TICKS);
                s.u.birth[0]=birth;
                // Isolate respiration from transport, predation and weather.
                for tick in (start..end).step_by(8) {
                    s.u.simulation_ticks=tick;
                    let sun=climate::daylight(tick);
                    if role==Plant {botany::step_cell(&mut s.u,0,0,sun);}
                    else {woodland::step(&mut s.u,0,0,sun);}
                }
                let c=s.u.cells[0];
                let expected=if cfg!(feature="hydrated-mature-cold-rest")&&generous&&role==Plant {70}else{40};
                assert_eq!((c.species,c.ra,c.rb,s.u.birth[0]),(role,expected,pack(2,1),birth),
                    "full winter paid reserves: generous={generous} role={role:?}");
                s.u.temperatures[0]=20;
                s.u.simulation_ticks=climate::YEAR_TICKS;
                if role==Plant {
                    botany::step_cell(&mut s.u,0,0,100);
                    assert!(s.u.cells[0].ra>expected);
                }
            }
        }
    }

    #[test]
    fn rain_cannot_turn_a_leading_bud_into_an_unbounded_trunk() {
        let mut s=Scenario::new(3,10);
        for y in 1..=3 {s.set(1,y,Water);}
        for y in 4..=7 {s.set(1,y,TreeStem);}
        let (mut a,mut n,mut e)=(3,3,60);
        let before=s.u.cells.clone();
        assert!(!extend(&mut s.u,14,4,&mut a,&mut n,&mut e));
        assert_eq!(s.u.cells,before);
        assert_eq!((a,n,e),(3,3,60));
    }

    #[test]
    fn frozen_dry_and_deep_seeds_wait() {
        for kind in [Seed,TreeSeed] {
            for material in [Soil,Organic,Water] {
                let mut s=bed(kind,material,4);
                assert_ne!(s.u.spot_report(0,5)[8],0);
                grow(&mut s);
                assert_eq!(s.u.cells[5].species,kind);
            }
            let mut s=bed(kind,Soil,1);
            s.u.temperatures[4]=-4;
            grow(&mut s);
            assert_eq!(s.u.cells[5].species,kind);
            let mut s=bed(kind,Organic,1);
            s.u.cells[6].rb=0;
            grow(&mut s);
            assert_eq!(s.u.cells[5].species,kind);
        }
    }
}
