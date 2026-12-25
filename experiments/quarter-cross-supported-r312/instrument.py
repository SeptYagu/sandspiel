from pathlib import Path
import sys
src=Path(sys.argv[1]);lab=Path(sys.argv[2]);k=src/'lifetime/seed_grains_r70/mod.rs';f=src/'lifetime/stock_hundred_planted_r210.rs';g=src/'lifetime/seed_grains_r70/guards.rs'
def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(p,a,t.count(a));p.write_text(t.replace(a,b))
ch(k,'pub(crate) struct Kernel {','pub(crate) struct Kernel {\n    r312_cross_support:bool,r312_cross_paid:Vec<serde_json::Value>,r312_sole_rejected:u64,')
ch(k,'    if y+1>=h||t.positions[i+1]!=Some(parent)||u.cells[i+1].species!=Species::Plant {return false;}',
'''    if y+1>=h||u.cells[i+1].species!=Species::Plant{return false;}
    let different=t.positions[i+1]!=Some(parent);
    if different&&!k.r312_cross_support{return false;}
    if different&&t.records[parent].parts[0]<=1{k.r312_sole_rejected+=1;return false;}
    // Independent true mother proof: physical support may be another living
    // plant, but no identity or material is borrowed from that neighboring parent.
    let actual_cross=if different {
        let other=t.positions[i+1].expect("actual adjacent other plant has identity");
        assert_ne!(other,parent);
        Some((other,t.records[other].clone(),t.records[parent].parts,u.cells[i+1],u.birth[i+1],u.temperatures[i+1],u.rng.position))
    }else{None};''')
ch(k,'    lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);\n    true',
'''    if let Some((other,other_before,parent_before,below,born,heat,rng))=actual_cross {
        let parent_after=t.records[parent].parts;
        assert_eq!(parent_before[0],parent_after[0]+1);assert!(parent_after[0]>0);
        assert!(t.records[parent].finish.is_none());assert_eq!(t.positions[i+1],Some(other));
        assert_eq!(t.records[other],other_before);
        assert_eq!((u.cells[i+1],u.birth[i+1],u.temperatures[i+1]),(below,born,heat));
        assert_eq!(u.rng.position,rng);
        for id in ids.iter().copied(){assert_eq!(t.records[id].parent,Some(parent));assert_ne!(t.records[id].parent,Some(other));}
        k.r312_cross_paid.push(serde_json::json!({"actualTick":tick,"head":i,"actualParent":parent,"actualBelowOtherParent":other,
            "actualParentBeforeParts":parent_before,"actualParentAfterParts":parent_after,"actualFourChildren":ids,
            "actualHeadWNE":[w,n,e],"actualChildWater":funded_w,"actualChildEnergy":share,"actualResidualWater":residual,"actualUnusedEnergy":unused,
            "actualBelowBefore":below,"actualBelowAfter":u.cells[i+1],"actualBelowBirthStamp":born,"actualBelowHeat":heat,"actualRngUnchanged":true}));
    }
    lifecycle::clear(u,i);u.cells[i]=EMPTY_CELL;u.marks.write(i);
    true''')
ch(f,'packet::r308_begin(&mut s.u);','packet::r308_begin(&mut s.u);packet::r312_begin(&mut s.u);')
ch(f,'"r308":packet::r308_report(&s.u),','"r312":packet::r312_report(&s.u),"r308":packet::r308_report(&s.u),')
with k.open('a')as o:o.write((lab/'module.rs').read_text())
with g.open('a')as o:o.write((lab/'guard.rs').read_text())
