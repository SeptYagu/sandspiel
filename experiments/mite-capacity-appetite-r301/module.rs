// R301 test-only two independent actual alternatives. No map/lineage affects food selection.
pub(crate) fn r301_begin(u:&mut Universe,mode:&str){u.test_grains.r301_mode=match mode{"capacity"=>1,"priority"=>2,_=>panic!("unknown actual R301 mode")};}
pub(crate) fn r301_capacity_defers(u:&mut Universe,m:usize,j:usize)->bool{
 if u.test_grains.r301_mode!=1||!u.test_grains.enabled||u.cells[m].species!=Species::Mite{return false;}
 let a=u.cells[m];let parked=crate::shared_bed::r301_actual_parked_seed(u,j);
 let prey=parked.map(|x|x.0).unwrap_or(u.cells[j]);
 if !matches!(prey.species,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf){return false;}
 let partial=u.test_partial_leaf_grazing&&matches!(prey.species,Species::Plant|Species::TreeLeaf)&&prey.ra>=46;
 let energy=if partial{24}else{30};let need_water=botany::water(a.rb)<2&&botany::water(prey.rb)>0;
 let need_mineral=botany::nutrient(a.rb)==0&&(!partial||botany::nutrient(prey.rb)>0);
 let overflow=a.ra.saturating_add(energy).saturating_sub(100);
 if overflow==0||need_water||need_mineral{return false;}
 let t=u.life_trial.as_ref().expect("actual normal field");let animal=t.positions[m].expect("live mite");
 let target=if let Some((_,id))=parked{id.expect("real parked seed identity")}else{t.positions[j].expect("real visible food identity")};
 let slot=prey.species as usize;
 u.test_grains.r301_capacity_counts[slot]+=1;u.test_grains.r301_capacity_potential_overflow[slot]+=u64::from(overflow);
 if u.test_grains.r301_capacity_examples.len()<1024 && u.test_grains.r301_seen_pairs.insert((animal,target)){
  u.test_grains.r301_capacity_examples.push(serde_json::json!({"tick":u.simulation_ticks,"mite":animal,"target":target,"miteCell":m,"targetCell":j,"beforeMite":a,"actualTarget":prey,"parked":parked.is_some(),"partial":partial,"actualFullMealEnergy":energy,"overflowIfEatenNow":overflow,"needWater":need_water,"needMineral":need_mineral}));
 }
 // Deliberately no mutation. Caller continues original ring and actual
 // quarter fallback; an eligible hungry mite can still eat other real food.
 true
}
fn r301_tiny_before(u:&mut Universe,m:usize,j:usize,ring:[Option<usize>;8])->bool{
 let(h,a,b)=(u.height as usize,u.cells[m],u.cells[j]);if !(73..=79).contains(&a.ra){return false;}
 let real=|k:usize|{
  if (m/h).abs_diff(k/h)+(m%h).abs_diff(k%h)!=1{return None;}
  let(x,y)=(2*(k/h),2*(k%h));
  [(x,y),(x+1,y),(x,y+1),(x+1,y+1)].iter().find_map(|p|u.test_grains.grains.get(p).copied().map(|g|(k,*p,g)))
 };
 let Some((at,physical,g))=real(j).or_else(||ring.iter().flatten().find_map(|&k|real(k)))else{return false;};
 let trial=u.life_trial.as_ref().expect("actual identity trial");let (plant,mite)=(trial.positions[j].expect("living grass owner"),trial.positions[m].expect("live mite"));
 let parts=trial.records[plant].parts;let stamp=u.birth[j];let count=u.test_grains.grains.len();let tick=u.simulation_ticks;
 let neighbors=[(j%h>0).then(||j-1),j.checked_sub(h),(j+h<u.cells.len()).then(||j+h)];
 let isolated=j%h+1<h&&matches!(u.cells[j+1].species,Species::Soil|Species::Organic)&&!neighbors.iter().flatten().any(|&i|u.cells[i].species==Species::Plant);
 let prior_husk=u.test_grains.husks.get(&physical).copied().unwrap_or_default();let old_rng=u.rng.position;
 let eater_w=botany::water(a.rb);let eater_n=botany::nutrient(a.rb);
 assert!(autonomous_bite(u,m,at));assert_eq!(u.test_grains.grains.len()+1,count);
 assert_eq!(u.test_grains.eaten.last(),Some(&g.id));assert_eq!((u.cells[m].ra,u.cells[j],u.birth[j]),(a.ra+7,b,stamp));
 let got_w=botany::water(u.cells[m].rb)-eater_w;let husk=u.test_grains.husks[&physical];assert!(got_w<=g.w);
 assert_eq!((husk.q,husk.w),(prior_husk.q+1,prior_husk.w+u32::from(g.w-got_w)));
 assert_eq!(botany::nutrient(u.cells[m].rb),eater_n);assert_eq!(u.rng.position,old_rng);
 let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[j],Some(plant));assert_eq!(tr.records[plant].parts,parts);assert_eq!(tr.records[g.id].finish,Some((tick,Outcome::Eaten)));
 u.test_grains.r301_priority.push(serde_json::json!({"kind":"quarter","tick":tick,"plant":plant,"mite":mite,"grain":g.id,"grainOwner":g.owner,"grainBirth":g.born,"source":m,"root":j,"grainCoarse":at,"beforeMite":a,"afterMite":u.cells[m],"sameRoot":b,"sameAgeStamp":stamp,"sameRootPartCount":parts,"trueGrainWater":g.w,"isolatedBasalBefore":isolated,"grainPhysical":physical,"priorHuskQW":[prior_husk.q,prior_husk.w],"afterHuskQW":[husk.q,husk.w],"actualWaterIntoMite":got_w}));
 true
}
fn r301_whole_seed_before(u:&mut Universe,m:usize,j:usize,ring:[Option<usize>;8])->bool{
 let a=u.cells[m];let b=u.cells[j];let stamp=u.birth[j];let old_rng=u.rng.position;
 for &at in ring.iter().flatten(){
  if at==j{continue;}
  let parked=crate::shared_bed::r301_actual_parked_seed(u,at);
  let c=if let Some((c,_))=parked{c}else if u.cells[at].species==Species::Seed{u.cells[at]}else{continue;};
  let tr=u.life_trial.as_ref().expect("identity");
  let (plant,mite)=(tr.positions[j].expect("living grass"),tr.positions[m].expect("living mite"));let seed=if let Some((_,id))=parked{id.expect("actual parked seed")}else{tr.positions[at].expect("actual visible seed")};
  let parts=tr.records[plant].parts;let tick=u.simulation_ticks;let host=u.cells[at];
  if parked.is_some(){assert!(crate::shared_bed::consume(u,m,at));assert_eq!(u.cells[at],host);}
  else{crate::fauna::eat(u,m,at);}
  let dw=botany::water(c.rb).min(botany::MAX_WATER-botany::water(a.rb));let dn=(botany::nutrient(c.rb)+1).min(botany::MAX_RESERVE-botany::nutrient(a.rb));
  assert_eq!((u.cells[m].ra,u.cells[m].rb),(a.ra.saturating_add(30).min(100),botany::pack(botany::water(a.rb)+dw,botany::nutrient(a.rb)+dn)));
  assert_eq!((u.cells[j],u.birth[j],u.rng.position),(b,stamp,old_rng));
  let tr=u.life_trial.as_ref().unwrap();assert_eq!((tr.positions[j],tr.records[plant].parts),(Some(plant),parts));assert_eq!(tr.records[seed].finish,Some((tick,Outcome::Eaten)));
  u.test_grains.r301_priority.push(serde_json::json!({"kind":if parked.is_some(){"parkedWhole"}else{"visibleWhole"},"tick":tick,"plant":plant,"mite":mite,"grain":seed,"source":m,"root":j,"grainCoarse":at,"beforeMite":a,"afterMite":u.cells[m],"sameRoot":b,"sameAgeStamp":stamp,"sameRootPartCount":parts,"actualWholeSeedBefore":c,"actualWaterIntoMite":dw,"actualMineralIntoMite":dn}));
  return true;
 }
 false
}
pub(crate) fn r301_priority_before(u:&mut Universe,m:usize,j:usize,ring:[Option<usize>;8])->bool{
 if u.test_grains.r301_mode!=2||!u.test_grains.enabled||u.cells[m].species!=Species::Mite||u.cells[j].species!=Species::Plant{return false;}
 // True grain meals are conditional on actual nutritional state: a mite
 // needing mineral searches whole grass seeds first; at high energy an
 // actually sufficient tiny meal can instead satisfy the usual hunger.
 let n=botany::nutrient(u.cells[m].rb);
 u.test_grains.r301_priority_opportunities+=1;
 if n>0&&r301_tiny_before(u,m,j,ring){return true;}
 if r301_whole_seed_before(u,m,j,ring){return true;}
 if n==0&&r301_tiny_before(u,m,j,ring){return true;}
 false
}
// Actual completed ordinary Mite meal, not an imagined available meal or
// per-bite predicted savings; real before/after energy, water and reserve.
pub(crate) fn r301_actual_meal(u:&mut Universe,a:Cell,b:Cell,after:Cell,nominal:u8){
 if u.test_grains.r301_mode==0||!u.test_grains.enabled||a.species!=Species::Mite{return;}
 let k=b.species as usize;let received=after.ra-a.ra;
 assert_eq!(after.ra,a.ra.saturating_add(nominal).min(100));
 let row=&mut u.test_grains.r301_real_consumption[k];
 row[0]+=1;row[1]+=u64::from(nominal);row[2]+=u64::from(received);row[3]+=u64::from(nominal-received);
 row[4]+=u64::from(botany::water(after.rb)-botany::water(a.rb));row[5]+=u64::from(botany::nutrient(after.rb)-botany::nutrient(a.rb));
}
pub(crate) fn r301_report(u:&Universe)->serde_json::Value{
 let k=&u.test_grains;let t=u.life_trial.as_ref().unwrap();
 let receipts=k.r301_priority.iter().map(|r|{
  let id=r["plant"].as_u64().unwrap()as usize;let grain=r["grain"].as_u64().unwrap()as usize;let mut row=r.clone();row["actualProtectedRootRecord"]=serde_json::to_value(&t.records[id]).unwrap();row["actualConsumedSeedRecord"]=serde_json::to_value(&t.records[grain]).unwrap();row
 }).collect::<Vec<_>>();
 serde_json::json!({"mode":k.r301_mode,"actualCapacityCandidateDeferralsByFood":k.r301_capacity_counts,"potentialOverflowNotSavedEnergyByFood":k.r301_capacity_potential_overflow,"distinctFirstCapacityExamplesCapped1024":k.r301_capacity_examples,"actualCompletedOrdinaryMealEnergyWaterMineralByFood":k.r301_real_consumption,"priorityOpportunities":k.r301_priority_opportunities,"actualPaidPriority":receipts})
}
