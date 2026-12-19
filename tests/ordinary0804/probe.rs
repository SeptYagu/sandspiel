use super::*;
use super::super::{Species::{Water,Soil,Organic,Stone,Wall,Empty},Cell};
use std::{env,fs,collections::{BTreeMap,BTreeSet}};
use serde_json::{Value,json};
const END:u32=48000;const CUT:u32=28800;const DAY:u32=9600;
fn bed(u:&Universe,i:usize)->bool {matches!(u.cells[i].species,Soil|Organic)}
// A unique seed-derived adult owns many shoot cells. Retain its actual first emerging root, not just any shoot.
#[derive(Clone,Debug)]
struct Roots {i:Option<usize>,host:Option<usize>,anchor:&'static str,first_loss:Option<u32>,est:Option<u32>}
fn acquire(u:&Universe,id:usize,tick:u32)->Roots {
    let t=u.life_trial.as_ref().unwrap();let n=u.height as usize;
    let i=t.records[id].ordinary_site;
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
fn from_case(path:&str,n:usize,seed:u32)->Universe{
    let b=fs::read(format!("{}/cells",path)).unwrap();let heat=fs::read(format!("{}/heat",path)).unwrap();
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));let mut u=Universe::new(n as i32,n as i32);
    u.reset();u.seed_initial_simulation(seed);u.test_shared_bed=true;
    for i in 0..n*n {let j=4*i;
        let s=match b[j]{0=>Empty,1=>Wall,2=>Species::Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,z=>panic!("unexpected {}",z)};
        u.cells[i]=Cell{species:s,ra:b[j+1],rb:b[j+2],clock:b[j+3]};
        u.temperatures[i]=i16::from_le_bytes([heat[2*i],heat[2*i+1]]);
    }u
}

fn digest(u:&Universe)->u64{
    let mut h=14695981039346656037u64;
    let mut byte=|b:u8|{h^=b as u64;h=h.wrapping_mul(1099511628211);};
    for (i,c) in u.cells.iter().enumerate(){
        for b in [c.species as u8,c.ra,c.rb,c.clock]{byte(b)}
        for b in u.temperatures[i].to_le_bytes(){byte(b)}for b in u.birth[i].to_le_bytes(){byte(b)}
    }
    for a in u.simulation_random_state(){for b in a.to_le_bytes(){byte(b)}}
    for a in u.shared_bed_checkpoint(){for b in a.to_le_bytes(){byte(b)}}
    for a in u.weather_checkpoint(){for b in a.to_le_bytes(){byte(b)}}
    h
}
fn observations(u:&Universe)->Value{
    let t=u.life_trial.as_ref().unwrap();
    let species=[Plant,Seed,Fungus,Mite,Predator,TreeSeed,TreeStem];let mut v=vec![];
    for sp in species {
        let mut count=[0u32;5];
        for r in &t.records{if r.species!=sp {continue}
            count[0]+=u32::from(r.finish.is_none());count[1]+=u32::from(r.arrival);
            count[2]+=u32::from(r.parent.is_some()&&!r.arrival);count[3]+=u32::from(r.finish.is_some());
            count[4]+=u32::from(r.parent.is_none()&&!r.arrival&&r.finish.is_none());
        }v.push(count);
    }
    let stats=u.ecology_stats();json!({"stats":stats,"ledger":u.ecology_water_ledger(),"records":v,"digest":format!("{:016x}",digest(u))})
}
#[test] #[ignore]
fn ordinary_pair_arm(){
    let envname=env::var("CASE_ENV").unwrap();let season:u32=env::var("CASE_SEASON").unwrap().parse().unwrap();
    assert!(season<4);let start=season*10*DAY;let off=env::var("CASE_MODE").unwrap()=="ageoff";
    let buffer=env::var("CASE_BUFFER").unwrap()=="1";
    let (mut u,n,meta)=if envname=="basin"{
        let seed=0x08040001+season;let s=seasonal_basin_layout(seed,off,start,true);
        (s.u,40,json!({"env":"basin","n":40,"h":26,"sim":seed}))
    }else{
        let idx=["grassland","wetland","mountain","desert"].iter().position(|&v|v==envname.as_str()).unwrap();
        let n=if (idx+season as usize)%2==0 {300}else{450};
        let path=format!("cases/{}-{}",envname,n);let m:Value=serde_json::from_slice(&fs::read(format!("{path}/meta.json")).unwrap()).unwrap();
        let mut u=from_case(&path,n,m["sim"].as_u64().unwrap() as u32);u.restore_simulation_ticks(start);Trial::start(&mut u,off);
        (u,n,m)
    };u.test_shared_bed=true;u.test_n2_buffer=buffer;
    let tr=u.life_trial.as_ref().unwrap();tr.audit(&u);
    let mut founders:BTreeMap<usize,Option<usize>>=BTreeMap::new();let mut initial_seeds=BTreeSet::new();
    let mut roots:BTreeMap<usize,Roots>=BTreeMap::new();let mut mother=BTreeSet::new();
    let mut emitted:BTreeMap<usize,usize>=BTreeMap::new();let mut sprouts:BTreeMap<usize,usize>=BTreeMap::new();
    let mut last=tr.records.len();for id in 0..last{let a=&tr.records[id];assert!(!a.arrival&&a.parent.is_none());
        if a.species==Seed{initial_seeds.insert(id);founders.insert(id,None);}
        if a.species==Plant{mother.insert(id);founders.insert(id,Some(id));roots.insert(id,acquire(&u,id,start));}
    }
    if envname!="basin"{assert_eq!(initial_seeds.len() as u64,meta["ledger"]["seeds"].as_u64().unwrap());}
    let mut days=vec![observations(&u)];
    for elapsed in 1..=END{
        u.tick();let now=u.simulation_ticks;assert_eq!(now,start+elapsed);
        let tr=u.life_trial.as_ref().unwrap();
        for id in last..tr.records.len(){let a=&tr.records[id];let Some(p)=a.parent else{continue};
            if a.species==Plant && (initial_seeds.contains(&p)||emitted.contains_key(&p)) {
                assert_eq!(a.birth,now);assert_eq!(tr.records[p].finish,Some((a.birth,Outcome::Germinated)));
                assert_ne!(tr.records[p].contact&12,0,"natural emergence without eligible bed");
                roots.insert(id,acquire(&u,id,now));
                if initial_seeds.contains(&p){assert!(founders[&p].is_none());founders.insert(p,Some(id));mother.insert(id);}
                else{assert!(sprouts.insert(p,id).is_none());}
            }else if a.species==Seed && mother.contains(&p)&&elapsed<=CUT{
                assert!(!a.arrival);emitted.insert(id,p);
            }
        }last=tr.records.len();
        for (&id,r) in roots.iter_mut(){check_root(&u,id,r,now);}
        if elapsed%DAY==0{tr.audit(&u);days.push(observations(&u));}
    }
    let tr=u.life_trial.as_ref().unwrap();let end=start+END;
    let frame=|id:usize|{let a=&tr.records[id];let r=&roots[&id];
        json!({"id":id,"germ":a.birth-start,"alive":a.finish.is_none(),"finish":a.finish,"age_obs":a.finish.map_or(end,|x|x.0).saturating_sub(a.birth),
                "root":r.anchor,"retained":r.i.is_some()&&r.first_loss.is_none(),"proven":r.est.is_some(),
                "duration":r.i.map(|_|r.first_loss.unwrap_or(end)-a.birth),"censored_short":r.i.is_some()&&r.first_loss.is_none()&&end-a.birth<DAY})};
    let mut f0=vec![];for (&seed,adult) in &founders{let a=&tr.records[seed];f0.push(json!({"founder":seed,"site":a.ordinary_site,"plant":adult.map(frame)}));}
    let mut f1=vec![];for (&id,&p) in &emitted{let a=&tr.records[id];
        f1.push(json!({"seed":id,"mother":p,"birth":a.birth-start,"contact":a.contact,"plant":sprouts.get(&id).copied().map(frame)}));}
    assert_eq!(u.n2_cost_audit[0],u.n2_cost_audit[1]+u.n2_cost_audit[2]);assert!(u.n2_cost_audit[2]<=u.n2_cost_audit[1]);
    let result=json!({"env":envname,"size":n,"meta":meta,"season":season,"ageoff":off,"start":start,"buffer":buffer,"days":days,
        "f0":f0,"f1":f1,"budget":u.n2_cost_audit,"coupons_end":u.n2_coupon.len()});
    fs::write(env::var("REPORT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
