"""Exact native-only historical quarter transport on current research tree.
No product/default, compiler or native execution below.
"""
from pathlib import Path
import shutil,sys

def ch(p,a,b):
 t=p.read_text();assert t.count(a)==1,(str(p),a,t.count(a));p.write_text(t.replace(a,b))

def integrate(src,history):
 botany=src/'botany.rs';lib=src/'lib.rs';fauna=src/'fauna.rs';life=src/'lifetime.rs';native=src/'lifetime/stock_hundred_planted_r210.rs'
 src_kernel=history/'seed_grains_r70'
 target=src/'lifetime/seed_grains_r70'
 assert not target.exists()
 shutil.copytree(src_kernel,target)
 k=target/'mod.rs'
 ch(lib,'    life_trial: Option<lifetime::Trial>,','    life_trial: Option<lifetime::Trial>,\n    #[cfg(test)] test_grains:lifetime::seed_grains_r70::Kernel,')
 ch(lib,'            life_trial: None,','            life_trial: None,\n            #[cfg(test)] test_grains:Default::default(),')
 ch(lib,'            shared_bed::step(self);','            #[cfg(test)] lifetime::seed_grains_r70::step(self);\n            shared_bed::step(self);')
 ch(life,'mod checkpoint;','mod checkpoint;\npub(crate) mod seed_grains_r70;')
 ch(life,'        super::shared_bed::audit_life(u,&mut owned);','        super::shared_bed::audit_life(u,&mut owned);\n        seed_grains_r70::audit(u,&mut owned);')
 # Only place paid quarter groups after the ordinary open cap. Existing real
 # chute releases an intact whole Seed and still emits its own actual whole Seed.
 ch(botany,'            if suitable && lit && matches!(stage,Stage::Mature) && e>=12 && y>0 && y+1<h &&','''            #[cfg(test)]
            let r300_open_terminal=y>0&&matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas);
            if suitable && lit && matches!(stage,Stage::Mature) && e>=12 && y>0 && y+1<h &&''')
 # Preserve historical R261 ordering: actual schedule and physically open
 # cap are checked before logging real quarter occupancy; new mutable crown
 # route is called only after that pure occupation decision.
 guard='''
                        {
                            #[cfg(test)] { !r300_open_terminal||!super::lifetime::seed_grains_r70::blocks_terminal_from_fresh_compact(u,i-1) }
                            #[cfg(not(test))] { true }
                        }'''
 original='(x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0'
 ch(botany,original+'\n                    }',original+' &&'+guard+'\n                    }')
 ch(botany,original+' && ripe_head_open(u,i,x,e,a,n)',original+' &&'+guard+' && ripe_head_open(u,i,x,e,a,n)')
 ch(botany,'''                #[cfg(test)]
                super::lifetime::seed_head(u,i);''','''                #[cfg(test)]
                if r300_open_terminal&&super::lifetime::seed_grains_r70::offer(u,i,a,n,e){return;}
                #[cfg(test)]
                super::lifetime::seed_head(u,i);''')
 ch(botany,'let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);','''let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|{
                    if u.cells[j].species!=Species::Empty{return false;}
                    #[cfg(test)] if super::lifetime::seed_grains_r70::blocks_whole(u,j){return false;}
                    true
                });''')
 with botany.open('a')as f:f.write('''
// Tester reuses the exact retained production-side funding helper. This
// projection exposes its values to the native quarter bank only, not an API.
#[cfg(test)]
pub(super) fn r300_funding(w:u8,n:u8,e:u8,tick:u32,index:usize)->Option<([u8;4],[u8;4],u8,u8)>{
    seed_packet_payment::funded_quarter_packet(w,n,e,tick,index).map(|v|(v.water,v.energy,v.residual_water,v.unused_energy))
}
''')
 tail='''    }
    if water(u.cells[i].rb)<2 {'''
 ch(fauna,tail,'''        #[cfg(test)]
        if c.species==Species::Mite&&u.test_grains.enabled {
            for (dx,dy) in adjacent() {
                if let Some(j)=index(u,x+dx,y+dy) {
                    if crate::lifetime::seed_grains_r70::autonomous_bite(u,i,j) {return;}
                }
            }
        }
    }
    if water(u.cells[i].rb)<2 {''')
 # Preserve historical guards/fixtures and modes. The ordinary R300 world
 # requests exactly the currently retained helper's equal physical policy.
 ch(k,'    r261_on:bool,','    r300_use_retained:bool,r300_paid:Vec<(u32,usize,usize,u8,u8,u8,[usize;4],[u8;4],[u8;4],u8,u8)>,r300_bites:Vec<[u64;10]>,\n    r261_on:bool,')
 ch(k,'    let mut ids=[0;GRAINS];\n    let funded_w=','    let mut ids=[0;GRAINS];\n    let mut funded_w=')
 ch(k,'    let share:[u8;4]=','    let mut share:[u8;4]=')
 ch(k,'    assert!(t.records[parent].finish.is_none());\n    for (j,q) in p.iter().copied().enumerate() {','''    let mut residual=w-w.min(4);
    let mut unused=e-share.iter().sum::<u8>();
    if k.r300_use_retained{
        let actual=botany::r300_funding(w,n,e,tick,i).expect("same physical paid scope");
        assert_eq!((funded_w,share,residual,unused),actual);
        (funded_w,share,residual,unused)=actual;
    }
    assert!(t.records[parent].finish.is_none());
    for (j,q) in p.iter().copied().enumerate() {''')
 ch(k,'    t.remove(i,u.cells[i],temp,tick,Outcome::SeedSet);\n    let mut ids=[0;GRAINS];','    let mut ids=[0;GRAINS];')
 ch(k,'    assert!(t.records[parent].finish.is_none());\n    for (j,q) in p.iter().copied().enumerate() {','    t.remove(i,u.cells[i],temp,tick,Outcome::SeedSet);\n    assert!(t.records[parent].finish.is_none());\n    for (j,q) in p.iter().copied().enumerate() {')
 ch(k,'    if w>4 {k.husks.entry(p[0]).or_default().w+=u32::from(w-4);}','''    if residual>0 {k.husks.entry(p[0]).or_default().w+=u32::from(residual);}
    if k.r300_use_retained{k.r300_paid.push((tick,i,parent,w,n,e,ids,funded_w,share,residual,unused));}''')
 ch(k,'        let a=&mut u.cells[mite];\n        let dw=','        let a=&mut u.cells[mite];\n        let before=*a;\n        let dw=')
 ch(k,'        self.eaten.push(g.id);true','''        if self.r300_use_retained{
            self.r300_bites.push([u.simulation_ticks as u64,g.id as u64,g.owner as u64,i as u64,mite as u64,before.ra as u64,u.cells[mite].ra as u64,before.rb as u64,u.cells[mite].rb as u64,g.w as u64]);
        }
        self.eaten.push(g.id);true''')
 with k.open('a')as f:f.write('''
// R300: independently retain historical R261 field settings; no world labels.
pub(crate) fn r300_begin(u:&mut Universe){
    u.test_grains.enabled=true;u.test_grains.compact_terminal=true;u.test_grains.honor_existing_grain_above=true;
    r243_mode(u,"two");r251_begin(u,"own");r252_begin(u,"local");r256_begin(u,"stuck");r258_begin(u,"global");r261_begin(u,"share");
    u.test_grains.r300_use_retained=true;
}
pub(crate) fn r300_bites(u:&Universe)->(usize,u64){
    (u.test_grains.r300_bites.len(),u.test_grains.r300_bites.iter().map(|r|r[6]-r[5]).sum::<u64>())
}
pub(crate) fn r300_report(u:&Universe)->serde_json::Value{
    let trial=u.life_trial.as_ref().unwrap();
    let all=u.test_grains.r300_paid.iter().flat_map(|r|r.6).map(|id|{
        let r=&trial.records[id];let p=r.parent.expect("actual parent");
        assert_eq!(r.species,Species::Seed);assert!(!r.arrival);
        (id,r,p,&trial.records[p])
    }).collect::<Vec<_>>();
    serde_json::json!({"paid":u.test_grains.r300_paid,"bites":u.test_grains.r300_bites,"actualPacketLineage":all,"dryPaid":r251_facts(u),"crowded":r256_facts(u),"settled":r243_settled(u),"actual":world_receipt(u),"perPhysicalLayer":quarter_field_events(u)})
}
''')
 with (target/'guards.rs').open('a')as f:f.write("""
#[test]
fn r300_retained_helper_actual_four_independent_conserved_native_grains(){
 for (w,n,e) in [(1u8,0u8,48u8),(1,0,49),(2,0,76),(6,0,90),(0,0,100),(1,1,76),(1,0,47),(2,0,75)]{
  let mut s=stem(true,true,false);let i=s.idx(X,Y);let parent=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
  r300_begin(&mut s.u);s.u.cells[i].ra=e;s.u.cells[i].rb=botany::pack(w,n);
  let budget=stock_plus_small(&s.u);let prior=state(&s.u);let admissible=botany::r300_funding(w,n,e,s.u.simulation_ticks,i);
  let paid=offer(&mut s.u,i,w,n,e);assert_eq!(paid,admissible.is_some());
  verify(&s,budget);
  if let Some((a,b,residual,unused))=admissible{
    let k=&s.u.test_grains;assert_eq!(k.r300_paid.len(),1);let row=&k.r300_paid[0];assert_eq!((row.2,row.3,row.4,row.5),(parent,w,n,e));
    assert_eq!((row.7,row.8,row.9,row.10),(a,b,residual,unused));
    assert_eq!(k.grains.len(),4);assert_eq!(row.6.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),4);
    for j in 0..4{let g=k.grains.values().find(|g|g.id==row.6[j]).unwrap();assert_eq!((g.owner,g.w,g.e),(parent,a[j],b[j]));}
    assert_eq!(u32::from(w),a.iter().map(|&v|u32::from(v)).sum::<u32>()+u32::from(residual));
    assert_eq!(u32::from(e),b.iter().map(|&v|u32::from(v)).sum::<u32>()+u32::from(unused));
  }else{assert_eq!(prior,state(&s.u));assert!(s.u.test_grains.r300_paid.is_empty());}
 }
}
""")
 # Keep original full state hashes before first real quarter deposit; the separate
 # exact physical quarter bank digest is also recorded daily, not hidden in coarse.
 ch(native,'    r299_begin();','''    r299_begin();
    use crate::lifetime::seed_grains_r70 as packet;
    let quarter=match env::var("R300_MODE").unwrap().as_str(){"quarter"=>true,"old"=>false,_=>panic!("unknown packet mode")};
    if quarter{packet::r300_begin(&mut s.u);}
    let mut packet_days=Vec::new();''')
 ch(native,'        assert_eq!(start+DAY*day,tick);assert_eq!(&q[25..=26],budget.as_slice());','''        assert_eq!(start+DAY*day,tick);
        let (total_w,total_q)=packet::stock_plus_small(u);
        assert_eq!((total_w,total_q),(u64::from(budget[0]),4*u64::from(budget[1])));
        if !quarter{assert_eq!(&q[25..=26],budget.as_slice());}
        packet_days.push(json!({"day":day,"tick":tick,"coarse":[q[25],q[26]],"totalWQ":[total_w,total_q],"layerOnly":[total_w-u64::from(q[25]),total_q-4*u64::from(q[26])],"physical":packet::r239_live_digest(u),"actual":packet::world_receipt(u),"actualBitesAndEnergy":packet::r300_bites(u)}));''')
 ch(native,'"r299":r299_finished(&s.u),','"r299":r299_finished(&s.u),"r300":{"enabled":quarter,"days":packet_days,"detail":packet::r300_report(&s.u)},')

if __name__=='__main__':integrate(Path(sys.argv[1]),Path(sys.argv[2]))
