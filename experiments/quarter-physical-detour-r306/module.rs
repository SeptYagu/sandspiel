// Research-only verification of the production-compatible physical selector.
// Observer g.id is used only to reconstruct the exact historical comparator,
// never as an input to the new ordering.
impl Kernel{
    fn r306_detour_order(&mut self,u:&Universe,old:Pos,g:Grain,diag:[Option<usize>;2])->([usize;2],Option<(Pos,u64)>){
        let former=if (g.id+(u.simulation_ticks/8)as usize)%2==0{[0,1]}else{[1,0]};
        if !self.r306_physical_order{return(former,None);}
        let actual=botany::quarter_diagonal_order(g.born,u.simulation_ticks,old.0,old.1);
        let legal=diag.map(|x|x.map(|x|(x,old.1+1)).filter(|&p|Self::air(u,p)&&Self::air(u,(p.0,old.1))&&!self.occupied(&p)));
        if legal[0].is_some()&&legal[1].is_some(){
            self.r306_both_legal+=1;
            if actual!=former{
                // Both checked actual slots therefore the old selected
                // point differs. The real phase code will commit the new.
                return(actual,Some((legal[former[0]].unwrap(),u.rng.position)));
            }
        }
        (actual,None)
    }
    fn r306_real_move(&mut self,u:&Universe,old:Pos,g:Grain,new:Pos,former:Pos,old_rng:u64){
        assert_ne!(new,former);
        assert_eq!(self.grains.get(&new),Some(&g));
        assert!(!self.grains.contains_key(&old));
        assert_eq!(u.rng.position,old_rng);
        assert_eq!((new.1,former.1),(old.1+1,old.1+1));
        assert_eq!(new.0.abs_diff(old.0),1);assert_eq!(former.0.abs_diff(old.0),1);
        self.r306_different_moves+=1;
        if self.r306_examples.len()<8{
            self.r306_examples.push(serde_json::json!({
                "tick":u.simulation_ticks,"actualGrain":g.id,
                "actualBorn":g.born,"from":old,"oldPhysicalChoice":former,
                "actualNewMove":new,"sameWater":g.w,"sameEnergy":g.e,
                "rngUnchanged":true
            }));
        }
    }
}
pub(crate) fn r306_begin(u:&mut Universe){u.test_grains.r306_physical_order=true;}
pub(crate) fn r306_report(u:&Universe)->serde_json::Value{
    let k=&u.test_grains;
    serde_json::json!({"actualBothDiagonalSlotsLegal":k.r306_both_legal,
                      "actualDifferentCommittedPhysicalMoves":k.r306_different_moves,
                      "actualExamples":k.r306_examples,"actualOfferSameStampOwnerGroups":k.r306_offer_scope_counts,"actualOfferWithoutBelowPlant":k.r306_offer_no_below,"actualOfferStampOwnerMismatchExamples":k.r306_offer_scope_examples})
}
