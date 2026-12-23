use sha2::{Digest,Sha256};
use std::{env,fs,path::PathBuf};
const END:u32=22;
fn opening(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(1760779111u32,0,0,false),"f0-g-a"=>(3865784343u32,20,0,true),
          _=>panic!("unknown frozen 100-founder case")};
       let (n,h,y)=(301,17,9);
       let mut s=Scenario::new(n,h);s.u.test_shared_bed=true;
       s.u.seed_initial_simulation(rng);
       s.soil(0,y+1,n,16,4,crate::soil::INITIAL_FERTILITY);
       for x in 0..n {s.set(x,16,Wall);}
       for k in 0..100 {s.set_with(1+3*k,y,Plant,55,crate::botany::pack(1,1));}
       if web{
          for patch in 0..10{
              let x=3+30*patch;s.set(x,y,Wood);
              s.set_with(x+6,y,Organic,crate::botany::pack(2,4),0);
              s.set(x+12,y,Water);s.set(x+18,y-1,Mite);
          }
          for x in [35,185]{s.set(x,y-1,Predator);}
       }
       s.u.temperatures.fill(18+offset);
       s.u.restore_simulation_ticks(day*DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R173_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&fs::read(p.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));
    let (b,heat)=(fs::read(p.join("cells.bin")).unwrap(),fs::read(p.join("heat.bin")).unwrap());
    let n=m["n"].as_u64().unwrap() as usize;
    assert_eq!((b.len(),heat.len()),(4*n*n,2*n*n));
    assert_eq!(m["ShaCells"],json!(format!("{:x}",Sha256::digest(&b))));
    assert_eq!(m["ShaHeat"],json!(format!("{:x}",Sha256::digest(&heat))));
    let mut s=Scenario::new(n,n);
    for (i,c) in b.chunks_exact(4).enumerate(){
        let species=match c[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,
            _=>panic!("not a stock initial terrain material")};
        assert_eq!(c[3],0);
        s.u.cells[i]=crate::Cell{species,ra:c[1],rb:c[2],clock:c[3]};
        s.u.temperatures[i]=i16::from_le_bytes([heat[i*2],heat[i*2+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let v=s.u.ecology_stats();
    assert_eq!([v[25],v[26],v[Seed as usize],v[Water as usize]].map(u64::from),
        ["W","N","Seed","Water"].map(|k|m[k].as_u64().unwrap()));
    (s,m,false)
}

#[test]
#[ignore]
fn r173_stock_actual_early_parent_minerals(){
    use Species::*;
    let label=env::var("R173_CASE").unwrap();
    let arm=env::var("R173_ARM").unwrap();
    let observing=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("fixed observation switch")};
    let (mut s,map,controlled)=opening(&label);
    let origin=s.u.simulation_ticks;
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let t=s.u.life_trial.as_ref().unwrap();
    let init=t.records.iter().enumerate().filter_map(|(i,x)|
      (x.species==(if controlled{Plant}else{Seed}) && x.birth==origin && x.parent.is_none() && !x.arrival).then_some(i))
      .collect::<BTreeSet<_>>();
    assert_eq!(init.len(),if controlled{100}else{map["Seed"].as_u64().unwrap() as usize});
    let mut states=Vec::new();
    start(observing,controlled);
    for day in 0..=END{
        if day>0{s.run(DAY);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();
        t.audit(u);
        assert!(!t.no_expiry);
        let at=u.simulation_ticks;
        let res=u.ecology_stats();
        let wl=u.ecology_water_ledger();let nl=u.ecology_mineral_ledger();
        assert_eq!(at,origin+DAY*day);
        assert_eq!(&res[25..=26],budget.as_slice());
        assert_eq!([wl.iter().sum::<u32>(),nl.iter().sum::<u32>()],[res[25],res[26]]);
        let hash=format!("{:x}",Sha256::digest(serde_json::to_vec(&proof_state(u)).unwrap()));
        states.push(json!({"day":day,"tick":at,"sha":hash,"water":wl,"minerals":nl,
          "plants":res[Plant as usize],"fungi":res[Fungus as usize],"mites":res[Mite as usize]}));
    }
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let founders=t.records.iter().enumerate().filter_map(|(i,x)|{
        let own=if controlled{init.contains(&i)}else{x.parent.is_some_and(|p|init.contains(&p))};
        (x.species==Plant && own && !x.arrival).then_some((i,(x.birth,x.finish.map(|(tick,o)|(tick,format!("{o:?}"))))))
    }).collect::<BTreeMap<_,_>>();
    let direct=t.records.iter().enumerate().filter_map(|(i,x)|{
        if x.species!=Seed||x.arrival{return None;}
        let p=x.parent?;let (born,_)=founders.get(&p)?;
        (x.birth-*born<FIVE).then_some((i,(p,x.birth,x.finish.map(|(tick,o)|(tick,format!("{o:?}"))))))
    }).collect::<BTreeMap<_,_>>();
    let observed=finish().map(|v|{
        let rows=v.rows.into_iter().map(|(id,days)|{
            assert!(founders.contains_key(&id));
            let real=days.into_iter().map(|(day,d)|json!({"ownerDay":day,"positiveBranchN":d.passes_with_n,
              "n0Classes":d.before_choice_n0,"actualPaidBranchSeeds":d.real_paid_seed,"actualPaidClones":d.real_paid_clone,
              "firstExamples":d.first})).collect::<Vec<_>>();
            (id,real)
        }).collect::<BTreeMap<_,_>>();
        json!({"ownerRows":rows,"actualPaidClones":v.act_clones,"actualPaidBranchSeeds":v.act_seeds})
    });
    let ans=json!({"case":label,"arm":arm,"opening":map,"normalAge":true,"initial":init,
      "trueFounders":founders,"first5PhysicalNewSeeds":direct,"states":states,"budget":budget,"observer":observed});
    fs::write(env::var("R173_RESULT").unwrap(),serde_json::to_vec(&ans).unwrap()).unwrap();
}
