
// Independent native public-tick snapshots compared with a real compiled
// WASM public Universe using the same concrete field and ordinary ticks.
// No runtime API or simulation flags are added.
#[cfg(test)]
mod public_paid_root_tick {
    use super::*;
    use serde_json::{json,Value};
    use sha2::{Digest,Sha256};
    fn sha(b:&[u8])->String {format!("{:x}",Sha256::digest(b))}
    fn snap(u:&Universe,i:usize,j:usize)->Value {
        let c=&u.cells;
        let read=|k:usize|[c[k].species as u8,c[k].ra,c[k].rb,c[k].clock];
        let cells:Vec<_>=c.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect();
        let birth:Vec<_>=u.birth.iter().flat_map(|x|x.to_le_bytes()).collect();
        let temps:Vec<_>=u.temperatures.iter().flat_map(|x|x.to_le_bytes()).collect();
        let wind:Vec<_>=u.winds.iter().flat_map(|w|[w.dx,w.dy,w.pressure,w.density]).collect();
        let burn:Vec<_>=u.burns.iter().flat_map(|w|[w.dx,w.dy,w.pressure,w.density]).collect();
        json!({"tick":u.simulation_ticks(),"root":read(i),"donor":read(j),"cellsSha":sha(&cells),
            "birthSha":sha(&birth),"temperatureSha":sha(&temps),"windSha":sha(&wind),"burnSha":sha(&burn),
            "stats":u.ecology_stats(),"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
            "water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger(),
            "seed":u.grass_seed_birth_observation(),"germ":u.grass_germination_observation(),
            "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),"shared":u.shared_bed_checkpoint(),
            "arrivals":u.natural_colony_arrivals()})
    }
    #[test]
    fn actual_public_paid_root_native_wasm_review(){
        use Species::*;
        for case in 0..9u8{for random in 1..=16u32{
            let n=9usize;let i=4*n+4;let j=match case{2|8=>5*n+4,7=>i-1,_=>i+1};
            let mut u=Universe::new(n as i32,n as i32);
            u.test_shared_bed=true;
            u.cells.fill(new_cell(Wall,0,0,0));u.temperatures.fill(20);
            let rn=if case==1{0}else if case==3{2}else{1};
            let rw=if case==4{0}else{3};
            u.cells[i]=new_cell(Plant,95,pack(rw,rn),0);
            if j!=i+1{u.cells[i+1]=new_cell(Soil,0,0,0);}
            let dn=if case==6{0}else if case==8{1}else{3};
            let dw=if case==5{0}else{2};
            u.cells[j]=new_cell(Organic,pack(dw,dn),32,0);
            if case==8{u.cells[j-1]=new_cell(Seed,30,pack(1,0),0);}
            u.seed_initial_simulation(random);u.restore_simulation_ticks(5376);u.flush_undos();
            let stock=u.ecology_stats()[25..=26].to_vec();let mut snaps=vec![snap(&u,i,j)];
            let mut elapsed=0;
            for stop in [8,16,32]{
                while elapsed<stop{u.tick();elapsed+=1;}
                assert_eq!(u.ecology_stats()[25..=26],stock[..]);
                snaps.push(snap(&u,i,j));
            }
            println!("ACTUAL_PUBLIC_ROOT {}",json!({"case":case,"seed":random,"rootSite":i,"donorSite":j,"stock":stock,"snaps":snaps}));
        }}
    }
}
