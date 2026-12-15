use super::*;

// Identical fungal founders and full material inventory in both arms.
// In the uncoupled arm, exchange a column containing a wood cell with its
// grass-and-soil counterpart two columns away, preserving founder coordinates.
fn detritus_basin(seed:u32,start:u32,coupled:bool) -> Scenario {
    let mut s=seasonal_basin(seed,true,start);
    s.u.life_trial=None;
    for x in [4,12,20,28] {
        s.set_with(x,17,Fungus,55,botany::pack(3,2));
        if !coupled {
            for y in [18,19] {
                let a=s.idx(x,y);let b=s.idx(x+2,y);
                s.u.cells.swap(a,b);
                s.u.temperatures.swap(a,b);
            }
        }
    }
    Trial::start(&mut s.u,true);
    s
}


fn window(s:&Scenario)->[u32;6] {
    let u=&s.u;
    let fungus:Vec<_>=u.cells.iter().enumerate().filter(|(_,c)|c.species==Fungus)
        .map(|(i,_)| ((i/s.h) as i32,(i%s.h) as i32)).collect();
    let mut n=[fungus.len() as u32,0,0,0,0,0];
    for (i,c) in u.cells.iter().enumerate() {
        if c.species!=Mite { continue; }
        n[1]+=1;
        if c.ra>79 { continue; }
        n[2]+=1;
        let (x,y)=((i/s.h) as i32,(i%s.h) as i32);
        if fungus.iter().any(|&(a,b)|(a-x).abs().max((b-y).abs())<=4){n[3]+=1;}
        if !fungus.iter().any(|&(a,b)|(a-x).abs().max((b-y).abs())==1){continue;}
        n[4]+=1;
        let also_food=(-1..=1).any(|dy|(-1..=1).any(|dx| {
            if dx==0&&dy==0 {return false}
            let (a,b)=(x+dx,y+dy);
            if a<0||b<0||a>=s.w as i32||b>=s.h as i32{return false}
            let tissue=u.cells[s.idx(a as usize,b as usize)].species;
            matches!(tissue,Species::Plant|Species::Seed|Species::TreeSeed|Species::TreeLeaf)
        }));
        if also_food{n[5]+=1;}
    }
    n
}


fn litter_bed(seed:u32,start:u32,beside:bool) -> Scenario {
    let mut s=detritus_basin(seed,start,true);
    for center in [4,12,20,28] {
        let xs=if beside {[center-1,center,center+1]}else{[center+2,center+3,center+4]};
        for x in xs {
            let i=s.idx(x,19);
            let stock=s.u.cells[i];
            assert_eq!(stock.species,Species::Soil);
            // Reassign the existing local mineral and water units at setup.
            // Do not add resources or replace matter during the actual run.
            s.set_with(x,19,Species::Organic,botany::pack(stock.rb,stock.ra),0);
        }
    }
    s
}


fn row(s: &Scenario,y:usize) -> Vec<(u8,u8,u8,i16)> {
    let mut v:Vec<_>=(0..s.w).map(|x| {
        let i=s.idx(x,y);
        let c=s.u.cells[i];
        (c.species as u8,c.ra,c.rb,s.u.temperatures[i])
    }).collect();
    v.sort_unstable();
    v
}

#[test]
fn detritus_fixture_matches_inventory_and_observer_is_readonly() {
    let mut control=detritus_basin(4,10*DAY_TICKS,true);
    let detached=detritus_basin(4,10*DAY_TICKS,false);
    for y in 0..control.h {assert_eq!(row(&control,y),row(&detached,y));}
    for x in [4,12,20,28] {
        assert_eq!(control.u.cells[control.idx(x,17)].species,Fungus);
        assert_eq!(detached.u.cells[detached.idx(x,17)].species,Fungus);
        assert_eq!(control.u.cells[control.idx(x,18)].species,Species::Wood);
        assert_eq!(detached.u.cells[detached.idx(x+2,18)].species,Species::Wood);
        for xx in (x-1)..=(x+1) {
            assert_ne!(detached.u.cells[detached.idx(xx,18)].species,Species::Wood);
        }
    }
    let mut observed=detritus_basin(4,10*DAY_TICKS,true);
    observed.u.habitat.detritus_observe=true;
    let inventory=control.u.ecology_stats()[25..=26].to_vec();
    for _ in 0..(DAY_TICKS/120) {
        let _=window(&observed);
        control.run(120);observed.run(120);
        assert_eq!(control.u.cells,observed.u.cells);
        assert_eq!(control.u.temperatures,observed.u.temperatures);
        assert_eq!(control.u.birth,observed.u.birth);
        assert_eq!(control.u.simulation_random_state(),observed.u.simulation_random_state());
        assert_eq!(control.u.life_trial,observed.u.life_trial);
        assert_eq!(observed.u.ecology_stats()[25..=26],inventory);
    }
}

#[test]
fn paired_litter_beds_only_reposition_equal_substrate_inventory() {
    let mut a=litter_bed(16,0,false);
    let mut b=litter_bed(16,0,true);
    for y in 0..a.h {assert_eq!(row(&a,y),row(&b,y));}
    assert_eq!(a.count(Species::Organic),12);
    assert_eq!(b.count(Species::Organic),12);
    assert_eq!(a.u.ecology_stats()[25..=26],b.u.ecology_stats()[25..=26]);
    let mut before=detritus_basin(16,0,true);
    assert_eq!(a.u.ecology_stats()[25..=26],before.u.ecology_stats()[25..=26]);
}

#[test]
#[ignore]
fn paired_litter_beds_screen() {
    for (season,seeds) in checkpoint::SEEDS.iter().enumerate() {
        let start=season as u32*10*DAY_TICKS;
        for &seed in seeds {
            let control=litter_bed(seed,start,false);
            let connected=litter_bed(seed,start,true);
            for y in 0..control.h {assert_eq!(row(&control,y),row(&connected,y));}
            let ledger=control.u.ecology_stats()[25..=26].to_vec();
            for (arm,mut s) in [("separated",control),("connected",connected)] {
                s.u.habitat.detritus_observe=true;
                assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                let mut population=Vec::new();
                let mut demography=Vec::new();
                let mut diet=Vec::new();
                let mut windows=Vec::new();
                for _ in 0..20 {
                    for _ in 0..8 { windows.push(window(&s)); s.run(DAY_TICKS/8); }
                    let t=s.u.life_trial.as_ref().unwrap();
                    t.audit(&s.u);
                    assert_eq!(s.u.ecology_stats()[25..=26],ledger);
                    population.push([s.count(Plant),s.count(Mite),s.count(Predator),s.count(Fungus),s.count(Species::Wood)]);
                    diet.push((s.u.habitat.detritus_bites,s.u.habitat.detritus_logs));
                    // [recorded natural offspring, arrivals, consumed, living nonfounders]
                    demography.push([Mite,Predator].map(|species| {
                        let mut counts=[0u32;4];
                        for a in t.records.iter().filter(|a| a.species==species) {
                            counts[0]+=u32::from(a.parent.is_some());
                            counts[1]+=u32::from(a.arrival);
                            counts[2]+=u32::from(matches!(a.finish,Some((_,Outcome::Eaten))));
                            counts[3]+=u32::from((a.arrival||a.parent.is_some())&&a.finish.is_none());
                        }
                        counts
                    }));
                }
                let t=s.u.life_trial.as_ref().unwrap();
                let obs=|species| {
                    let g:Vec<_>=t.records.iter()
                        .filter(|a| !a.arrival && a.parent.is_none() && a.species==species)
                        .map(|a| serde_json::json!({
                            "ticks":a.finish.map_or(s.u.simulation_ticks,|v|v.0)-a.birth,
                            "alive":a.finish.is_none(),
                            "cause":a.finish.map(|v|format!("{:?}",v.1)),
                        })).collect();
                    assert_eq!(g.len(),if species==Predator {1} else {4});
                    g
                };
                println!("DETRITUS_SCREEN {}",serde_json::json!({
                    "season":season,"seed":seed,"arm":arm,"ledger":ledger,
                    "mites":obs(Mite),"predator":obs(Predator),"fungi":obs(Fungus),"population":population,"demography":demography,"diet":diet,"windows":windows
                }));
            }
        }
    }
}
