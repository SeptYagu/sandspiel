// CI-only exact native witnesses; no production test or feature setting added.
#[cfg(test)]
#[test]
fn r340_actual_young_root_direct_and_full_tick(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    let make=|seed:u32,mode:u8|{
        let n=9usize;let i=4*n+2;let j=i+1;let k=i+2;
        let mut u=Universe::new(n as i32,n as i32);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
        let age=match mode{0|6=>4,1=>0,4=>2,5=>3,_=>1};
        let tick=age*lifecycle::TICKS_PER_PHASE+7;u.restore_simulation_ticks(tick);
        let energy=match mode{0|3=>77,2|5|6=>76,4=>60,_=>70};
        u.cells.fill(new_cell(Species::Wall,0,0,0));
        u.cells[i]=new_cell(Species::Plant,energy,pack(6,u8::from(mode==11)),0);
        u.cells[j]=new_cell(Species::Soil,u8::from(mode==7),if mode==9{0}else{2},0);
        u.cells[k]=new_cell(Species::Soil,if mode==8{1}else{5},if mode==10{0}else{2},0);
        u.birth.fill(0);u.birth[i]=1;u.temperatures.fill(23);(u,i,j,k,tick)
    };
    for seed in 1..=48u32{for mode in 0..12u8{
        let(mut u,i,j,k,tick)=make(seed,mode);let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R340_ROOT_FULL_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"root":i,"middle":j,"donor":k,"before":before,"after":after}));
    }}
    for mode in 0..12u8{
        let(mut u,i,j,k,tick)=make(329,mode);u.restore_simulation_ticks(tick+1);
        let before=snap(&u);let old=u.cells[k].ra;transport(&mut u);let after=snap(&u);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        assert_eq!(before["rng"],after["rng"]);assert_eq!(before["birth"],after["birth"]);assert_eq!(before["heat"],after["heat"]);
        let expected=u8::from((matches!(mode,0|6)&&cfg!(feature="established-root-secondary-mineral"))||(matches!(mode,2|4|5)&&cfg!(feature="established-root-secondary-mineral-young-reserve")));
        assert_eq!(u.cells[k].ra,old-expected);
        if mode!=7&&mode!=11{assert_eq!(nutrient(u.cells[i].rb),expected);}
        if mode==7{assert_eq!(u.cells[j].ra,0);assert_eq!(nutrient(u.cells[i].rb),1);}
        if mode==11{assert_eq!(nutrient(u.cells[i].rb),1);}
        println!("R340_ROOT_DIRECT {}",serde_json::json!({"mode":mode,"root":i,"middle":j,"donor":k,"before":before,"after":after}));
    }
}
