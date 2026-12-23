use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::{Cell as Toggle,RefCell},collections::{BTreeMap,BTreeSet,VecDeque},env,fs,path::PathBuf};
const R169_D:u32=crate::climate::DAY_TICKS;
const R169_END:u32=90;
thread_local!{
    static R169_ACTIVE:Toggle<bool>=const{Toggle::new(false)};
    static R169_EXPIRY:RefCell<BTreeMap<usize,Value>>=const{RefCell::new(BTreeMap::new())};
    static R169_MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};
}
pub(crate) fn active()->bool {R169_ACTIVE.with(Toggle::get)}
pub(crate) fn expiry(u:&Universe,i:usize,ready:bool) {
    let grain=u.cells[i]; assert_eq!(grain.species,Species::Seed);
    let tr=u.life_trial.as_ref().expect("actual expired original identity");
    let owner=tr.positions[i].expect("actual visible seed");
    let r=&tr.records[owner]; let now=u.simulation_ticks;
    assert_eq!(r.species,Species::Seed);assert!(r.finish.is_none()&&now>=r.birth);
    let x=i/(u.height as usize);
    let h=u.height as usize;
    let bed=if i%h+1<h{
       let b=u.cells[i+1];
       Some([b.species as i64,b.ra as i64,b.rb as i64,u.temperatures[i+1] as i64])
    }else{None};
    R169_EXPIRY.with(|v|{
      assert!(v.borrow_mut().insert(owner,json!({"seed":owner,"x":x,"y":i%h,"born":r.birth,
          "tick":now,"originalAgeStamp":u.birth[i],"realBodyT":u.temperatures[i],"actualBed":bed,
          "ordinaryReadyIgnoringExpiry":ready})).is_none());
    });
}
pub(crate) fn r169_meal(a:Species,b:Species) {
    use Species::*;
    let index=match(a,b){(Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,(Mite,TreeLeaf)=>3,
        (Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return};
    R169_MEALS.with(|m|if let Some(t)=m.borrow_mut().as_mut(){t[index]+=1;});
}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn grounded_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u; let r=u.life_trial.as_ref().unwrap();
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten()
          .any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut rooted=BTreeSet::new();let mut food=BTreeSet::new();let mut cells=0;
    while let Some(i)=q.pop_front() {
        let owner=r.positions[i].expect("real grass tissue owner");rooted.insert(owner);
        let fs=faces(i,s.h,u.cells.len());
        if u.cells[i].ra>=46&&fs.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
            cells+=1;food.insert(owner);
        }
        for j in fs.iter().flatten().copied(){
            if !seen[j]&&u.cells[j].species==Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
        }
    }
    (rooted,food,cells)
}
fn open_case(label:&str,opening:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R169_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));assert_eq!(m["opening"],json!(opening));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock opening material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let q=s.u.ecology_stats();
    assert_eq!([q[25],q[26],q[Seed as usize],q[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    assert_eq!(q[Seed as usize]>0,opening=="seeded");
    (s,m)
}
fn state(u:&Universe)->String{
    let t=u.life_trial.as_ref().unwrap();
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
       "at":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],
       "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"trial":t,"parked":u.shared_bed_checkpoint(),
       "grass":[u.grass_seed_birth_observation(),u.grass_germination_observation()],
       "animal":[u.animal_birth_observation(),u.animal_death_observation()],
       "resources":[u.water_flow_observation(),u.grass_mineral_flow_observation()],
       "arrival":u.natural_colony_arrivals()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}

#[test]
#[ignore]
fn r169_two_year_lineage(){
    use Species::*;
    let label=env::var("R169_CASE").unwrap();
    let opening=env::var("R169_OPENING").unwrap();
    let mode=env::var("R169_ARM").unwrap();
    let enabled=match mode.as_str(){"on"=>true,"off"=>false,_=>panic!("exact observer arms")};
    let (mut s,m)=open_case(&label,&opening);
    let start=s.u.simulation_ticks;
    assert!(start==0||start==30*R169_D);
    R169_ACTIVE.with(|v|v.set(enabled));R169_MEALS.with(|m|*m.borrow_mut()=Some([0;6]));
    R169_EXPIRY.with(|v|v.borrow_mut().clear());
    let roster=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,p)|{
        (p.species==Seed && !p.arrival && p.parent.is_none() && p.birth==start).then_some(i)
    }).collect::<BTreeSet<_>>();
    assert_eq!(roster.len(),m["Seed"].as_u64().unwrap() as usize);
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let mut days=Vec::new();let mut durable=BTreeMap::<usize,Value>::new();let mut boundaries=BTreeMap::<u32,Value>::new();
    let anchors=[30*R169_D,40*R169_D,70*R169_D,80*R169_D];
    for d in 0..=R169_END{
        if d>0{s.run(R169_D);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();
        assert!(!t.no_expiry);t.audit(u);
        let q=u.ecology_stats();let at=u.simulation_ticks;
        let water=u.ecology_water_ledger();let minerals=u.ecology_mineral_ledger();
        assert_eq!(at,start+d*R169_D);
        assert_eq!(&q[25..=26],budget.as_slice());
        assert_eq!([water.iter().sum::<u32>(),minerals.iter().sum::<u32>()],[q[25],q[26]]);
        let (roots,edible,foliage)=grounded_food(&s);
        if anchors.contains(&at){
            let mut plant=Vec::new();let mut seed=Vec::new();
            for (i,g) in t.records.iter().enumerate().filter(|(_,g)|g.finish.is_none()){
                if g.species==Seed {seed.push(i);}
                if g.species==Plant&&roots.contains(&i){plant.push(i);}
            }
            boundaries.insert(at,json!({"grass":plant,"seeds":seed,"edible":edible}));
        }
        for &i in &roots{
            let a=&t.records[i];if !(7*R169_D..8*R169_D).contains(&(at-a.birth)){continue;}
            let Some(parent)=a.parent else{continue;};
            assert_eq!(t.records[parent].species,Seed);
            let winter_then_spring=[(30,40),(70,80)].iter().any(|&(w,p)|
                t.records[parent].birth<=w*R169_D && a.birth>=p*R169_D && a.birth<(p+10)*R169_D);
            if winter_then_spring{
               assert!(durable.insert(i,json!([i,parent,a.birth,at,edible.contains(&i)])).is_none());
            }
        }
        let meals=R169_MEALS.with(|r|*r.borrow().as_ref().unwrap());
        days.push(json!({"d":d,"tick":at,"state":state(u),"budgets":[q[25],q[26]],"water":water,"minerals":minerals,
            "foliage":foliage,"Plant":q[Plant as usize],"Seed":q[Seed as usize],"Fungus":q[Fungus as usize],
            "Mite":q[Mite as usize],"Predator":q[Predator as usize],"meals":meals,"trueAmbient":u.natural_colony_arrivals()}));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let identities=t.records.iter().enumerate().filter(|(_,a)|matches!(a.species,Seed|Plant))
        .map(|(i,a)|json!([i,a.species as u8,a.parent,a.birth,a.arrival,a.finish.map(|(end,k)|(end,format!("{k:?}")))]))
        .collect::<Vec<_>>();
    let expired=R169_EXPIRY.with(|v|std::mem::take(&mut *v.borrow_mut()));
    assert!(enabled||expired.is_empty());
    for (&i,v) in &expired{
        let a=&t.records[i];assert_eq!(a.finish,Some((v["tick"].as_u64().unwrap() as u32,Outcome::Expired)));
    }
    let result=json!({"case":label,"opening":opening,"arm":mode,"recipe":m,"budgets":budget,
         "normalAge":true,"days":days,"openingSeeds":roster,"identity":identities,"boundaries":boundaries,
         "springDurable":durable,"expiredVisible":expired});
    fs::write(env::var("R169_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}

#[test]
#[ignore]
fn r169_native_read_only_expiry_guard(){
    use Species::*;
    let run=|code:u8,on:bool|{
        let mut s=Scenario::new(5,6);
        s.u.seed_initial_simulation(779230155);
        let (x,y)=(2,2);let i=s.idx(x,y);let below=s.idx(x,y+1);
        s.set_with(x,y,Seed,30,0);
        s.set_with(x,y+1,Soil,6,if code==1{0}else{4});
        if code==2{s.set(x+1,y,Fire);}
        s.u.temperatures.fill(18);
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
        let uid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        let expiry_clock=lifecycle::assigned_limit_ticks(Seed,0);
        let first=if code==3 {8}else{expiry_clock};
        s.u.simulation_ticks=first;s.u.marks.clear();
        let ledger=s.u.ecology_stats()[25..=26].to_vec();
        let original_donor=s.u.cells[below];
        R169_ACTIVE.with(|v|v.set(on));R169_EXPIRY.with(|v|v.borrow_mut().clear());
        if code<3{botany::step_cell(&mut s.u,x,y,100);}
        else{
           for _ in 0..64 {
              if s.u.cells[i].species!=Seed{break;}
              s.u.simulation_ticks+=8;s.u.marks.clear();botany::step_cell(&mut s.u,x,y,100);
           }
        }
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
        let end=t.records[uid].finish.unwrap();
        assert_eq!(end.1,if code==2{Outcome::Hazard}else if code==3{Outcome::Germinated}else{Outcome::Expired});
        if code!=3{assert_eq!(s.u.cells[below],original_donor);}
        if code==3{assert_eq!((s.u.cells[below].rb,s.u.cells[below].ra),(3,5));}
        let v=R169_EXPIRY.with(|v|std::mem::take(&mut *v.borrow_mut()));
        let r=json!({"case":code,"clock":first,"actualEnd":[end.0,format!("{:?}",end.1)],"state":state(&s.u),"budget":ledger});
        (r,v)
    };
    let mut proof=Vec::new();
    for code in 0..=3 {
        let (stock,none)=run(code,false);let (observed,actual)=run(code,true);
        assert_eq!(stock,observed);
        assert!(none.is_empty());
        if code<2 {
            assert_eq!(actual.len(),1);
            let a=actual.values().next().unwrap();
            assert_eq!(a["ordinaryReadyIgnoringExpiry"],json!(code==0));
            assert_eq!(a["tick"],observed["clock"]);
        }else{assert!(actual.is_empty());}
        proof.push(json!({"state":observed,"visibleAgeProbe":actual}));
    }
    fs::write(env::var("R169_RESULT").unwrap(),serde_json::to_vec(&json!({
        "readOnlyExactNative":true,"noRulesChange":true,"cases":proof
    })).unwrap()).unwrap();
}
