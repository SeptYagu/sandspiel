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

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct AquaticGrazer {
    id:u32,site:usize,born:u32,energy:u8,structural:u8,reserve:u8,initial_paid:usize,
    moves:Vec<(u32,usize,usize)>,meals:Vec<AquaticMeal>,hold:bool,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct AquaticMeal {
    tick:u32,grazer:u32,source:usize,alga:usize,algal_parent:Option<usize>,mouth:usize,
    algae_energy_before:u8,transferred_energy:u8,grazer_energy_before:u8,grazer_energy_after:u8, transferred_mineral:u8,
}
const GRAZER_ID:u32=1_000_001;
thread_local!{static FLEA:RefCell<Option<AquaticGrazer>>=const{RefCell::new(None)};}
fn current_grazer()->AquaticGrazer{FLEA.with(|v|v.borrow().as_ref().unwrap().clone())}
fn take_grazer()->AquaticGrazer{FLEA.with(|v|v.borrow_mut().take().unwrap())}
fn aquatic_budget(s:&Scenario)->[u32;2] {
    let mut total=budget(s);
    total[1]+=FLEA.with(|v|v.borrow().as_ref().map_or(0,|a|u32::from(a.structural)+u32::from(a.reserve)));
    total
}
fn put_grazer(s:&mut Scenario,i:usize,full:bool)->bool{
    let Some(anchor)=support(&s.u,i)else{return false;};
    let cost=1+u8::from(full);
    if s.u.cells[i].species!=Species::Water||s.u.temperatures[i]<=0
        ||s.u.cells[anchor].ra<cost{return false;}
    FLEA.with(|v|{
        assert!(v.borrow().is_none());
        s.u.cells[anchor].ra-=cost;
        *v.borrow_mut()=Some(AquaticGrazer{id:GRAZER_ID,site:i,born:s.u.simulation_ticks,energy:18,
            structural:1,reserve:u8::from(full),initial_paid:anchor,moves:Vec::new(),meals:Vec::new(),hold:false});
    });
    true
}
fn wet_near(u:&Universe,i:usize)->[Option<usize>;4]{
    let (w,h)=(u.width as usize,u.height as usize);
    let (x,y)=i_to_xy(u,i);
    [if x>0{Some(i-h)}else{None},if x+1<w{Some(i+h)}else{None},
     if y>0{Some(i-1)}else{None},if y+1<h{Some(i+1)}else{None}]
}
fn true_food(u:&Universe,p:&Bed,i:usize)->Option<usize>{
    let &id=p.occupied.get(&i)?;
    let b=&p.parts[id];
    if b.status!="active"||b.end.is_some()||b.energy==0||habitat(u,i).is_none(){return None;}
    Some(id)
}
fn local_food(u:&Universe,p:&Bed,at:usize)->Option<(usize,usize,usize,u8)>{
    if u.cells[at].species!=Species::Water{return None;}
    use std::collections::{BTreeSet,VecDeque};
    let mut q=VecDeque::from([(at,at,0u8)]);
    let mut seen=BTreeSet::from([at]);
    while let Some((i,via,dist))=q.pop_front(){
        if let Some(id)=true_food(u,p,i){return Some((id,i,via,dist));}
        if dist==4{continue;}
        for j in wet_near(u,i).iter().flatten().copied(){
            if u.cells[j].species==Species::Water&&seen.insert(j){
                q.push_back((j,if dist==0{j}else{via},dist+1));
            }
        }
    }
    None
}
pub(crate) fn after_native_flea(u:&mut Universe){
    let tick=u.simulation_ticks;
    if tick%MAINT!=0{return;}
    FLEA.with(|v|{
        let mut v=v.borrow_mut();let Some(a)=v.as_mut()else{return;};
        a.hold=u.cells[a.site].species!=Species::Water;
        a.energy=a.energy.checked_sub(1).expect("terminal grazer circulation is outside this guard");
        if a.hold||a.reserve!=0||a.energy>=30{return;}
        ACTIVE.with(|p|{
            let mut p=p.borrow_mut();let Some(b)=p.as_mut()else{return;};
            let Some((id,src,via,dist))=local_food(u,b,a.site)else{return;};
            if dist>1{
                assert!(wet_near(u,a.site).contains(&Some(via)));
                assert_eq!(u.cells[via].species,Species::Water);
                a.moves.push((tick,a.site,via));a.site=via;return;
            }
            assert!(src==a.site||wet_near(u,a.site).contains(&Some(src)));
            assert_eq!(u.cells[a.site].species,Species::Water);assert_eq!(u.cells[src].species,Species::Water);
            assert_eq!(b.occupied.remove(&src),Some(id));
            let prey=&mut b.parts[id];
            assert!(prey.end.is_none());assert_eq!((prey.status,prey.site),("active",src));
            let e=prey.energy.min(16);assert!(e>0);
            let before=a.energy;
            a.energy+=e;a.reserve+=1;
            a.meals.push(AquaticMeal{tick,grazer:a.id,source:src,alga:id,algal_parent:prey.parent,mouth:a.site,
                algae_energy_before:prey.energy,transferred_energy:e,grazer_energy_before:before,
                grazer_energy_after:a.energy,transferred_mineral:1});
            // One real structure is now in the eater's mineral reserve,
            // not returned again through the old algae mortality routine.
            prey.end=Some(tick);prey.status="eaten_by_aquatic_grazer";prey.energy=0;
        });
    });
}
fn food_bench(wall:bool,prey:bool)->(Scenario,usize,usize,[u32;2]){
    let mut s=pool(18,true,true,false);
    let from=if wall{7}else{9};let cut=9;
    if wall{for y in 0..10{s.set(cut,y,Species::Wall);}s.u.temperatures.fill(20);}
    let start_site=s.idx(from,9);let total=aquatic_budget(&s);
    start(false);
    if prey{assert_eq!(init(&mut s,start_site),Some(0));}
    for _ in 0..8{s.run(MAINT);assert_eq!(aquatic_budget(&s),total);}
    let child_site=ACTIVE.with(|v|{
       let v=v.borrow();let b=v.as_ref().unwrap();
       match prey{
           false=>{assert!(b.parts.is_empty());start_site}
           true=>{
               let j=b.parts.iter().find(|p|p.parent==Some(0)&&p.end.is_none()).expect("true paid child already exists");
               assert!(habitat(&s.u,j.site).is_some());j.site
           }
       }
    });
    let release=if wall{s.idx(cut+1,9)}else{
       let (x,y)=i_to_xy(&s.u,child_site);
       let sign=if x<from{-1isize}else{1};
       let x=x.checked_add_signed(2*sign).unwrap();s.idx(x,y)
    };
    (s,child_site,release,total)
}
fn proof_state(s:&Scenario)->serde_json::Value{
    use serde_json::json;
    let f=current_grazer();
    ACTIVE.with(|v|{
        let v=v.borrow();let b=v.as_ref().unwrap();
        json!({"grazer":f,"actualNativeWater":s.count(Species::Water),"bodies":b.parts,
              "paidAlgae":b.payments,"nativeReturns":b.returns,"stranded":b.stranded,"closedWN":aquatic_budget(s)})
    })
}
fn edge_proof_store(label:&str,row:serde_json::Value){
    let path=std::env::var("R137_RESULT").unwrap();
    let mut v:serde_json::Map<String,serde_json::Value>=std::fs::read(&path).ok()
        .map(|x|serde_json::from_slice(&x).unwrap()).unwrap_or_default();
    v.insert(label.to_owned(),row);std::fs::write(path,serde_json::to_vec(&v).unwrap()).unwrap();
}
fn warm_measured_grazing(){
    use serde_json::json;
    let (mut s,prey_site,release,total)=food_bench(false,true);
    let phase=s.u.simulation_ticks;
    let (prey_id,prior,prior_count)=ACTIVE.with(|v|{
        let v=v.borrow();let b=v.as_ref().unwrap();
        let (id,j,via,dist)=local_food(&s.u,b,release).expect("true food reached through real water");
        assert_eq!(j,prey_site);assert_eq!(dist,2);assert!(via!=j&&via!=release);
        assert_eq!(b.parts[id].parent,Some(0));
        (id,b.parts[id].clone(),b.parts.len())
    });
    let starting_budget=aquatic_budget(&s);assert_eq!(starting_budget,total);
    let a=s.idx(release/s.h,release%s.h+1);let init_n=s.u.cells[a].ra;
    let mut checks=Vec::new();
    assert!(put_grazer(&mut s,release,false));
    assert_eq!(s.u.cells[a].ra+1,init_n);
    assert_eq!(aquatic_budget(&s),total);
    let before=proof_state(&s);
    // Compare exact chronology against a distinct physical no-grazer
    // chamber. No changes to actual producer deployment or food access in it.
    let main_bed=take();let main_flea=take_grazer();
    let (mut control,control_site,_,control_total)=food_bench(false,true);
    assert_eq!(control_site,prey_site);assert_eq!(control_total,total);
    for _ in 0..8 {control.run(MAINT);assert_eq!(aquatic_budget(&control),total);}
    let control_res=take();
    assert_eq!(control_res.parts[prey_id].birth,prior.birth);
    assert!(control_res.parts[prey_id].end.is_none());
    assert!(habitat(&control.u,prey_site).is_some());
    ACTIVE.with(|v|*v.borrow_mut()=Some(main_bed));FLEA.with(|v|*v.borrow_mut()=Some(main_flea));
    for _ in 0..8 {
        s.run(MAINT);
        let z=aquatic_budget(&s);assert_eq!(z,total);
        let a=current_grazer();assert_eq!(a.id,GRAZER_ID);assert_eq!(a.born,phase);
        assert_eq!(s.u.cells[a.site].species,Species::Water);
        checks.push(json!([s.u.simulation_ticks(),a.site,s.u.cells[a.site].species,a.reserve,z]));
    }
    let after=proof_state(&s);
    edge_proof_store("feeding",json!({"before":before,"after":after,"nativeIntervals":checks,
      "originalTrueAlgaeCount":prior_count,"trueStartChild":prey_id,"independentControlChildAlive":true,
      "controlChild":control_res.parts[prey_id],"startTick":phase,"initialConsumerPaidRealN":[init_n,init_n-1]}));
    let a=take_grazer();let b=take();
    assert_eq!(a.moves.len(),1);assert_eq!(a.meals.len(),1);assert_eq!(a.reserve,1);
    let e=&a.meals[0];
    assert_eq!((e.grazer,e.alga,e.algal_parent,e.source,e.transferred_mineral),(GRAZER_ID,prey_id,Some(0),prey_site,1));
    assert_eq!(e.grazer_energy_before+e.transferred_energy,e.grazer_energy_after);
    assert!(e.transferred_energy>0&&e.transferred_energy<=e.algae_energy_before);
    assert_eq!(b.parts[prey_id].status,"eaten_by_aquatic_grazer");
    assert_eq!(b.parts[prey_id].end,Some(e.tick));
    assert!(!b.returns.iter().any(|r|r.1==prey_id));assert!(b.stranded.is_empty());
    assert_eq!(b.parts[0].end,None);
    assert!(b.parts.iter().enumerate().any(|(i,p)|i!=prey_id&&p.parent==Some(0)&&p.end.is_none()&&habitat(&s.u,p.site).is_some()));
    assert_eq!(b.occupied.len()+b.returns.len()+a.meals.len(),b.payments.len());
}
fn blocked_grazing_controls(){
    use serde_json::json;
    use Species::*;
    let mut results=Vec::new();
    for (label,wall,prey,full) in [("no-food",false,false,false),("real-water-wall",true,true,false),("reserved",false,true,true)] {
        let (mut s,prey_site,site,total)=food_bench(wall,prey);
        if wall {
            let ((x,y),(px,py))=(i_to_xy(&s.u,site),i_to_xy(&s.u,prey_site));
            assert_eq!(y,py);assert!(px<9 && x>9 && x.abs_diff(px)<=4);
            assert_eq!(s.u.cells[s.idx(9,y)].species,Wall);
            ACTIVE.with(|v|{
                let v=v.borrow();let b=v.as_ref().unwrap();
                assert!(true_food(&s.u,b,prey_site).is_some());
                assert!(local_food(&s.u,b,site).is_none());
            });
        }
        assert!(put_grazer(&mut s,site,full));
        for _ in 0..4 {s.run(MAINT);assert_eq!(aquatic_budget(&s),total);}
        let a=take_grazer();let b=take();
        assert_eq!((a.reserve,a.site),(u8::from(full),site));
        assert!(a.moves.is_empty()&&a.meals.is_empty()&&!a.hold);
        let available=b.parts.iter().filter(|p|p.end.is_none()&&habitat(&s.u,p.site).is_some()).count();
        if prey{assert!(available>=1);}else{assert_eq!(available,0);}
        assert_eq!(s.u.cells[site].species,Water);
        results.push(json!({"case":label,"meals":0,"moves":0,"realProducers":available,"finalHost":s.u.cells[site].species,
           "sameConsumer":a.id,"closedWN":total}));
    }
    let (mut s,_,site,total)=food_bench(false,true);
    assert!(put_grazer(&mut s,site,false));
    s.u.temperatures.fill(-10);
    crate::thermal::step(&mut s.u);
    assert_eq!(s.u.cells[site].species,Ice);assert_eq!(aquatic_budget(&s),total);
    // A single deterministic phase witness through the exact same action
    // entry at the existing elapsed tick, while the fixture is genuinely Ice.
    after_native_flea(&mut s.u);
    assert_eq!(aquatic_budget(&s),total);
    let a=take_grazer();let b=take();
    assert!(a.hold&&a.meals.is_empty()&&a.moves.is_empty()&&a.reserve==0);
    assert!(b.parts.iter().any(|p|p.end.is_none()));
    results.push(json!({"case":"real-ice","moves":0,"meals":0,"sameConsumer":a.id,"actualPhase":s.u.cells[site].species,"closedWN":total}));
    edge_proof_store("negative",json!(results));
}
#[test]
#[ignore]
fn r137_native_real_aquatic_food_edge(){
    warm_measured_grazing();
    blocked_grazing_controls();
    edge_proof_store("verdict",serde_json::json!({"passedPhysicalFeedingOnly":true,"notOrdinaryEcologyOrRelease":true}));
}

const GRAZER_NORMAL_AGE:u32=7*DAY;
const GRAZER_MATURE:u32=DAY;
const GRAZER_MIN_BROOD_E:u8=20;
const GRAZER_CHILD_E:u8=8;
#[derive(Clone,Debug,Serialize)]
struct TrueGrazer {
    site:usize,birth:u32,parent:Option<usize>,e:u8,reserve:u8,
    last_child:Option<u32>,end:Option<u32>,status:&'static str,
}
#[derive(Clone,Debug,Serialize)]
struct TrueClutch { tick:u32,parent:usize,child:usize,place:usize,parent_e:u8,after_e:u8,child_e:u8,parent_n:u8,after_n:u8 }
#[derive(Default,Debug)]
struct GrazerCohort {
    individuals:Vec<TrueGrazer>, on:BTreeMap<usize,usize>, initial_debits:Vec<(usize,usize,u8,u8)>,
    true_meals:Vec<AquaticMeal>, prices:Vec<TrueClutch>, moves:Vec<(u32,usize,usize,usize)>,
    returns:Vec<(u32,usize,usize,u8,u8)>, stranded:Vec<(u32,usize,u8)>,
}
thread_local!{static COHORT:RefCell<Option<GrazerCohort>>=const{RefCell::new(None)};}
fn open_grazer_cohort(){COHORT.with(|c|{assert!(c.borrow().is_none());*c.borrow_mut()=Some(GrazerCohort::default());});}
fn take_grazer_cohort()->GrazerCohort{COHORT.with(|c|c.borrow_mut().take().unwrap())}
fn cohort_budget(s:&Scenario)->[u32;2]{
    let mut a=aquatic_budget(s);
    a[1]+=COHORT.with(|v|{
        let v=v.borrow();v.as_ref().map_or(0,|g|{
            g.on.values().map(|&id|u32::from(1+g.individuals[id].reserve)).sum::<u32>()
                +g.stranded.iter().map(|x|u32::from(x.2)).sum::<u32>()
        })
    });
    a
}
fn inoculate_grazer_cohort(s:&mut Scenario,i:usize)->Option<usize>{
    let k=support(&s.u,i)?;
    if s.u.cells[i].species!=Species::Water||s.u.temperatures[i]<=0||s.u.cells[k].ra==0{return None;}
    COHORT.with(|v|{
        let mut v=v.borrow_mut();let g=v.as_mut().unwrap();
        assert!(!g.on.contains_key(&i));
        let id=g.individuals.len();let pre=s.u.cells[k].ra;s.u.cells[k].ra-=1;
        g.initial_debits.push((id,k,pre,s.u.cells[k].ra));
        g.individuals.push(TrueGrazer{site:i,birth:s.u.simulation_ticks,parent:None,
              e:18,reserve:0,last_child:None,end:None,status:"active"});
        assert!(g.on.insert(i,id).is_none());Some(id)
    })
}
fn end_real_grazer(g:&mut GrazerCohort,u:&mut Universe,id:usize,reason:&'static str){
    let a=&mut g.individuals[id];
    assert_eq!(g.on.remove(&a.site),Some(id));
    a.end=Some(u.simulation_ticks);a.status=reason;
    let mass=1+a.reserve;
    if let Some(k)=wet_near(u,a.site).iter().flatten().copied()
        .find(|&j|u.cells[j].species==Species::Soil && u.cells[j].ra<=crate::soil::MAX_FERTILITY-mass){
        let pre=u.cells[k].ra;u.cells[k].ra+=mass;
        g.returns.push((u.simulation_ticks,id,k,pre,u.cells[k].ra));
    }else{
        // No fictitious teleport or removed N at an unreturnable location.
        // The fixture and every admissible scope demand this stays empty.
        g.stranded.push((u.simulation_ticks,id,mass));
    }
    a.reserve=0;
}
fn pay_child(g:&mut GrazerCohort,u:&Universe,adult:usize)->bool{
    let p=&g.individuals[adult];let tick=u.simulation_ticks;
    if tick-p.birth<GRAZER_MATURE||p.e<GRAZER_MIN_BROOD_E||p.reserve==0
        ||p.last_child.is_some_and(|b|tick-b<DAY/2){return false;}
    let Some(place)=wet_near(u,p.site).iter().flatten().copied()
        .find(|&j|u.cells[j].species==Species::Water&&(3..=42).contains(&u.temperatures[j])&&!g.on.contains_key(&j))else{return false};
    let before=p.e;let n=p.reserve;
    let child=g.individuals.len();
    let p=&mut g.individuals[adult];
    p.e-=GRAZER_CHILD_E;p.reserve-=1;p.last_child=Some(tick);
    g.prices.push(TrueClutch{tick,parent:adult,child,place,parent_e:before,after_e:p.e,child_e:GRAZER_CHILD_E,parent_n:n,after_n:p.reserve});
    g.individuals.push(TrueGrazer{site:place,birth:tick,parent:Some(adult),e:GRAZER_CHILD_E,reserve:0,last_child:None,end:None,status:"active"});
    assert!(g.on.insert(place,child).is_none());
    true
}
pub(crate) fn after_native_grazer_cohort(u:&mut Universe){
    let tick=u.simulation_ticks;
    if tick%MAINT!=0{return;}
    COHORT.with(|c|{
        let mut c=c.borrow_mut();let Some(g)=c.as_mut()else{return;};
        // Only original phase actors act; no just-born reproduction or
        // move may occur during its own birth pass.
        let old=g.on.values().copied().collect::<Vec<_>>();
        for id in old {
            let a=&mut g.individuals[id];
            let i=a.site;
            assert!(a.end.is_none());
            if tick-a.birth>=GRAZER_NORMAL_AGE&&!FIELD_GRAZER_AGE_OFF.with(|f|f.get()){end_real_grazer(g,u,id,"expired");continue;}
            if u.temperatures[i]< -12||u.temperatures[i]>55{end_real_grazer(g,u,id,"extreme");continue;}
            a.e=a.e.saturating_sub(1);
            if a.e==0{end_real_grazer(g,u,id,"exhausted");continue;}
            if u.cells[i].species!=Species::Water||!(3..=42).contains(&u.temperatures[i]){a.status="dormant";continue;}
            a.status="active";
            if pay_child(g,u,id){continue;}
            let (on,moves,true_meals)=(&mut g.on,&mut g.moves,&mut g.true_meals);
            let a=&mut g.individuals[id];
            if a.reserve!=0||a.e>=30{continue;}
            ACTIVE.with(|p|{
                let mut p=p.borrow_mut();let Some(b)=p.as_mut()else{return;};
                let Some((j,prey_site,via,dist))=local_food(u,b,i)else{return;};
                if dist>1{
                    if on.contains_key(&via){return;}
                    assert_eq!(u.cells[via].species,Species::Water);
                    assert!(wet_near(u,i).contains(&Some(via)));
                    assert_eq!(on.remove(&i),Some(id));
                    assert!(on.insert(via,id).is_none());
                    a.site=via;moves.push((tick,id,i,via));return;
                }
                assert!(i==prey_site||wet_near(u,i).contains(&Some(prey_site)));
                assert_eq!(b.occupied.remove(&prey_site),Some(j));
                let prey=&mut b.parts[j];assert!(prey.end.is_none());
                assert_eq!(u.cells[i].species,Species::Water);assert_eq!(u.cells[prey_site].species,Species::Water);
                let e=prey.energy.min(16);assert!(e>0);
                let before=a.e;a.e+=e;a.reserve+=1;
                true_meals.push(AquaticMeal{tick,grazer:id as u32,source:prey_site,alga:j,algal_parent:prey.parent,
                     mouth:i,algae_energy_before:prey.energy,transferred_energy:e,grazer_energy_before:before,
                     grazer_energy_after:a.e,transferred_mineral:1});
                prey.eaten_end(tick);
            });
        }
    });
}
impl Body {
    fn eaten_end(&mut self,tick:u32){
        self.end=Some(tick);self.status="eaten_by_aquatic_grazer";self.energy=0;
    }
}
fn generation_write(label:&str,part:serde_json::Value){
    let f=std::env::var("R138_RESULT").unwrap();
    let mut v:serde_json::Map<String,serde_json::Value>=std::fs::read(&f).ok()
        .map(|b|serde_json::from_slice(&b).unwrap()).unwrap_or_default();
    v.insert(label.to_string(),part);std::fs::write(f,serde_json::to_vec(&v).unwrap()).unwrap();
}
fn productive_native_generation(){
    use serde_json::json;
    use std::collections::BTreeSet;
    let mut s=pool(34,true,true,false);
    let total=cohort_budget(&s);start(false);open_grazer_cohort();
    for (j,x) in [5usize,11,16,23,28].iter().copied().enumerate(){
        let i=s.idx(x,9);assert_eq!(init(&mut s,i),Some(j));assert_eq!(cohort_budget(&s),total);
    }
    for _ in 0..8{s.run(MAINT);assert_eq!(cohort_budget(&s),total);}
    let starter=s.idx(19,9);let born_tick=s.u.simulation_ticks;
    assert!(ACTIVE.with(|v|local_food(&s.u,v.borrow().as_ref().unwrap(),starter).is_some()));
    assert_eq!(inoculate_grazer_cohort(&mut s,starter),Some(0));
    assert_eq!(cohort_budget(&s),total);
    let mut wet_at_age1=BTreeSet::new();let mut observations=Vec::new();
    for _ in 0..24{
        s.run(MAINT);
        assert_eq!(cohort_budget(&s),total);
        let tick=s.u.simulation_ticks;let end=COHORT.with(|v|{
            let v=v.borrow();let g=v.as_ref().unwrap();
            for (&i,&id) in &g.on{
                let r=&g.individuals[id];
                assert_eq!(i,r.site);
                if r.parent==Some(0)&&(DAY..DAY+MAINT).contains(&(tick-r.birth))&&s.u.cells[i].species==Species::Water{
                    wet_at_age1.insert(id);
                }
            }
            json!([tick,g.on.len(),g.true_meals.len(),g.prices.len(),g.returns.len(),g.stranded.len()])
        });
        observations.push(end);
    }
    let t=s.u.simulation_ticks;let g=take_grazer_cohort();let b=take();
    let living_wet_algae=b.parts.iter().filter(|p|p.end.is_none()&&habitat(&s.u,p.site).is_some()).count();
    let durable_fed=wet_at_age1.iter().copied().filter(|id|g.true_meals.iter().any(|m|m.grazer==*id as u32&&m.tick>g.individuals[*id].birth)
         &&g.individuals[*id].end.unwrap_or(t)-g.individuals[*id].birth>=DAY).collect::<Vec<_>>();
    generation_write("positive",json!({"opening":total,"startTick":born_tick,"lastTick":t,"observations":observations,
        "grazer":g.individuals,"actualSoilFounderDebit":g.initial_debits,"fed":g.true_meals,"actualClutches":g.prices,
        "naturalReturns":g.returns,"stranded":g.stranded,"moves":g.moves,"directWetDay1":wet_at_age1,
        "sameDirectWetDay1AndRealMeal":durable_fed,"remainingWetAlgae":living_wet_algae,"algae":b.parts,"actualAlgaeReturns":b.returns,
        "actualAlgaePayments":b.payments}));
    assert_eq!(g.initial_debits.len(),1);
    assert!(g.individuals[0].end.unwrap_or(t)-born_tick>=2*DAY,"original grazer must persist through at least two native days");
    assert!(!durable_fed.is_empty(),"need the same paid direct descendant to survive a day on actual Water and truly feed");
    assert!(living_wet_algae>1,"must leave living actual producer tissue");
    assert!(!g.prices.is_empty()&&g.prices.iter().any(|p|p.parent==0));
    assert!(g.stranded.is_empty()&&b.stranded.is_empty());
    for c in &g.prices {
        assert_eq!(c.parent_e-c.after_e,c.child_e);
        assert_eq!(c.parent_n-c.after_n,1);
        assert_eq!(g.individuals[c.child].parent,Some(c.parent));
        assert_eq!(g.individuals[c.child].birth,c.tick);
        assert!(g.true_meals.iter().any(|m|m.grazer==c.parent as u32&&m.tick<c.tick));
    }
    for meal in &g.true_meals {
        let p=&b.parts[meal.alga];assert_eq!(p.end,Some(meal.tick));
        assert_eq!(p.status,"eaten_by_aquatic_grazer");
        assert!(!b.returns.iter().any(|r|r.1==meal.alga));
    }
}
fn unfed_terminal_return(){
    use serde_json::json;
    let mut s=pool(18,true,true,false);
    let total=cohort_budget(&s);
    start(false);open_grazer_cohort();
    let i=s.idx(9,9);assert_eq!(inoculate_grazer_cohort(&mut s,i),Some(0));
    for _ in 0..24{s.run(MAINT);assert_eq!(cohort_budget(&s),total);}
    let g=take_grazer_cohort();let b=take();
    assert!(b.parts.is_empty()&&g.true_meals.is_empty()&&g.prices.is_empty());
    assert_eq!(g.individuals.len(),1);
    assert_eq!(g.individuals[0].status,"exhausted");
    assert_eq!(g.individuals[0].end,Some(18*MAINT));
    let r=&g.returns[0];
    assert_eq!((g.returns.len(),r.1,r.2,r.4-r.3),(1,0,i+1,1));
    assert!(g.stranded.is_empty()&&g.on.is_empty());
    generation_write("no-food-return",json!({"closedWN":total,"actualInitialSoilDebit":g.initial_debits,
        "realCohort":g.individuals,"actualReturns":g.returns,"actualChildren":0,"actualMeals":0}));
}
#[test]
#[ignore]
fn r138_one_real_aquatic_generation(){
    unfed_terminal_return();
    productive_native_generation();
    generation_write("verdict",serde_json::json!({"nativePaidIndependentGeneration":true,"notOrdinaryLifeOrRelease":true}));
}

#[derive(Default,Serialize)]
struct HydroSediment {
    location:BTreeMap<usize,usize>,
    transfers:Vec<(u32,usize,usize,usize,u8,Species,Species)>,
    settlements:Vec<(u32,usize,usize,usize,u8,u8,u8)>,
}
thread_local!{static SEDIMENT:RefCell<Option<HydroSediment>>=const{RefCell::new(None)};}
fn begin_settlement(){SEDIMENT.with(|s|{assert!(s.borrow().is_none());*s.borrow_mut()=Some(HydroSediment::default());});}
fn take_settlement()->HydroSediment{SEDIMENT.with(|s|s.borrow_mut().take().unwrap())}
fn open_residue_path(m:Species)->bool{matches!(m,Species::Water|Species::Empty|Species::Steam|Species::Cloud|Species::Gas)}
pub(crate) fn after_native_sediment(u:&mut Universe){
    SEDIMENT.with(|v|{
        let mut v=v.borrow_mut();let Some(s)=v.as_mut()else{return;};
        COHORT.with(|c|{
            let mut c=c.borrow_mut();let Some(g)=c.as_mut()else{return;};
            let waiting=g.stranded.clone();
            for (terminal,id,mass) in waiting {
                let actor=&g.individuals[id];
                assert_eq!(actor.end,Some(terminal));assert!(mass>0&&mass<=2);
                let i=*s.location.entry(id).or_insert(actor.site);
                let (_,y)=i_to_xy(u,i);
                if y+1>=u.height as usize||!open_residue_path(u.cells[i].species){continue;}
                let j=i+1;let next=u.cells[j].species;
                if next==Species::Soil {
                    let before=u.cells[j].ra;
                    if u.temperatures[j]<=0||u.cells[j].rb==0||before>crate::soil::MAX_FERTILITY-mass{continue;}
                    u.cells[j].ra+=mass;
                    let ix=g.stranded.iter().position(|q|*q==(terminal,id,mass)).unwrap();
                    g.stranded.remove(ix);
                    assert_eq!(s.location.remove(&id),Some(i));
                    g.returns.push((u.simulation_ticks,id,j,before,u.cells[j].ra));
                    s.settlements.push((u.simulation_ticks,id,i,j,mass,before,u.cells[j].ra));
                }else if open_residue_path(next){
                    s.location.insert(id,j);
                    s.transfers.push((u.simulation_ticks,id,i,j,mass,u.cells[i].species,next));
                }
            }
        });
    });
}
fn sediment_store(label:&str,row:serde_json::Value){
    let p=std::env::var("R139_RESULT").unwrap();
    let mut out:serde_json::Map<String,serde_json::Value>=std::fs::read(&p).ok()
        .map(|x|serde_json::from_slice(&x).unwrap()).unwrap_or_default();
    out.insert(label.to_owned(),row);
    std::fs::write(p,serde_json::to_vec(&out).unwrap()).unwrap();
}
fn actual_case(blocked:bool){
    use serde_json::json;
    use Species::*;
    let mut s=pool(18,true,true,false);
    let x=9;
    if blocked {
        // A controlled boundary comparison. The actual Water displaced
        // by adding a test wall is moved intact to a literal vacant host
        // before simulation starts; no initial W or N is discarded/added.
        let a=s.idx(x,8);let b=s.idx(x,3);
        assert_eq!(s.u.cells[a].species,Water);assert_eq!(s.u.cells[b].species,Empty);
        s.u.cells[b]=s.u.cells[a];s.u.temperatures[b]=s.u.temperatures[a];s.set(x,8,Wall);
    }
    let anchor_site=s.idx(x,9);let deep=s.idx(x,6);let total=cohort_budget(&s);
    start(false);open_grazer_cohort();begin_settlement();
    assert_eq!(inoculate_grazer_cohort(&mut s,anchor_site),Some(0));
    assert_eq!(cohort_budget(&s),total);
    // One authored deep starting position of an already physically funded
    // actual individual. This is not counted or advertised as native
    // swimming: no viable real food was placed in either chamber.
    assert_eq!(s.u.cells[deep].species,Water);assert_eq!(s.u.cells[deep+1].species,Water);
    COHORT.with(|v|{
        let mut v=v.borrow_mut();let g=v.as_mut().unwrap();
        assert_eq!(g.on.remove(&anchor_site),Some(0));assert!(g.on.insert(deep,0).is_none());
        g.individuals[0].site=deep;
    });
    let mut phase_checks=Vec::new();
    for _ in 0..(18*MAINT/8+16){
        s.run(8);let wn=cohort_budget(&s);assert_eq!(wn,total);
        let tick=s.u.simulation_ticks;
        if tick%(4*MAINT)==0||tick>=18*MAINT{
            phase_checks.push(json!([tick,s.u.cells[deep].species,wn]));
        }
    }
    let seds=take_settlement();let g=take_grazer_cohort();let old=take();
    let row=json!({"native":g.individuals,"actualInitialSoilDebit":g.initial_debits,"actualHostAtDeath":phase_checks
          .iter().find(|r|r[0].as_u64()==Some(u64::from(18*MAINT))),
          "authoredPlacement":{"paidSite":anchor_site,"testStartSite":deep,"notCountedAsSwim":true},
          "events":seds,"actualSoilReturns":g.returns,"heldPhysicalMineral":g.stranded,"budget":total,
          "observed":phase_checks,"nativeAlgaeZero":old.parts.is_empty(),
          "otherNativeMeals":g.true_meals.len(),"actualTerrestrialBirthsNotModified":true});
    sediment_store(if blocked{"solid-separation"}else{"settled"},row);
    assert!(old.parts.is_empty()&&g.true_meals.is_empty()&&g.prices.is_empty()&&g.moves.is_empty());
    assert_eq!(g.individuals.len(),1);assert_eq!(g.individuals[0].end,Some(18*MAINT));
    assert_eq!(g.individuals[0].status,"exhausted");
    assert_eq!(phase_checks.iter().find(|r|r[0].as_u64()==Some(u64::from(18*MAINT))).unwrap()[1],json!(Water));
    assert!(seds.transfers.iter().all(|q|q.1==0&&q.3==q.2+1&&q.4==1&&q.5==Water&&q.6==Water));
    if blocked{
        assert_eq!(seds.transfers.len(),1);
        assert_eq!(seds.location.get(&0),Some(&(deep+1)));
        assert_eq!(s.u.cells[deep+2].species,Wall);
        assert_eq!(g.stranded,vec![(18*MAINT,0,1)]);
        assert!(g.returns.is_empty()&&seds.settlements.is_empty());
    }else{
        assert_eq!(seds.transfers.len(),3);assert!(seds.location.is_empty());
        let q=&seds.settlements[0];assert_eq!((q.1,q.2,q.3,q.4,q.6-q.5),(0,anchor_site,anchor_site+1,1,1));
        assert_eq!(g.returns.len(),1);
        assert!(g.stranded.is_empty());
    }
}
#[test]
#[ignore]
fn r139_actual_terminal_sediment_return(){
    actual_case(false);
    actual_case(true);
    sediment_store("verdict",serde_json::json!({"actualNativeSedimentPass":true,"notFieldOrRelease":true}));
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
    let dir=PathBuf::from(std::env::var("R140_OPEN").unwrap());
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
thread_local!{static FIELD_GRAZER_AGE_OFF:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
fn founder_sites_before_food_design(u:&Universe,picks:&[usize])->Vec<usize>{
    let h=u.height as usize;let mut out:Vec<usize>=Vec::new();
    for &p in [picks[1],picks[6]].iter(){
        let x=p/h;
        let mut sites=(x.saturating_sub(12)*h..((x+13)*h).min(u.cells.len()))
          .filter(|&i| habitat(u,i).is_some_and(|(a,_,_)|u.cells[a].ra>0)
                    && out.iter().all(|&j|(j/h).abs_diff(i/h)>=6))
          .collect::<Vec<_>>();
        sites.sort_unstable_by_key(|&i|((i/h).abs_diff(x),(i%h).abs_diff(p%h),i));
        if let Some(&i)=sites.first(){out.push(i);}
    }
    out
}
fn old_digest(u:&Universe)->String{format!("{:x}",Sha256::digest(serde_json::to_vec(&digest(u)).unwrap()))}
#[test]
#[ignore]
fn r140_actual_paid_water_column_field(){
    use serde_json::json;
    use Species::*;
    let label=std::env::var("R140_CASE").unwrap();let arm=std::env::var("R140_ARM").unwrap();
    let (mut s,m)=assemble_field(&label);
    let flags=match arm.as_str(){"stock"=>(false,false,false),"algae"=>(true,false,false),
      "normal"=>(true,true,false),"age-off"=>(true,true,true),_=>panic!("arm")};
    let start_tick=s.u.simulation_ticks;assert_eq!(start_tick,0);
    let opening_hash=old_digest(&s.u);let initial=cohort_budget(&s);
    assert_eq!(initial.map(u64::from),[m["W"].as_u64().unwrap(),m["N"].as_u64().unwrap()]);
    let picks=m["picked"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as usize).collect::<Vec<_>>();
    assert_eq!(picks.len(),8);
    for (j,&i) in picks.iter().enumerate(){
        assert!(habitat(&s.u,i).is_some_and(|(anchor,sun,_)|sun>=35&&s.u.cells[anchor].ra>0));
        if j>0{assert!(i/s.h>=picks[j-1]/s.h+3);}
    }
    start(false);open_grazer_cohort();begin_settlement();
    FIELD_GRAZER_AGE_OFF.with(|f|f.set(flags.2));
    FIELD_MEALS.with(|v|*v.borrow_mut()=Some([0;6]));
    if flags.0{for (id,&i) in picks.iter().enumerate(){assert_eq!(init(&mut s,i),Some(id));}}
    assert_eq!(cohort_budget(&s),initial);
    let mut days=Vec::new();let mut phase_balances=Vec::new();let mut grass_durable=Vec::new();
    let mut algae_day1=BTreeSet::new();let mut grazer_day1=Vec::new();
    let mut start_sites=Vec::new();let mut before_introductions=None;
    const END:u32=42;const LAST:u32=35;
    for j in 0..=END*8{
        if j>0{s.run(MAINT);}
        let checked=cohort_budget(&s);assert_eq!(checked,initial);
        let u=&s.u;let tick=u.simulation_ticks;assert_eq!(tick,start_tick+j*MAINT);
        phase_balances.push(json!([tick,checked]));
        if j==8 && flags.0{
            before_introductions=Some(old_digest(&s.u));
            start_sites=founder_sites_before_food_design(&s.u,&picks);
            if flags.1 {
                for (k,&i) in start_sites.iter().enumerate(){
                   assert_eq!(inoculate_grazer_cohort(&mut s,i),Some(k));
                }
            }
            assert_eq!(cohort_budget(&s),initial);
        }
        let u=&s.u;
        ACTIVE.with(|v|{
           let v=v.borrow();let a=v.as_ref().unwrap();
           for (&i,&id) in &a.occupied{
              let b=&a.parts[id];
              if b.parent.is_some_and(|k|k<8)&&tick-b.birth==DAY&&habitat(u,i).is_some(){algae_day1.insert(id);}
           }
        });
        COHORT.with(|v|{
            let v=v.borrow();let g=v.as_ref().unwrap();
            for (&i,&id) in &g.on {
               let b=&g.individuals[id];assert_eq!(i,b.site);
               if b.parent.is_some_and(|k|k<start_sites.len())&&tick-b.birth==DAY
                  &&u.cells[i].species==Water&&(3..=42).contains(&u.temperatures[i]){
                  grazer_day1.push(json!([id,tick,i,u.cells[i].species,u.temperatures[i]]));
               }
            }
        });
        if j%8!=0{continue;}
        let day=j/8;
        let (rooted,edible,foliage)=rooted_food(&s);
        let t=u.life_trial.as_ref().unwrap();t.audit(u);
        let q=u.ecology_stats();
        let first=|id:usize| t.records[id].species==Seed && t.records[id].birth==start_tick
          && t.records[id].parent.is_none()&&!t.records[id].arrival;
        let family=|id:usize| {
            let a=&t.records[id];a.species==Seed&&!a.arrival&&a.parent.is_some_and(|j|{
                let b=&t.records[j];b.species==Plant&&!b.arrival&&b.parent.is_some_and(first)
            })
        };
        for (i,row) in t.records.iter().enumerate(){
            if row.species!=Plant||row.arrival||row.birth>start_tick+LAST*DAY||!(7*DAY..8*DAY).contains(&(tick-row.birth)){continue;}
            if row.parent.is_some_and(family)&&rooted.contains(&i){
                grass_durable.push(json!([i,row.parent.unwrap(),row.birth,tick,edible.contains(&i)]));
            }
        }
        let eggs=t.records.iter().filter(|r|r.species==Mite&&!r.arrival&&r.parent.is_some_and(|j|t.records[j].species==Mite)).count();
        let seeds=t.records.iter().enumerate().filter(|(id,r)|r.birth<=start_tick+LAST*DAY&&family(*id)).count();
        let producer=ACTIVE.with(|v|{
            let v=v.borrow();let b=v.as_ref().unwrap();
            json!({"alive":b.occupied.len(),"wet":b.occupied.keys().filter(|&&i|habitat(u,i).is_some()).count(),
                   "stranded":b.stranded.len(),"paid":b.payments.len()})
        });
        let grazer=COHORT.with(|v|{
            let v=v.borrow();let g=v.as_ref().unwrap();
            json!({"alive":g.on.len(),"wet":g.on.keys().filter(|&&i|u.cells[i].species==Water&&(3..=42).contains(&u.temperatures[i])).count(),
                   "heldN":g.on.values().map(|&i|u32::from(1+g.individuals[i].reserve)).sum::<u32>(),
                   "residueN":g.stranded.iter().map(|r|u32::from(r.2)).sum::<u32>(),"paid":g.prices.len(),
                   "meals":g.true_meals.len(),"returned":g.returns.len()})
        });
        days.push(json!({"day":day,"tick":tick,"oldState":old_digest(u),"nativeW":q[25],"nativeN":q[26],
           "terrestrialNormalAge":!t.no_expiry,"producer":producer,"grazer":grazer,"grassFoliage":foliage,
           "fungi":q[Fungus as usize],"mites":q[Mite as usize],"water":q[Water as usize],
           "trueMiteBirths":eggs,"grassDirectSeed":seeds,"typedMeals":FIELD_MEALS.with(|c|c.borrow().unwrap())}));
    }
    let b=take();let g=take_grazer_cohort();let sediment=take_settlement();
    FIELD_MEALS.with(|c|*c.borrow_mut()=None);FIELD_GRAZER_AGE_OFF.with(|f|f.set(false));
    let out=json!({"label":label,"arm":arm,"opening":m,"startHash":opening_hash,"preGrazerOldState":before_introductions,
        "phases":phase_balances,"days":days,"grazerFixedSites":start_sites,"algae":b.parts,
        "algaePayments":b.payments,"algaeReturns":b.returns,"algaeResidue":b.stranded,"algaeDirectWetDay1":algae_day1,
        "grazer":g.individuals,"grazerDebits":g.initial_debits,"grazerMeals":g.true_meals,"grazerClutches":g.prices,
        "grazerMoves":g.moves,"grazerReturns":g.returns,"grazerResidue":g.stranded,"grazerDirectWetDay1":grazer_day1,
        "sediment":sediment,"grassDirectRootedDay7":grass_durable});
    std::fs::write(std::env::var("R140_RESULT").unwrap(),serde_json::to_vec(&out).unwrap()).unwrap();
}
