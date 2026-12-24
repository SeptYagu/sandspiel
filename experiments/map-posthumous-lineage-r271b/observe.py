from pathlib import Path
p=Path('crate/src/lifetime.rs');s=p.read_text()
def edit(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
edit('''    fn register(&mut self,i:usize,role:Species,tick:u32,parent:Option<usize>) {
        let id=self.records.len();''','''    fn register(&mut self,i:usize,role:Species,tick:u32,parent:Option<usize>) {
        if let Some(id)=parent {
            let mother=&self.records[id];
            if mother.birth>tick||mother.finish.is_some_and(|end|end.0<tick){
                let sites:Vec<_>=self.positions.iter().enumerate().filter_map(|(j,p)|(*p==Some(id)).then_some(j)).collect();
                eprintln!("R271_REGISTER {}",serde_json::json!({"child":self.records.len(),"childRole":role as u8,"destination":i,"tick":tick,"parent":id,"parentRecord":mother,"remainingOwnSites":sites}));
            }
        }
        let id=self.records.len();''')
edit('''        if independent {t.offspring(i,j,role,u.simulation_ticks);}
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}''','''        if independent {
            let parent=t.positions[i].expect("missing tissue parent");
            let record=&t.records[parent];
            let now=u.simulation_ticks;
            if record.birth>now||record.finish.is_some_and(|end|end.0<now){
                let h=u.height as usize;let len=u.cells.len();
                let edges=|k:usize|[(k%h+1<h).then_some(k+1),k.checked_sub(h),(k+h<len).then_some(k+h),if k%h>0{Some(k-1)}else{None}];
                let mut roles=std::collections::BTreeMap::<usize,[usize;3]>::new();let mut supports=Vec::new();let mut seen=std::collections::BTreeSet::new();let mut queue=std::collections::VecDeque::new();
                if woodland::tissue(u.cells[i].species){seen.insert(i);queue.push_back(i);}
                while let Some(k)=queue.pop_front(){
                    let c=u.cells[k];let who=t.positions[k].expect("actual connected tissue identity");
                    let ds=roles.entry(who).or_default();ds[0]+=1;ds[1]+=usize::from(c.species==Species::TreeRoot);ds[2]+=usize::from(c.species==Species::TreeStem);
                    for q in edges(k).iter().flatten().copied(){
                        let bed=u.cells[q];
                        if c.species==Species::TreeRoot&&matches!(bed.species,Species::Soil|Species::Organic){
                            supports.push(serde_json::json!({"owner":who,"root":k,"soil":q,"cell":bed,"temperature":u.temperatures[q]}));
                        }
                        if woodland::tissue(bed.species)&&seen.insert(q){queue.push_back(q);}
                    }
                }
                eprintln!("R271_INDEPENDENT_GROW {}",serde_json::json!({"tick":u.simulation_ticks,"parent":parent,"parentRecord":record,"source":i,"destination":j,"sourceCell":u.cells[i],"sourceTemperature":u.temperatures[i],"sourceBirthStamp":u.birth[i],"destinationBefore":u.cells[j],"childRole":role as u8,"connectedActualOwners":roles,"actualRootSoilNeighbors":supports}));
            }
            t.offspring(i,j,role,u.simulation_ticks);
        }
        else {t.attach(t.positions[i].expect("missing tissue parent"),j,role);}''')
edit('''                assert!(p.birth<=record.birth && p.finish.map_or(true,|end|end.0>=record.birth));''','''                assert!(p.birth<=record.birth && p.finish.map_or(true,|end|end.0>=record.birth),"R271 strict parent lineage tick {}, child id {} {:?}, parent id {} {:?}",u.simulation_ticks,id,record,parent,p);''')
p.write_text(s)
