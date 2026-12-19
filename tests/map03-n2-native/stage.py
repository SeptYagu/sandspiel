"""Stage a test-only observer against the unchanged pinned game crate in the CI checkout."""
from pathlib import Path
import shutil
def sub(path,old,new):
    p=Path(path);s=p.read_text();assert s.count(old)==1,(path,old);p.write_text(s.replace(old,new))
f='crate/src/lifetime.rs'
sub(f,'mod satiety;','mod satiety;\nmod n2_native;')
sub(f,'    endpoint: Option<(usize,Cell,i16)>,','    #[serde(default)] n2_site:usize,\n    #[serde(default)] n2_contacts:Vec<(usize,u32)>,\n    endpoint: Option<(usize,Cell,i16)>,')
sub(f,'Self {endpoint:None,species:organism(species)', 'Self {n2_site:0,n2_contacts:vec![],endpoint:None,species:organism(species)')
sub(f,'self.attach(id,i,role);\n    }','self.records[id].n2_site=i;\n        self.attach(id,i,role);\n    }')
# Observe the actual native decision, before the RNG draw or bed-resource subtraction.
sub('crate/src/botany.rs','                if substrate&&u.temperatures[j]>0&&u.rng.gen_range(',
'''                #[cfg(test)]
                if substrate && u.temperatures[j]>0 { super::lifetime::n2_contact(u,i); }
                if substrate&&u.temperatures[j]>0&&u.rng.gen_range(''')
with Path(f).open('a') as out: out.write('''
pub(super) fn n2_contact(u:&mut Universe,i:usize){
    if let Some(t)=&mut u.life_trial {
        let id=t.positions[i].expect("eligible seed without native ID");
        let a=&mut t.records[id];assert_eq!(a.species,Seed);
        if !a.n2_contacts.iter().any(|&(p,_)|p==i){a.n2_contacts.push((i,u.simulation_ticks));}
    }
}
''')
shutil.copyfile('tests/map03-n2-native/n2_native.rs','crate/src/lifetime/n2_native.rs')
