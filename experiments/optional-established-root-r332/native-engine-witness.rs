// CI-only actual native witnesses for the same exact product source.
#[cfg(test)]
#[test]
fn r332_actual_established_secondary_mineral_direct_and_full_tick(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    let make=|seed:u32,mode:u8|{
        let n=9usize;let i=4*n+2;let j=i+1;let k=i+2;
        let mut u=Universe::new(n as i32,n as i32);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
        let tick=match mode{1=>7,8=>4808,9=>240007,_=>4807};u.restore_simulation_ticks(tick);
        u.cells.fill(new_cell(Species::Wall,0,0,0));
        u.cells[i]=new_cell(Species::Plant,77,pack(6,u8::from(mode==6)),0);
        if mode!=7{u.cells[j]=new_cell(Species::Soil,u8::from(mode==5),if mode==3{0}else if mode==4{1}else{2},0);}
        u.cells[k]=new_cell(Species::Soil,if mode==2{1}else{5},if mode==3{1}else if mode==4{0}else{2},0);
        u.birth.fill(0);u.birth[i]=1;u.temperatures.fill(23);(u,i,j,k,tick)
    };
    for seed in 1..=48u32{for mode in 0..10u8{
        let(mut u,i,j,k,tick)=make(seed,mode);
        let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R332_ROOT_FULL_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"root":i,"middle":j,"donor":k,"before":before,"after":after}));
    }}
    for mode in 0..10u8{
        if mode==8{continue;}
        let(mut u,i,j,k,tick)=make(329,mode);
        u.restore_simulation_ticks(tick+1);let before=snap(&u);transport(&mut u);let after=snap(&u);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        assert_eq!(before["rng"],after["rng"]);
        if matches!(mode,0|9){
            let expected=u8::from(cfg!(feature="established-root-secondary-mineral"));
            assert_eq!(nutrient(u.cells[i].rb),expected);assert_eq!(u.cells[k].ra,5-expected);
            assert_eq!(u.birth[i],1);assert_eq!(u.cells[j].ra,0);
        }
        println!("R332_ROOT_DIRECT {}",serde_json::json!({"mode":mode,"root":i,"middle":j,"donor":k,"before":before,"after":after}));
    }
}
