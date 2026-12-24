// One actual young, singleton, normally nourished shoot may root into a wet shielded bed.
fn grow_funded_young_root(u:&mut Universe,i:usize,y:usize)->bool {
    let h=u.height as usize;let w=u.width as usize;let x=i/h;
    if y+2>=h||x==0||x+1>=w{return false;}
    let j=i+1;let k=i+2;let parent=u.cells[i];let bed=u.cells[j];let deep=u.cells[k];
    // The exact actual ordinary metabolism and any normal shoot have already acted.
    // A normal new Plant neighbor, or any existing adjacent canopy, excludes this primary root.
    if parent.species!=Species::Plant||parent.ra<64||
       near(x,y,w,h).iter().flatten().any(|&v|u.cells[v].species==Species::Plant)||
       [i-h,i+h].iter().all(|&v|matches!(u.cells[v].species,Species::Soil|Species::Stone))||
       bed.species!=Species::Soil||deep.species!=Species::Soil||
       bed.rb<4||bed.rb>MAX_WATER||bed.ra==0||bed.ra>MAX_RESERVE+1||deep.rb==0||deep.ra==0||
       !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[j])||!(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[k])||
       ![j-h,j+h].iter().all(|&v|matches!(u.cells[v].species,Species::Soil|Species::Stone))||
       u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
    // Preserve the exposed source's actual E46 minimum. Root pays actual E18 and
    // exactly one structural mineral from the real covered bed; all remaining W/N retained.
    #[cfg(test)]
    super::lifetime::young_root_r278::record_before(u,i,j,parent,bed,deep);
    #[cfg(test)]
    super::lifetime::grow(u,i,j,Species::Plant,false);
    u.cells[i].ra=parent.ra-18;
    u.marks.write(j);
    u.cells[j]=new_cell(Species::Plant,18,pack(bed.rb,bed.ra-1),u.generation.wrapping_add(1));
    u.birth[j]=u.birth[i];
    u.grass_mineral_flow.record(super::grass_mineral_flow::Event::CoverToTissue);
    #[cfg(test)]
    super::lifetime::young_root_r278::record_after(u,i,j);
    true
}
