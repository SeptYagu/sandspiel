
// CI-only appended after exact shipping WASM build: real identical full-tick fixture.
#[cfg(test)]
#[test]
fn actual_paid_fungal_full_engine_native_witness(){
    use super::Species::*;
    use crate::{Universe,Cell};
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),
        "birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    for seed in 1..=96u32{
        for mode in 0..8u8{
            let n=9usize;let i=4*n+4;let j=3*n+4;let mut u=Universe::new(n as i32,n as i32);
            u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
            let age=if mode==1{1}else if mode==2{20}else{3};let tick=age*1200+7;u.restore_simulation_ticks(tick);
            u.cells.fill(Cell{species:Wall,ra:0,rb:0,clock:0});
            u.cells[i]=Cell{species:Fungus,ra:if mode==3{50}else{95},rb:2,clock:0};
            u.cells[j]=Cell{species:if mode==7{Soil}else{Organic},ra:if mode==7{3}else{crate::botany::pack(if mode==6{0}else{1},if mode==4{0}else if mode==6{1}else{2})},rb:0,clock:0};
            u.birth.fill(0);u.birth[i]=1;u.temperatures.fill(18);if mode==5{u.temperatures[j]=-40;}
            let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
            assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
            println!("FUNGAL_PAID_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"target":j,"before":before,"after":after}));
        }
    }
}
