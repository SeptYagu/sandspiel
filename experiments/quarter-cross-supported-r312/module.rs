
pub(crate) fn r312_begin(u:&mut Universe){u.test_grains.r312_cross_support=true;}
pub(crate) fn r312_report(u:&Universe)->serde_json::Value{
    let k=&u.test_grains;
    serde_json::json!({"actualCrossSupportedPayments":k.r312_cross_paid,"actualSoleMotherAlternativeRejected":k.r312_sole_rejected})
}
