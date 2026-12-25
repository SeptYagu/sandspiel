
// R297b test-only mirror of the existing drought test. No original assertion is changed.
#[cfg(test)]
mod r297b_drought_trace {
    use super::*;
    use sha2::{Digest,Sha256};
    fn sample(s:&Scenario)->serde_json::Value{
        let mut plants=0u32;let mut seeds=0u32;let mut dry=0u32;let mut plant_w=0u32;let mut plant_n=0u32;let mut plant_e=0u32;
        let(mut seed_w,mut soil_w,mut organic_w,mut liquid,mut steam,mut cloud,mut ice)=(0u32,0u32,0u32,0u32,0u32,0u32,0u32);
        for c in &s.u.cells{match c.species{
            Species::Plant=>{plants+=1;let w=botany::water(c.rb);dry+=u32::from(w==0);plant_w+=u32::from(w);plant_n+=u32::from(botany::nutrient(c.rb));plant_e+=u32::from(c.ra);},
            Species::Seed=>{seeds+=1;seed_w+=u32::from(botany::water(c.rb));},Species::Soil=>soil_w+=u32::from(c.rb),Species::Organic=>organic_w+=u32::from(botany::water(c.ra)),Species::Water=>liquid+=1,Species::Steam=>steam+=1,Species::Cloud=>cloud+=1,Species::Ice=>ice+=1,_=>{},
        }}let stats=s.u.ecology_stats();
        serde_json::json!({"tick":s.u.simulation_ticks,"plants":plants,"seeds":seeds,"dryPlants":dry,"plantWater":plant_w,"plantN":plant_n,"plantE":plant_e,"seedWater":seed_w,"soilWater":soil_w,"organicWater":organic_w,"freeLiquid":liquid,"steam":steam,"cloud":cloud,"ice":ice,"totalW":stats[25],"totalN":stats[26]})
    }
    fn physical_digest(s:&Scenario)->String{
        let mut h=Sha256::new();h.update(s.u.simulation_ticks.to_le_bytes());for c in &s.u.cells{h.update([c.species as u8,c.ra,c.rb,c.clock]);}for t in &s.u.temperatures{h.update(t.to_le_bytes());}for b in &s.u.birth{h.update(b.to_le_bytes());}format!("{:x}",h.finalize())
    }
    #[test]
    fn original_drought_fixture_actual_three_day_material_and_root_receipts(){
        let mode=std::env::var("R297B_MODE").unwrap();assert!(mode=="old"||mode=="new");
        let mut s=planting_bed(15,2);let initial=s.u.ecology_stats();let(w,n)=(initial[25],initial[26]);let start=s.u.simulation_ticks;
        botany::r297b_drought_begin(&mode);
        let mut rows=vec![sample(&s)];let mut checkpoints=vec![physical_digest(&s)];let mut peak=0usize;
        // Scenario::run only loops tick(), so segmenting last two days into
        // 8-tick blocks keeps the exact existing simulation and adds readout.
        const STEPS:u32=super::super::climate::DAY_TICKS/8;assert_eq!(STEPS,1200);
        for i in 1..=3*STEPS{
            s.run(8);let st=s.u.ecology_stats();assert_eq!((st[25],st[26]),(w,n),"actual complete drought material at {i}");assert_eq!(s.u.simulation_ticks,start+8*i);
            if i<=STEPS{peak=peak.max(s.count(Species::Plant));}rows.push(sample(&s));if i%STEPS==0{checkpoints.push(physical_digest(&s));}
        }
        let later=s.count(Species::Plant);assert!(peak>0);
        let receipts=botany::r297b_drought_finish();
        println!("R297B_ACTUAL_DROUGHT mode={mode} peak={peak} remaining={later} W={w} N={n} original_ratio={}",later*2<peak);
        let out=serde_json::json!({"mode":mode,"source":std::env::var("R297B_SOURCE").unwrap(),"start":start,"initialBudget":[w,n],"firstDayPeak":peak,"afterThreeDays":later,"wouldOriginalRatioPass":later*2<peak,"verifiedEveryEightTickMaterial":true,"rows":rows,"dayStateHashes":checkpoints,"actualPaidLitterReceipts":receipts,"externalInputsAfterOpening":0,"noDeployment":true,"diagnosticOnly":true});
        std::fs::write(std::env::var("R297B_OUTPUT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
    }
}
