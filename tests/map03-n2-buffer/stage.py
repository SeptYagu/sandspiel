"""Stage one fixed, non-shipping Grass conservation factor after exact historical slip."""
from pathlib import Path as P
def change(p,old,new):
 p=P(p); s=p.read_text(); assert s.count(old)==1,(p,old,s.count(old)); p.write_text(s.replace(old,new))
l='crate/src/lib.rs';b='crate/src/botany.rs';h='crate/src/lifetime/n2_native.rs'
change(l,'#[cfg(test)] test_n2_shed:bool,','''#[cfg(test)] test_n2_shed:bool,
    #[cfg(test)] test_n2_buffer:bool,
    #[cfg(test)] n2_coupon:std::collections::BTreeMap<usize,(u16,u8)>,
    #[cfg(test)] n2_cost_audit:[u64;5],''')
change(l,'#[cfg(test)] test_n2_shed:false,','''#[cfg(test)] test_n2_shed:false,
            #[cfg(test)] test_n2_buffer:false,
            #[cfg(test)] n2_coupon:Default::default(),
            #[cfg(test)] n2_cost_audit:[0;5],''')
# No lifecycle-IDs/observer, RNG, water or competition inside the rule.
change(b,'pub fn step_cell(u:', '''#[cfg(test)]
pub(crate) fn n2_charge(u:&mut Universe,i:usize,stamp:u16,reserve:u8,band:bool,cost:u8)->u8 {
    if !u.test_n2_buffer{return cost;}
    if !band || !(2..=36).contains(&reserve) || cost>1 {
        u.n2_coupon.remove(&i);
        u.n2_cost_audit[3]+=cost as u64;
        if reserve==1 {u.n2_cost_audit[4]+=cost as u64;}
        return cost;
    }
    let redeem=u.n2_coupon.get(&i)==Some(&(stamp,reserve));
    if !redeem {u.n2_coupon.remove(&i);}
    if cost==0{return 0;}
    u.n2_cost_audit[0]+=1;
    if redeem {u.n2_coupon.remove(&i);u.n2_cost_audit[2]+=1;0}
    else {u.n2_coupon.insert(i,(stamp,reserve-1));u.n2_cost_audit[1]+=1;cost}
}

pub fn step_cell(u:''')
# Target ONLY the first subtraction (Grass; fungal debit is a separate occurrence).
change(b,'else{maintenance};\n            let mut e=c.ra.min(100).saturating_sub(maintenance);',
'''else{maintenance};
            #[cfg(test)]
            let maintenance={let stamp=u.birth[i];n2_charge(u,i,stamp,c.ra,generous&&matches!(stage,Stage::Mature)&&suitable&&a==0,maintenance)};
            let mut e=c.ra.min(100).saturating_sub(maintenance);''')
change(h,'u.test_n2_shed=env::var("N2_POLICY").unwrap()=="candidate";',
'u.test_n2_shed=env::var("N2_POLICY").unwrap()=="candidate";u.test_n2_buffer=env::var("N2_BUFFER").as_deref()==Ok("1");')
change(h,'    assert!(u.cells==v.cells);','    assert_eq!(u.n2_coupon,v.n2_coupon);assert_eq!(u.n2_cost_audit,v.n2_cost_audit);\n    assert!(u.cells==v.cells);')
change(h,'    fs::write("shed.json",','''    assert_eq!(u.n2_cost_audit[0],u.n2_cost_audit[1]+u.n2_cost_audit[2]);assert!(u.n2_cost_audit[2]<=u.n2_cost_audit[1]);
    fs::write("budget.json",serde_json::to_vec(&u.n2_cost_audit.to_vec()).unwrap()).unwrap();
    fs::write("shed.json",''')
with P(h).open('a') as f:f.write(P('tests/map03-n2-buffer/micro.rs').read_text())
