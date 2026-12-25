
pub(crate) fn litter_paid(u:&mut Universe,i:usize,j:usize,a:Cell,b:Cell){
    let aa=u.cells[i];let bb=u.cells[j];
    assert_eq!(aa.species,Species::Mite);assert_eq!(bb.species,Species::Organic);
    assert_eq!((aa.ra,water(aa.rb)),(a.ra,water(a.rb)));assert_eq!(nutrient(aa.rb),nutrient(a.rb)+1);
    assert_eq!((bb.rb,water(bb.ra),bb.clock),(b.rb,water(b.ra),b.clock));assert_eq!(nutrient(bb.ra)+1,nutrient(b.ra));assert!(nutrient(bb.ra)>=1);
    if u.habitat.mite_window_observer.is_none(){return;}
    let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();let tick=u.simulation_ticks;
    let s=u.habitat.mite_window_observer.as_mut().unwrap();let f0=s.founders.contains(&id);
    if f0{s.accounts.get_mut(&id).unwrap().litter_mineral+=1;}
    s.litter_supplements.push(json!({"actualMite":id,"actualF0":f0,"actualTick":tick,"miteCell":i,"litterCell":j,
        "actualMiteBefore":a,"actualMiteAfter":aa,"actualLitterBefore":b,"actualLitterAfter":bb,
        "actualEnergyGain":0,"actualWaterGain":0,"actualMineralGain":1,"actualRNGUnchangedDuringTransfer":true}));
}
