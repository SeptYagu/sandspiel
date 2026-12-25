
// CI-only append after exact shipping WASM built: actual same raw fixture through full native tick.
#[cfg(test)]
#[test]
fn actual_seed_side_full_engine_native_witness(){
    use super::Species::*;
    use crate::{Universe,Cell};
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    for seed in [13u32,16,21,33,71,97,110,239].iter().copied(){
        for mode in 0..=10u8{
            let n=9usize;let i=4*n+3;let mut u=Universe::new(n as i32,n as i32);
            u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();let parity=u32::from(mode==10);u.restore_simulation_ticks(parity);
            u.cells.fill(Cell{species:Wall,ra:0,rb:0,clock:0});
            let set=|u:&mut Universe,x:usize,y:usize,k,e,r|u.cells[x*n+y]=Cell{species:k,ra:e,rb:r,clock:0};
            set(&mut u,4,3,if mode==6{TreeSeed}else{Seed},30,17);set(&mut u,4,4,if mode==5{Stone}else if mode==9{Empty}else{Seed},if mode==9{0}else{30},if mode==9{0}else{18});
            if matches!(mode,0|2|5|6|10){set(&mut u,3,3,Empty,0,0);set(&mut u,3,4,Empty,0,0);}
            if matches!(mode,1|2|10){set(&mut u,5,3,Empty,0,0);set(&mut u,5,4,Empty,0,0);}
            if mode==3{set(&mut u,3,4,Empty,0,0);set(&mut u,5,4,Empty,0,0);}
            if mode==4{set(&mut u,3,3,Empty,0,0);set(&mut u,3,4,Soil,3,2);}
            if mode==7{set(&mut u,3,3,Fungus,45,34);set(&mut u,3,4,Fungus,44,49);}
            if mode==8{set(&mut u,3,3,Empty,0,0);set(&mut u,3,4,Water,0,0);}
            u.birth.fill(0);u.birth[i]=1;if mode!=5&&mode!=9{u.birth[i+1]=2;}
            if mode==7{u.birth[i-n]=3;u.birth[i-n+1]=4;}
            u.temperatures.fill(20);if parity==0{u.temperatures[i]=17;u.temperatures[i-n+1]=24;u.temperatures[i+n+1]=28;}
            let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,parity+1);
            assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
            println!("SEED_SIDE_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"before":before,"after":after}));
        }
    }
}
