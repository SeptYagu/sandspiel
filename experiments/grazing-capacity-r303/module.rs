// Independent observation only of the new exact actual production bite.
pub(crate) fn r303_actual_saved_partial(u:&mut Universe,m:usize,j:usize,a:Cell,b:Cell,bite:u8){
 if u.test_grains.r301_mode!=3||!u.test_grains.enabled{return;}
 assert_eq!(a.species,Species::Mite);assert!(a.ra<=79);
 assert!(matches!(b.species,Species::Plant|Species::TreeLeaf)&&b.ra>=46);
 let ma=u.cells[m];let pa=u.cells[j];let old=a.ra.saturating_add(24).min(100);
 assert_eq!((ma.ra,pa.ra,pa.species),(old,b.ra-bite,b.species));assert_eq!(bite,old-a.ra);
 let dw=botany::water(b.rb).min(1).min(botany::MAX_WATER-botany::water(a.rb));
 let dn=botany::nutrient(b.rb).min(1).min(botany::MAX_RESERVE-botany::nutrient(a.rb));
 assert_eq!((ma.rb,pa.rb),(botany::pack(botany::water(a.rb)+dw,botany::nutrient(a.rb)+dn),botany::pack(botany::water(b.rb)-dw,botany::nutrient(b.rb)-dn)));
 let saved=24-bite;let row=&mut u.test_grains.r303_saved_counts[b.species as usize];row[0]+=1;row[1]+=u64::from(saved>0);row[2]+=u64::from(saved);
 if saved>0&&u.test_grains.r303_first_saved.is_none(){
  let tr=u.life_trial.as_ref().expect("true observed world");let root=tr.positions[j].expect("actual living root/leaf identity");let mite=tr.positions[m].expect("actual eater");
  u.test_grains.r303_first_saved=Some(serde_json::json!({"tick":u.simulation_ticks,"miteCell":m,"producerCell":j,"mite":mite,"producer":root,"beforeMite":a,"afterMite":ma,"beforeProducer":b,"afterProducer":pa,"sameProducerAgeStamp":u.birth[j],"actualConsumedEnergy":bite,"exactOldFullPartialCharge":24,"retainedProducerEnergy":saved,"actualWaterTransferred":dw,"actualMineralTransferred":dn}));
 }
}
