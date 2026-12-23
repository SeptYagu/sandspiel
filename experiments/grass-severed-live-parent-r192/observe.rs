use super::*;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf};

#[derive(Default)]
struct Tape {
    on: bool,
    // Every confirmed native detachment, mature/old, same viable
    // directly rooted owner, reachable ready soil, stock E>=12.
    n: [u64;5],
    stage: [u64;4],
    eligible_w_n: [u64;2],
    eligible: Vec<Value>,
    pending: Vec<Pending>,
}
#[derive(Clone)]
struct Pending {
    i: usize,
    old: Cell,
    stage: usize,
    same: Option<usize>,
    route: Option<usize>,
    paid: Option<Value>,
}
thread_local!{static TAPE: RefCell<Option<Tape>>=const{RefCell::new(None)};}
fn begin(on:bool){TAPE.with(|p|{let mut t=p.borrow_mut();assert!(t.is_none());*t=Some(Tape{on,..Tape::default()});});}
fn end()->Tape{TAPE.with(|p|p.borrow_mut().take().unwrap())}
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [(i%h+1<h).then_some(i+1),i.checked_sub(h),(i+h<len).then_some(i+h),i.checked_sub(1).filter(|_|i%h>0)]
}
fn anchor(u:&Universe,i:usize)->bool{
    faces(i,u.height as usize,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic))
}
fn warm(t:i16)->bool{(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t)}
fn route(u:&Universe,i:usize)->Option<usize>{
    let h=u.height as usize;
    for gap in 1..=6 {
        if i%h+gap>=h{return None;}
        let j=i+gap;let c=u.cells[j];
        if c.species==Species::Empty{continue;}
        return (gap>=2&&c.species==Species::Soil&&c.ra>0&&c.rb>0&&
              warm(u.temperatures[j])&&warm(u.temperatures[j-1])).then_some(j);
    }
    None
}
pub(crate) fn before(u:&Universe,plants:&[usize],rooted:&[bool]){
    TAPE.with(|p|{
        let mut p=p.borrow_mut();let Some(v)=p.as_mut().filter(|x|x.on)else{return;};
        assert!(v.pending.is_empty());
        if !plants.iter().any(|&i|!rooted[i]){return;}
        let t=u.life_trial.as_ref().unwrap();
        let mut live=BTreeMap::new();
        for &i in plants {
            let c=u.cells[i];
            assert_eq!(c.species,Species::Plant);
            if !rooted[i]||c.ra==0||!anchor(u,i)||
               matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Expired){continue;}
            let id=t.positions[i].unwrap();assert!(t.records[id].finish.is_none());
            live.entry(id).or_insert(i);
        }
        for &i in plants {
            if rooted[i]{continue;}
            let c=u.cells[i];let id=t.positions[i].unwrap();let record=&t.records[id];
            assert_eq!(record.species,Species::Plant);
            assert!(record.finish.is_none());
            let stage=lifecycle::stage_at(u,i) as usize;
            let same=if matches!(stage,1|2)&&!record.arrival {live.get(&id).copied()} else {None};
            let bed=same.and_then(|_|route(u,i));
            let paid=match (same,bed) {
                (Some(k),Some(j)) if c.ra>=12 => Some(json!({
                    "i":i,"r":k,"j":j,"id":id,"tick":u.simulation_ticks,"age":u.simulation_ticks-record.birth,
                    "source":c,"stage":stage,"root":u.cells[k],"soil":u.cells[j],
                    "emptyPath":(i+1..j).map(|x|[x,u.cells[x].species as usize]).collect::<Vec<_>>(),
                    "rootSupport":faces(k,u.height as usize,u.cells.len())[..3].iter().flatten()
                        .filter(|&&g|matches!(u.cells[g].species,Species::Soil|Species::Organic))
                        .map(|&g|(g,u.cells[g])).collect::<Vec<_>>(),
                    "sourceTemperature":u.temperatures[i],"landTemperature":u.temperatures[j-1],"bedTemperature":u.temperatures[j],
                    "w":botany::water(c.rb),"n":botany::nutrient(c.rb)+1
                })),
                _=>None
            };
            v.pending.push(Pending{i,old:c,stage,same,route:bed,paid});
        }
    });
}
pub(crate) fn after(u:&Universe){
    TAPE.with(|p|{
        let mut p=p.borrow_mut();let Some(v)=p.as_mut().filter(|x|x.on)else{return;};
        if v.pending.is_empty(){return;}
        let t=u.life_trial.as_ref().unwrap();
        for q in v.pending.drain(..) {
            let c=u.cells[q.i];
            assert_eq!(c.species,Species::Organic);
            assert_eq!((c.ra,c.rb,u.birth[q.i]),(botany::pack(botany::water(q.old.rb),botany::nutrient(q.old.rb)+1),0,0));
            assert!(t.positions[q.i].is_none());
            v.n[0]+=1;v.stage[q.stage]+=1;
            if matches!(q.stage,1|2){v.n[1]+=1;}
            if q.same.is_some(){v.n[2]+=1;}
            if q.route.is_some(){v.n[3]+=1;}
            if let Some(mut x)=q.paid{
                let k=q.same.unwrap();let id=t.positions[k].unwrap();
                assert_eq!(x["id"],json!(id));assert!(t.records[id].finish.is_none());
                assert_eq!(u.cells[k].species,Species::Plant);assert!(anchor(u,k));
                v.n[4]+=1;v.eligible_w_n[0]+=u64::from(botany::water(q.old.rb));
                v.eligible_w_n[1]+=u64::from(botany::nutrient(q.old.rb)+1);
                x["actualLitter"]=json!(c);v.eligible.push(x);
            }
        }
    });
}
fn state(u:&Universe)->String{
    let v=json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"tick":u.simulation_ticks,
        "generation":u.generation as u32,"thermalTick":u.thermal_tick as u32,"wind":u.winds,"burns":u.burns,
        "rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),"bank":u.shared_bed_checkpoint(),
        "arrivals":u.natural_colony_arrivals(),"trial":u.life_trial.as_ref().unwrap(),
        "nativeSeedBirthCounter":u.grass_seed_birth_observation(),"nativeMiteBirthCounter":u.animal_birth_observation(),
        "nativeMiteDeathCounter":u.animal_death_observation()});
    format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn ledger(u:&Universe)->[u32;2]{
    let s=u.ecology_stats();
    let wn=[u.ecology_water_ledger().iter().sum::<u32>(),u.ecology_mineral_ledger().iter().sum::<u32>()];
    assert_eq!(wn,[s[25],s[26]]);wn
}
#[test]
#[ignore]
fn r192_native_confirmed_detachment_observer(){
    use Species::*;
    const CASES:[&str;7]=["real-live-same-owner","young","unrelated-coarse-age","dry-soil","frozen-soil","wall","still-rooted"];
    fn trial(name:&str,rng:u32)->(Scenario,usize,usize,usize){
        let mut s=Scenario::new(12,14);
        let (root,tip,other)=(s.idx(4,7),s.idx(4,6),s.idx(8,7));
        s.set_with(4,7,Plant,94,botany::pack(2,2));
        s.set_with(8,7,Plant,58,botany::pack(2,1));
        s.set_with(4,8,Soil,7,3);
        s.set_with(8,8,Soil,7,3);
        s.set_with(6,9,Soil,8,if name=="dry-soil"{0}else{3});
        if name=="wall"{s.set(6,8,Wall);}
        s.u.temperatures.fill(18);
        if name=="frozen-soil"{let j=s.idx(6,9);s.u.temperatures[j]=0;}
        s.u.seed_initial_simulation(rng);Trial::start(&mut s.u,false);
        lifecycle::born(&mut s.u,root);lifecycle::born(&mut s.u,other);
        let wn=ledger(&s.u);
        s.u.simulation_ticks+=8;s.u.marks.clear();
        botany::step_cell(&mut s.u,4,7,100);
        assert_eq!(ledger(&s.u),wn);
        (s,root,tip,other)
    }
    let fixed=(1..=128).find(|&seed|{
        let (s,root,tip,_)=trial(CASES[0],seed);
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();
        u.cells[tip].species==Plant && t.positions[root]==t.positions[tip]&&u.cells[tip].ra>=12
    }).expect("native old paid clone; no synthesized observer input");
    let mut out=vec![];
    for name in CASES {
        let mut ids=vec![];let mut rows=vec![];
        for on in [false,true]{
            let (mut s,root,tip,other)=trial(name,fixed);
            let u=&mut s.u;
            assert_eq!(u.cells[tip].species,Plant);
            assert_eq!(u.birth[root],u.birth[other]);
            let t=u.life_trial.as_ref().unwrap();
            let id=t.positions[root].unwrap();
            assert_eq!(t.positions[tip],Some(id),"real clone keeps its true original owner");
            assert_ne!(t.positions[other],Some(id),"same stamp does not establish ownership");
            let budget=ledger(u);
            let (src,x,y,dx,dy)=if name=="unrelated-coarse-age"{(other,8,7,-2,-1)}else{(tip,4,6,2,0)};
            let placed=u.get_index(x+dx,y+dy);
            let before=u.cells[src];
            if name!="still-rooted"{
                assert_eq!(u.cells[placed].species,Empty);
                let moved_id=u.life_trial.as_ref().unwrap().positions[src];
                crate::SandApi{x,y,universe:&mut *u}.move_to(dx,dy,before,false);
                assert_eq!(u.life_trial.as_ref().unwrap().positions[placed],moved_id);
            }
            if name!="young"{u.simulation_ticks=4808;}
            u.marks.clear();
            assert_eq!(lifecycle::stage_at(u,root) as usize,if name=="young"{0}else{1});
            let pre=state(u);
            begin(on);
            botany::transport(u);
            let tape=end();let post=state(u);
            assert_eq!(ledger(u),budget);u.life_trial.as_ref().unwrap().audit(u);
            assert_eq!(u.life_trial.as_ref().unwrap().positions[root],Some(id));
            if name=="still-rooted"{assert_eq!(u.cells[tip].species,Plant);}
            else{
                assert_eq!(u.cells[placed].species,Organic);
                assert_eq!(u.cells[placed].ra,botany::pack(botany::water(before.rb),botany::nutrient(before.rb)+1));
            }
            assert_eq!(tape.n[0],u64::from(on&&name!="still-rooted"),"{name}");
            assert_eq!(tape.n[4],u64::from(on&&name==CASES[0]),"{name}");
            ids.push([pre,post]);
            rows.push(json!({"enabled":on,"stockWandN":budget,"funnel":tape.n,"stages":tape.stage,"rows":tape.eligible}));
        }
        assert_eq!(ids[0],ids[1],"instrument cannot affect physical or lineage state");
        out.push(json!({"case":name,"stockStateBeforeAfter":ids[0],"arms":rows}));
    }
    fs::write(env::var("R192_RESULT").unwrap(),serde_json::to_vec(&json!({"nativeObserverOnly":true,"paidCloneRng":fixed,"cases":out})).unwrap()).unwrap();
}

const R192_DAY:u32=crate::climate::DAY_TICKS;
const R192_CUT:u32=42;
const R192_END:u32=R192_CUT+7;
fn open(label:&str)->(Scenario,Value,bool){
    use Species::*;
    if label.starts_with("f0-"){
       let (rng,day,offset,web)=match label {
          "f0-g-s"=>(1238801181u32,0,0,false),"f0-g-a"=>(4186613992u32,20,0,true),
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
       s.u.restore_simulation_ticks(day*R192_DAY);
       Trial::start(&mut s.u,false);
       for k in 0..100{let i=s.idx(1+3*k,y);lifecycle::born(&mut s.u,i);}
       assert_eq!(s.count(Plant),100);
       let q=s.u.ecology_stats();
       let m=json!({"label":label,"n":n,"height":h,"controlled":true,"evolution":rng,"openingTick":day*R192_DAY,
         "startTemp":18+offset,"initialAnimals":web,"W":q[25],"N":q[26],"carriedOrganic":q[Organic as usize]});
       return(s,m,true);
    }
    let p=PathBuf::from(env::var("R192_OPEN").unwrap());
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
fn r192_ordinary_stock_real_detachments(){
    use Species::*;
    let label=env::var("R192_CASE").unwrap();let arm=env::var("R192_ARM").unwrap();
    let on=match arm.as_str(){"off"=>false,"on"=>true,_=>panic!("observer parity arm")};
    let (mut s,opening,f0)=open(&label);
    let start=s.u.simulation_ticks();let wn=ledger(&s.u);
    let t=s.u.life_trial.as_ref().unwrap();
    let role=if f0{Plant}else{Seed};
    let roster:BTreeSet<_>=t.records.iter().enumerate().filter_map(|(i,r)|
        (!r.arrival&&r.birth==start&&r.parent.is_none()&&r.species==role).then_some(i)).collect();
    assert_eq!(roster.len(),if f0{100}else{opening["Seed"].as_u64().unwrap() as usize});
    begin(on);
    let mut days=vec![];
    for day in 0..=R192_END {
        if day>0{s.run(R192_DAY);}
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
        assert_eq!(u.simulation_ticks(),start+day*R192_DAY);
        assert_eq!(ledger(u),wn);assert!(!t.no_expiry);
        let q=u.ecology_stats();
        days.push(json!({"day":day,"tick":u.simulation_ticks(),"state":state(u),"wn":wn,"grass":q[Plant as usize],
            "fungi":q[Fungus as usize],"litter":q[Organic as usize],"mites":q[Mite as usize],"predators":q[Predator as usize],
            "water":u.ecology_water_ledger(),"minerals":u.ecology_mineral_ledger()}));
    }
    let mut tape=end();assert!(tape.pending.is_empty());
    let u=&s.u;let t=u.life_trial.as_ref().unwrap();
    let direct=|owner:usize| {
        let r=&t.records[owner];
        !r.arrival&&r.species==Plant&&
        if f0 {roster.contains(&owner)}else{r.parent.is_some_and(|seed|roster.contains(&seed))}
    };
    let owner_ids:BTreeSet<usize>=tape.eligible.iter().map(|x|x["id"].as_u64().unwrap() as usize).collect();
    let owner_records:Vec<_>=owner_ids.into_iter().map(|i|{
        let r=&t.records[i];json!([i,r.birth,r.finish.map(|(a,b)|(a,format!("{b:?}"))),direct(i)])
    }).collect();
    let seeds:Vec<_>=t.records.iter().enumerate().filter_map(|(i,r)|{
        let p=r.parent?;
        (r.species==Seed&&!r.arrival&&direct(p)&&r.birth<=start+R192_CUT*R192_DAY).then(||json!([i,p,r.birth]))
    }).collect();
    let parent_rows:Vec<_>=if f0{
        roster.iter().map(|&i|{
            let r=&t.records[i];
            let (f,o)=r.finish.expect("complete actual original founder lifetime retention, no substitution");
            assert!(f<=start+R192_CUT*R192_DAY);json!([i,f,format!("{o:?}")])
        }).collect()
    }else{vec![]};
    tape.eligible.sort_by_key(|x|(x["tick"].as_u64().unwrap(),x["i"].as_u64().unwrap()));
    let report=json!({"case":label,"arm":arm,"founderFixture":f0,"normalAge":true,"opening":opening,
        "roster":roster,"days":days,"actualStockFounderRows":parent_rows,"actualStockDirectSeeds":seeds,
        "funnel":tape.n,"stages":tape.stage,"litterWandNAtPossibleRoute":tape.eligible_w_n,
        "actuallyDetachedExistingTissues":tape.eligible,"trackedExistingOwners":owner_records});
    fs::write(env::var("R192_RESULT").unwrap(),serde_json::to_vec(&report).unwrap()).unwrap();
}
