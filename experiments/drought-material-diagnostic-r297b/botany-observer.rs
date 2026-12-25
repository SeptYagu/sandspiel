
// R297b test-only passive paid litter geometry in the exact original drought scenario.
#[cfg(test)]
thread_local!{static R297B_DROUGHT:std::cell::RefCell<Option<(String,Vec<serde_json::Value>)>>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
pub(super) fn r297b_drought_begin(mode:&str){R297B_DROUGHT.with(|v|{assert!(v.borrow().is_none());*v.borrow_mut()=Some((mode.to_string(),Vec::new()));});}
#[cfg(test)]
fn r297b_drought_before(u:&Universe,i:usize,y:usize,pre:Cell,pb:Cell,dw:u8,dn:u8)->Option<serde_json::Value>{
    if !R297B_DROUGHT.with(|v|v.borrow().is_some()){return None;}
    let h=u.height as usize;let x=i/h;let j=i+1;let source=u.cells[i];let bed=u.cells[j];let floor=(y+2<h).then(||u.cells[i+2]);let lower=(y+3<h).then(||u.cells[i+3]);
    assert_eq!((pre.species,pb.species,source.species,bed.species,dw,dn),(Species::Seed,Species::Organic,Species::Plant,Species::Organic,1,1));
    assert!(water(pb.ra)>0&&nutrient(pb.ra)>0);assert_eq!((bed.ra,bed.rb),(pack(water(pb.ra)-dw,nutrient(pb.ra)-dn),pb.rb));assert_eq!((source.ra,source.rb),(55,pack(water(pre.rb)+dw,nutrient(pre.rb)+dn)));
    let claims=[u.shared_bed.has_claim(i),u.shared_bed.has_claim(j)];let side=[if x>0{Some(j-h)}else{None},if x+1<u.width as usize{Some(j+h)}else{None}];let adjacent=near(x,y+1,u.width as usize,h);let open=side.iter().flatten().any(|&k|u.cells[k].species==Species::Empty);let hazard=tissue_hazard(u,&adjacent,u.temperatures[i]).is_some();
    let common=bed.ra==0&&!claims[0]&&!claims[1]&&open&&!hazard;let old=common&&floor.is_some_and(|c|c.species==Species::Soil);
    let hydrated=water(source.rb)>=MAX_WATER/2;let resting=floor.is_some_and(|c|c.species==Species::Soil||(c.species==Species::Organic&&nutrient(c.ra)>0&&lower.is_none_or(|q|!matches!(q.species,Species::Empty|Species::Fungus))));
    Some(serde_json::json!({"tick":u.simulation_ticks,"i":i,"j":j,"preSeed":pre,"preBed":pb,"source":source,"bed":bed,"floor":floor,"floorBelow":lower,"sourceHeat":u.temperatures[i],"bedHeat":u.temperatures[j],"stamp":u.birth[i],"claims":claims,"lateralOpen":open,"hazard":hazard,"hydrated":hydrated,"resting":resting,"oldWouldSeat":old,"newWouldSeat":common&&hydrated&&resting,"paidW":dw,"paidN":dn}))
}
#[cfg(test)]
fn r297b_drought_after(u:&Universe,record:Option<serde_json::Value>,moved:bool){
    let Some(mut r)=record else{return;};let i=r["i"].as_u64().unwrap()as usize;let j=r["j"].as_u64().unwrap()as usize;
    let expected=R297B_DROUGHT.with(|v|{let q=v.borrow();let m=&q.as_ref().unwrap().0;r[if m=="old"{"oldWouldSeat"}else{"newWouldSeat"}].as_bool().unwrap()});assert_eq!(moved,expected);
    let (p,o)=if moved{(j,i)}else{(i,j)};let a=u.cells[p];let b=u.cells[o];
    for (k,c) in [("source",a),("bed",b)]{let actual=serde_json::json!(c);for n in ["species","ra","rb"]{assert_eq!(actual[n],r[k][n]);}}
    assert_eq!(u.birth[p]as u64,r["stamp"].as_u64().unwrap());assert_eq!((u.temperatures[p]as i64,u.temperatures[o]as i64),(r["sourceHeat"].as_i64().unwrap(),r["bedHeat"].as_i64().unwrap()));
    if !r["floor"].is_null(){assert_eq!(serde_json::json!(u.cells[j+1]),r["floor"]);}if !r["floorBelow"].is_null(){assert_eq!(serde_json::json!(u.cells[j+2]),r["floorBelow"]);}
    r["moved"]=serde_json::json!(moved);r["actualPosition"]=serde_json::json!(p);r["actualAfterSource"]=serde_json::json!(u.cells[i]);r["actualAfterBed"]=serde_json::json!(u.cells[j]);R297B_DROUGHT.with(|v|v.borrow_mut().as_mut().unwrap().1.push(r));
}
#[cfg(test)]
pub(super) fn r297b_drought_finish()->Vec<serde_json::Value>{R297B_DROUGHT.with(|v|v.borrow_mut().take().unwrap().1)}
