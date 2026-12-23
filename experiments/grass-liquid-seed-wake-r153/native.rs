use super::*;
use crate::SandApi;
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{cell::RefCell,collections::BTreeMap,env,fs,path::PathBuf};

const DAY:u32=crate::climate::DAY_TICKS;
const END:u32=35;
const FIRST:u32=28;

#[derive(Clone,Copy,Serialize)]
struct Motion {seed:usize,source:usize,dest:usize,dx:i32,at:u32,bed:Option<usize>,seed_pos:usize,
    stored_water:u8,stored_mineral:u8,from_initial_plant:bool}
pub(crate) struct Intent{ data:Motion,heat:i16,from:Cell,old_into:Species,seed_cell:Cell,seed_birth:u16 }
#[derive(Default)]
struct Observe{start:u32,fixture:bool,events:u64,qualified:u64,first:BTreeMap<usize,Motion>,bank:BTreeMap<usize,Motion>}
thread_local!{static TRACE:RefCell<Option<Observe>>=const{RefCell::new(None)};}
fn start(on:bool,at:u32,fixture:bool){
    TRACE.with(|t|*t.borrow_mut()=on.then(||Observe{start:at,fixture,..Observe::default()}));
}
fn take()->Option<Observe>{TRACE.with(|t|t.borrow_mut().take())}
pub(crate) fn at_liquid_origin(api:&SandApi<'_>,dx:i32)->Option<Intent>{
    TRACE.with(|t|{
        let t=t.borrow();let m=t.as_ref()?;
        let u=&*api.universe;
        let (x,y)=(api.x,api.y);let (w,h)=(u.width,u.height);
        if y<1||y>=h||dx==0||dx.abs()>2||x+dx<0||x+dx>=w{return None;}
        let now=u.simulation_ticks;
        if now>=m.start+DAY*FIRST{return None;}
        let a=u.get_index(x,y);let b=u.get_index(x+dx,y);let pos=a-1;
        if u.cells[pos].species!=Seed||u.cells[a].species!=Species::Water{return None;}
        let tr=u.life_trial.as_ref()?;
        let id=tr.positions[pos].expect("actual free original Seed identity");
        let seed=&tr.records[id];
        if seed.species!=Seed || seed.finish.is_some() || seed.arrival {return None;}
        let parent=seed.parent.and_then(|id|tr.records.get(id));
        if !m.fixture && !parent.is_some_and(|p|p.species==Plant && !p.arrival){return None;}
        assert!(!matches!(lifecycle::stage_at(u,pos),lifecycle::Stage::Expired)||!m.fixture);
        if matches!(lifecycle::stage_at(u,pos),lifecycle::Stage::Expired){return None;}
        let from_initial=parent.and_then(|r|r.parent).is_some_and(|id|{
            let z=&tr.records[id];z.species==Seed && !z.arrival && z.parent.is_none()
        });
        let direction=dx.signum();let bx=x+dx+direction;
        let corridor=(1..=dx.abs()).all(|i|u.cells[u.get_index(x+i*direction,y-1)].species==Species::Empty);
        let bank=if corridor && bx>=0 && bx<w {
            let j=u.get_index(bx,y);let above=j-1;let ground=u.cells[j];
            let (water,n)=match ground.species{
               Species::Soil=>(ground.rb,ground.ra),
               Species::Organic=>(botany::water(ground.ra),botany::nutrient(ground.ra)),
               _=>(0,0)
            };
            let safety=[if y>=2{Some(above-1)}else{None},if bx>=1{Some(u.get_index(bx-1,y-1))}else{None},
                if bx+1<w{Some(u.get_index(bx+1,y-1))}else{None}];
            let safe=safety.iter().flatten().all(|&k|!matches!(u.cells[k].species,Species::Fire|Species::Lava));
            (safe&&u.cells[above].species==Species::Empty&&u.temperatures[j]>0&&water>0&&n>0
                &&(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[pos])
                &&(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[above])
                &&crate::sprout::cover_blocker(u,above,(y-1) as usize)==0).then_some(j)
        }else{None};
        let (stored_water,stored_mineral)=bank.map_or((0,0),|j|match u.cells[j].species{
            Species::Soil=>(u.cells[j].rb,u.cells[j].ra),_ => (botany::water(u.cells[j].ra),botany::nutrient(u.cells[j].ra))
        });
        Some(Intent{data:Motion{seed:id,source:a,dest:b,dx,at:now,bed:bank,seed_pos:pos,stored_water,stored_mineral,from_initial_plant:from_initial},
           heat:u.temperatures[a],from:u.cells[a],old_into:u.cells[b].species,seed_cell:u.cells[pos],seed_birth:u.birth[pos]})
    })
}
pub(crate) fn after_liquid_move(api:&SandApi<'_>,intent:Option<Intent>){
    let Some(held)=intent else{return;};let z=held.data;let u=&*api.universe;
    assert_eq!(u.simulation_ticks,z.at);
    assert_eq!(u.cells[z.source].species,held.old_into);
    assert_ne!(held.old_into,Species::Water);
    assert_eq!(u.cells[z.dest].species,Species::Water);
    assert_eq!(u.cells[z.dest].ra,held.from.ra);
    assert_eq!(u.temperatures[z.dest],held.heat);
    assert!(u.cells[z.seed_pos]==held.seed_cell && u.birth[z.seed_pos]==held.seed_birth);
    assert_eq!(u.life_trial.as_ref().unwrap().positions[z.seed_pos],Some(z.seed));
    TRACE.with(|q|{
        let mut r=q.borrow_mut();let m=r.as_mut().unwrap();
        m.events+=1;m.first.entry(z.seed).or_insert(z);
        if z.bed.is_some(){m.qualified+=1;m.bank.entry(z.seed).or_insert(z);}
    });
}
fn digest(u:&Universe)->String{
 let v=json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,"burn":u.burns,
     "tick":[u.simulation_ticks,u.generation as u32,u.thermal_tick as u32],"rng":u.simulation_random_state(),"weather":u.weather_checkpoint(),
     "track":u.life_trial,"bed":u.shared_bed_checkpoint(),"waterFlow":u.water_flow_observation(),
     "mineralFlow":u.grass_mineral_flow_observation(),"animalBirth":u.animal_birth_observation(),
     "animalDeath":u.animal_death_observation(),"grassBirth":u.grass_seed_birth_observation(),
     "germ":u.grass_germination_observation(),"arrivals":u.natural_colony_arrivals()});
 format!("{:x}",Sha256::digest(serde_json::to_vec(&v).unwrap()))
}
fn open(label:&str)->(Scenario,Value){
    use Species::*;
    let p=PathBuf::from(env::var("R153_OPEN").unwrap());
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
    (s,m)
}
#[test]
#[ignore]
fn r153_stock_flow_and_genuine_grass(){
    let label=env::var("R153_CASE").unwrap();let arm=env::var("R153_ARM").unwrap();
    let on=match arm.as_str(){"on"=>true,"off"=>false,_=>panic!("arm")};
    let (mut s,opening)=open(&label);
    let begin=s.u.simulation_ticks;
    s.u.start_water_flow_observation();s.u.start_grass_mineral_flow_observation();
    let frozen=s.u.ecology_stats()[25..=26].to_vec();
    start(on,begin,false);
    let mut checkpoints=Vec::new();
    for day in 0..=END{
        if day>0{s.run(DAY);}
        let u=&s.u;let tr=u.life_trial.as_ref().unwrap();tr.audit(u);
        assert!(!tr.no_expiry);
        assert_eq!(u.simulation_ticks,begin+day*DAY);
        assert_eq!(&u.ecology_stats()[25..=26],frozen.as_slice());
        checkpoints.push((day,u.simulation_ticks,digest(u),u.simulation_random_state(),frozen.clone()));
    }
    let tr=s.u.life_trial.as_ref().unwrap();
    let raw=take().map(|data|{
        let mut outcomes=Vec::new();let mut germinated=BTreeMap::new();
        for (j,act) in tr.records.iter().enumerate(){
           if act.species==Plant {if let Some(p)=act.parent{germinated.insert(p,j);}}
        }
        for (&id,event) in data.bank.iter(){
            let r=&tr.records[id];assert_eq!(r.species,Seed);
            let o=r.parent.expect("true live parent at real old production");
            assert_eq!(tr.records[o].species,Plant);assert!(r.birth<=event.at);
            assert!(event.at<begin+FIRST*DAY);
            let germ=germinated.get(&id).map(|&j|{assert_eq!(r.finish.unwrap().1,Outcome::Germinated);
                let endpoint=tr.records[j].finish.map(|(a,b)|(a,format!("{:?}",b)));
                (j,tr.records[j].birth,endpoint)
            });
            outcomes.push(json!({"trueSeed":id,"trueParent":o,"trueBorn":r.birth,"priorSurface":data.first[&id],
               "strictBank":event,"seedEndpoint":r.finish.map(|(t,c)|(t,format!("{:?}",c))),"actualOlderStockGerm":germ}));
        }
        let true_total=tr.records.iter().filter(|r|r.species==Seed && !r.arrival &&
           r.parent.is_some_and(|id|tr.records[id].species==Plant&&!tr.records[id].arrival)).count();
        json!({"boardRealParentSeeds":true_total,"allActualMovingWaterEvents":data.events,"strictBankEvents":data.qualified,
            "firstSameSeedActualSurface":data.first,"bankSameSeedFate":outcomes})
    });
    fs::write(env::var("R153_RESULT").unwrap(),serde_json::to_vec(&json!({"case":label,"arm":arm,"opening":opening,
       "normalAge":true,"checks":checkpoints,"trace":raw})).unwrap()).unwrap();
}

fn micro(dx:i32,dry:bool,covered:bool,source:Species,on:bool)->(String,Option<Observe>){
    let (x,y)=(4usize,4usize);let mut s=Scenario::new(9,8);
    s.u.seed_initial_simulation(120972481);
    s.u.temperatures.fill(22);
    for a in 0..9{s.set(a,y+1,Species::Wall);}
    let flow=if dx<0{111}else{110};
    let dest=(x as i32+dx) as usize;let bed=(dest as i32+dx.signum()) as usize;
    s.set_with(x,y,Species::Water,flow,0);
    s.set_with(x,y-1,source,30,0);
    s.set_with(bed,y,Species::Soil,6,if dry{0}else{4});
    if covered {
       let flat=(x as i32+dx.signum()) as usize;
       s.set(flat,y-1,Species::Wall);
    }
    Trial::start(&mut s.u,false);
    let a=s.idx(x,y);let b=s.idx(dest,y);let old=s.u.cells[a];
    let climate=s.u.temperatures[a];
    let equal=s.u.ecology_stats()[25..=26].to_vec();
    let grain=s.u.cells[a-1];let id=s.u.life_trial.as_ref().unwrap().positions[a-1];
    start(on,0,true);
    crate::species::update_water(old,SandApi{x:x as i32,y:y as i32,universe:&mut s.u});
    assert_eq!(s.u.cells[a].species,Species::Empty);
    assert_eq!((s.u.cells[b].species,s.u.cells[b].ra,s.u.temperatures[b]),(Species::Water,flow,climate));
    assert_eq!(s.u.ecology_stats()[25..=26],equal[..]);
    assert!(s.u.cells[a-1]==grain && s.u.life_trial.as_ref().unwrap().positions[a-1]==id);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    (digest(&s.u),take())
}
#[test]
#[ignore]
fn r153_actual_flow_observer_guard(){
    let fixtures=[(2,false,false,Seed,1,1),(-1,false,false,Seed,1,1),
       (2,true,false,Seed,1,0),(2,false,true,Seed,1,0),(2,false,false,TreeSeed,0,0)];
    let mut outcomes=Vec::new();
    for (dx,dry,covered,role,water,candidate) in fixtures{
        let (a,_)=micro(dx,dry,covered,role,false);let (b,t)=micro(dx,dry,covered,role,true);
        assert_eq!(a,b);let t=t.unwrap();assert_eq!((t.events,t.qualified),(water,candidate));
        assert_eq!(t.bank.len(),candidate as usize);
        for v in t.bank.values(){assert_eq!(v.dx,dx);assert_eq!((v.stored_water,v.stored_mineral),(4,6));}
        outcomes.push(json!({"dx":dx,"dry":dry,"covered":covered,"seedSpecies":role as u8,
             "actualNativeWaterAndSeed":water,"strictBank":candidate,"physicalObserverSame":true}));
    }
    fs::write(env::var("R153_RESULT").unwrap(),serde_json::to_vec(&json!({"native":true,"checks":outcomes})).unwrap()).unwrap();
}
