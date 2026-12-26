
// R366 same already-observed R364 physiological admission as sole factor,
// without the independently optional detrital energy or mineral feature.
#[cfg(all(test,not(feature="mite-paid-detrital-energy"),not(feature="mite-paid-detrital-spare-mineral")))]
#[test]
fn r366_actual_appetite_without_detrital_feature(){
    use crate::{lifetime::{self,Trial},scenarios::Scenario};use Species::*;
    let(mut quarter,mut withheld,mut ordinary,mut real_drink)=(0u32,0u32,0u32,0u32);
    for seed in 1..=32u32{for k in 0..9u8{
        let mut s=Scenario::new(9,8);let x=4usize;let y=1usize;let i=s.idx(x,y);let head=i+1;let low=i+2;let donor=s.idx(x-1,y);
        s.u.seed_initial_simulation(seed);
        let e=if matches!(k,1|2|3|6|7|8){79}else{60};
        let w=if matches!(k,2|3|7|8){0}else{1};
        s.set_with(x,y,Mite,e,pack(w,1));s.set_with(x,y+2,Plant,55,pack(1,0));s.set_with(x,y+3,Soil,4,3);
        if k==3{s.set_with(x-1,y,Soil,3,1);}
        if k==4{s.set_with(x+1,y,Seed,30,pack(1,0));}
        if k==5{s.set_with(x-1,y,Organic,pack(2,2),0);}
        if k==7{s.set_with(x-2,y,Soil,3,1);}
        if k==8{s.set_with(x-1,y+2,Soil,3,1);}
        s.u.temperatures.fill(18);Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);lifecycle::born(&mut s.u,low);
        lifetime::grow(&mut s.u,low,head,Plant,false);s.set_with(x,y+1,Plant,85,pack(2,0));s.u.birth[head]=s.u.birth[low];s.u.temperatures.fill(18);
        s.u.restore_simulation_ticks(2*super::climate::DAY_TICKS+8);s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
        s.u.test_quarters.mode=2;s.u.test_quarters.appetite_priority=if k==6{0}else{2};
        s.u.habitat.measure_hunger=true;let ledger=super::botany::quarter_bridge::stock_plus_quarters(&s.u);
        assert!(super::botany::quarter_bridge::offer(&mut s.u,head,2,0,85));
        assert_eq!(super::botany::quarter_bridge::stock_plus_quarters(&s.u),ledger);
        let old_donor=s.u.cells[donor];let old_mite=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        update(&mut s.u,x as i32,y as i32);
        let q=super::botany::quarter_bridge::receipt(&s.u);let p=super::botany::quarter_bridge::r364_meal_receipts(&s.u);let whole=s.u.test_fauna_tally[0];
        let want_q=matches!(k,0|2|5|6|7|8);let want_w=matches!(k,1|3);
        assert_eq!(q["actualMiteQuarterMeals"],serde_json::json!(u64::from(want_q)));
        assert_eq!(p["actualDetritalEOnlyPayments"],0);
        assert_eq!(whole,u32::from(k==4));
        if want_q{quarter+=1;assert_eq!(q["actualLiveGrains"],3);}
        else{assert_eq!(q["actualLiveGrains"],4);}
        if want_w{withheld+=1;assert!(p["actualRepeatedWellFedQuarterRejections"].as_u64().unwrap()>0);assert_eq!(p["actualDistinctLiveSeedIDsEncounteredAndWithheldAtLeastOnce"],4);}
        if matches!(k,2|7|8){assert_eq!(q["actualFirstPaidMiteMeal"]["realWaterTransfer"],1);
            let route=super::botany::quarter_bridge::r366_water_route_shadow(&s.u);let rows=route["actualRecordedSatedDryPaidQuarterMeals"].as_array().unwrap();assert_eq!(rows.len(),1);
            let options=rows[0][7].as_array().unwrap();assert_eq!(rows[0][5],true); // empty terminal head forces the real downward move
            if k==2{assert!(options.is_empty());}
            else if k==7{assert!(!options.iter().any(|v|v[1]==serde_json::json!(s.idx(x-2,y))));} // original lateral-donor false positive: forced fall cannot reach it
            else{assert!(options.iter().any(|v|v[0]==serde_json::json!(head)&&v[1]==serde_json::json!(s.idx(x-1,y+2))));}
        }
        if k==3{assert_eq!(s.u.habitat.water_flux[0][0],1);real_drink+=1;}
        if k==4{ordinary+=1;}
        if k==5{assert_eq!(s.u.cells[donor],old_donor);}
        assert!(s.u.life_trial.as_ref().unwrap().records[old_mite].finish.is_none());
        assert_eq!(super::botany::quarter_bridge::stock_plus_quarters(&s.u),ledger);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }}
    assert_eq!((quarter,withheld,ordinary,real_drink),(192,64,32,32));
    println!("R366_APPETITE_ONLY actualContexts=288 quarterMeals={quarter} wellFedWithheld={withheld} ordinaryFoodFirst={ordinary} realDrinkInstead={real_drink} detritalPayments=0 trueDryForcedFallAlternativeRouteControl=32 noRouteControl=32 lateralDonorForcedFallNegative=32");
}

// Pure passive read following an actual quarter water meal. The only
// changed coarse cell is the receiving animal's reserves; the local geometry
// and all potential source cells remain exactly the prior actual ones.
#[cfg(test)]
fn r366_observe_water_route(u:&mut Universe,i:usize,x:i32,y:i32,before:Cell){
    let floor=if u.generous_ecology(){72}else{85};
    if before.ra<floor||water(before.rb)!=0||water(u.cells[i].rb)==0{return;}
    let falling=safe(u,x,y+1)&&!support(u,x,y);
    let exposed=nearby_water(u,x,y).and_then(|(a,b)|index(u,a,b));
    let mut near=Vec::new();
    for &(dx,dy) in &ADJ {
        if falling&&(dx!=0||dy!=1){continue;}
        let (tx,ty)=(x+dx,y+dy);
        if !safe(u,tx,ty)||(dy<0&&!support(u,tx,ty)&&!support(u,x,y)){continue;}
        let dest=index(u,tx,ty).unwrap();
        for &(ax,ay) in &ADJ {
            if let Some(donor)=index(u,tx+ax,ty+ay) {
                if drinkable(u,donor){near.push((dest,donor,u.cells[donor],u.temperatures[donor]));}
            }
        }
    }
    super::botany::quarter_bridge::r366_record_water_route(u,i,before,falling,exposed,near);
}
