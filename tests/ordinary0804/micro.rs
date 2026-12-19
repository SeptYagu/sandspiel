
#[test]
fn n2_grass_buffer_finite_and_isolated() {
    use crate::{botany,Species::*};
    let mut u=Universe::new(3,3);u.test_n2_buffer=true;
    // Irregular opportunities, zeroes, identity and environmental band changes.
    assert_eq!(botany::n2_charge(&mut u,4,7,16,true,0),0);
    assert_eq!(botany::n2_charge(&mut u,4,7,16,true,1),1);
    for _ in 0..77{assert_eq!(botany::n2_charge(&mut u,4,7,15,true,0),0);}
    assert_eq!(botany::n2_charge(&mut u,4,7,15,true,1),0);
    assert_eq!(botany::n2_charge(&mut u,4,7,15,true,1),1);
    assert_eq!(botany::n2_charge(&mut u,4,8,14,true,1),1,"different birth cannot redeem");
    assert_eq!(botany::n2_charge(&mut u,4,8,13,false,0),0);
    assert_eq!(botany::n2_charge(&mut u,4,8,13,true,1),1,"interruption clears coupon");
    assert_eq!(botany::n2_charge(&mut u,4,8,12,true,4),4,"no discount on heavier costs");
    assert_eq!(botany::n2_charge(&mut u,4,8,2,true,1),1);
    assert_eq!(botany::n2_charge(&mut u,4,8,1,true,1),1,"terminal unit never waived");
    fn sandbox(kind:Species,ra:u8,rb:u8,t:i16,start:u32,on:bool)->Universe{
        let mut u=Universe::new(3,3);u.reset();u.cells.fill(crate::EMPTY_CELL);
        u.seed_initial_simulation(7);u.restore_simulation_ticks(start);
        u.birth[4]=1;u.temperatures[4]=t;u.cells[4]=Cell{species:kind,ra,rb,clock:0};u.test_n2_buffer=on;u
    }
    fn step(u:&mut Universe,light:u8){u.simulation_ticks+=8;u.generation=u.generation.wrapping_add(2);botany::step_cell(u,1,1,light);}
    let phase=crate::lifecycle::TICKS_PER_PHASE;
    for light in [0,100] {
        let mut a=sandbox(Plant,12,0,20,6*phase,false);let mut b=sandbox(Plant,12,0,20,6*phase,true);
        let base=a.simulation_ticks;let initial=b.ecology_stats();
        for _ in 0..=1000 {if a.cells[4].species==Plant {step(&mut a,light);}if b.cells[4].species==Plant{step(&mut b,light);}
            if a.cells[4].species!=Plant&&b.cells[4].species!=Plant{break;}}
        assert_eq!((a.cells[4].species,b.cells[4].species),(Organic,Organic));
        assert!(a.simulation_ticks<b.simulation_ticks && b.simulation_ticks-base<=23*40*8);
        assert!(b.n2_cost_audit[2]>0 && b.n2_cost_audit[4]>0);
        // At two different death times the generation byte must not match: compare the two words of actual RNG state.
        assert_eq!(a.simulation_random_state()[..2],b.simulation_random_state()[..2]);
        assert_eq!(initial[25..27],b.ecology_stats()[25..27]);
    }
    // Fixed nonqualifying native pathways: pre-/post-maturity, wet, heated, chilled, fire, seed, fungus.
    for (kind,ra,w,t,clock,fire) in [
        (Plant,20,0,18,phase,false),(Plant,20,0,18,235*phase,false),(Plant,20,0,18,290*phase,false),
        (Plant,20,2,18,6*phase,false),(Plant,20,0,51,6*phase,false),(Plant,20,0,2,6*phase,false),
        (Plant,20,0,-20,6*phase,false),(Plant,20,0,18,6*phase,true),
        (Seed,25,0,18,6*phase,false),(Fungus,25,0,18,6*phase,false)]{
        let mut a=sandbox(kind,ra,botany::pack(w,0),t,clock,false);let mut b=sandbox(kind,ra,botany::pack(w,0),t,clock,true);
        if fire {a.cells[3].species=Fire;b.cells[3].species=Fire;}
        for j in 0..40 {let light=if j%3==0{0}else{100};step(&mut a,light);step(&mut b,light);
            assert_eq!(a.cells,b.cells);assert_eq!(a.birth,b.birth);assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            if a.cells[4].species!=kind{break;}}
        assert_eq!(b.n2_cost_audit[2],0);
    }
}
