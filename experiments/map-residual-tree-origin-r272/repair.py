from pathlib import Path
p=Path('crate/src/lifetime.rs');s=p.read_text()
def edit(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
edit('''#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(Serialize,Deserialize)]
pub(super) struct Individual {''','''// A real residual woody organ can physically emit a seed after its
// own whole tree's last viable root/stem is gone. Keep its source separate
// from normal whole-parent offspring, founders, and natural arrivals.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct ResidualTreeOrigin {
    owner:usize,source:usize,destination:usize,source_cell:Cell,
    source_temperature:i16,source_birth_stamp:u16,whole_finish:(u32,Outcome),
    source_owner_parts:[usize;3],
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(Serialize,Deserialize)]
pub(super) struct Individual {''')
edit('''    pub(super) parent: Option<usize>,
    arrival: bool,''','''    pub(super) parent: Option<usize>,
    arrival: bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    residual_tree_origin:Option<ResidualTreeOrigin>,''')
edit('''Self {endpoint:None,species:organism(species),parent,arrival:false,birth,finish:None,last_brood:None,matured:false,parts:[0;3]}''','''Self {endpoint:None,species:organism(species),parent,arrival:false,residual_tree_origin:None,birth,finish:None,last_brood:None,matured:false,parts:[0;3]}''')
edit('''    fn living(&self)->bool {''','''    fn ordinary_founder(&self)->bool { !self.arrival&&self.parent.is_none()&&self.residual_tree_origin.is_none() }
    fn living(&self)->bool {''')
edit('''self.records.iter().filter(|a|!a.arrival && a.parent.is_none() && a.species==s && a.finish.is_none()).count()''','''self.records.iter().filter(|a|a.ordinary_founder() && a.species==s && a.finish.is_none()).count()''')
edit('''            if let Some(parent)=record.parent {''','''            if let Some(origin)=&record.residual_tree_origin {
                assert_eq!(record.species,TreeSeed);
                assert!(record.parent.is_none()&&!record.arrival&&!record.ordinary_founder());
                assert!(origin.owner<id&&origin.source<u.cells.len()&&origin.destination<u.cells.len());
                assert_eq!(origin.source_cell.species,Species::TreeLeaf);
                assert!(origin.source_owner_parts[0]>0&&(origin.source_owner_parts[1]==0||origin.source_owner_parts[2]==0));
                assert!(botany::water(origin.source_cell.rb)>=2&&botany::nutrient(origin.source_cell.rb)>=2);
                let whole=&self.records[origin.owner];
                assert_eq!(whole.species,TreeStem);
                assert_eq!(whole.finish,Some(origin.whole_finish));
                assert!(whole.birth<=record.birth&&origin.whole_finish.0<record.birth);
            }
            if let Some(parent)=record.parent {''')
edit('''        if independent {t.offspring(i,j,role,u.simulation_ticks);}
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}''','''        if independent {
            let owner=t.positions[i].expect("missing tissue parent");
            let whole=&t.records[owner];let now=u.simulation_ticks;
            // Only the actual woody-leaf seed emission from a previously
            // ended whole tree gets this explicitly non-founder origin.
            // Ordinary parent links still face the exact old strict audit.
            let residual=if role==TreeSeed&&u.cells[i].species==Species::TreeLeaf&&whole.species==TreeStem {
                match whole.finish {
                    Some(finish) if finish.0<now=>Some(ResidualTreeOrigin{
                        owner,source:i,destination:j,source_cell:u.cells[i],source_temperature:u.temperatures[i],
                        source_birth_stamp:u.birth[i],whole_finish:finish,source_owner_parts:whole.parts,
                    }),
                    _=>None,
                }
            }else{None};
            if let Some(origin)=residual {
                assert!(origin.source_owner_parts[0]>0&&(origin.source_owner_parts[1]==0||origin.source_owner_parts[2]==0));
                assert_eq!(u.cells[j].species,Species::Empty);
                assert!(botany::water(origin.source_cell.rb)>=2&&botany::nutrient(origin.source_cell.rb)>=2);
                t.register(j,role,now,None);
                t.records.last_mut().unwrap().residual_tree_origin=Some(origin);
            }else{t.offspring(i,j,role,now);}
        }
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}''')
# The game is unchanged; only this #[cfg(test)] source and test-specific native readout.
with open('crate/src/lifetime/r272_origin_guard.rs','r')as f:guard=f.read()
s+='\n'+guard
p.write_text(s)
n=Path('crate/src/lifetime/wet_bank_meadow_0123.rs');v=n.read_text();a='''    println!("WET_BANK_NATIVE_CLOSED''';i=v.index(a);assert v.count(a)==1
v=v[:i]+'''    let residuals:Vec<_>=t.records.iter().enumerate().filter_map(|(id,r)|r.residual_tree_origin.as_ref().map(|origin|{
        let children:Vec<_>=t.records.iter().enumerate().filter_map(|(j,c)|(c.parent==Some(id)).then_some((j,c.birth,c.finish))).collect();
        assert_eq!(r.species,TreeSeed);assert!(!r.ordinary_founder()&&!r.arrival&&r.parent.is_none());
        assert_eq!(t.records[origin.owner].finish,Some(origin.whole_finish));
        if let Some((tick,Outcome::Germinated))=r.finish {assert_eq!(children.len(),1);assert_eq!(children[0].1,tick);}else{assert!(children.is_empty());}
        serde_json::json!({"id":id,"seedRecord":r,"origin":origin,"wholeParentAtEnd":t.records[origin.owner],"children":children})
    })).collect();
    println!("R272_TYPED_RESIDUAL_ORIGINS {}",serde_json::json!(residuals));
'''+v[i:];n.write_text(v)
