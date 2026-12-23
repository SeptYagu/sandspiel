use super::*;
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};
const R170_D:u32=crate::climate::DAY_TICKS;
const R170_END:u32=42;

#[derive(Default)]
struct Trace {
    valid:BTreeMap<usize,(u32,u32,u32,Value)>,
    ready:BTreeMap<usize,u32>,
}
thread_local!{static TRACE:RefCell<Option<Trace>>=const{RefCell::new(None)};}
pub(crate) fn active()->bool {TRACE.with(|m|m.borrow().is_some())}
fn begin(on:bool){TRACE.with(|m|*m.borrow_mut()=on.then(Trace::default));}
fn finish()->Option<Trace>{TRACE.with(|m|m.borrow_mut().take())}
pub(crate) fn actual_stock_ready(u:&Universe,i:usize){
    let Some(t)=u.life_trial.as_ref()else{return;};
    let Some(seed)=t.positions[i]else{return;};
    if t.records[seed].species!=Species::Seed{return;}
    TRACE.with(|r|if let Some(m)=r.borrow_mut().as_mut() {
        m.ready.entry(seed).or_insert(u.simulation_ticks);
    });
}
pub(crate) fn actual_visit(u:&Universe,i:usize) {
    use Species::*;
    if !active(){return;}
    let h=u.height as usize;let x=i/h;let y=i%h;
    if y==0 || y+1==h || u.cells[i].species!=Organic || u.temperatures[i]<=0
       || !crate::botany::lateral_litter_seed_is_dry_only(u,i-1){return;}
    let floor=u.cells[i+1];
    // A material-specific read only. Do not confuse a still falling litter
    // patch with the new steady-site hydrology question.
    if !matches!(floor.species,Soil|Organic|Stone|Wall){return;}
    let v=match floor.species {Soil=>floor.rb,Organic=>botany::water(floor.ra),_=>0};
    if v>=2 && u.temperatures[i+1]>0 {return;}
    let sides=[i.checked_sub(h),if x+1<u.width as usize{Some(i+h)}else{None}];
    let Some(j)=sides.iter().flatten().copied().find(|&j|{
        let c=u.cells[j];c.species==Soil&&u.temperatures[j]>0&&c.rb>=2
    })else{return;};
    let Some(tr)=u.life_trial.as_ref()else{return;};
    let seed=tr.positions[i-1].expect("actual free visible seed in this stock sample");
    let record=&tr.records[seed];
    assert!(record.finish.is_none()&&record.species==Seed);
    let at=u.simulation_ticks;
    let a=json!({"seed":seed,"tick":at,"seedCell":i-1,"litterCell":i,
       "litterW":botany::water(u.cells[i].ra),"litterN":botany::nutrient(u.cells[i].ra),
       "litterTemp":u.temperatures[i],"floor":[floor.species as i16,v as i16,u.temperatures[i+1]],
       "donorSide":j,"donorW":u.cells[j].rb,"oldDonorTemp":u.temperatures[j]});
    TRACE.with(|v|{
       let mut v=v.borrow_mut();let x=v.as_mut().unwrap();
       let row=x.valid.entry(seed).or_insert((at,at,0,a));
       row.1=at;row.2+=1;
    });
}
fn digest(u:&Universe)->String{
    let t=u.life_trial.as_ref().expect("actual original stock lineages");
    let data=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
      "t":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),
      "weather":u.weather_checkpoint(),"parked":u.shared_bed_checkpoint(),"lineage":t,
      "grass":[u.grass_seed_birth_observation(),u.grass_germination_observation()],
      "animals":[u.animal_birth_observation(),u.animal_death_observation()],
      "ambient":u.natural_colony_arrivals(),"flows":[u.water_flow_observation(),u.grass_mineral_flow_observation()]});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&data).unwrap()))
}

#[test]
#[ignore]
fn r170_native_exact_wick_window(){
    use Species::*;
    let run=|case:u8,on:bool|{
        let mut s=Scenario::new(9,9); s.u.test_shared_bed=true;
        s.u.seed_initial_simulation(1512045397);
        let (x,y)=(4,4);let i=s.idx(x,y);let seed=i-1;
        s.set_with(x,y-1,Seed,30,0);
        s.set_with(x,y,Organic,botany::pack(if case==6{1}else{0},if case==4{0}else{3}),5);
        s.set_with(x,y+1,if case==5{Water}else{Soil},5,if case==1{2}else{1});
        s.set_with(x+1,y,Soil,7,if case==2{1}else{3});s.set(x+1,y+1,Wall);
        s.u.temperatures.fill(18);
        if case==3{s.u.temperatures[i+s.h]=0;}
        if case==7{s.u.temperatures[seed]=2;}
        Trial::start(&mut s.u,false);
        let owner=s.u.life_trial.as_ref().unwrap().positions[seed].unwrap();
        // Native colonization schedule is 150 staggered ecology phases,
        // derived from the original 9600-tick standard day.
        let visit=(R170_D/8/8) as usize;
        s.u.simulation_ticks=8*((i%visit) as u32);
        let before=s.u.ecology_stats()[25..=26].to_vec();
        let pre=digest(&s.u);begin(on);
        crate::colonization::step(&mut s.u);
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
        assert_eq!(t.positions[seed],Some(owner));
        assert_eq!(botany::water(s.u.cells[i].ra),u8::from(case==1||case==6));
        let state=json!({"case":case,"before":pre,"after":digest(&s.u),"tick":s.u.simulation_ticks,
          "stockLitterW":botany::water(s.u.cells[i].ra),"knownSeed":owner,"actualWholeWN":before});
        (state,finish())
    };
    let mut rows=Vec::new();
    for case in 0..=7{
       let (off,n)=run(case,false);assert!(n.is_none());
       let (on,tr)=run(case,true);let tr=tr.unwrap();
       assert_eq!(off,on);
       let seen=tr.valid.len();
       assert_eq!(seen,(case==0) as usize);
       if let Some(p)=tr.valid.values().next(){
          assert_eq!(p.2,1);assert_eq!(p.3["seed"],on["knownSeed"]);assert_eq!(p.3["donorW"],json!(3));
       }
       rows.push(json!({"exactBoth":on,"actualShadow":tr.valid}));
    }
    fs::write(env::var("R170_RESULT").unwrap(),serde_json::to_vec(&json!({"nativeNoTreatment":true,"cases":rows})).unwrap()).unwrap();
}

fn setup(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R170_OPEN").unwrap());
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
            _=>panic!("not a stock initial species")};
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
    (s,m)
}
#[test]
#[ignore]
fn r170_stock_lateral_wick_survey(){
    use Species::*;
    let label=env::var("R170_CASE").unwrap();
    let arm=env::var("R170_ARM").unwrap();
    let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("known frozen arms")};
    let (mut s,m)=setup(&label);begin(on);
    let start=s.u.simulation_ticks;
    let budget=s.u.ecology_stats()[25..=26].to_vec();
    let roster=s.u.life_trial.as_ref().unwrap().records.iter().enumerate().filter_map(|(i,r)|
       (r.species==Seed&&r.parent.is_none()&&!r.arrival&&r.birth==start).then_some(i)).collect::<BTreeSet<_>>();
    assert_eq!(roster.len(),m["Seed"].as_u64().unwrap() as usize);
    let mut days=Vec::new();
    for d in 0..=R170_END {
      if d>0{s.run(R170_D);}
      let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
      let q=u.ecology_stats();let w=u.ecology_water_ledger();let n=u.ecology_mineral_ledger();
      assert_eq!(&q[25..=26],budget.as_slice());assert_eq!(u.simulation_ticks,start+d*R170_D);
      assert_eq!([w.iter().sum::<u32>(),n.iter().sum::<u32>()],[q[25],q[26]]);
      days.push(json!([d,u.simulation_ticks,digest(u),w,n,q[Plant as usize],q[Fungus as usize],q[Mite as usize]]));
    }
    let t=s.u.life_trial.as_ref().unwrap();
    let births=t.records.iter().enumerate().filter_map(|(i,s)|{
        if s.species!=Seed||s.arrival||s.birth>start+28*R170_D{return None;}
        let p=s.parent?;let f=&t.records[p];let a=f.parent?;
        if f.arrival||f.species!=Plant||!roster.contains(&a){return None;}
        let end=s.finish.map(|(q,k)|(q,format!("{k:?}")));
        Some((i,json!({"seed":i,"mother":p,"originalParentSeed":a,"born":s.birth,"end":end})))
    }).collect::<BTreeMap<_,_>>();
    let trace=finish().map(|tr|{
        let Trace{valid,ready}=tr;
        let rows=valid.into_iter().filter_map(|(id,(first,last,passes,initial))|{
           let born=births.get(&id)?;
           assert!(first>=born["born"].as_u64().unwrap() as u32);
           let s=&t.records[id];
           if let Some((q,_))=s.finish{assert!(last<=q);}
           Some(json!({"grain":born,"first":first,"last":last,"actualVisits":passes,"initialContact":initial,
                       "realStockFirstReady":ready.get(&id)}))
        }).collect::<Vec<_>>();
        rows
    });
    let result=json!({"case":label,"arm":arm,"normalAge":true,"opening":m,"budget":budget,"roster":roster,
       "trueDirectNewSeeds":births,"days":days,"truePhysicalWitnesses":trace});
    fs::write(env::var("R170_RESULT").unwrap(),serde_json::to_vec(&result).unwrap()).unwrap();
}
