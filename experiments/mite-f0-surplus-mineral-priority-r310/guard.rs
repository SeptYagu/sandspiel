
#[cfg(test)]
#[test]
fn actual_surplus_appetite_preserves_remaining_producer_and_separates_seed_choice(){
    let mut changed=[[0u32;8];2];
    for seed in 1u32..=48 {
        for mode in 0..8 {
            let world=|policy:u8|{
                let mut u=Universe::new(9,9);
                u.habitat.f0_mineral=true;u.habitat.f0_mineral_policy=policy;u.generation=2;u.simulation_ticks=8;
                u.seed_initial_simulation(seed);u.temperatures.fill(20);u.cells.fill(cell(Species::Wall,0,0,0));
                let i=u.get_index(4,4);let j=u.get_index(3,4);let k=u.get_index(5,4);let h=u.get_index(4,3);
                u.cells[i]=cell(Species::Mite,65,pack(1,u8::from(mode==7)),0);lifecycle::born(&mut u,i);
                u.cells[j]=cell(Species::Plant,70,pack(1,0),0);lifecycle::born(&mut u,j);
                let b=match mode {
                    1=>cell(Species::Plant,70,pack(1,1),0),
                    2=>cell(Species::Plant,69,pack(1,2),0),
                    3=>cell(Species::Plant,70,pack(0,2),0),
                    4|5=>cell(Species::Seed,25,pack(1,0),0),
                    6=>cell(Species::Fungus,70,pack(1,1),0),
                    _=>cell(Species::Plant,70,pack(1,2),0)};
                u.cells[k]=b;lifecycle::born(&mut u,k);if mode==5{u.cells[h]=b;lifecycle::born(&mut u,h);}
                u
            };
            let mut old=world(0);old.habitat.f0_mineral=false;
            let i=old.get_index(4,4);let j=old.get_index(3,4);let k=old.get_index(5,4);
            let budget=old.ecology_stats()[25..=26].to_vec();update(&mut old,4,4);
            for policy in 1u8..=2 {
                let mut new=world(policy);update(&mut new,4,4);
                assert_eq!(&old.ecology_stats()[25..=26],&budget[..]);assert_eq!(&new.ecology_stats()[25..=26],&budget[..]);assert_eq!(old.simulation_random_state(),new.simulation_random_state());
                if old.cells!=new.cells {
                    assert!(mode==0||mode==6||(mode==5&&policy==2));
                    changed[usize::from(policy-1)][mode]+=1;
                    assert_eq!(nutrient(old.cells[i].rb),0);assert!(nutrient(new.cells[i].rb)>0);
                    assert!(new.cells[i].ra>=old.cells[i].ra&&water(new.cells[i].rb)>=water(old.cells[i].rb));
                    assert_eq!(new.cells[j].ra,70);
                    if mode==0{assert_eq!(new.cells[k].species,Species::Plant);assert!(new.cells[k].ra>=46&&nutrient(new.cells[k].rb)>=1);}
                }
            }
        }
    }
    assert!(changed[0][0]>0&&changed[0][6]>0&&changed[1][0]>0&&changed[1][5]>0&&changed[1][6]>0);
    assert_eq!(changed[0][1..6],[0,0,0,0,0]);assert_eq!(changed[1][1..5],[0,0,0,0]);assert_eq!(changed[0][7],0);assert_eq!(changed[1][7],0);
    println!("ACTUAL_SURPLUS_APPETITE_FIXTURE pairs=768 changed={:?}",changed);
}
