// Static research observation to place immediately before original
// if y+1>=h || t.positions[i+1]!=Some(parent) || below!=Plant return.
// Current original true-parent gate remains unchanged. Only actual already
// funded, real four-free-subslot offers reach this observation.
if k.r306_physical_order && y+1<h && u.cells[i+1].species==Species::Plant {
    let same_stamp=u.birth[i]!=0&&u.birth[i]==u.birth[i+1];
    let same_owner=t.positions[i+1]==Some(parent);
    let slot=2*usize::from(same_stamp)+usize::from(same_owner);
    k.r306_offer_scope_counts[slot]+=1;
    if same_stamp!=same_owner && k.r306_offer_scope_examples.len()<8 {
        k.r306_offer_scope_examples.push(serde_json::json!({
             "tick":tick,"head":i,"below":i+1,
             "headStamp":u.birth[i],"belowStamp":u.birth[i+1],
             "actualParent":parent,"actualBelowOwner":t.positions[i+1],
             "parentParts":t.records[parent].parts,
             "sameStamp":same_stamp,"sameActualOwner":same_owner
        }));
    }
}
