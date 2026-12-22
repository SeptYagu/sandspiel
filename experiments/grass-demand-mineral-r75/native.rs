//! Ordinary initial mineral still transferred; only speculative stocking is deferred.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
use crate::{botany,climate,soil};
const DAY:u32=climate::DAY_TICKS;
const GROWTH_E:u8=65;
#[derive(Default)]
struct Meter{
    on:bool, offers:u64,deferred:u64,first:Option<[usize;5]>,sites:BTreeMap<usize,u32>,real_seeds:BTreeSet<usize>,meals:[u64;4],
}
thread_local!{static M:RefCell<Option<Meter>>=RefCell::new(None);}
fn set(on:bool){M.with(|m|*m.borrow_mut()=Some(Meter{on,..Default::default()}));}
fn rm()->Meter{M.with(|m|m.borrow_mut().take().unwrap())}
pub(crate) fn spare_restock(u:&Universe,i:usize,j:usize,n:u8)->bool{
    if n==0||u.cells[i].ra>=GROWTH_E{return false;}
    M.with(|x|{
        let mut m=x.borrow_mut();let Some(q)=m.as_mut()else{return false;};
        let d=u.cells[j];assert_eq!(d.species,Species::Soil);assert!(d.ra>0&&n<4);
        q.offers+=1;
        if q.first.is_none(){q.first=Some([u.simulation_ticks as usize,i,j,n as usize,d.ra as usize]);}
        if !q.on{return false;}
        q.deferred+=1;q.sites.insert(j,u.simulation_ticks);
        true
    })
}
pub(crate) fn real_seed_purchase(u:&Universe,i:usize,j:usize,dn:u8){
    if dn==0{return;}
    M.with(|x|{
        let mut m=x.borrow_mut();let Some(q)=m.as_mut()else{return;};
        if !q.on||!q.sites.get(&j).is_some_and(|t|u.simulation_ticks.saturating_sub(*t)<=DAY){return;}
        let t=u.life_trial.as_ref().unwrap();let i=t.positions[i].unwrap();
        assert_eq!(t.records[i].species,Species::Seed);q.real_seeds.insert(i);
    });
}
pub(crate) fn real_meal(a:Species,b:Species){
    if a!=Species::Mite{return;}
    let k=match b{Species::Plant=>0,Species::Seed=>1,Species::Fungus=>2,_=>3};
    M.with(|x|{if let Some(m)=x.borrow_mut().as_mut(){m.meals[k]+=1;}});
}
fn digest(x:&[u8])->String{format!("{:x}",Sha256::digest(x))}
fn v(x:&Value,k:&str)->usize{x[k].as_u64().unwrap() as usize}
fn opening(cap:&str)->(Scenario,bool) {
    use Species::*;
    if cap.starts_with("f0") {
        let (d,rng,y)=match cap{"f0-demand-spring"=>(0,763584902,10),"f0-demand-autumn"=>(20,1559764668,11),_=>panic!("unknown simple founder strip")};
        let mut s=Scenario::new(409,20);
        s.u.seed_initial_simulation(rng);
        s.u.test_shared_bed=true;
        s.soil(0,y+1,405,19,4,soil::INITIAL_FERTILITY);
        for x in 0..409{s.set(x,19,Wall);}
        for q in 0..100 {
            s.set_with(3+q*4,y,Plant,55,botany::pack(1,1));
        }
        s.u.restore_simulation_ticks(d*DAY);Trial::start(&mut s.u,false);
        for q in 0..100 {let i=s.idx(3+q*4,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let path=PathBuf::from(env::var("R75_LAYOUT").unwrap());
        let m:Value=serde_json::from_slice(&fs::read(path.join("meta.json")).unwrap()).unwrap();
        assert_eq!(m["label"],cap);
        let n=v(&m,"size");let b=fs::read(path.join("cells.bin")).unwrap();let ht=fs::read(path.join("heat.bin")).unwrap();
        assert_eq!((b.len(),ht.len()),(4*n*n,2*n*n));assert_eq!(m["cells"],json!(digest(&b)));assert_eq!(m["heat"],json!(digest(&ht)));
        let mut s=Scenario::new(n,n);
        for (i,a) in b.chunks_exact(4).enumerate(){
            s.u.cells[i]=Cell{species:match a[0] {0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("unexpected opening species")},ra:a[1],rb:a[2],clock:a[3]};
            s.u.temperatures[i]=i16::from_le_bytes([ht[i*2],ht[i*2+1]]);
        }
        s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(v(&m,"rng") as u32);
        s.u.restore_simulation_ticks(v(&m,"absoluteDay") as u32*DAY);
        let e=s.u.ecology_stats();
        assert_eq!([e[25] as usize,e[26] as usize,s.count(Seed)],[v(&m,"W"),v(&m,"N"),v(&m,"S")]);
        Trial::start(&mut s.u,false);
        (s,false)
    }
}
fn families(t:&Trial,id:usize,founder:bool)->bool{
    use Species::*;
    let child=&t.records[id];if child.species!=Seed||child.arrival{return false;}
    let Some(m)=child.parent else{return false;};let a=&t.records[m];if a.arrival||a.species!=Plant{return false;}
    if founder{return a.parent.is_none();}
    a.parent.is_some_and(|q|{
        let p=&t.records[q];p.species==Seed&&!p.arrival&&p.parent.is_none()
    })
}
fn rooted_edible(s:&Scenario)->BTreeSet<usize> {
    let u=&s.u;let h=s.h;let mut result=BTreeSet::new();let mut queue=VecDeque::new();let mut done=vec![false;u.cells.len()];
    let edge=|i:usize|[(i%h+1<h).then(||i+1),i.checked_sub(h),(i+h<u.cells.len()).then(||i+h),if i%h>0{Some(i-1)}else{None}];
    let t=u.life_trial.as_ref().unwrap();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species!=Species::Plant{continue;}
        if edge(i)[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)){
            queue.push_back(i);done[i]=true;
        }
    }
    while let Some(i)=queue.pop_front(){
        let owner=t.positions[i].unwrap();let e=edge(i);
        if u.cells[i].ra>=46&&e.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Species::Mite|Species::Fungus)){
            result.insert(owner);
        }
        for j in e.iter().flatten().copied(){
            if !done[j]&&u.cells[j].species==Species::Plant&&t.positions[j]==Some(owner){
                queue.push_back(j);done[j]=true;
            }
        }
    }
    result
}
fn state(s:&Scenario)->String {
    let u=&s.u;
    let y=json!({"time":u.simulation_ticks,"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
       "life":u.life_trial.as_ref().unwrap()});
    digest(&serde_json::to_vec(&y).unwrap())
}

#[test]
fn r75_native_real_one_mineral_shared_bed(){
    fn fixture(on:bool,n:u8,e:u8,seed:bool,rng:u32)->(Scenario,Meter,usize,usize,usize,(u32,u32)){
        use Species::*;
        let mut a=Scenario::new(8,8);let y=4;
        for x in 0..8 {a.set(x,y+1,Wall);}
        a.set_with(3,y,Plant,e,botany::pack(1,n));
        a.set_with(4,y,Soil,1,5);
        if seed {a.set_with(4,y-1,Seed,30,botany::pack(0,0));}
        a.u.temperatures.fill(18);a.u.seed_initial_simulation(rng);
        let p=a.idx(3,y);let soil=a.idx(4,y);let s=a.idx(4,y-1);
        Trial::start(&mut a.u,false);
        let b=a.u.ecology_stats();let wn=(b[25],b[26]);
        set(on);a.run(8);let q=rm();
        let k=a.u.ecology_stats();assert_eq!((k[25],k[26]),wn);
        a.u.life_trial.as_ref().unwrap().audit(&a.u);
        (a,q,p,soil,s,wn)
    }
    let mut actual=0;
    for rng in 1..=16u32{
        let (a,x,ap,as0,aseed,wb)=fixture(false,1,55,true,rng);
        let (b,y,bp,bs,bseed,wc)=fixture(true,1,55,true,rng);
        assert_eq!(wb,wc);assert_eq!(x.first,y.first);assert_eq!(y.deferred,1);
        assert_eq!(a.u.cells[ap].species,Species::Plant);
        assert_eq!(b.u.cells[bp].species,Species::Plant);
        assert_eq!(a.u.cells[as0].ra,0);
        assert_eq!(a.u.cells[aseed].species,Species::Seed);
        if b.u.cells[bseed].species==Species::Plant {
            actual+=1;assert_eq!(b.u.cells[bs].ra,0);
            assert_eq!(y.real_seeds.len(),1);
            let t=b.u.life_trial.as_ref().unwrap();let c=t.positions[bseed].unwrap();
            let id=*y.real_seeds.iter().next().unwrap();assert_eq!(t.records[c].parent,Some(id));
            assert_eq!(t.records[id].finish,Some((8,Outcome::Germinated)));
        }else{assert_eq!(b.u.cells[bs].ra,1);assert!(y.real_seeds.is_empty());}
    }
    assert!(actual>0&&actual<16);
    for (n,e) in [(0,55),(1,66)]{
        let (a,x,_,j,_,_)=fixture(false,n,e,false,7);
        let (b,y,_,k,_,_)=fixture(true,n,e,false,7);
        assert_eq!(x.offers,0);assert_eq!(y.deferred,0);
        assert_eq!(a.u.cells[j].ra,0);assert_eq!(b.u.cells[k].ra,0);
        assert_eq!(state(&a),state(&b));
    }
    println!("R75_GUARD {}",json!({"nativeDaughterBeforeStock":actual,"nativeTrials":16,
        "oldFirstAndReadyUptakePreserved":true,"closed":true}));
}
#[test]
#[ignore]
fn r75_demand_mineral_normal_world(){
    let case=env::var("R75_CASE").unwrap();let arm=env::var("R75_ARM").unwrap();
    assert!(matches!(arm.as_str(),"stock"|"demand"));
    let (mut s,f0)=opening(&case);
    let start=s.u.simulation_ticks;let k=s.u.ecology_stats();
    let budget=[k[25],k[26]];let initial=state(&s);let mut strict=BTreeSet::new();let mut days=Vec::new();
    set(arm=="demand");
    for d in 0..=44u32{
        if d>0{s.run(DAY);}
        let u=&s.u;let k=u.ecology_stats();assert_eq!([k[25],k[26]],budget);
        let t=u.life_trial.as_ref().unwrap();t.audit(u);
        let a=rooted_edible(&s);
        for &i in &a{
            let p=&t.records[i];if !(7*DAY..8*DAY).contains(&(u.simulation_ticks-p.birth)){continue;}
            if let Some(q)=p.parent.filter(|&id|families(t,id,f0)&&t.records[id].birth<=start+36*DAY){
                assert_eq!(t.records[q].finish,Some((p.birth,Outcome::Germinated)));strict.insert(q);
            }
        }
        let seeds=t.records.iter().enumerate().filter(|&(i,b)|b.birth<=start+36*DAY&&families(t,i,f0)).count();
        let actual_mites=t.records.iter().filter(|r|r.species==Species::Mite&&!r.arrival&&r.parent.is_some()).count();
        let (meal,def,ri)=M.with(|m|{let x=m.borrow();let v=x.as_ref().unwrap();(v.meals,v.deferred,v.real_seeds.len())});
        days.push(json!({"d":d,"budget":budget,"seeds":seeds,"edible7":strict.len(),"rootFood":a.len(),
          "mites":k[Species::Mite as usize],"fungi":k[Species::Fungus as usize],"mitesBorn":actual_mites,
          "meals":meal,"deferred":def,"recentSoilPurchases":ri}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let ages:Vec<_>=if f0 {t.records.iter().filter(|b|b.species==Species::Plant&&!b.arrival&&b.parent.is_none())
            .map(|b|b.finish.map(|(t,_)|t-b.birth)).collect()}else{Vec::new()};
    if f0{assert_eq!(ages.len(),100);assert!(ages.iter().all(|i|i.is_some_and(|x|x<=36*DAY)));}
    let m=rm();
    let exact_durable=m.real_seeds.intersection(&strict).count();
    println!("R75_WORLD {}",json!({"case":case,"arm":arm,"initial":initial,"budget":budget,"days":days,
        "founderLife":ages,"normalAge":!t.no_expiry,"firstOpportunity":m.first,"actualDeferrals":m.deferred,
        "distinctDonors":m.sites.len(),"associatedSeedPurchases":m.real_seeds.len(),"associatedDurableGenuineFamily":exact_durable}));
}
