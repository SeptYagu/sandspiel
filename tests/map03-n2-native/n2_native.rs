// Test-only child of lifetime.rs. Never called by the public engine.
use super::*;
use super::super::{Cell,Species::{Empty,Water,Soil,Organic,Stone,Wall}};
use serde_json::{json,Value};
use std::{fs,env,collections::BTreeMap};

const END:u32=48000;const CUT:u32=28800;const DAY:u32=9600;
fn bed(u:&Universe,i:usize)->bool {matches!(u.cells[i].species,Soil|Organic)}
// A unique seed-derived adult owns many shoot cells. Retain its actual first emerging root, not just any shoot.
#[derive(Clone,Debug)]
struct Roots {i:Option<usize>,host:Option<usize>,anchor:&'static str,first_loss:Option<u32>,est:Option<u32>}
fn acquire(u:&Universe,id:usize,tick:u32)->Roots {
    let t=u.life_trial.as_ref().unwrap();let n=u.height as usize;
    let i=t.records[id].n2_site;
    let at=|j:usize|t.positions[j]==Some(id)&&u.cells[j].species==Plant;
    let mut out=Roots{i:None,host:None,anchor:"unknown",first_loss:None,est:None};
    if i%n+1<n&&at(i)&&bed(u,i+1) {out.i=Some(i);out.anchor="direct";}
    else if i%n>=1&&i%n+1<n&&at(i-1)&&u.cells[i].species==Plant&&t.positions[i].is_some()&&t.positions[i]!=Some(id)&&bed(u,i+1){
        out.i=Some(i-1);out.host=t.positions[i];out.anchor="shared";
    }else if at(i) {out.i=Some(i);out.anchor="unrooted";out.first_loss=Some(tick);}
    out
}
fn check_root(u:&Universe,id:usize,r:&mut Roots,tick:u32) {
    if r.first_loss.is_some()||r.i.is_none() {return;}
    let i=r.i.unwrap();let t=u.life_trial.as_ref().unwrap();let n=u.height as usize;
    let rooted=t.positions[i]==Some(id)&&u.cells[i].species==Plant&&if let Some(h)=r.host {
        i%n+2<n&&u.cells[i+1].species==Plant&&t.positions[i+1]==Some(h)&&bed(u,i+2)
    }else{i%n+1<n&&bed(u,i+1)};
    if !rooted {r.first_loss=Some(tick);}
    else if tick-t.records[id].birth>=DAY && r.est.is_none(){r.est=Some(tick);}
}
fn region(x:usize,center:usize,side:i64)->&'static str {
    match (x as i64-center as i64)*side {0=>"center",1..=12=>"matched-open",-12..=-1=>"matched-opposite",13.. =>"outside-open",_=>"outside-opposite"}
}
fn loc(i:usize,tick:u32,n:usize,c:usize,side:i64)->Value{
    let x=i/n;json!({"tick":tick,"x":x,"y":i%n,"dx":x as i64-c as i64,"region":region(x,c,side)})
}
fn from_case(path:&str,n:usize,seed:u32)->Universe{
    let b=fs::read(format!("{}/cells",path)).unwrap();let heat=fs::read(format!("{}/heat",path)).unwrap();
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));let mut u=Universe::new(n as i32,n as i32);
    u.reset();u.seed_initial_simulation(seed);u.test_shared_bed=true;
    for i in 0..n*n {let j=4*i;
        let s=match b[j]{0=>Empty,1=>Wall,3=>Water,13=>Stone,19=>Seed,22=>Soil,z=>panic!("unexpected {}",z)};
        u.cells[i]=Cell{species:s,ra:b[j+1],rb:b[j+2],clock:b[j+3]};
        u.temperatures[i]=i16::from_le_bytes([heat[2*i],heat[2*i+1]]);
    }u
}
fn parity(u:&Universe,v:&Universe){
    assert_eq!(u.simulation_ticks,v.simulation_ticks);assert_eq!(u.simulation_random_state(),v.simulation_random_state());
    assert!(u.cells==v.cells);assert!(u.temperatures==v.temperatures);assert!(u.birth==v.birth);
    assert_eq!(u.shared_bed_checkpoint(),v.shared_bed_checkpoint());assert_eq!(u.weather_checkpoint(),v.weather_checkpoint());
}
#[test] #[ignore]
fn n2_fixed_natural_family(){
    let n:usize=env::var("N2_SIZE").unwrap().parse().unwrap();let seed_id:u32=env::var("N2_ID").unwrap().parse().unwrap();
    let arm=env::var("N2_ARM").unwrap();let mode=env::var("N2_MODE").unwrap();let dir=env::var("N2_CASE").unwrap();
    assert!([300,450].contains(&n)&&[1,7].contains(&seed_id));assert!(["A","B","C"].contains(&arm.as_str()));
    assert!(["normal","ageoff"].contains(&mode.as_str()));let sim_seed=0x4d415000u32+seed_id;
    let meta:Vec<[i64;3]>=serde_json::from_slice(&fs::read(format!("{}/meta.json",dir)).unwrap()).unwrap();
    assert_eq!(meta.len(),2);let mut u=from_case(&dir,n,sim_seed);let mut wit=Some(from_case(&dir,n,sim_seed));
    Trial::start(&mut u,mode=="ageoff");
    let mut founder_seed=vec![];let mut adult=[None;2];
    for m in &meta{let i=m[0] as usize*n+m[1] as usize;assert_eq!(u.cells[i].species,Seed);founder_seed.push(u.life_trial.as_ref().unwrap().positions[i].unwrap());}
    let init=u.ecology_water_ledger();let total:u32=init.iter().sum();let t=u.life_trial.as_ref().unwrap();
    assert_eq!(t.records.len(),18);t.audit(&u);
    let mut roots:BTreeMap<usize,Roots>=BTreeMap::new();let mut emit:BTreeMap<usize,usize>=BTreeMap::new();
    let mut spr:BTreeMap<usize,usize>=BTreeMap::new();let mut last=t.records.len();let mut days=vec![];
    for now in 1..=END{
        u.tick();
        if let Some(v)=wit.as_mut(){v.tick();if now==128{parity(&u,v);wit=None;}}
        let tr=u.life_trial.as_ref().unwrap();
        for id in last..tr.records.len(){
            let a=&tr.records[id];let Some(pid)=a.parent else {continue};
            if a.species==Plant {
                if let Some(k)=founder_seed.iter().position(|&v|v==pid){
                    assert!(adult[k].replace(id).is_none());assert_eq!(tr.records[pid].finish,Some((a.birth,Outcome::Germinated)));
                    assert_eq!(a.birth,now);roots.insert(id,acquire(&u,id,now));
                }else if emit.contains_key(&pid){
                    assert!(spr.insert(pid,id).is_none());assert_eq!(tr.records[pid].finish,Some((a.birth,Outcome::Germinated)));
                    assert_eq!(a.birth,now);roots.insert(id,acquire(&u,id,now));
                }
            }else if a.species==Seed && a.birth<=CUT {
                if let Some(k)=adult.iter().position(|x|*x==Some(pid)){
                    assert!(!a.arrival);assert!(emit.insert(id,k).is_none());
                }
            }
        }
        last=tr.records.len();
        for (&id,r) in &mut roots {check_root(&u,id,r,now);}
        if now%DAY==0{
            tr.audit(&u);assert_eq!(u.ecology_water_ledger().iter().sum::<u32>(),total,"whole-board water");
            days.push(json!({"tick":now,"families":(0..2).map(|k|{
                let id=adult[k];json!({"seed_alive":tr.records[founder_seed[k]].finish.is_none(),
                    "adult_id":id,"adult_alive":id.map_or(false,|v|tr.records[v].finish.is_none()),
                    "root_unbroken":id.is_some_and(|v|roots[&v].i.is_some()&&roots[&v].first_loss.is_none())})
            }).collect::<Vec<_>>()}));
        }
    }
    let tr=u.life_trial.as_ref().unwrap();let mut rows=vec![];
    for (&id,&k) in &emit {
        let c=meta[k][0] as usize;let side=meta[k][2];let a=&tr.records[id];let child=spr.get(&id).copied();
        let contact=a.n2_contacts.iter().map(|&(p,t)|loc(p,t,n,c,side)).collect::<Vec<_>>();
        let mut primary=false;
        let germ=child.map(|v|{
            let g=&tr.records[v];let r=&roots[&v];let exact=a.n2_contacts.iter().find(|&&(p,t)|p==g.n2_site&&t<=g.birth).copied();
            // Germination always passed the native eligibility hook, including shared custody.
            assert!(exact.is_some(),"no eligible receiving contact at actual germination site");
            let duration=r.i.map(|_|r.first_loss.unwrap_or(END).saturating_sub(g.birth));
            primary=r.est.is_some()&&r.i.is_some_and(|p|region(p/n,c,side)=="matched-open");
            json!({"adult_id":v,"germination_eval":loc(g.n2_site,g.birth,n,c,side),
                "actual_emergence":r.i.map(|p|loc(p,g.birth,n,c,side)),"same_site_contact":exact.map(|(p,t)|loc(p,t,n,c,side)),
                "root_support":r.anchor,"host_id":r.host,"first_root_loss":r.first_loss,"proven_9600":r.est,
                "observed_duration":duration,"right_censored_before_9600":r.i.is_some()&&r.first_loss.is_none()&&r.est.is_none()&&END-g.birth<DAY,
                "adult_finish":g.finish,"adult_alive_end":g.finish.is_none(),"primary":primary})
        });
        rows.push(json!({"bank":k,"id":id,"f0_id":adult[k],"source":loc(a.n2_site,a.birth,n,c,side),
            "contacts_first_by_site":contact,"first_contact":contact.first(),"first_matched_contact":contact.iter().find(|v|v["dx"].as_i64().is_some_and(|d|d!=0&&d.abs()<=12)),
            "seed_finish":a.finish,"seed_alive_censored_at_end":a.finish.is_none(),"germination":germ,"primary":primary}));
    }
    let mothers=(0..2).map(|k|{let a=adult[k];let seed=&tr.records[founder_seed[k]];json!({"bank":k,"initial_seed_id":founder_seed[k],
        "initial_seed_finish":seed.finish,"f0_id":a,"f0_birth":a.map(|id|tr.records[id].birth),
        "f0_finish":a.and_then(|id|tr.records[id].finish),"f0_ongoing_at_end":a.is_some_and(|id|tr.records[id].finish.is_none()),
        "f0_anchor":a.map(|id|roots[&id].anchor),"f0_first_root_loss":a.and_then(|id|roots[&id].first_loss),
        "f0_root_retained_end":a.is_some_and(|id|roots[&id].i.is_some()&&roots[&id].first_loss.is_none())})}).collect::<Vec<_>>();
    let output=json!({"n":n,"id":seed_id,"arm":arm,"mode":mode,"sim_seed":sim_seed,"end":END,"cutoff":CUT,"meta":meta,
        "initial_water":init,"final_water":u.ecology_water_ledger(),"initial_seed_count":18,"witness_ticks":128,
        "founders":mothers,"days":days,"f1":rows,"all_record_count":tr.records.len()});
    fs::write(env::var("N2_OUTPUT").unwrap(),serde_json::to_vec_pretty(&output).unwrap()).unwrap();
}
