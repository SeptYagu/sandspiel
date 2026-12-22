use super::*;
use sha2::{Digest,Sha256};
use std::cell::RefCell;
use std::collections::BTreeMap;

const DAY:u32=crate::climate::DAY_TICKS;
const MAINT:u32=DAY/8;
const MATURE:u32=DAY/2;
const EXPIRE:u32=DAY*3;

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct Body {
    parent:Option<usize>, birth:u32, site:usize, anchor:usize, energy:u8,
    last_split:Option<u32>, status:&'static str, end:Option<u32>,
}
#[derive(Default)]
struct Bed {
    no_age:bool, parts:Vec<Body>, occupied:BTreeMap<usize,usize>, payments:Vec<(u32,Option<usize>,usize,usize,u8,u8)>,
    returns:Vec<(u32,usize,usize,u8,u8)>, photos:Vec<(u32,usize,usize,u8,i16,u8,u8)>,
    dormant:Vec<(u32,usize,Species,u8)>, stranded:Vec<(u32,usize)>,
}
thread_local!{static ACTIVE:RefCell<Option<Bed>>=const{RefCell::new(None)};}
fn start(no_age:bool){ACTIVE.with(|v|*v.borrow_mut()=Some(Bed{no_age,..Bed::default()}));}
fn take()->Bed{ACTIVE.with(|v|v.borrow_mut().take().unwrap())}
fn budget(s:&Scenario)->[u32;2]{
    let r=s.u.ecology_stats();
    let bound=ACTIVE.with(|v|v.borrow().as_ref().map_or(0,|b|b.occupied.len() as u32+b.stranded.len() as u32));
    [r[25],r[26]+bound]
}
fn i_to_xy(u:&Universe,i:usize)->(usize,usize){let h=u.height as usize;(i/h,i%h)}
fn as_i(u:&Universe,x:usize,y:usize)->usize{x*u.height as usize+y}
fn support(u:&Universe,i:usize)->Option<usize>{
    let (_,y)=i_to_xy(u,i);
    (y+2<(u.height as usize)&&u.cells[i+1].species==Species::Soil&&u.cells[i+2].species==Species::Soil)
        .then_some(i+1)
}
fn habitat(u:&Universe,i:usize)->Option<(usize,u8,i16)>{
    let d=support(u,i)?;
    let (x,y)=i_to_xy(u,i);let t=u.temperatures[i];let s=u.cells[d];
    if u.cells[i].species!=Species::Water||!(3..=42).contains(&t)||u.temperatures[d]<=0||s.rb==0{return None;}
    Some((d,crate::climate::light_at(u,x,y),t))
}
fn enroll(b:&mut Bed,u:&mut Universe,site:usize,parent:Option<usize>,energy:u8)->Option<usize>{
    if b.occupied.contains_key(&site){return None;}
    let (anchor,light,_)=habitat(u,site)?;
    if light<35||u.cells[anchor].ra==0{return None;}
    let tick=u.simulation_ticks;
    let before=u.cells[anchor].ra;u.cells[anchor].ra-=1;
    let id=b.parts.len();
    b.parts.push(Body{parent,birth:tick,site,anchor,energy,last_split:None,status:"active",end:None});
    assert!(b.occupied.insert(site,id).is_none());
    b.payments.push((tick,parent,id,anchor,before,u.cells[anchor].ra));
    Some(id)
}
fn init(s:&mut Scenario,i:usize)->Option<usize>{ACTIVE.with(|v|enroll(v.borrow_mut().as_mut().unwrap(),&mut s.u,i,None,12))}
fn end(b:&mut Bed,u:&mut Universe,id:usize,cause:&'static str){
    let o=&mut b.parts[id];
    assert_eq!(b.occupied.remove(&o.site),Some(id));assert!(o.end.is_none());
    o.end=Some(u.simulation_ticks);o.status=cause;
    if u.cells[o.anchor].species==Species::Soil&&u.cells[o.anchor].ra<crate::soil::MAX_FERTILITY{
        let before=u.cells[o.anchor].ra;u.cells[o.anchor].ra+=1;
        b.returns.push((u.simulation_ticks,id,o.anchor,before,u.cells[o.anchor].ra));
    }else{
        // Proven fail-closed experimental accounting: cannot pass this
        // fixture or be released with inaccessible retained residue.
        b.stranded.push((u.simulation_ticks,id));
    }
}
fn dest(b:&Bed,u:&Universe,i:usize)->Option<usize>{
    let(w,h)=(u.width as usize,u.height as usize);let (x,y)=i_to_xy(u,i);
    let mut xs=[x.checked_sub(1),x.checked_add(1).filter(|n|*n<w)];
    if (u.simulation_ticks/MAINT)%2==0{xs.reverse();}
    for nx in xs.iter().flatten().copied(){
        for dy in [0isize,-1,1]{
            let Some(ny)=y.checked_add_signed(dy).filter(|n|*n<h)else{continue};
            let j=as_i(u,nx,ny);
            if b.occupied.contains_key(&j) {continue;}
            if dy!=0&&u.cells[as_i(u,nx,y)].species!=Species::Water
                &&u.cells[as_i(u,x,ny)].species!=Species::Water {continue;}
            if habitat(u,j).is_some_and(|(k,sun,_)|sun>=35&&u.cells[k].ra>0){return Some(j);}
        }
    }
    None
}
pub(crate) fn after_native_ecology(u:&mut Universe){
    if u.simulation_ticks%MAINT!=0{return;}
    ACTIVE.with(|v|{
        let mut v=v.borrow_mut();let Some(b)=v.as_mut() else{return;};
        let now=u.simulation_ticks;
        // Freeze old actors so newly born children cannot act in this phase.
        let acting=b.occupied.values().copied().collect::<Vec<_>>();
        for id in acting{
            let o=&b.parts[id];let (i,age)=(o.site,now-o.birth);
            assert!(o.end.is_none());
            if !b.no_age&&age>=EXPIRE{end(b,u,id,"expired");continue;}
            if support(u,i)!=Some(o.anchor){end(b,u,id,"detached");continue;}
            if u.temperatures[i]>55||u.temperatures[i]< -12{end(b,u,id,"extreme");continue;}
            let env=habitat(u,i);
            let before=o.energy;
            if let Some((_,sun,t))=env.filter(|r|r.1>=35){
                let e=(before+4).min(32);
                b.parts[id].energy=e;
                b.photos.push((now,id,i,sun,t,before,e));
            }else{
                b.parts[id].energy=before.saturating_sub(1);
            }
            let o=&mut b.parts[id];
            o.status=if env.is_some(){"active"}else{"dormant"};
            if env.is_none(){b.dormant.push((now,id,u.cells[i].species,o.energy));}
            if o.energy==0{end(b,u,id,"exhausted");continue;}
            if age<MATURE||o.energy<16||o.last_split.is_some_and(|t|now-t<MATURE)||!env.is_some_and(|r|r.1>=35){continue;}
            if let Some(j)=dest(b,u,i){
                let child=enroll(b,u,j,Some(id),8).expect("tested real paid destination");
                assert!(child>id);
                b.parts[id].energy-=8;
                b.parts[id].last_split=Some(now);
            }
        }
    });
}
fn pool(size:usize,material:bool,donors:bool,shade:bool)->Scenario{
    use Species::*;
    let mut s=Scenario::new(size,16);
    s.u.seed_initial_simulation(49710225);
    // Timber-free narrow chamber boundaries, not a replacement of any lake bottom.
    for y in 0..16 {s.set(0,y,Wall);s.set(size-1,y,Wall);}
    for x in 1..size-1{
        if shade{s.set(x,1,Wall);}
        for y in 10..16{s.set_with(x,y,Soil,if donors{4}else if x==size/2{1}else{0},crate::soil::CAPACITY);}
        if material{for y in 4..10{s.set_with(x,y,Water,110,0);}}
    }
    s.u.temperatures.fill(20);
    s
}
fn digest(u:&Universe)->serde_json::Value {
    serde_json::json!({"cells":u.cells,"temp":u.temperatures,"birth":u.birth,"wind":u.winds,
       "burn":u.burns,"tick":u.simulation_ticks,"rng":u.simulation_random_state(),
       "weather":u.weather_checkpoint(),"track":u.life_trial,"sharedBed":u.shared_bed_checkpoint(),
       "animalBirth":u.animal_birth_observation(),"animalDeath":u.animal_death_observation(),
       "grassBirth":u.grass_seed_birth_observation(),"grassGerm":u.grass_germination_observation(),
       "arrivals":u.natural_colony_arrivals()})
}
fn old_pass()->serde_json::Value {
    let mut a=pool(18,true,true,false);let mut b=pool(18,true,true,false);
    a.run(2*MAINT);
    start(false);b.run(2*MAINT);let off=take();
    assert!(off.parts.is_empty());
    assert_eq!(digest(&a.u),digest(&b.u));
    serde_json::json!({"exactEmptyState":true,"ticks":b.u.simulation_ticks,"closedWN":budget(&b)})
}
fn grow_and_age(no_age:bool)->serde_json::Value {
    use serde_json::json;
    let mut s=pool(18,true,true,false);
    let x=s.w/2;let i=s.idx(x,9);let initial=budget(&s);
    start(no_age);
    assert_eq!(init(&mut s,i),Some(0));assert_eq!(budget(&s),initial);
    let mut points=Vec::new();
    for _ in 0..(DAY*15/(4*MAINT)){
        s.run(MAINT);assert_eq!(budget(&s),initial);
        ACTIVE.with(|v|{
            let v=v.borrow();let b=v.as_ref().unwrap();
            assert!(b.stranded.is_empty());
            assert_eq!(b.parts.iter().filter(|o|o.end.is_none()).count(),b.occupied.len());
            for (&j,&id) in &b.occupied{
                let o=&b.parts[id];assert_eq!(j,o.site);assert!(o.end.is_none());
                assert_eq!(support(&s.u,j),Some(o.anchor));
            }
            let snap=json!({"world":digest(&s.u),"bodies":b.parts,"occupied":b.occupied,
                "payments":b.payments,"returns":b.returns,"photo":b.photos,"dormant":b.dormant});
            let hash=format!("{:x}",Sha256::digest(serde_json::to_vec(&snap).unwrap()));
            points.push(json!([s.u.simulation_ticks,s.count(Species::Water),
                b.occupied.len(),b.parts.len(),b.parts[0].end,hash]));
        });
    }
    let b=take();
    let t=s.u.simulation_ticks;
    let kids=b.parts.iter().enumerate().filter(|(_,x)|x.parent==Some(0)).collect::<Vec<_>>();
    let living_hosts=kid_habitat(&s,&kids);
    let result=json!({"ageOff":no_age,"ticks":t,"points":points,
        "bodies":b.parts,"birthPayments":b.payments,"actualSoilReturns":b.returns,
        "actualPhotosynthesis":b.photos,"dormancyRecords":b.dormant,"noResidual":b.stranded.is_empty(),
        "direct":kids.iter().map(|(id,_)|*id).collect::<Vec<_>>(),
        "directStillLiveAfterDay":kids.iter().filter(|(_,a)|a.end.unwrap_or(t)-a.birth>=DAY).count(),
        "directLivingWaterHostAtEnd":living_hosts,"closedWN":initial});
    fs_out_append(if no_age{"ageOff"}else{"normal"},result.clone());
    assert!(kids.len()>=2,"need two actually paid independent children from same true adult");
    assert!(kids.iter().filter(|(_,a)|a.end.unwrap_or(t)-a.birth>=DAY).count()>=2);
    assert!(b.photos.iter().any(|x|x.1==0&&x.6>x.5));
    assert!(b.photos.iter().any(|x|kids.iter().any(|(id,_)|*id==x.1)&&x.6>x.5));
    assert!(b.payments.iter().all(|e|e.4-e.5==1));
    assert!(b.returns.iter().all(|e|e.4-e.3==1));
    assert!(living_hosts>0,"at least one genuinely live physical daughter host required");
    if no_age{assert!(b.parts[0].end.is_none());}
    else{assert_eq!((b.parts[0].end,b.parts[0].status),(Some(EXPIRE),"expired"));
         assert!(b.returns.iter().any(|x|x.1==0&&x.0==EXPIRE));}
    result
}
fn kid_habitat(s:&Scenario,kids:&[(usize,&Body)])->usize{
    kids.iter().filter(|(_,o)|o.end.is_none()&&habitat(&s.u,o.site).is_some()).count()
}
fn negative_inputs()->serde_json::Value {
    use serde_json::json;
    let mut rows=Vec::new();
    for (name,water,minerals,roof) in [("dry",false,true,false),("shadow",true,true,true),("finite",true,false,false)] {
        let mut s=pool(12,water,minerals,roof);
        let i=s.idx(s.w/2,9);let initial=budget(&s);
        start(false);
        let id=init(&mut s,i);assert_eq!(id,if name=="finite"{Some(0)}else{None});
        for _ in 0..8{s.run(MAINT);assert_eq!(budget(&s),initial);}
        let b=take();assert_eq!(b.payments.len(),usize::from(name=="finite"));assert!(b.stranded.is_empty());
        rows.push(json!({"case":name,"actualDaughters":b.parts.iter().filter(|o|o.parent.is_some()).count(),
            "hostKindAfter":s.u.cells[i].species,"closedWN":initial}));
    }
    rows.into()
}
fn wall_guard()->serde_json::Value {
    use Species::*;
    let mut s=pool(18,true,true,false);
    let cut=9;
    for y in 0..10{s.set(cut,y,Wall);}
    s.u.temperatures.fill(20);
    let i=s.idx(cut-1,9);let far=s.idx(cut+1,9);let original=budget(&s);
    let (h0,light,_)=habitat(&s.u,far).expect("actual far-side shallow water");
    assert!(light>=35&&s.u.cells[h0].ra>0);
    start(false);assert_eq!(init(&mut s,i),Some(0));
    for _ in 0..(2*DAY/MAINT){
        s.run(MAINT);assert_eq!(budget(&s),original);
    }
    let b=take();
    assert!(b.parts.iter().any(|x|x.parent==Some(0)));
    assert!(b.parts.iter().all(|x|i_to_xy(&s.u,x.site).0<cut));
    assert!(b.stranded.is_empty());
    let far_live=s.u.cells[far].species==Water;
    assert!(far_live,"right pool must contain genuine water at end");
    serde_json::json!({"actualWall":true,"oppositeWaterStillPresent":far_live,
        "actualLeftDaughters":b.parts.len()-1,"actualRightDaughters":0,"closedWN":original})
}
fn phase_guard()->serde_json::Value {
    use serde_json::json;
    let mut s=pool(12,true,true,false);
    let i=s.idx(s.w/2,9);let initial=budget(&s);
    start(false);let id=init(&mut s,i).unwrap();
    assert_eq!(s.u.cells[i].species,Species::Water);
    // A controlled thermal input; change no particle and call the same
    // shipped thermal physics entry; no claim of natural particular weather.
    s.u.temperatures.fill(-10);crate::thermal::step(&mut s.u);
    assert_eq!(s.u.cells[i].species,Species::Ice);assert!(habitat(&s.u,i).is_none());
    assert_eq!(budget(&s),initial);
    s.u.temperatures.fill(20);crate::thermal::step(&mut s.u);
    assert_eq!(s.u.cells[i].species,Species::Water);
    // The stock Ice -> Water transaction explicitly resets temperature to
    // zero, which cannot be an already-warm living host. Keep this genuine
    // newly thawed water and let native ticks supply the actual next heat.
    assert_eq!(s.u.temperatures[i],0);assert!(habitat(&s.u,i).is_none());
    assert_eq!(budget(&s),initial);
    let mut warm_ticks=0;
    for _ in 0..32 {
        if habitat(&s.u,i).is_some(){break;}
        s.run(8);warm_ticks+=8;assert_eq!(budget(&s),initial);
        assert_eq!(s.u.cells[i].species,Species::Water);
    }
    let warm_temperature=habitat(&s.u,i).expect("actually rewarmed same Water host").2;
    assert!(warm_ticks>0 && (3..=42).contains(&warm_temperature));
    let b=take();assert_eq!(b.occupied.get(&i),Some(&id));assert_eq!(b.parts[id].birth,0);
    assert_eq!(b.parts.len(),1);assert!(b.returns.is_empty()&&b.stranded.is_empty());
    json!({"actualPhase":["Water","Ice","Water"],"sameActualBody":id,"newBirths":0,
           "actualThawTemperature":0,"nativeRewarmTicks":warm_ticks,"nativeWarmTemperature":warm_temperature,"closedWN":initial})
}
fn fs_out_append(k:&str,v:serde_json::Value){
    let file=std::env::var("R135_RESULT").unwrap();
    let mut contents:serde_json::Map<String,serde_json::Value>=std::fs::read(&file).ok()
        .map(|o|serde_json::from_slice(&o).unwrap()).unwrap_or_default();
    contents.insert(k.to_owned(),v);
    std::fs::write(file,serde_json::to_vec(&contents).unwrap()).unwrap();
}
#[test]
#[ignore]
fn r135_actual_shoreline_growth_lifecycle(){
    fs_out_append("physicalPhase",phase_guard());
    fs_out_append("reference",old_pass());
    fs_out_append("negative",negative_inputs());
    fs_out_append("wall",wall_guard());
    let n=grow_and_age(false);let a=grow_and_age(true);
    // Initial plant bodies, sun, and concrete offspring are actual model
    // events; equally maintained arms must remain identical through pre-expiry.
    assert_eq!(n["closedWN"],a["closedWN"]);
    let compare=|r:&serde_json::Value|r["points"].as_array().unwrap().iter()
        .filter(|p|p[0].as_u64().unwrap() < u64::from(EXPIRE)).cloned().collect::<Vec<_>>();
    assert_eq!(compare(&n),compare(&a));
    fs_out_append("verdict",serde_json::json!({"passedTestOnly":true,"notOrdinaryFieldLIFE120":true}));
}

use std::collections::{BTreeSet,VecDeque};
fn faces(i:usize,h:usize,len:usize)->[Option<usize>;4]{
    [if i%h+1<h{Some(i+1)}else{None},i.checked_sub(h),
     if i+h<len{Some(i+h)}else{None},if i%h>0{Some(i-1)}else{None}]
}
fn rooted_food(s:&Scenario)->(BTreeSet<usize>,BTreeSet<usize>,u32) {
    use Species::*;
    let u=&s.u; let r=u.life_trial.as_ref().unwrap();
    let mut seen=vec![false;u.cells.len()];let mut q=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Plant&&faces(i,s.h,u.cells.len())[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Organic)){
            seen[i]=true;q.push_back(i);
        }
    }
    let mut rooted=BTreeSet::new();let mut food=BTreeSet::new();let mut cells=0;
    while let Some(i)=q.pop_front(){
      let owner=r.positions[i].expect("real rooted owner");rooted.insert(owner);
      let n=faces(i,s.h,u.cells.len());
      if u.cells[i].ra>=46 && n.iter().flatten().any(|&j|matches!(u.cells[j].species,Empty|Mite|Fungus)){
          food.insert(owner);cells+=1;
      }
      for j in n.iter().flatten().copied(){
        if !seen[j]&&u.cells[j].species==Plant&&r.positions[j]==Some(owner){seen[j]=true;q.push_back(j);}
      }
    }
    (rooted,food,cells)
}

thread_local!{static FIELD_MEALS:RefCell<Option<[u32;6]>>=const{RefCell::new(None)};}
pub(crate) fn actual_meal(a:Species,b:Species){
    use Species::*;
    let idx=match(a,b){
        (Mite,Plant)=>0,(Mite,Seed)=>1,(Mite,Fungus)=>2,
        (Mite,TreeLeaf)=>3,(Mite,TreeSeed)=>4,(Predator,Mite)=>5,_=>return
    };
    FIELD_MEALS.with(|m|if let Some(counts)=m.borrow_mut().as_mut(){counts[idx]+=1;});
}
fn assemble_field(label:&str)->(Scenario,serde_json::Value){
    use Species::*;
    use serde_json::{json,Value};
    use std::path::PathBuf;
    let dir=PathBuf::from(std::env::var("R136_OPEN").unwrap());
    let m:Value=serde_json::from_slice(&std::fs::read(dir.join("open.json")).unwrap()).unwrap();
    assert_eq!(m["label"],json!(label));let n=m["n"].as_u64().unwrap() as usize;
    let (c,h)=(std::fs::read(dir.join("cells.bin")).unwrap(),std::fs::read(dir.join("heat.bin")).unwrap());
    assert_eq!((c.len(),h.len()),(4*n*n,2*n*n));
    assert_eq!(m["shaCells"],json!(format!("{:x}",Sha256::digest(&c))));
    assert_eq!(m["shaHeat"],json!(format!("{:x}",Sha256::digest(&h))));
    let mut s=Scenario::new(n,n);
    for (i,f) in c.chunks_exact(4).enumerate(){
        let species=match f[0]{0=>Empty,1=>Wall,2=>Sand,3=>Water,13=>Stone,19=>Seed,22=>Soil,_=>panic!("stock cells")};
        s.u.cells[i]=Cell{species,ra:f[1],rb:f[2],clock:f[3]};
        s.u.temperatures[i]=i16::from_le_bytes([h[2*i],h[2*i+1]]);
    }
    s.u.test_shared_bed=true;
    s.u.seed_initial_simulation(m["evolution"].as_u64().unwrap() as u32);
    s.u.restore_simulation_ticks(m["openingTick"].as_u64().unwrap() as u32);
    Trial::start(&mut s.u,false);
    let q=s.u.ecology_stats();
    assert_eq!(q[Seed as usize] as u64,m["openingSeed"].as_u64().unwrap());
    assert_eq!(q[Water as usize] as u64,m["liquid"].as_u64().unwrap());
    (s,m)
}
#[test]
#[ignore]
fn r136_actual_normal_shoreline_field(){
    use serde_json::json;
    use Species::*;
    let label=std::env::var("R136_CASE").unwrap();let arm=std::env::var("R136_ARM").unwrap();
    let (mut s,m)=assemble_field(&label);
    let flags=match arm.as_str(){"stock"=>(false,false),"normal"=>(true,false),"age-off"=>(true,true),_=>panic!("arm")};
    let start_tick=s.u.simulation_ticks;
    let opening_hash=format!("{:x}",Sha256::digest(serde_json::to_vec(&digest(&s.u)).unwrap()));
    let initial=budget(&s);
    assert_eq!(initial.map(u64::from),[m["W"].as_u64().unwrap(),m["N"].as_u64().unwrap()]);
    let picks=m["picked"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as usize).collect::<Vec<_>>();
    assert_eq!(picks.len(),8);
    for (j,&i) in picks.iter().enumerate(){
        assert!(habitat(&s.u,i).is_some_and(|(anchor,sun,_)|sun>=35&&s.u.cells[anchor].ra>0));
        if j>0{assert!(i/s.h>=picks[j-1]/s.h+3);}
    }
    start(flags.1);FIELD_MEALS.with(|v|*v.borrow_mut()=Some([0;6]));
    if flags.0 {for (id,i) in picks.iter().copied().enumerate(){assert_eq!(init(&mut s,i),Some(id));}}
    assert_eq!(budget(&s),initial);
    let mut days=Vec::new();let mut genuine_durable=BTreeSet::new();let mut true_seed_durable=Vec::new();
    const LAST_BIRTH_DAY:u32=21;const END:u32=28;
    for day in 0..=END{
        if day>0{s.run(DAY);}
        assert_eq!(budget(&s),initial);
        let tick=s.u.simulation_ticks;
        assert_eq!(tick,start_tick+day*DAY);
        let (rooted,edible,foliage)=rooted_food(&s);
        let u=&s.u;let t=u.life_trial.as_ref().unwrap();t.audit(u);
        let q=u.ecology_stats();
        let first=|id:usize| t.records[id].species==Seed && t.records[id].birth==start_tick
          && t.records[id].parent.is_none()&&!t.records[id].arrival;
        let family=|id:usize| {
            let a=&t.records[id];a.species==Seed&&!a.arrival&&a.parent.is_some_and(|j|{
                let b=&t.records[j];b.species==Plant&&!b.arrival&&b.parent.is_some_and(first)
            })
        };
        for (i,row) in t.records.iter().enumerate(){
            if row.species!=Plant||row.arrival||row.birth>start_tick+LAST_BIRTH_DAY*DAY||!(7*DAY..8*DAY).contains(&(tick-row.birth)){continue;}
            if row.parent.is_some_and(family)&&rooted.contains(&i){
                true_seed_durable.push(json!([i,row.parent.unwrap(),row.birth,tick,edible.contains(&i)]));
            }
        }
        let eggs=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some_and(|j|t.records[j].species==Mite)).count();
        let seeds=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start_tick+LAST_BIRTH_DAY*DAY&&family(*id)).count();
        let snap=ACTIVE.with(|v|{
            let v=v.borrow();let b=v.as_ref().unwrap();
            let physical=b.parts.iter().enumerate().filter_map(|(id,x)|
                (x.end.is_none()&&habitat(u,x.site).is_some()).then_some(id)).collect::<Vec<_>>();
            for &id in &physical {
                let r=&b.parts[id];
                if r.parent.is_some_and(|j|j<8)&&(DAY..2*DAY).contains(&(tick-r.birth)){genuine_durable.insert(id);}
            }
            json!({"alive":b.occupied.len(),"physicalWet":physical.len(),
               "physicalWetOriginal":physical.iter().filter(|j|**j<8).count(),"stranded":b.stranded.len(),
               "returned":b.returns.len(),"actualPhasesSun":b.photos.len(),"paidBodies":b.parts.len()})
        });
        let meals=FIELD_MEALS.with(|c|c.borrow().unwrap());
        days.push(json!({"day":day,"tick":tick,"oldState":format!("{:x}",Sha256::digest(serde_json::to_vec(&digest(u)).unwrap())),
           "budget":initial,"nativeW":q[25],"nativeN":q[26],"nontestingAge":!t.no_expiry,
           "algae":snap,"foliage":foliage,"fungi":q[Fungus as usize],"mites":q[Mite as usize],
           "water":q[Water as usize],"mitesTrue":eggs,"seed":seeds,"typedActualMeals":meals}));
    }
    let b=take(); FIELD_MEALS.with(|c|*c.borrow_mut()=None);
    let out=json!({"label":label,"arm":arm,"opening":m,"startHash":opening_hash,"days":days,
        "parents":b.parts.iter().take(if flags.0{8}else{0}).collect::<Vec<_>>(),"bodies":b.parts,
        "payments":b.payments,"returns":b.returns,"stranded":b.stranded,
        "algaeDirectWetOwnAge1":genuine_durable,"directGrassOwnAge7":true_seed_durable});
    std::fs::write(std::env::var("R136_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
