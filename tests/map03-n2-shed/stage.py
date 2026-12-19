"""Single isolated intervention; runtime selection is in the generated test harness only."""
from pathlib import Path
def change(p,old,new):
 p=Path(p);s=p.read_text();assert s.count(old)==1,(p,old,s.count(old));p.write_text(s.replace(old,new))
l='crate/src/lib.rs';p='crate/src/species.rs';h='crate/src/lifetime/n2_native.rs';r='crate/src/lifetime/n2_route.rs'
change(l,'    test_shared_bed: bool,','    test_shared_bed: bool,\n    #[cfg(test)] test_n2_shed:bool,')
change(l,'#[cfg(test)] test_shared_bed:false,','#[cfg(test)] test_shared_bed:false,\n            #[cfg(test)] test_n2_shed:false,')
# Only the ordinary update_seed, AFTER existing shared parking and after read-only vanilla route probe.
old='    if loose && api.get(0,-1).species==Species::Water {'
change(p,old,'''    #[cfg(test)]
    if enabled && cell.species==Species::Seed && below==Species::Plant && api.get(0,2).species==Species::Plant {
        let left=api.get(-1,0).species==Species::Empty && api.get(-1,1).species==Species::Empty;
        let right=api.get(1,0).species==Species::Empty && api.get(1,1).species==Species::Empty;
        if left||right {
            let src=api.universe.get_index(api.x,api.y);
            let dx=if left && (!right || (api.x+api.y+i32::from(api.universe.birth[src]))%2==0){-1}else{1};
            crate::lifetime::n2_route::site_event(api.universe,src,dx);
            if api.universe.test_n2_shed {api.move_to(dx,1,cell,true);return;}
        }
    }
'''+old)
with Path(r).open('a') as f:f.write(Path('tests/map03-n2-shed/observer.rs').read_text())
change(h,'u.test_shared_bed=true;','u.test_shared_bed=true;u.test_n2_shed=env::var("N2_POLICY").unwrap()=="candidate";')
change(h,'    let init=u.ecology_water_ledger();','''    parity(&u,&shadow);assert_eq!(u.life_trial,shadow.life_trial);
    let initial_stats=u.ecology_stats();
    let mut monitoring:BTreeMap<usize,(usize,Option<Value>)>=BTreeMap::new();
    let init=u.ecology_water_ledger();''')
# Never change original outcome.json (full baseline parity archive). Daily extras emitted separately below.
change(h,'let mut days=vec![];','let mut days=vec![];let mut material=vec![];')
change(h,'        last=tr.records.len();','''        // Fixed-ID live custody sampled after every complete native tick. The cache is only an index hint;
        // on a miss check real bank or real grid identity. No inference from cell colour.
        for &id in emit.keys(){
            let rec=&tr.records[id];if rec.finish.is_some(){continue;}
            let row=monitoring.entry(id).or_insert((rec.n2_site,None));
            if row.1.is_some(){continue;}
            let (idx,parked)=if tr.positions[row.0]==Some(id){(row.0,false)}else{
                let cached=row.0;let (x,y)=(cached/n,cached%n);
                let local=(-1i32..=1).flat_map(|dx|(-1i32..=1).map(move|dy|(dx,dy))).find_map(|(dx,dy)|{
                    let (a,b)=(x as i32+dx,y as i32+dy); if a<0||b<0||a>=n as i32||b>=n as i32{return None;}
                    let k=a as usize*n+b as usize;(tr.positions[k]==Some(id)).then_some(k)});
                if let Some(k)=local{(k,false)}else if let Some((k,_,_))=u.shared_bed.n2_slots().into_iter().find(|&(_,v,_)|v==Some(id)){(k,true)}
                else{(tr.positions.iter().position(|&v|v==Some(id)).expect("live seed absent"),false)}
            };
            row.0=idx;
            if idx%n+1<n && bed(&u,idx+1){row.1=Some(json!({"tick":now,"age":now-rec.birth,"x":idx/n,"y":idx%n,"parked":parked,"bed":u.cells[idx+1].species}));}
        }
        last=tr.records.len();''')
change(h,'            days.push(json!','''            material.push(json!({"tick":now,"stats":u.ecology_stats(),"water":u.ecology_water_ledger(),
             "identity_records":tr.records.len(),"species":u.cells.iter().fold([0u32;32],|mut a,c|{a[c.species as usize]+=1;a}).to_vec()}));
            days.push(json!''')
change(h,'    fs::write("route.json",','''    fs::write("shed.json",serde_json::to_vec(&json!({"initial_stats":initial_stats,"material":material,
        "first_tick_end_bed_by_id":monitoring.into_iter().map(|(id,(_,v))|(id,v)).collect::<BTreeMap<_,_>>(),
        "move_witness":crate::lifetime::n2_route::move_data()})).unwrap()).unwrap();
    fs::write("route.json",''')
with Path(h).open('a') as f:f.write(Path('tests/map03-n2-shed/micro.rs').read_text())
