
#[cfg(test)]
fn f0_mild_hydrated_mite_payment(c:Cell,t:i16,resting:bool,phase:u32,stride:u32,cost:u8,enabled:bool)->u8{
    // Use the existing real payment clock; an alternating one-unit base
    // reduction is a lower metabolic debit, not an energy/food grant.
    if enabled && c.species==Species::Mite && !resting && water(c.rb)>0 &&
        (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t) &&
        phase%stride==0 && (phase/stride)%2==0 && cost>=2 {
        cost-1
    }else{cost}
}

#[cfg(test)]
#[test]
fn actual_mild_hydrated_mite_cost_reduction_is_a_real_single_payment(){
    fn world(random:u32,mode:u8,enabled:bool)->(Universe,usize){
        let mut u=Universe::new(9,9);u.habitat.f0_metabolic_discount=enabled;u.generation=2;
        u.seed_initial_simulation(random);u.temperatures.fill(if mode==2{-2}else if mode==3{45}else{20});
        u.cells.fill(cell(Species::Wall,0,0,0));
        let i=u.get_index(4,4);
        let s=if mode==6{Species::Predator}else{Species::Mite};
        let e=if mode==7{2}else{95};
        u.cells[i]=cell(s,e,pack(if mode==1{0}else{2},1),0);lifecycle::born(&mut u,i);
        let phase=if mode==4{MAINTENANCE_STRIDE*17}else if mode==5{MAINTENANCE_STRIDE*16+1}else{MAINTENANCE_STRIDE*16};
        u.simulation_ticks=phase*8;(u,i)
    }
    let mut paid=0;let mut deferred_exhaustion=0;
    for random in 1..=48 {
        for mode in 0..8{
            let(mut a,i)=world(random,mode,false);let(mut b,j)=world(random,mode,true);assert_eq!(i,j);
            let ledger=a.ecology_stats()[25..=26].to_vec();
            let pre=b.cells[j];
            update(&mut a,4,4);update(&mut b,4,4);
            assert_eq!(&a.ecology_stats()[25..=26],&ledger[..]);assert_eq!(&b.ecology_stats()[25..=26],&ledger[..]);
            if mode==0{
                assert_eq!((a.cells[i].ra,b.cells[i].ra),(93,94));assert_eq!(a.cells[i].rb,pre.rb);assert_eq!(b.cells[i].rb,pre.rb);
                assert_eq!(a.birth,b.birth);assert_eq!(a.simulation_random_state(),b.simulation_random_state());
                for k in 0..a.cells.len(){if k!=i{assert_eq!(a.cells[k],b.cells[k]);}}paid+=1;
            }else if mode==7{
                assert_eq!(a.cells[i].species,Species::Organic);assert_eq!(b.cells[i].species,Species::Mite);
                assert_eq!(b.cells[i].ra,1);assert_eq!(b.cells[i].rb,pre.rb);deferred_exhaustion+=1;
            }else{
                assert_eq!(a.cells,b.cells);assert_eq!(a.birth,b.birth);assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            }
        }
    }
    assert_eq!((paid,deferred_exhaustion),(48,48));
    println!("ACTUAL_MITE_METABOLIC_PAYMENT pairs=384 finite_one_unit={paid} genuine_exhaustion_deferred={deferred_exhaustion}");
}
