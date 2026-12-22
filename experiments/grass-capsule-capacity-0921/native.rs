//! Stock-only observation: no birth, movement, grave or resource changes.
use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
use crate::{botany,climate,soil};
const DAY:u32=climate::DAY_TICKS;
#[derive(Clone,Copy)]
struct Head { mother:usize,at:usize,t:u32,w:u8,n:u8,e:u8,below_mother:bool }
#[derive(Clone,Copy)]
struct Exit { src:usize,dst:usize,t:u32,mother_alive:bool }
#[derive(Default)]
struct Probe{heads:BTreeMap<usize,Head>,exits:BTreeMap<usize,Exit>}
thread_local!{static WATCH:RefCell<Option<Probe>>=RefCell::new(None);}
pub(crate) fn born(u:&Universe,i:usize,w:u8,n:u8,e:u8) {
    WATCH.with(|a| {
        let mut q=a.borrow_mut(); let Some(k)=q.as_mut() else{return;};
        let v=u.life_trial.as_ref().unwrap();let id=v.positions[i].unwrap();let seed=&v.records[id];
        let mother=seed.parent.unwrap();let below=i+1;
        assert_eq!((seed.species,seed.birth,u.cells[i].species,u.cells[i].ra,u.cells[i].rb),
            (Species::Seed,u.simulation_ticks,Species::Seed,e.min(30),botany::pack(w,n)));
        assert_eq!(v.records[mother].species,Species::Plant);
        assert!(k.heads.insert(id,Head{mother,at:i,t:u.simulation_ticks,w,n,e,
            below_mother:v.positions[below]==Some(mother)&&u.cells[below].species==Species::Plant}).is_none());
    });
}
pub(crate) fn departed(u:&Universe,src:usize,dst:usize){
    WATCH.with(|a| {
        let mut q=a.borrow_mut();let Some(k)=q.as_mut() else{return;};
        if u.cells[dst].species!=Species::Seed{return;}
        let v=u.life_trial.as_ref().unwrap();let id=v.positions[dst].unwrap();
        let Some(head)=k.heads.get(&id) else{return;};
        let h=u.height as usize;
        assert_eq!(src+1,dst);assert_ne!(dst%h,0);
        let p=&v.records[id];assert!(p.living()&&!p.arrival&&p.parent==Some(head.mother));
        assert!(head.t<=u.simulation_ticks);
        k.exits.entry(id).or_insert(Exit{src,dst,t:u.simulation_ticks,mother_alive:v.records[head.mother].living()});
    });
}
fn digest(x:&[u8])->String{format!("{:x}",Sha256::digest(x))}
fn v(x:&Value,k:&str)->usize{x[k].as_u64().unwrap() as usize}
fn opening(cap:&str)->(Scenario,bool) {
    use Species::*;
    if cap.starts_with("f0") {
        let (d,rng,y)=match cap{"f0-spring"=>(0,2809231681,10),"f0-autumn"=>(20,3617302501,11),_=>panic!("unknown simple founder strip")};
        let mut s=Scenario::new(405,20);
        s.u.seed_initial_simulation(rng);
        s.u.test_shared_bed=true;
        s.soil(0,y+1,405,19,4,soil::INITIAL_FERTILITY);
        for x in 0..405{s.set(x,19,Wall);}
        for q in 0..100 {
            s.set_with(3+q*4,y,Plant,55,botany::pack(1,1));
        }
        s.u.restore_simulation_ticks(d*DAY);Trial::start(&mut s.u,false);
        for q in 0..100 {let i=s.idx(3+q*4,y);lifecycle::born(&mut s.u,i);}
        assert_eq!(s.count(Plant),100);
        (s,true)
    }else{
        let path=PathBuf::from(env::var("R74_LAYOUT").unwrap());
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
#[ignore]
fn r74_capsule_actual_stock_capacity() {
    let case=env::var("R74_CASE").unwrap();let scope=env::var("R74_MODE").unwrap();
    assert!(matches!(scope.as_str(),"on"|"off"));
    let (mut s,f0)=opening(&case);
    let start=s.u.simulation_ticks;let k=s.u.ecology_stats();let budget=[k[25],k[26]];
    let first=state(&s);
    WATCH.with(|a|*a.borrow_mut()=if scope=="on"{Some(Probe::default())}else{None});
    let mut days=Vec::new();let mut viable=BTreeSet::new();
    for d in 0..=44{
        if d>0{s.run(DAY);}
        let u=&s.u;let k=u.ecology_stats();
        assert_eq!([k[25],k[26]],budget);
        let t=u.life_trial.as_ref().unwrap();t.audit(u);
        assert_eq!(u.simulation_ticks,start+d*DAY);
        let alive=rooted_edible(&s);
        for i in alive{
            let plant=&t.records[i];
            if !(7*DAY..8*DAY).contains(&(u.simulation_ticks-plant.birth)){continue;}
            if let Some(seed)=plant.parent.filter(|&j|families(t,j,f0)){
                assert_eq!(t.records[seed].finish,Some((plant.birth,Outcome::Germinated)));
                viable.insert(seed);
            }
        }
        let direct=t.records.iter().enumerate().filter(|&(i,b)|b.birth<=start+36*DAY&&families(t,i,f0)).count();
        days.push(json!({"d":d,"budget":budget,"direct":direct,"edible7":viable.len(),"state":state(&s)}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let times:Vec<_>=if f0 {t.records.iter().filter(|b|b.species==Species::Plant&&!b.arrival&&b.parent.is_none())
           .map(|b|b.finish.map(|(t,_)|t-b.birth)).collect()} else {Vec::new()};
    if f0 {assert_eq!(times.len(),100);assert!(times.iter().all(|x|x.is_some_and(|v|v<=36*DAY)));}
    let stats=WATCH.with(|a|a.borrow_mut().take()).map(|p| {
        let mut total=0usize;let mut funded=0;let mut ordinary=0;let mut promising=Vec::new();
        for (id,c) in p.heads {
            if c.t>start+36*DAY||!families(t,id,f0){continue;}
            total+=1;
            if c.w<4||c.n!=0||c.e<76||!c.below_mother{continue;}
            funded+=1;
            let Some(e)=p.exits.get(&id) else {continue;};
            ordinary+=1;
            if !e.mother_alive||e.t>start+36*DAY{continue;}
            let d=&t.records[id];
            promising.push(json!({"seed":id,"parent":c.mother,"bornAt":c.at,"birth":c.t,"w":c.w,"n":c.n,"e":c.e,
              "actualFrom":e.src,"actualTo":e.dst,"actualExit":e.t,"trueGerminated":d.finish.is_some_and(|(_,o)|o==Outcome::Germinated),
              "trueEdible7":viable.contains(&id)}));
        }
        json!({"actualHeads":total,"finiteBudget":funded,"departedLiteralEmpty":ordinary,"eligibleStillLive":promising})
    });
    println!("R74_CAPACITY {}",json!({"case":case,"mode":scope,"initial":first,"budget":budget,
      "normalAge":!t.no_expiry,"founderLife":times,"days":days,"observer":stats}));
}
