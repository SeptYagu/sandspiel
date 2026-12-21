//! Isolated native proof for one current true food boundary. No live overrides.
use super::*;
use serde_json::json;

fn fixture(which:u8)->(Universe,usize,u32) {
    let mut u=Universe::new(11,8);
    let i=u.get_index(5,5);
    let mut put=|x:i32,y:i32,species:Species,ra:u8,rb:u8|{
        let j=u.get_index(x,y);
        u.cells[j]=Cell{species,ra,rb,clock:0};u.temperatures[j]=20;
    };
    put(5,5,Soil,4,4);put(5,4,Empty,0,0);
    if which<=2 || (4..=7).contains(&which) {
        put(6,5,TreeStem,70,pack(2,1));
        for y in 2..=4{put(6,y,TreeLeaf,70,pack(2,1));}
    }
    if which==1 {
        put(4,4,Mite,42,pack(1,0));
        put(3,4,Mite,42,pack(1,0)); // nearby in the old wider patch, not adjacent to the placement
    }
    if which==2 || (5..=7).contains(&which) {
        put(4,4,Mite,42,pack(1,0));
        put(4,3,Mite,43,pack(1,0));
    }
    if which==3||which==4||which==10 {
        for x in [3,4,6,7]{
            if which!=4||x!=6 {put(x,5,Plant,80,pack(2,1));}
            else {put(5,6,Plant,80,pack(2,1));}
        }
    }
    if which==5 {put(4,5,Fire,110,0);}
    if which==6 {put(5,5,Soil,4,0);}
    if which==7 {put(5,4,Wall,0,0);}
    if which==8||which==9 {
        for x in 4..=6 {put(x,5,Organic,pack(3,5),0);}
    }
    let roll=match which{8=>0,9=>1,10=>2,_=>3};
    (u,i,roll)
}

fn actual(which:u8, selected:bool)->Vec<u32> {
    let (mut u,i,roll)=fixture(which);
    let before=u.ecology_stats();
    let rng=u.simulation_random_state();
    let start=u.animal_birth_observation();
    let seeds=u.grass_seed_birth_observation();
    let source=u.cells[i];
    let old=u.cells[i-1];
    let stamp=u.birth[i-1];
    establish(&mut u,i,roll);
    let after=u.ecology_stats();
    assert_eq!(u.simulation_random_state(),rng);
    assert_eq!(u.animal_birth_observation(),start);
    assert_eq!(u.grass_seed_birth_observation(),seeds);
    assert_eq!(&before[25..27],&after[25..27]);
    let want=match which{
        0|1|4 if !selected=>Predator,
        2=>Predator,3=>Mite,7=>Wall,8=>Seed,9=>Fungus,10=>TreeSeed,
        _=>Empty
    };
    let a=u.cells[i-1];
    assert_eq!(a.species,want);
    let got=matches!(want,Predator|Mite|Seed|TreeSeed|Fungus);
    if got {
        assert_eq!(u.birth[i-1],lifecycle::stamp(u.simulation_ticks));
        assert_eq!(u.temperatures[i-1],20);
        let dest=u.cells[i];
        let seeded=matches!(want,Seed|TreeSeed);
        let source_math=|c:Cell|if c.species==Soil{(c.rb,c.ra)}else{(water(c.ra),nutrient(c.ra))};
        let (w,n)=source_math(source);
        assert_eq!(source_math(dest),(w-u8::from(!seeded),n-1));
        assert_eq!((a.ra,a.rb),if seeded{(25,0)}else if want==Fungus{(30,1)}else{(40,1)});
    }else{
        assert_eq!(u.cells[i],source);
        assert_eq!(a,old);
        assert_eq!(u.birth[i-1],stamp);
    }
    println!("COLONY_FOOD_GUARD {}",json!({"fixture":which,"shape":format!("{:?}",a.species),"placed":got,
       "stored":[a.ra,a.rb],"water":after[25],"mineral":after[26],"rng":rng,
       "originalResource":[source.ra,source.rb],"remainingResource":[u.cells[i].ra,u.cells[i].rb],
       "trueParentReproduction":0}));
    after
}

#[test]
#[ignore]
fn real_natural_predator_food_neighborhood_guard() {
    let a=std::env::var("COLONY_FOOD_ARM").unwrap();
    assert!(matches!(a.as_str(),"stock"|"prey"));
    let selected=a=="prey";
    for q in 0..11 {actual(q,selected);}
    // Ordinary phase + independent deterministic visit draw, not just a
    // direct probe of the helper. Select a preregistered sweep of explicit
    // starting random streams, count only actually committed world births.
    let mut totals=[0u32;3];let mut offered=[0u32;3];
    for which in 0..3 {
        for seed in 0..128 {
            for pass in 0..8 {
                let (mut u,i,_)=fixture(which);
                u.seed_initial_simulation(seed);
                u.simulation_ticks=((pass*VISIT+i%VISIT)*8) as u32;
                let r=draw(u.rng.position,u.simulation_ticks,i);
                if r&15!=0||(r>>4)%4!=3 {continue;}
                offered[which as usize]+=1;
                let e=u.ecology_stats();let rng=u.simulation_random_state();
                step(&mut u);
                assert_eq!(u.simulation_random_state(),rng);
                assert_eq!(&u.ecology_stats()[25..27],&e[25..27]);
                if u.cells[i-1].species==Predator {totals[which as usize]+=1;}
            }
        }
    }
    assert!(offered.iter().all(|&n|n>0));
    assert!(offered.iter().all(|&n|n==offered[0]));
    assert_eq!(totals[2],offered[2]);
    assert_eq!(&totals[..2],if selected{&[0,0][..]}else{&offered[..2]});
    println!("COLONY_FOOD_ACTUAL_PHASE {}",json!({"offered":offered,"arrivals":totals,"mainRngUnchanged":true,"parentBirthsAttributed":false}));
}
