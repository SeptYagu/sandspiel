
// Real mineral complement from already-dead litter, not invented nutrition.
// It has no free food energy or water, and leaves at least one mineral.
#[cfg(test)]
fn f0_litter_mineral(u:&mut Universe,i:usize,x:i32,y:i32,offset:usize,mature:bool,t:i16) {
    if !u.habitat.f0_litter{return;}
    let a=u.cells[i];
    if a.species!=Species::Mite||!mature||!(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t)||
       a.ra<72||water(a.rb)==0||nutrient(a.rb)>0||!brood_window(Species::Mite,u.birth[i],u.simulation_ticks){return;}
    if !ADJ.iter().any(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy)&&species(u,x+dx,y+dy)==Species::Empty){return;}
    let Some(j)=ADJ.iter().cycle().skip(offset).take(8).filter_map(|&(dx,dy)|index(u,x+dx,y+dy))
        .find(|&j|u.cells[j].species==Species::Organic&&nutrient(u.cells[j].ra)>=2)else{return;};
    let b=u.cells[j];let before=u.simulation_random_state();let new_n=nutrient(b.ra)-1;
    u.cells[j].ra=pack(water(b.ra),new_n);
    u.cells[i].rb=pack(water(a.rb),1);
    let after=u.simulation_random_state();assert_eq!(before,after);
    mite_window_observation::litter_paid(u,i,j,a,b);
}
#[cfg(test)]
#[test]
fn actual_detrital_mineral_only_supports_a_real_otherwise_ready_mite(){
    fn world(seed:u32,mode:u8,enabled:bool)->(Universe,usize,usize){
        let mut u=Universe::new(9,9);u.habitat.f0_litter=enabled;u.generation=2;
        u.seed_initial_simulation(seed);u.temperatures.fill(20);u.cells.fill(cell(Species::Wall,0,0,0));
        let i=u.get_index(4,4);let j=u.get_index(3,4);let k=u.get_index(5,4);
        u.cells[i]=cell(Species::Mite,90,pack(if mode==6{0}else{2},u8::from(mode==2)),0);lifecycle::born(&mut u,i);
        u.cells[j]=if mode==7{cell(Species::Soil,4,3,0)}else{cell(Species::Organic,pack(1,if mode==1{1}else{2}),27,0)};
        if mode!=3{u.cells[k]=EMPTY_CELL;let alternate=u.get_index(4,3);u.cells[alternate]=EMPTY_CELL;}
        u.simulation_ticks=match mode{4=>9608,5=>1200,_=>9600};(u,i,j)
    }
    let(mut actual,mut births)=(0,0);
    for seed in 1u32..=48{
        for mode in 0..8{
            let(mut a,i,j)=world(seed,mode,false);let(mut b,i2,j2)=world(seed,mode,true);assert_eq!((i,j),(i2,j2));
            let mat=a.ecology_stats()[25..=26].to_vec();let dead=a.cells[j];
            update(&mut a,4,4);update(&mut b,4,4);
            assert_eq!(&a.ecology_stats()[25..=26],&mat[..]);assert_eq!(&b.ecology_stats()[25..=26],&mat[..]);
            if mode==0{
                let after=b.cells[j];assert_eq!(after.species,Species::Organic);assert_eq!(after.rb,dead.rb);
                assert_eq!(water(after.ra),water(dead.ra));assert_eq!(nutrient(after.ra)+1,nutrient(dead.ra));
                assert_eq!(a.cells[j],dead);actual+=1;
                let n=b.cells.iter().filter(|c|c.species==Species::Mite).count();
                assert!(n==1||n==2);births+=n-1;
                let total_n=b.cells.iter().filter(|c|c.species==Species::Mite).map(|c|usize::from(nutrient(c.rb))).sum::<usize>();
                assert_eq!(total_n+n-1,1);
            }else{
                assert_eq!(a.cells,b.cells);assert_eq!(a.birth,b.birth);assert_eq!(a.simulation_random_state(),b.simulation_random_state());
            }
        }
    }
    assert_eq!(actual,48);assert!(births>0);
    println!("ACTUAL_DETRITAL_COMPLEMENT pairs=384 realMineralTransfers={actual} realBroods={births}");
}
