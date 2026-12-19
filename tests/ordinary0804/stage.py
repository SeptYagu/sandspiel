from pathlib import Path as P
import shutil
def change(p,old,new):
 p=P(p);s=p.read_text();assert s.count(old)==1,(p,old,s.count(old));p.write_text(s.replace(old,new))
l='crate/src/lib.rs';b='crate/src/botany.rs';h='crate/src/lifetime.rs'
change(l,'    test_shared_bed: bool,','''    test_shared_bed: bool,
    #[cfg(test)] test_n2_buffer:bool,
    #[cfg(test)] n2_coupon:std::collections::BTreeMap<usize,(u16,u8)>,
    #[cfg(test)] n2_cost_audit:[u64;5],''')
change(l,'#[cfg(test)] test_shared_bed:false,','''#[cfg(test)] test_shared_bed:false,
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

change(h,'mod satiety;', 'mod satiety;\nmod ordinary0804;')
change(h,'    endpoint: Option<(usize,Cell,i16)>,','    #[serde(default)] ordinary_site:usize,\n    #[serde(default)] contact:u8,\n    endpoint: Option<(usize,Cell,i16)>,')
change(h,'Self {endpoint:None,species:organism(species)', 'Self {ordinary_site:0,contact:0,endpoint:None,species:organism(species)')
change(h,'self.attach(id,i,role);\n    }','self.records[id].ordinary_site=i;\n        self.attach(id,i,role);\n    }')
change(b,'            if suitable&&y+1<h&&super::sprout::cover_blocker(u,i,y)==0 {','''            #[cfg(test)] if y+1<h{super::lifetime::ordinary_contact(u,i,false);}
            if suitable&&y+1<h&&super::sprout::cover_blocker(u,i,y)==0 {''')
change(b,'                if substrate&&u.temperatures[j]>0&&u.rng.gen_range(','''                #[cfg(test)] if substrate&&u.temperatures[j]>0 {super::lifetime::ordinary_contact(u,i,true);}
                if substrate&&u.temperatures[j]>0&&u.rng.gen_range(''')
with P(h).open('a') as out:out.write('''
pub(super) fn ordinary_contact(u:&mut Universe,i:usize,eligible:bool){
    let k=match u.cells[i+1].species{Species::Soil=>1,Species::Organic=>2,_=>return};
    if let Some(t)=&mut u.life_trial{let id=t.positions[i].expect("seed missing identity");
        assert_eq!(t.records[id].species,Seed);t.records[id].contact|=if eligible{k<<2}else{k};}
}
''')
shutil.copyfile('tests/ordinary0804/probe.rs','crate/src/lifetime/ordinary0804.rs')
with P('crate/src/lifetime/ordinary0804.rs').open('a') as f:f.write(P('tests/ordinary0804/micro.rs').read_text())
