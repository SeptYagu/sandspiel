// Official CI-only full-tick witness after exact source default/opt-in WASM build.
#[cfg(test)]
#[test]
fn actual_early_detrital_full_engine_native_witness(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),
        "birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    for seed in 1..=48u32{for mode in 0..10u8{
        let n=9usize;let i=4*n+4;let j=3*n+4;let k=5*n+4;
        let mut u=Universe::new(n as i32,n as i32);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
        let tick=match mode{0=>9600,5=>1200,_=>9608}-1;u.restore_simulation_ticks(tick);
        u.cells.fill(cell(Species::Wall,0,0,0));
        u.cells[i]=cell(Species::Mite,if mode==8{70}else{90},pack(if mode==6{0}else{2},u8::from(mode==3)),0);
        u.cells[j]=if mode==7{cell(Species::Soil,4,3,0)}else{cell(Species::Organic,pack(1,if mode==2{1}else{2}),27,0)};
        if mode!=4{u.cells[k]=EMPTY_CELL;u.cells[i-1]=EMPTY_CELL;}
        u.birth.fill(0);u.birth[i]=1;u.temperatures.fill(20);if mode==9{u.temperatures[i]=1;}
        let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("MITE_DETRITAL_FULL_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"target":j,"before":before,"after":after}));
    }}
}
