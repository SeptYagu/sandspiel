
#[cfg(test)]
#[test]
fn r355_optional_full_engine_real_wet_mineral(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    // Keep this complete real-tick witness independent of the direct root
    // intake control in the product test. No painted living tissue.
    for seed in 1..=32u32{for kind in 0..15u8{
        let mut u=Universe::new(3,7);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();u.restore_simulation_ticks(if kind==11{7}else{15});
        u.cells.fill(Cell{species:Species::Wall,ra:0,rb:0,clock:0});u.birth.fill(0);u.temperatures.fill(20);
        let a=u.get_index(1,3);let b=u.get_index(1,4);let c=|s,ra,rb|Cell{species:s,ra,rb,clock:0};
        u.cells[a]=c(Species::Soil,match kind{5=>4,6=>5,10=>1,12=>253,13=>254,14=>255,_=>0},match kind{1=>0,2=>1,9=>6,_=>2});
        u.cells[b]=c(if kind==7{Species::Stone}else{Species::Soil},match kind{6=>0,10=>3,12|13|14=>255,_=>5},match kind{1=>1,2=>0,9=>6,_=>2});
        if kind==3{u.temperatures[b]=0;}if kind==4{u.temperatures[a]=0;}if kind==8{u.cells[b+1]=c(Species::Soil,8,2);}
        let before=snap(&u);u.tick();let after=snap(&u);
        assert_eq!(u.simulation_ticks,if kind==11{8}else{16});assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R355_OPTIONAL_FULL_ENGINE {}",serde_json::json!({"seed":seed,"kind":kind,"upper":a,"lower":b,"before":before,"after":after}));
    }}
}
