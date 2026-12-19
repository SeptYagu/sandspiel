"""Read-only after the frozen native stages; generated instrumentation only, in Actions."""
from pathlib import Path
def sub(p,a,b):
 p=Path(p);s=p.read_text();assert s.count(a)==1,(p,a);p.write_text(s.replace(a,b))
r='crate/src/lifetime/n2_route.rs'
f='crate/src/lifetime/n2_native.rs'
with Path(r).open('a') as out: out.write(Path('tests/map03-n2-gap/observer.rs').read_text())
sub(r,'let key=if loose&&up==Water','gap(u,i,id.unwrap(),b);\n let key=if loose&&up==Water')
# Read grid AND any parked/detached identity, without taking ownership.
bank='crate/src/shared_bed.rs'
sub(bank,'impl Bank{','''impl Bank{
    #[cfg(test)] pub(crate) fn n2_slots(&self)->Vec<(usize,Option<usize>,Species)> {
        self.slots.iter().map(|(&i,q)|(i,q.id,q.cell.species)).collect()
    }''')
sub(f,'parity(&u,&shadow);','parity(&u,&shadow);assert_eq!(u.shared_bed.n2_slots(),shadow.shared_bed.n2_slots());')
sub(f,'    fs::write("route.json",','''    let slots=u.shared_bed.n2_slots();
    let terminal=emit.keys().map(|&id|{
        let a=&tr.records[id];
        let grid=tr.positions.iter().enumerate().filter_map(|(i,&v)|(v==Some(id)).then_some((i/n,i%n))).collect::<Vec<_>>();
        let parked=slots.iter().filter_map(|&(i,q,s)|(q==Some(id)).then_some((i/n,i%n,s))).collect::<Vec<_>>();
        let end=a.endpoint.map(|(i,c,_)|(i/n,i%n,c.species));
        serde_json::json!({"id":id,"grid":grid,"parked":parked,"endpoint":end})
    }).collect::<Vec<_>>();
    fs::write("gap.json",serde_json::to_vec(&json!({"runs":crate::lifetime::n2_route::gaps(),"terminal":terminal})).unwrap()).unwrap();
    fs::write("route.json",''')
