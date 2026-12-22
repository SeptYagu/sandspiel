//! Intentional fresh-fixture-only zero-opening-seed physical ecology rule.
use super::*;
use crate::climate;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const DAY:u32=climate::DAY_TICKS;
#[derive(Default)]
struct Context{role:u8,records:BTreeMap<usize,[usize;5]>,post:BTreeMap<usize,String>}
thread_local!{static R:RefCell<Context>=RefCell::new(Context::default());}
fn configure(role:u8){R.with(|c|*c.borrow_mut()=Context{role,..Default::default()});}
pub(crate) fn policy()->u8{R.with(|c|c.borrow().role)}
pub(crate) fn mark(u:&Universe,ground:usize,site:usize,n:u8){
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[site].unwrap();
    let c=&t.records[id];
    assert_eq!(c.species,Species::Seed);
    assert!(c.arrival&&c.parent.is_none()&&c.birth==u.simulation_ticks);
    assert_eq!(u.cells[ground].ra+1,n);assert_eq!(u.cells[site].species,Species::Seed);
    let separated=usize::from(u.cells.iter().enumerate().any(|(i,x)|i!=site&&matches!(x.species,Species::Seed|Species::Plant)));
    let fingerprint=state(u);
    R.with(|p|{let mut p=p.borrow_mut();
        assert!(p.records.insert(id,[site,ground,u.simulation_ticks as usize,n as usize,separated]).is_none());
        assert!(p.post.insert(id,fingerprint).is_none());
    });
}
fn diag()->BTreeMap<usize,[usize;5]>{R.with(|c|c.borrow().records.clone())}
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn num(x:&Value,k:&str)->usize{x[k].as_u64().unwrap() as usize}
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
fn state(u:&Universe)->String {
    let y=json!({"time":u.simulation_ticks,"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burns":u.burns,
       "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bed":u.shared_bed_checkpoint(),
       "life":u.life_trial.as_ref().unwrap()});
    digest(&serde_json::to_vec(&y).unwrap())
}

#[test]
fn r77_bootstrap_native_public_guard(){
    use Species::*;
    let t=(1..=8).map(|i|i*DAY/8).find(|&t|climate::daylight(t)>=35).unwrap();
    for kind in ["off","on","dry","frozen","seeded","beside_rock"]{
        let mut s=Scenario::new(11,8);
        for x in 0..11{
            s.set(x,7,Wall);
            if kind!="beside_rock"||x==5{s.set_with(x,6,Soil,5,if kind=="dry"{0}else{4});}
        }
        s.u.temperatures.fill(if kind=="frozen"{-15}else{19});
        if kind=="seeded"{s.set_with(5,5,Seed,25,0);}
        s.u.seed_initial_simulation(275194822);
        s.u.restore_simulation_ticks(t-8);
        s.u.test_shared_bed=true;Trial::start(&mut s.u,false);
        let old=s.u.ecology_stats();
        configure(if kind=="off"{0}else{2});
        s.run(8);
        let next=s.u.ecology_stats();
        assert_eq!(old[25..=26],next[25..=26]);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let hits=diag();
        if kind=="on"{
            assert_eq!(hits.len(),1);let m=*hits.values().next().unwrap();
            assert_eq!(s.u.cells[m[0]].species,Seed);assert_eq!(s.u.cells[m[1]].ra+1,m[3] as u8);
            assert_eq!(s.u.natural_colony_arrivals()[2],1);
        }else{assert!(hits.is_empty(),"unexpected actual pioneer in {}",kind);}
        let _=configure(0);
    }
    fn separated_trial(role:u8,t:u32)->usize {
        use Species::*;
        let mut s=Scenario::new(26,8);
        for x in 0..26 {s.set(x,7,Wall);}
        for x in 16..24 {s.set_with(x,6,Soil,5,4);}
        s.set_with(2,5,Seed,25,0);
        s.u.temperatures.fill(19);s.u.seed_initial_simulation(257422092);
        s.u.restore_simulation_ticks(t-8);s.u.test_shared_bed=true;
        Trial::start(&mut s.u,false);let w=s.u.ecology_stats();configure(role);
        s.run(8);let now=s.u.ecology_stats();assert_eq!(w[25..=26],now[25..=26]);
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
        let p=diag();configure(0);
        assert!(p.values().all(|r|r[4]==1));
        p.len()
    }
    assert_eq!(separated_trial(1,t),0);
    assert_eq!(separated_trial(2,t),1);
    println!("R77_GUARD {}",json!({"actualPaidNaturalSeed":1,"unchangedNegatives":5,
      "closedWholeMaterial":true,"independentOutsideExistingNeighborhood":1,"singleGlobalPolicyMadeNone":true}));
}
#[test]
#[ignore]
fn r77_seedless_pioneer_whole_world(){
    use Species::*;
    let path=PathBuf::from(env::var("R77_LAYOUT").unwrap());
    let meta:Value=serde_json::from_slice(&fs::read(path.join("meta.json")).unwrap()).unwrap();
    let arm=env::var("R77_ARM").unwrap();
    let case=env::var("R77_CASE").unwrap();
    assert_eq!(meta["case"],case);assert!(matches!(arm.as_str(),"stock"|"single"|"local"));
    let bare=meta["bare"].as_bool().unwrap();
    let n=num(&meta,"size");
    let raw=fs::read(path.join("cells.bin")).unwrap();let temp=fs::read(path.join("heat.bin")).unwrap();
    assert_eq!((raw.len(),temp.len()),(4*n*n,2*n*n));
    assert_eq!(meta["cells"],json!(digest(&raw)));assert_eq!(meta["heat"],json!(digest(&temp)));
    let mut s=Scenario::new(n,n);
    for (i,p) in raw.chunks_exact(4).enumerate(){
        s.u.cells[i]=Cell{species:match p[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("non-v1 terrain species")},ra:p[1],rb:p[2],clock:p[3]};
        s.u.temperatures[i]=i16::from_le_bytes([temp[i*2],temp[i*2+1]]);
    }
    s.u.test_shared_bed=true;s.u.seed_initial_simulation(num(&meta,"rng") as u32);
    s.u.restore_simulation_ticks(num(&meta,"openingTicks") as u32);
    Trial::start(&mut s.u,false);
    let stats=s.u.ecology_stats();let x=[stats[25],stats[26]];
    assert_eq!([x[0] as usize,x[1] as usize,s.count(Seed)],[num(&meta,"W"),num(&meta,"N"),num(&meta,"S")]);
    if bare {assert_eq!(s.count(Seed),0);}else{assert!(s.count(Seed)>0);}
    let basis=state(&s.u);configure(if !bare||arm=="stock"{0}else if arm=="single"{1}else{2});let start=s.u.simulation_ticks;
    let mut rows=Vec::new();let mut edible_from_pioneer=BTreeSet::new();let mut later_edible=BTreeSet::new();
    for d in 0..=42u32{
        if d>0{s.run(DAY);}
        let u=&s.u;let q=u.ecology_stats();
        assert_eq!([q[25],q[26]],x);assert_eq!(u.simulation_ticks,start+d*DAY);
        let tr=u.life_trial.as_ref().unwrap();tr.audit(u);let a=rooted_edible(&s);
        let seen=diag();let mut true_crops=BTreeSet::new();let mut rooted_founders=BTreeSet::new();
        for (id,r) in tr.records.iter().enumerate(){
            if r.arrival {continue;}
            let Some(parent)=r.parent else{continue;};let upstream=&tr.records[parent];
            if r.species==Plant&&seen.contains_key(&parent)&&upstream.species==Seed&&a.contains(&id){
                rooted_founders.insert(id);
                let t=u.simulation_ticks-r.birth;
                if (7*DAY..8*DAY).contains(&t){edible_from_pioneer.insert(id);}
            }
            if r.species==Seed&&upstream.species==Plant&&upstream.parent.is_some_and(|p|seen.contains_key(&p)){
                true_crops.insert(id);
            }
            if r.species==Plant&&a.contains(&id)&&upstream.species==Seed&&upstream.parent.is_some_and(|a|{
                let plant=&tr.records[a];plant.species==Plant&&plant.parent.is_some_and(|p|seen.contains_key(&p))
            }){
                let t=u.simulation_ticks-r.birth;
                if (7*DAY..8*DAY).contains(&t){later_edible.insert(id);}
            }
        }
        rows.push(json!({"d":d,"clock":u.simulation_ticks,"budget":x,
            "nativeArrivals":u.natural_colony_arrivals(),
            "paidPioneers":seen.len(),"edibleOriginal":edible_from_pioneer.len(),"edibleCropNext":later_edible.len(),
            "rootedPioneerNow":rooted_founders.len(),"realPioneerPlantSeeds":true_crops.len(),
            "grass":q[Plant as usize],"fungi":q[Fungus as usize],"mites":q[Mite as usize],
            "state":state(&s.u)}));
    }
    let paid=diag();let mut endpoints=Vec::new();
    let post=R.with(|p|p.borrow().post.clone());assert_eq!(paid.len(),post.len());
    let t=s.u.life_trial.as_ref().unwrap();
    for (id,at) in paid{
        let r=&t.records[id];
        assert!(r.arrival&&r.parent.is_none()&&r.birth as usize==at[2]);
        endpoints.push(json!({"id":id,"site":at[0],"donor":at[1],"start":at[2],"oldDonorN":at[3],"otherGrassAlreadyPhysical":at[4]!=0,"postState":post.get(&id).unwrap(),"finish":r.finish}));
    }
    configure(0);
    println!("R77_WORLD {}",json!({"case":case,"arm":arm,"bare":bare,"initial":basis,"meta":meta,"budget":x,
        "ageOn":!t.no_expiry,"rows":rows,"actualPaidEndpoints":endpoints}));
}
