// Exact one-time, physically buried grass root after the standard visible Seed paid birth.
// This test candidate does not add a species or change the normal failed-seed path.
fn grow_paid_primary_root(u:&mut Universe,i:usize,y:usize)->bool {
    let h=u.height as usize;let w=u.width as usize;let x=i/h;
    if y+2>=h||x==0||x+1>=w{return false;}
    let j=i+1;let k=i+2;let parent=u.cells[i];let bed=u.cells[j];let deep=u.cells[k];
    // The tip must occupy a real warm, damp, mineral-bearing existing Soil,
    // be shielded laterally by solid ground and remain directly rooted below.
    // A failed check never changes the already genuine aboveground germination.
    if parent.species!=Species::Plant||parent.ra<18||bed.species!=Species::Soil||deep.species!=Species::Soil||
       bed.rb==0||bed.rb>MAX_WATER||bed.ra==0||bed.ra>MAX_RESERVE+1||deep.rb==0||deep.ra==0||
       !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[j])||!(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[k])||
       ![j-h,j+h].iter().all(|&v|matches!(u.cells[v].species,Species::Soil|Species::Stone))||
       u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
    // Existing cover-to-tissue convention (the bed supplies its real single
    // structural mineral; all remaining water/mineral stay in that actual tissue).
    // The source pays actual energy only. No new individual or age reset.
    #[cfg(test)]
    super::lifetime::grow(u,i,j,Species::Plant,false);
    u.cells[i].ra=parent.ra-18;
    u.marks.write(j);
    u.cells[j]=new_cell(Species::Plant,18,pack(bed.rb,bed.ra-1),u.generation.wrapping_add(1));
    u.birth[j]=u.birth[i];
    u.grass_mineral_flow.record(super::grass_mineral_flow::Event::CoverToTissue);
    #[cfg(test)]
    super::lifetime::primary_root_r277::record(u,i,j,parent,bed);
    true
}
