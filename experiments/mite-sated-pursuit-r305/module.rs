// Research-only effect of using the existing actual appetite threshold
// consistently for deliberate pursuit, not a new physiology or death gate.
pub(crate) fn r305_sated_target(u:&mut Universe,i:usize,old:Option<(i32,i32)>)->bool {
    if !u.test_grains.enabled||!u.test_grains.r305_sated_pursuit{return false;}
    let a=u.cells[i];
    if a.species!=Species::Mite||a.ra<=79{return false;}
    let Some((x,y))=old else{return false;};
    if x<0||y<0||x>=u.width||y>=u.height{return false;}
    let j=u.get_index(x,y);let b=u.cells[j];
    assert_ne!(i,j);
    assert!(matches!(b.species,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf));
    // Nothing is consumed, moved, or changed by the choice. The existing
    // closest-water, gravity and ordinary wander path executes next.
    let h=u.height as usize;let dist=(i/h).abs_diff(j/h)+(i%h).abs_diff(j%h);
    assert!((1..=4).contains(&dist));
    let k=&mut u.test_grains;
    k.r305_sated_count+=1;
    let food=match b.species{Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,Species::TreeSeed=>3,Species::TreeLeaf=>4,_=>unreachable!()};
    k.r305_sated_by_food[food]+=1;
    if a.rb&15==0{k.r305_sated_dry+=1;}
    if k.r305_sated_examples.len()<8 {
        k.r305_sated_examples.push(serde_json::json!({"tick":u.simulation_ticks,"miteCell":i,"foodCell":j,"mite":a,"food":b,"range":dist}));
    }
    true
}
pub(crate) fn r305_sated_report(u:&Universe)->serde_json::Value {
    let k=&u.test_grains;
    serde_json::json!({"actualSatedFoodTargetsSuppressedNotMeals":k.r305_sated_count,"actualSatedTargetsByFood":k.r305_sated_by_food,"actualSatedAndDry":k.r305_sated_dry,"actualExamples":k.r305_sated_examples})
}
