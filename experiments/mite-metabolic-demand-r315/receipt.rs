
#[cfg(test)]
pub(crate) fn life_mite_discount(u:&mut Universe,i:usize,before:Cell,old_cost:u8,new_cost:u8,phase:u32,stride:u32,t:i16){
    if old_cost==new_cost{return;}
    assert_eq!(old_cost,new_cost+1);
    let now=u.cells[i];assert_eq!(now.species,Species::Mite);
    assert_eq!(now.rb,before.rb);
    assert_eq!(now.ra,before.ra.saturating_sub(new_cost));
    assert!(water(before.rb)>0&&(super::super::botany::TEMP_MIN..=super::super::botany::TEMP_MAX).contains(&t));
    assert_eq!(phase%stride,0);assert_eq!((phase/stride)%2,0);
    let old_debit=before.ra.min(old_cost);let actual=before.ra.min(new_cost);assert_eq!(before.ra-now.ra,actual);
    if let Some(id)=founder(u,i){
        let tick=u.simulation_ticks;
        let screen=u.habitat.mite_window_observer.as_mut().unwrap();
        let a=screen.accounts.get_mut(&id).unwrap();
        a.discounted_payments+=1;
        a.discounted_actual_debit+=u64::from(actual);
        a.discounted_same_state_counterfactual_debit+=u64::from(old_debit);
        screen.mite_discount_rows.push(json!({"parent":id,"tick":tick,"slot":i,
            "temperature":t,"paidPhase":phase,"stride":stride,"before":res(before),"after":res(now),
            "oldPolicyCounterfactualDebit":old_debit,"actualDebit":actual}));
    }
}
