#[cfg(test)]
#[test]
fn r350_paid_low_plant_exact_two_mode_real_engine(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    let make=|seed:u32,kind:u8|{
        let mut u=Universe::new(9,9);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();u.restore_simulation_ticks(7);
        let i=u.get_index(4,4);let j=u.get_index(3,4);
        u.cells.fill(cell(Species::Wall,0,0,0));u.birth.fill(0);u.temperatures.fill(20);
        let e=match kind{0=>60,1=>70,2=>64,3=>79,4=>70,5=>48,6=>68,7=>79,8=>65,9=>65,10=>65,11=>100,_=>65};
        let food=match kind{0|4|5|6|9|10|11|12|13|14=>45,1=>32,2=>30,3=>23,7=>22,_=>46};
        let aw=if matches!(kind,1|6){0}else{1};let bw=if kind==6{0}else{2};let an=u8::from(kind!=4);
        u.cells[i]=cell(if kind==13{Species::Predator}else{Species::Mite},e,pack(aw,an),0);u.birth[i]=1;
        u.cells[j]=cell(if kind==9{Species::Seed}else if kind==13{Species::Mite}else if kind==14{Species::TreeLeaf}else{Species::Plant},food,pack(bw,1),0);u.birth[j]=1;
        u.test_partial_leaf_grazing=kind!=10;u.test_generous_ecology=kind!=12;
        (u,i,j)
    };
    for seed in 1..=48u32{for kind in [0u8,1,2,3,4,5,6,7,8,9,11,13,14]{
        let(mut u,i,j)=make(seed,kind);let before=snap(&u);u.tick();let after=snap(&u);
        assert_eq!(u.simulation_ticks,8);assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R350_SMALL_GRAZE_FULL_ENGINE {}",serde_json::json!({"seed":seed,"kind":kind,"mite":i,"donor":j,"before":before,"after":after}));
    }}
    for seed in 1..=48u32{for kind in 0..15u8{
        let(mut u,i,j)=make(seed,kind);let before=snap(&u);let a=u.cells[i];let b=u.cells[j];eat(&mut u,i,j);let after=snap(&u);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);assert_eq!(before["rng"],after["rng"]);
        if cfg!(feature="mite-paid-low-plant-graze")&&kind<4{
            let bite=24u8.min(100-a.ra).min(b.ra-22);
            assert!(bite>0&&u.cells[i].ra>=72&&u.cells[j].ra>=22);assert_eq!(u.cells[i].ra,a.ra+bite);assert_eq!(u.cells[j].ra,b.ra-bite);
            assert_eq!(u.cells[j].species,Species::Plant);assert_eq!(before["birth"],after["birth"]);assert_eq!(before["heat"],after["heat"]);
        }
        println!("R350_SMALL_GRAZE_DIRECT {}",serde_json::json!({"seed":seed,"kind":kind,"mite":i,"donor":j,"before":before,"after":after}));
    }}
}
