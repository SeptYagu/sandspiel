// Test-only real source-lifetime and material receipts for the narrow visible
// seed placement rule. Never part of the actual shipped source.
#[derive(serde::Serialize)]
pub(crate) struct R299Row{
    tick:u32,seed:usize,child:usize,source:usize,bed:usize,
    pre_seed:Cell,pre_bed:Cell,paid_w:u8,paid_n:u8,source_cell:Cell,bed_cell:Cell,floor_cell:Option<Cell>,floor_below_cell:Option<Cell>,hydrated:bool,resting:bool,original_firm_eligible:bool,prior_r297_eligible:bool,source_heat:i16,bed_heat:i16,stamp:u16,claims:[bool;2],lateral_open:[bool;2],destination_hazard:bool,
    eligible:bool,moved:bool,after_source:Cell,after_bed:Cell,after_source_heat:i16,after_bed_heat:i16,after_stamp:u16,actual_position:usize,
}
thread_local!{static R299:RefCell<Option<(bool,Vec<R299Row>)>>=const{RefCell::new(None)};}
pub(crate) fn r299_begin(){R299.with(|v|{let mut v=v.borrow_mut();assert!(v.is_none());*v=Some((true,Vec::new()));});}
pub(crate) fn r299_active()->bool{R299.with(|v|v.borrow().as_ref().map_or(true,|p|p.0))}
pub(crate) fn r299_before(u:&Universe,i:usize,y:usize,pre_seed:Cell,pre_bed:Cell,paid_w:u8,paid_n:u8)->Option<R299Row>{
    if !R299.with(|v|v.borrow().is_some()){return None;}
    let h=u.height as usize;let j=i+1;let t=u.life_trial.as_ref().unwrap();let child=t.positions[i].unwrap();let seed=t.records[child].parent.unwrap();
    assert_eq!(t.records[seed].species,Species::Seed);assert_eq!(t.records[seed].finish,Some((u.simulation_ticks,Outcome::Germinated)));
    assert_eq!(t.records[child].species,Species::Plant);assert_eq!(t.records[child].birth,u.simulation_ticks);
    let source=u.cells[i];let bed=u.cells[j];let floor=(y+2<h).then(||u.cells[i+2]);let claims=[u.shared_bed.has_claim(i),u.shared_bed.has_claim(j)];
    assert_eq!(source.species,Species::Plant);assert_eq!(bed.species,Species::Organic);
    assert_eq!((pre_seed.species,pre_bed.species,paid_w,paid_n),(Species::Seed,Species::Organic,1,1));
    assert!(botany::water(pre_bed.ra)>0&&botany::nutrient(pre_bed.ra)>0);
    assert_eq!(bed.ra,botany::pack(botany::water(pre_bed.ra)-paid_w,botany::nutrient(pre_bed.ra)-paid_n));
    assert_eq!(bed.rb,pre_bed.rb);
    assert_eq!((source.ra,source.rb),(55,botany::pack(botany::water(pre_seed.rb)+paid_w,botany::nutrient(pre_seed.rb)+paid_n)));

    let x=i/h;let sides=[if x>0{Some(j-h)}else{None},if x+1<u.width as usize{Some(j+h)}else{None}];
    let lateral_open=sides.map(|p|p.is_some_and(|q|u.cells[q].species==Species::Empty));
    let destination_hazard=u.temperatures[i] < -12||u.temperatures[i]>55||sides.iter().flatten().any(|&p|matches!(u.cells[p].species,Species::Fire|Species::Lava))||floor.is_some_and(|q|matches!(q.species,Species::Fire|Species::Lava));
    let floor_below=(y+3<h).then(||u.cells[i+3]);
    let hydrated=botany::water(source.rb)>=botany::MAX_WATER/2;
    let resting=floor.is_some_and(|c|c.species==Species::Soil||(c.species==Species::Organic&&botany::nutrient(c.ra)>0&&floor_below.is_none_or(|q|!matches!(q.species,Species::Empty|Species::Fungus))));
    let common=bed.ra==0&&!claims[0]&&!claims[1]&&lateral_open.iter().any(|v|*v)&&!destination_hazard;
    let original_firm_eligible=common&&floor.is_some_and(|q|q.species==Species::Soil);
    let prior_r297_eligible=common&&hydrated&&resting;
    let eligible=original_firm_eligible&&hydrated;
    Some(R299Row{tick:u.simulation_ticks,seed,child,source:i,bed:j,pre_seed,pre_bed,paid_w,paid_n,source_cell:source,bed_cell:bed,floor_cell:floor,floor_below_cell:floor_below,hydrated,resting,original_firm_eligible,prior_r297_eligible,source_heat:u.temperatures[i],bed_heat:u.temperatures[j],stamp:u.birth[i],claims,lateral_open,destination_hazard,eligible,moved:false,after_source:source,after_bed:bed,after_source_heat:u.temperatures[i],after_bed_heat:u.temperatures[j],after_stamp:u.birth[i],actual_position:i})
}
pub(crate) fn r299_after(u:&Universe,mut row:Option<R299Row>,moved:bool){
    let Some(mut r)=row.take()else{return;};assert_eq!(moved,r299_active()&&r.eligible);let a=r.source;let b=r.bed;
    let t=u.life_trial.as_ref().unwrap();let p=if moved{b}else{a};let other=if moved{a}else{b};
    assert_eq!(t.positions[p],Some(r.child));assert!(t.positions[other].is_none());assert_eq!(t.records[r.child].parent,Some(r.seed));
    assert_eq!(t.records[r.seed].finish,Some((r.tick,Outcome::Germinated)));
    if let Some(f)=r.floor_cell{assert_eq!(u.cells[b+1],f);}
    if let Some(f)=r.floor_below_cell{assert_eq!(u.cells[b+2],f);}
    let same_body=|c:Cell,d:Cell| (c.species,c.ra,c.rb)==(d.species,d.ra,d.rb);
    assert!(same_body(u.cells[p],r.source_cell)&&same_body(u.cells[other],r.bed_cell));
    assert_eq!((u.temperatures[p],u.temperatures[other],u.birth[p]),(r.source_heat,r.bed_heat,r.stamp));
    assert_eq!([u.shared_bed.has_claim(a),u.shared_bed.has_claim(b)],r.claims);
    r.moved=moved;r.after_source=u.cells[a];r.after_bed=u.cells[b];r.after_source_heat=u.temperatures[a];r.after_bed_heat=u.temperatures[b];r.after_stamp=u.birth[p];r.actual_position=p;
    R299.with(|v|v.borrow_mut().as_mut().expect("R299 observer still active").1.push(r));
}
fn r299_finished(u:&Universe)->Vec<serde_json::Value>{
    let events=R299.with(|v|v.borrow_mut().take().expect("R299 observer active").1);
    let t=u.life_trial.as_ref().unwrap();
    events.into_iter().map(|r|{
        let child=&t.records[r.child];let seed=&t.records[r.seed];
        assert_eq!((child.species,child.parent,child.birth),(Species::Plant,Some(r.seed),r.tick));
        assert_eq!(seed.finish,Some((r.tick,Outcome::Germinated)));
        let mut v=serde_json::to_value(r).unwrap();v["child_finish"]=serde_json::json!(child.finish);v
    }).collect()
}
