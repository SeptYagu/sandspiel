// Research-only alternative to destroying a real low-energy producer.
// The consumer gets exactly the original full meal's actual E/W/N, preserving
// both tissues and all old reach, RNG, life age and material accounting.
fn r304_equivalent_intact_foliage(u:&Universe,m:usize,j:usize,k:usize)->bool{
 let a=u.cells[m];let original=u.cells[j];let alternative=u.cells[k];
 if a.species!=Species::Mite||!(76..=79).contains(&a.ra)||
  !u.test_partial_leaf_grazing||!matches!(original.species,Species::Plant|Species::TreeLeaf)||original.ra>=46||
  !matches!(alternative.species,Species::Plant|Species::TreeLeaf)||alternative.ra<46||j==k||u.shared_bed.has_claim(k){return false;}
 let h=u.height as usize;
 if (m/h).abs_diff(k/h)>1||(m%h).abs_diff(k%h)>1||m==k{return false;}
 let w_room=botany::MAX_WATER-botany::water(a.rb);let n_room=botany::MAX_RESERVE-botany::nutrient(a.rb);
 let old_w=botany::water(original.rb).min(w_room);let old_n=(botany::nutrient(original.rb)+1).min(n_room);
 let alt_w=botany::water(alternative.rb).min(1).min(w_room);let alt_n=botany::nutrient(alternative.rb).min(1).min(n_room);
 a.ra.saturating_add(24).min(100)==a.ra.saturating_add(30).min(100)&&old_w==alt_w&&old_n==alt_n
}
pub(crate) fn r304_mature_before(u:&mut Universe,m:usize,j:usize,ring:[Option<usize>;8])->bool{
 if !u.test_grains.r304_mature_priority||!u.test_grains.enabled{return false;}
 let a=u.cells[m];let b=u.cells[j];
 if a.species!=Species::Mite||!(76..=79).contains(&a.ra)||!matches!(b.species,Species::Plant|Species::TreeLeaf)||b.ra>=46{return false;}
 u.test_grains.r304_mature_opportunities+=1;
 let Some(at)=ring.iter().flatten().copied().find(|&k|r304_equivalent_intact_foliage(u,m,j,k))else{return false;};
 let other=u.cells[at];let stamp=u.birth[j];let other_stamp=u.birth[at];let tick=u.simulation_ticks;let rng=u.rng.position;
 let tr=u.life_trial.as_ref().expect("actual normal research lineage");let (root,alt,mite)=(tr.positions[j].unwrap(),tr.positions[at].unwrap(),tr.positions[m].unwrap());
 let parts=tr.records[root].parts;let altparts=tr.records[alt].parts;
 let old_w=botany::water(b.rb).min(botany::MAX_WATER-botany::water(a.rb));let old_n=(botany::nutrient(b.rb)+1).min(botany::MAX_RESERVE-botany::nutrient(a.rb));
 crate::fauna::eat(u,m,at);
 let got=u.cells[m];let paid=u.cells[at];let bite=got.ra-a.ra;
 assert_eq!((got.ra,got.rb),(a.ra.saturating_add(30).min(100),botany::pack(botany::water(a.rb)+old_w,botany::nutrient(a.rb)+old_n)));
 assert_eq!((paid.species,paid.ra,paid.rb),(other.species,other.ra-bite,botany::pack(botany::water(other.rb)-old_w,botany::nutrient(other.rb)-old_n)));
 assert_eq!((u.cells[j],u.birth[j],u.birth[at],u.rng.position),(b,stamp,other_stamp,rng));
 let tr=u.life_trial.as_ref().unwrap();
 assert_eq!((tr.positions[j],tr.positions[at],tr.records[root].parts,tr.records[alt].parts),(Some(root),Some(alt),parts,altparts));
 u.test_grains.r304_actual_mature.push(serde_json::json!({"tick":tick,"mite":mite,"oldProducer":root,"alternateProducer":alt,"miteCell":m,"oldProducerCell":j,"alternateProducerCell":at,"beforeMite":a,"afterMite":got,"sameOldProducer":b,"oldAgeStamp":stamp,"beforeAlternate":other,"afterAlternate":paid,"alternateAgeStamp":other_stamp,"sameOldParts":parts,"sameAlternateParts":altparts,"actualEnergy":bite,"actualWater":old_w,"actualMineral":old_n}));
 true
}
pub(crate) fn r304_mature_report(u:&Universe)->serde_json::Value{
 let k=&u.test_grains;let tr=u.life_trial.as_ref().unwrap();
 let rows=k.r304_actual_mature.iter().map(|r|{
  let o=r["oldProducer"].as_u64().unwrap()as usize;let n=r["alternateProducer"].as_u64().unwrap()as usize;
  let mut x=r.clone();x["actualOldRootRecord"]=serde_json::to_value(&tr.records[o]).unwrap();x["actualAlternateRootRecord"]=serde_json::to_value(&tr.records[n]).unwrap();x
 }).collect::<Vec<_>>();
 serde_json::json!({"actualOpportunities":k.r304_mature_opportunities,"actualPaidAlternatives":rows})
}
