#[cfg(test)]
#[test]
fn r343_paid_detrital_exact_three_mode_real_engine(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"stats":u.ecology_stats()});
    let make=|seed:u32,kind:u8|{
        let mut u=Universe::new(9,9);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();u.restore_simulation_ticks(7);
        let i=u.get_index(4,4);let j=u.get_index(3,4);let k=u.get_index(5,4);
        u.cells.fill(cell(Species::Wall,0,0,0));u.birth.fill(0);u.temperatures.fill(20);
        u.cells[i]=cell(if kind==12{Species::Predator}else{Species::Mite},if kind==8{72}else{65},pack(if matches!(kind,9|10){0}else{2},if kind==3{1}else{0}),0);u.birth[i]=1;
        u.cells[j]=cell(Species::Organic,pack(if kind==10{0}else{1},if kind==2{1}else{3}),if kind==4{92}else if kind==5{93}else{20},0);
        if kind==6{u.temperatures[j]=0;}
        if kind==7{u.cells[k]=cell(Species::Plant,75,pack(1,1),0);u.birth[k]=1;}
        if kind==9{u.cells[k]=cell(Species::Water,0,0,0);}
        if kind==13{u.test_generous_ecology=false;}
        if kind==11{u.cells[j]=cell(Species::Wall,0,0,0);}
        (u,i,j)
    };
    for seed in 1..=48u32{for kind in 0..13u8{
        let(mut u,i,j)=make(seed,kind);let before=snap(&u);u.tick();let after=snap(&u);
        assert_eq!(u.simulation_ticks,8);assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R343_DETRITAL_FULL_ENGINE {}",serde_json::json!({"seed":seed,"kind":kind,"mite":i,"donor":j,"before":before,"after":after}));
    }}
    for seed in 1..=48u32{for kind in 0..14u8{
      let(mut u,i,j)=make(seed,kind);let before=u.cells.clone();let before_state=snap(&u);
      #[cfg(feature="mite-paid-detrital-energy")]
      let paid=paid_detrital_energy(&mut u,i,4,4,(seed%8)as usize);
      #[cfg(not(feature="mite-paid-detrital-energy"))]
      let paid=false;
      let expected=cfg!(feature="mite-paid-detrital-energy")&&matches!(kind,0|1|2|3|4|10);assert_eq!(paid,expected,"kind {}",kind);
      let n=u8::from(paid&&cfg!(feature="mite-paid-detrital-spare-mineral")&&matches!(kind,0|1|4|10));
      let after=snap(&u);assert_eq!(before_state["stats"][25],after["stats"][25]);assert_eq!(before_state["stats"][26],after["stats"][26]);assert_eq!(before_state["birth"],after["birth"]);assert_eq!(before_state["heat"],after["heat"]);assert_eq!(before_state["rng"],after["rng"]);
      if paid{assert_eq!(u.cells[i].ra,before[i].ra+8);assert_eq!(u.cells[j].rb,before[j].rb+4);assert_eq!(u.cells[i].rb,pack(water(before[i].rb),nutrient(before[i].rb)+n));assert_eq!(u.cells[j].ra,pack(water(before[j].ra),nutrient(before[j].ra)-n));assert_eq!(u.cells[i].species,before[i].species);assert_eq!(u.cells[j].species,before[j].species);assert_eq!(u.cells[i].clock,before[i].clock);assert_eq!(u.cells[j].clock,before[j].clock);for k in 0..u.cells.len(){if k!=i&&k!=j{assert_eq!(u.cells[k],before[k]);}}}else{assert_eq!(u.cells,before);}
      println!("R343_DETRITAL_DIRECT {}",serde_json::json!({"seed":seed,"kind":kind,"paid":paid,"mineral":n}));
    }}
}
