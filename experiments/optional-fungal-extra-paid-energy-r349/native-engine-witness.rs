
#[cfg(test)]
#[test]
fn r349_actual_fungal_extra_native_witness(){
    use super::Species::*;
    use crate::{Universe,Cell};
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    let make=|seed:u32,mode:u8| {
        let n=9usize;let i=4*n+4;let j=3*n+4;let mut u=Universe::new(n as i32,n as i32);
        u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
        let age=if mode==6{1}else if mode==7{20}else{3};let tick=age*1200+7;u.restore_simulation_ticks(tick);
        u.cells.fill(Cell{species:Wall,ra:0,rb:0,clock:0});
        let e=match mode{1=>63,2=>62,5=>54,_=>95};let w=if mode==3{1}else{2};
        u.cells[i]=Cell{species:Fungus,ra:e,rb:w,clock:0};
        u.cells[j]=Cell{species:Organic,ra:crate::botany::pack(if matches!(mode,3|4){0}else{1},if mode==8{0}else{2}),rb:0,clock:0};
        u.birth.fill(0);u.birth[i]=1;u.temperatures.fill(18);if mode==9{u.temperatures[j]=-40;}
        (u,i,j,tick)
    };
    for seed in 1..=96u32{for mode in 0..10u8{
        let(mut u,i,j,tick)=make(seed,mode);let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R349_FUNGAL_EXTRA_FULL {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"target":j,"before":before,"after":after}));
        let(mut u,i,j,tick)=make(seed,mode);u.restore_simulation_ticks(tick+1);
        assert_eq!(((u.simulation_ticks/8)as usize+i)%2,1);
        let before=snap(&u);step_cell(&mut u,4,4,LIGHT_MIN);let after=snap(&u);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R349_FUNGAL_EXTRA_DIRECT {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"target":j,"before":before,"after":after}));
    }}
}
