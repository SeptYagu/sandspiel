// Physical-only old dry-bed self-water local random opportunity.
// The original ID-based private stream is retained only for observation.
impl Kernel{
    fn r308_actual_dry_roll(&mut self,u:&Universe,p:Pos,g:Grain,i:usize,chance:i32,before:u64)->i32{
        let oldkey=before^(g.id as u64).rotate_left(17)^(i as u64).rotate_left(37)^u64::from(u.simulation_ticks).rotate_left(53);
        let old=crate::SimulationRandom::new(oldkey).gen_range(0..chance);
        if !self.r308_active{return old;}
        let actualkey=botany::r308_physical_dry_key(before,g.born,p,u.width as usize,u.height as usize,i,u.simulation_ticks).unwrap();
        let new=crate::SimulationRandom::new(actualkey).gen_range(0..chance);
        assert_eq!(u.rng.position,before);
        self.r308_rolls+=1;self.r308_old_pass+=u64::from(old==0);self.r308_new_pass+=u64::from(new==0);
        if (old==0)!=(new==0){
            self.r308_changed+=1;
            if self.r308_examples.len()<12 {
                self.r308_examples.push(serde_json::json!({"tick":u.simulation_ticks,"grainBorn":g.born,"physicalSlot":p,
                    "actualGrainObservation":g.id,"oldRoll":old,"newRoll":new,"chance":chance,"rngBefore":before,"rngAfter":u.rng.position,
                    "oldKey":oldkey,"actualPhysicalKey":actualkey,"water":g.w,"energy":g.e,"coarse":i,
                    "actualDrySoilReserve":u.cells[i+1].ra,"actualDrySoilWater":u.cells[i+1].rb}));
            }
        }
        new
    }
}
pub(crate) fn r308_begin(u:&mut Universe){u.test_grains.r308_active=true;}
pub(crate) fn r308_report(u:&Universe)->serde_json::Value{
    let k=&u.test_grains;
    assert_eq!(k.r308_new_pass,k.r308_paid);
    serde_json::json!({"actualLocalDryRolls":k.r308_rolls,"oldLocalPassCountCounterfactual":k.r308_old_pass,
        "actualNewLocalPass":k.r308_new_pass,"actualPaidDrySettlement":k.r308_paid,
        "actualChangedAdmittedRoll":k.r308_changed,"actualExamples":k.r308_examples})
}
pub(crate) fn r308_bank_snapshot(u:&Universe,day:u32)->serde_json::Value{
    use sha2::{Digest,Sha256};
    let k=&u.test_grains;
    assert!(k.micro.is_empty(),"current genuine reduced-volume regime remains grain/husk only");
    let grains=k.grains.iter().map(|(&(x,y),g)|(x,y,g.born,g.w,g.e)).collect::<Vec<_>>();
    let husks=k.husks.iter().map(|(&(x,y),h)|(x,y,h.q,h.w)).collect::<Vec<_>>();
    let (words,totals)=botany::r308_actual_bank(&grains,&husks,u.width as usize,u.height as usize);
    assert_eq!(totals,k.totals());assert_eq!(totals.1%4,0);
    let hash=format!("{:x}",Sha256::digest(words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()));
    let row=if matches!(day,0|7|14|28|56) {
        serde_json::json!({"actualQuarterWords":words,"actualLegacySharedBed":u.shared_bed_checkpoint()})
    }else{serde_json::Value::Null};
    serde_json::json!({"day":day,"tick":u.simulation_ticks,"width":u.width,"height":u.height,
        "actualGrains":grains.len(),"actualHuskSlots":husks.len(),"actualLayerWater":totals.0,"actualLayerQ":totals.1,
        "actualPhysicalCheckpointSHA":hash,"selectedActualSnapshot":row})
}
