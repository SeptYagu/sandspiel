// R302 research-only minimum real urgent material of old actual meal.
// Retain original appetite preference unless alternative actually misses
// needed water or mineral which the original existing meal could provide.
fn r302_fit(u:&mut Universe,m:usize,j:usize,w:u8,n:u8,kind:usize,at:usize)->bool{
 if u.test_grains.r301_mode!=3{return true;}
 let a=u.cells[m];let b=u.cells[j];
 let aw=botany::water(a.rb);let an=botany::nutrient(a.rb);
 let bw=botany::water(b.rb);let bn=botany::nutrient(b.rb);
 let partial=u.test_partial_leaf_grazing&&b.ra>=46;
 let old_w=bw.min(if partial{1}else{botany::MAX_WATER}).min(botany::MAX_WATER-aw);
 let old_n=if partial{bn.min(1)}else{bn+1};
 let req_w=old_w.min(2u8.saturating_sub(aw));
 let req_n=u8::from(an==0&&old_n>0);
 let got_w=w.min(botany::MAX_WATER-aw);let got_n=n.min(botany::MAX_RESERVE-an);
 let lack_w=got_w<req_w;let lack_n=got_n<req_n;
 if !(lack_w||lack_n){return true;}
 let k=&mut u.test_grains;
 k.r302_rejected[kind]+=1;k.r302_rejected[2]+=u64::from(lack_w);k.r302_rejected[3]+=u64::from(lack_n);
 if k.r302_first_rejected.is_none(){
  k.r302_first_rejected=Some(serde_json::json!({"tick":u.simulation_ticks,"miteCell":m,"rootCell":j,"alternativeCoarse":at,"beforeMite":a,"actualOldPlant":b,"actualOldPartial":partial,"alternativeKind":kind,"actualAlternativeStoredWater":w,"actualAlternativeStoredMineral":n,"minimumNeededWater":req_w,"minimumNeededMineral":req_n,"actualAlternativeCanDeliverWater":got_w,"actualAlternativeCanDeliverMineral":got_n,"insufficientWater":lack_w,"insufficientMineral":lack_n}));
 }
 false
}
