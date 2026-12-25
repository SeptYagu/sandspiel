
// Test-only independent appetite selection: no new food, draws, or payments.
#[cfg(test)]
fn f0_partial(u:&Universe,b:Cell)->bool {
    u.test_partial_leaf_grazing&&matches!(b.species,Species::Plant|Species::TreeLeaf)&&b.ra>=46
}
#[cfg(test)]
fn f0_gain(u:&Universe,a:Cell,b:Cell)->[u8;3] {
    let partial=f0_partial(u,b);
    [(if partial{24u8}else{30u8}).min(100u8.saturating_sub(a.ra)),
     water(b.rb).min(if partial{1}else{MAX_WATER}).min(MAX_WATER-water(a.rb)),
     (if partial{nutrient(b.rb).min(1)}else{nutrient(b.rb)+1}).min(MAX_RESERVE-nutrient(a.rb))]
}
#[cfg(test)]
fn f0_mineral_select(u:&mut Universe,i:usize,x:i32,y:i32,offset:usize)->Option<usize> {
    let a=u.cells[i];
    if !u.habitat.f0_mineral||a.species!=Species::Mite||nutrient(a.rb)>0{return None;}
    let actual=|k|super::shared_bed::actual_f0_food_cell(u,k);
    let chosen=||ADJ.iter().cycle().skip(offset).take(8).filter_map(|&(dx,dy)|index(u,x+dx,y+dy))
        .filter(|&j|food(Species::Mite,u.cells[j].species));
    let old_index=chosen().next()?;
    let old=actual(old_index);let prior=f0_gain(u,a,old);
    if prior[2]>0{return None;}
    let seeds=chosen().filter(|&k|actual(k).species==Species::Seed).count();
    let mut best:Option<(u8,usize,Cell,[u8;3])>=None;
    for j in chosen() {
        let b=actual(j);let gain=f0_gain(u,a,b);
        if gain[2]==0||gain[0]<prior[0]||gain[1]<prior[1]{continue;}
        // Prefer a still-living plant bite carrying real reserve first,
        // then existing fungus, then only clustered real ordinary seeds.
        // Never kill weak plants or a rare solitary seed for this preference.
        let rank=if f0_partial(u,b){0}else if b.species==Species::Fungus{1}
            else if b.species==Species::Seed&&seeds>=2{2}else{continue;};
        if best.as_ref().map_or(true,|z|rank<z.0){best=Some((rank,j,b,gain));}
    }
    let (rank,j,b,gain)=best?;
    mite_window_observation::mineral_selected(u,i,j,old_index,old,b,prior,gain,rank,seeds);
    Some(j)
}
#[cfg(test)]
#[test]
fn actual_mineral_priority_preserves_real_energy_water_and_producer() {
    let mut counts=[0u32;6];
    for seed in 1u32..=48 {
        for mode in 0..6 {
            let world=|opt:bool|{
                let mut u=Universe::new(9,9);
                u.habitat.f0_mineral=opt;u.generation=2;u.simulation_ticks=8;
                u.seed_initial_simulation(seed);u.temperatures.fill(20);
                u.cells.fill(cell(Species::Wall,0,0,0));
                let i=u.get_index(4,4);let j=u.get_index(3,4);let k=u.get_index(5,4);
                let h=u.get_index(4,3);
                u.cells[i]=cell(Species::Mite,65,pack(1,u8::from(mode==2)),0);lifecycle::born(&mut u,i);
                u.cells[j]=cell(Species::Plant,70,pack(1,0),0);lifecycle::born(&mut u,j);
                let b=match mode {3=>cell(Species::Plant,70,pack(0,1),0),
                    4|5=>cell(Species::Seed,25,pack(1,0),0),
                    _=>cell(Species::Plant,70,pack(1,u8::from(mode!=1)),0)};
                u.cells[k]=b;lifecycle::born(&mut u,k);
                if mode==5{u.cells[h]=b;lifecycle::born(&mut u,h);}
                u
            };
            let mut a=world(false);let mut b=world(true);
            let i=a.get_index(4,4);let j=a.get_index(3,4);let k=a.get_index(5,4);
            let budget=a.ecology_stats()[25..=26].to_vec();
            update(&mut a,4,4);update(&mut b,4,4);
            assert_eq!(&a.ecology_stats()[25..=26],&budget[..]);assert_eq!(&b.ecology_stats()[25..=26],&budget[..]);
            assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            assert_eq!(a.cells[i].species,Species::Mite);assert_eq!(b.cells[i].species,Species::Mite);
            if a.cells!=b.cells {
                assert!(mode==0||mode==5);counts[mode]+=1;
                assert_eq!(nutrient(a.cells[i].rb),0);assert!(nutrient(b.cells[i].rb)>0);
                assert!(b.cells[i].ra>=a.cells[i].ra&&water(b.cells[i].rb)>=water(a.cells[i].rb));
                assert_eq!(b.cells[j].species,Species::Plant);assert_eq!(b.cells[j].ra,70);
                if mode==0{assert_eq!(b.cells[k].species,Species::Plant);assert_eq!(b.cells[k].ra,46);}
            }else if mode==0||mode==5 {assert!(nutrient(a.cells[i].rb)>0);}
        }
    }
    assert!(counts[0]>0&&counts[5]>0);assert_eq!(counts[1..5],[0,0,0,0]);
    println!("ACTUAL_MINERAL_PRIORITY_FIXTURE cases=288 changed={:?}",counts);
}
