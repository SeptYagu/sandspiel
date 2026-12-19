// Independent exact arithmetic: length-prefixed little-endian fields, no hashing as an equality proxy.
fn dump_public_fields(u:&crate::Universe,habitat:&str){
 let mut out=Vec::<u8>::new();
 let mut add=|bytes:Vec<u8>|{out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());out.extend_from_slice(&bytes);};
 let words=|v:Vec<u32>|v.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<u8>>();
 add(words(vec![u.width as u32,u.height as u32,u.simulation_ticks]));
 add(u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect());
 add(u.temperatures.iter().flat_map(|v|v.to_le_bytes()).collect());
 add(u.birth.iter().flat_map(|v|v.to_le_bytes()).collect());
 for ws in [&u.winds,&u.burns]{add(ws.iter().flat_map(|c|[c.dx,c.dy,c.pressure,c.density]).collect());}
 add(words(u.simulation_random_state()));add(u.weather_checkpoint().into_iter().flat_map(i32::to_le_bytes).collect());
 add(words(u.shared_bed_checkpoint()));add(words(u.ecology_stats()));add(words(u.ecology_water_ledger()));
 add(words(u.animal_birth_observation()));add(words(u.animal_death_observation()));
 add(words(u.grass_germination_observation()));
 let dir=std::env::var("PROOF").unwrap();
 std::fs::write(format!("{}/{}-{:06}.bin",dir,habitat,u.simulation_ticks),out).unwrap();
}
