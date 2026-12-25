
pub(crate) fn mineral_selected(u:&mut Universe,i:usize,j:usize,old_index:usize,old:Cell,new:Cell,prior:[u8;3],gain:[u8;3],rank:u8,seeds:usize) {
    if u.habitat.mite_window_observer.is_none(){return;}
    let id=u.life_trial.as_ref().unwrap().positions[i].unwrap();
    let a=u.cells[i];let tick=u.simulation_ticks;
    let screen=u.habitat.mite_window_observer.as_mut().unwrap();
    assert!(screen.pending_mineral.is_none());
    screen.pending_mineral=Some(json!({"tick":tick,"actualMite":id,"actualF0":screen.founders.contains(&id),
        "i":i,"j":j,"oldIndex":old_index,"oldFood":old,"newFood":new,
        "before":res(a),"oldGain":prior,"expectedGain":gain,"rank":rank,"localActualSeeds":seeds}));
}
pub(crate) fn mineral_after(u:&mut Universe,i:usize,j:usize,a:Cell,b:Cell,partial:bool) {
    let Some(screen)=u.habitat.mite_window_observer.as_mut()else{return;};
    let Some(mut row)=screen.pending_mineral.take()else{return;};
    assert_eq!(row["i"],json!(i));assert_eq!(row["j"],json!(j));
    assert_eq!(row["newFood"],json!(b));assert_eq!(row["before"],json!(res(a)));
    let after=res(u.cells[i]);let before=res(a);
    let gain=[after[0]-before[0],after[1]-before[1],after[2]-before[2]];
    assert_eq!(row["expectedGain"],json!(gain));assert!(gain[2]>0);
    row["actualGain"]=json!(gain);row["actualAfter"]=json!(after);row["actualPartial"]=json!(partial);
    row["actualFoodAfter"]=json!(u.cells[j]);
    screen.mineral_choices.push(row);
}
pub(crate) fn mineral_report(screen:&Screen)->&[Value] {
    assert!(screen.pending_mineral.is_none());&screen.mineral_choices
}
