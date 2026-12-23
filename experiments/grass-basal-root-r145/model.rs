use super::*;
use serde_json::json;
use std::{cell::RefCell,collections::BTreeMap};
use crate::scenarios::Scenario;
const DAY:u32=crate::climate::DAY_TICKS;
#[derive(Clone,Debug)]
struct Root {id:usize,soil:usize,above:usize,stamp:u16,e:u8,w:u8,invalid:bool,quiet:Option<u32>}
#[derive(Default)]
struct Underground {
    roots:BTreeMap<usize,Root>,
    debris:BTreeMap<usize,(u32,u32)>,
    paid:Vec<(u32,usize,usize,u8,u8,u8,u8,u8,u8)>,
    recovery:Vec<(u32,usize,usize,u16,u8,u8,u8,u8,u8,u8)>,
    terminal:Vec<(u32,usize,usize,Outcome,u8)>,
}
thread_local!{static LAYER:RefCell<Option<Underground>>=const{RefCell::new(None)};}
fn enable(){LAYER.with(|s|{assert!(s.borrow().is_none());*s.borrow_mut()=Some(Underground::default());});}
fn take()->Underground{LAYER.with(|s|s.borrow_mut().take().unwrap())}
fn genuine_support(u:&Universe,i:usize)->bool{
    u.cells[i].species==Species::Soil&&u.temperatures[i]>0
}
pub(crate) fn movement(u:&Universe,a:usize,b:usize){
    if u.cells[a].species!=Species::Soil&&u.cells[b].species!=Species::Soil{return;}
    LAYER.with(|s|{
        let mut r=s.borrow_mut();let Some(r)=r.as_mut()else{return;};
        for rr in r.roots.values_mut(){if rr.soil==a||rr.soil==b{rr.invalid=true;}}
    });
}
pub(crate) fn audit(u:&Universe,owned:&mut [[usize;3]]){
    LAYER.with(|s|{
        let s=s.borrow();let Some(r)=s.as_ref()else{return;};
        for (&id,z) in &r.roots{
            assert_eq!(id,z.id);assert_eq!(z.soil,z.above+1);
            assert!(z.invalid||u.cells[z.soil].species==Species::Soil);
            owned[id][0]+=1;
        }
    });
}
fn budget(u:&Universe)->[u32;2] {
    let q=u.ecology_stats();let mut out=[q[25],q[26]];
    LAYER.with(|s|{
        let s=s.borrow();let Some(r)=s.as_ref()else{return;};
        for z in r.roots.values(){out[0]+=u32::from(z.w);out[1]+=1;}
        for &(w,n) in r.debris.values(){out[0]+=w;out[1]+=n;}
    });
    out
}
fn establish(u:&mut Universe,above:usize)->Option<usize>{
    if u.cells[above].species!=Species::Plant||above%(u.height as usize)+1>=u.height as usize{return None;}
    let soil=above+1;
    if !genuine_support(u,soil)||u.cells[soil].ra==0||u.cells[soil].rb==0||u.cells[above].ra<36{return None;}
    let id=u.life_trial.as_ref()?.positions[above]?;
    if u.birth[above]==0||u.life_trial.as_ref()?.records[id].finish.is_some(){return None;}
    LAYER.with(|s|{
        let mut r=s.borrow_mut();let g=r.as_mut()?;
        if g.roots.contains_key(&id)||g.roots.values().any(|o|o.soil==soil){return None;}
        let (n,w,e)=(u.cells[soil].ra,u.cells[soil].rb,u.cells[above].ra);
        u.cells[soil].ra-=1;u.cells[soil].rb-=1;u.cells[above].ra-=30;
        let stamp=u.birth[above];let tick=u.simulation_ticks;
        g.roots.insert(id,Root{id,soil,above,stamp,e:30,w:1,invalid:false,quiet:None});
        let t=u.life_trial.as_mut().unwrap();assert_eq!(t.records[id].species,Species::Plant);
        t.records[id].parts[0]+=1;
        g.paid.push((tick,id,soil,n,n-1,w,w-1,e,e-30));Some(id)
    })
}
fn retire(u:&mut Universe,g:&mut Underground,r:Root,reason:Outcome){
    let t=u.life_trial.as_mut().unwrap();let actual=&mut t.records[r.id];
    assert!(actual.finish.is_none());actual.parts[0]-=1;
    if !actual.living(){
        actual.finish=Some((u.simulation_ticks,reason));
        // Diagnostic original body endpoint, not a new aboveground particle.
        actual.endpoint=Some((r.soil,Cell{species:Species::Plant,ra:r.e,rb:crate::botany::pack(r.w,0),clock:u.generation},
            u.temperatures[r.soil]));
    }
    let e=g.debris.entry(r.soil).or_insert((0,0));e.0+=u32::from(r.w);e.1+=1;
    g.terminal.push((u.simulation_ticks,r.id,r.soil,reason,r.w));
}
fn deposit(u:&mut Universe,g:&mut Underground){
    let size=u.height as usize;let len=u.cells.len();
    let keys=g.debris.keys().copied().collect::<Vec<_>>();
    for j in keys{
        let up=j.checked_sub(1).filter(|&p|j%size>0&&u.cells[p].species==Species::Empty);
        let left=j.checked_sub(size).filter(|&p|u.cells[p].species==Species::Empty);
        let right=j.checked_add(size).filter(|&p|p<len&&u.cells[p].species==Species::Empty);
        let Some(site)=up.or(left).or(right)else{continue;};
        let (w,n)=g.debris[&j];let nw=w.min(6);let nn=n.min(15);
        assert!(nw>0||nn>0);
        u.cells[site]=Cell{species:Species::Organic,ra:crate::botany::pack(nw as u8,nn as u8),rb:0,clock:u.generation.wrapping_add(1)};
        u.temperatures[site]=u.temperatures[j];u.marks.write(site);
        let m=g.debris.get_mut(&j).unwrap();m.0-=nw;m.1-=nn;
        if *m==(0,0){g.debris.remove(&j);}
    }
}
pub(crate) fn phase(u:&mut Universe){
    if u.life_trial.is_none(){return;}
    let tick=u.simulation_ticks;let h=u.height as usize;
    LAYER.with(|s|{
        let mut z=s.borrow_mut();let Some(g)=z.as_mut()else{return;};
        let ids=g.roots.keys().copied().collect::<Vec<_>>();
        for id in ids{
            let mut r=g.roots.remove(&id).unwrap();
            let a=&u.life_trial.as_ref().unwrap().records[id];
            assert!(a.finish.is_none());
            let stage=lifecycle::stage(Species::Plant,tick,r.stamp);
            let expired=!u.life_trial.as_ref().unwrap().no_expiry&&matches!(stage,lifecycle::Stage::Expired);
            let t=u.temperatures[r.soil];
            let why=if r.invalid||u.cells[r.soil].species!=Species::Soil{Some(Outcome::Detached)}
                else if !(-12..=55).contains(&t){Some(Outcome::Temperature)}
                else if expired{Some(Outcome::Expired)}else{None};
            if let Some(why)=why{retire(u,g,r,why);continue;}
            if tick% (DAY/8)==0{r.e=r.e.saturating_sub(1);}
            if r.e==0{retire(u,g,r,Outcome::Exhausted);continue;}
            if a.parts[0]>1{r.quiet=None;g.roots.insert(id,r);continue;}
            let last=*r.quiet.get_or_insert(tick);
            if tick-last>=DAY&&r.e>=19&&r.w>0&&u.cells[r.above].species==Species::Empty
              &&genuine_support(u,r.soil)&&u.cells[r.soil].ra>0
              &&(3..=42).contains(&u.temperatures[r.above])
              &&crate::climate::light_at(u,r.above/h,r.above%h)>=crate::botany::LIGHT_MIN{
                let (w,n,e)=(r.w,u.cells[r.soil].ra,r.e);
                r.w-=1;u.cells[r.soil].ra-=1;r.e-=18;
                u.cells[r.above]=Cell{species:Species::Plant,ra:18,rb:crate::botany::pack(1,0),clock:u.generation.wrapping_add(1)};
                u.birth[r.above]=r.stamp;u.marks.write(r.above);
                u.life_trial.as_mut().unwrap().attach(id,r.above,Species::Plant);
                g.recovery.push((tick,id,r.above,r.stamp,w,r.w,n,n-1,e,r.e));
                r.quiet=None;
            }
            g.roots.insert(id,r);
        }
        deposit(u,g);
    });
}
fn board(isolated_mineral:bool)->(Scenario,usize,usize,usize){
    use Species::*;
    let mut s=Scenario::new(10,12);
    s.soil(0,5,10,11,4,if isolated_mineral{0}else{6});
    if isolated_mineral{
        let root=s.idx(4,5);
        assert_eq!(s.u.cells[root].species,Soil);
        s.u.cells[root].ra=1;
    }
    for x in 0..10{s.set(x,11,Wall);}
    s.set_with(4,4,Plant,42,crate::botany::pack(2,0));
    s.set_with(3,4,Mite,35,crate::botany::pack(1,0));
    s.u.temperatures.fill(17);
    let (plant,mite)=(s.idx(4,4),s.idx(3,4));
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,plant);lifecycle::born(&mut s.u,mite);
    let id=s.u.life_trial.as_ref().unwrap().positions[plant].unwrap();
    (s,plant,mite,id)
}
fn checked(s:&Scenario,w:[u32;2]){
    assert_eq!(budget(&s.u),w);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
fn ate(s:&mut Scenario,plant:usize,mite:usize,w:[u32;2])->[u8;3]{
    assert_eq!(s.u.cells[plant].species,Species::Plant);assert_eq!(s.u.cells[mite].species,Species::Mite);
    let (old,wb,nb)=(s.u.cells[mite].ra,crate::botany::water(s.u.cells[mite].rb),crate::botany::nutrient(s.u.cells[mite].rb));
    assert!(s.u.cells[plant].ra<46);
    crate::fauna::eat(&mut s.u,mite,plant);
    assert_eq!(s.u.cells[plant].species,Species::Empty);checked(s,w);
    [s.u.cells[mite].ra-old,crate::botany::water(s.u.cells[mite].rb)-wb,crate::botany::nutrient(s.u.cells[mite].rb)-nb]
}
fn raw_cutoff(arm:&str,control_clock:bool)->serde_json::Value{
    let mineral_control=arm=="no-soil-mineral-left";
    let (mut s,plant,mite,id)=board(mineral_control);
    let root=plant+1;enable();let w=budget(&s.u);let stamp=s.u.birth[plant];
    if arm!="stock"{assert_eq!(establish(&mut s.u,plant),Some(id));checked(&s,w);}
    let meal=ate(&mut s,plant,mite,w);
    if mineral_control{
        assert_eq!(w[1],1); // the root alone holds the only mineral in this arm
        assert_eq!(s.u.ecology_stats()[26],0);
    }
    let before=s.u.life_trial.as_ref().unwrap().records[id].finish;
    if arm=="stock"{assert_eq!(before,Some((0,Outcome::Eaten)));}else{assert!(before.is_none());}
    let mut actual_move=None;
    if arm=="moved-ground"{
        // Authored physical Water, identically counted as a real external
        // lab input before the observed actual stock exchange; no matter
        // deletion and no artificial move of the anchored Soil.
        let j=root+1;
        assert_eq!(s.u.cells[j].species,Species::Soil);
        let old=s.u.cells[j];let spare=s.idx(8,4);assert_eq!(s.u.cells[spare].species,Species::Empty);
        s.u.cells[spare]=old;
        s.u.cells[j]=Cell{species:Species::Water,ra:110,rb:0,clock:0};
        let before_move=budget(&s.u);assert_eq!(before_move,[w[0]+1,w[1]]);
        let orig=s.u.cells[root];
        crate::species::update_soil(orig,crate::SandApi{x:4,y:5,universe:&mut s.u});
        assert_eq!(s.u.cells[root].species,Species::Water);
        assert_eq!(s.u.cells[j].species,Species::Soil);
        assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(orig.ra,orig.rb));
        checked(&s,before_move);actual_move=Some(before_move);
    }
    if arm=="no-soil-mineral-left" {
        // One actual phase establishes the true absence timer. An authored
        // control clock then isolates the next eligibility check before
        // unrelated soil fertility can change; not a longevity experience.
        s.run(8);checked(&s,w);
        assert_eq!(s.u.cells[root].ra,0);
        s.u.restore_simulation_ticks(DAY);
    }
    if control_clock{
        let t=lifecycle::assigned_limit_ticks(Species::Plant,0);
        s.u.restore_simulation_ticks(t-8);
    }
    let w=actual_move.unwrap_or(w);
    let horizon=if actual_move.is_some()||control_clock||arm=="no-soil-mineral-left"{8}else{3*DAY};
    let mut checks=0;
    let mut edible=None;let mut actual_first_shoot=None;
    for _ in 0..horizon/8{
        s.run(8);checked(&s,w);checks+=1;
        let u=&s.u;
        let events=LAYER.with(|r|r.borrow().as_ref().unwrap().recovery.clone());
        if let Some(shot)=events.first(){
            if actual_first_shoot.is_none(){
                assert_eq!(u.cells[plant].species,Species::Plant);
                assert_eq!(u.life_trial.as_ref().unwrap().positions[plant],Some(id));assert_eq!(u.birth[plant],stamp);
                assert_eq!(u.cells[plant].ra,18);
                actual_first_shoot=Some([u.simulation_ticks,plant as u32,id as u32,18]);
            }
            if edible.is_none()&&u.simulation_ticks>=shot.0+DAY/8 {
                let at=u.life_trial.as_ref().unwrap().positions.iter().enumerate().find_map(|(i,z)|{
                    (*z==Some(id)&&u.cells[i].species==Species::Plant&&u.cells[i].ra>=46).then_some(i)
                });
                if let Some(i)=at{edible=Some([u.simulation_ticks,i as u32,id as u32,u32::from(u.cells[i].ra)]);}
            }
        }
    }
    let l=s.u.life_trial.as_ref().unwrap();let r=l.records[id].finish;let birth=l.records[id].birth;
    let layer=take();
    json!({"arm":arm,"sameParent":id,"birth":birth,"originalStamp":stamp,"actualMiteWholeMeal":meal,
       "parentFinishImmediatelyAfterGrazing":before,"final":r,"actualMoveBudget":actual_move,
       "normalAgeClockBoundaryOnly":control_clock,"actualWn":w,"checkedPhases":checks,
       "ownedRootPayments":layer.paid,"physicalReemergence":layer.recovery,"sameIdRealNewTissue":actual_first_shoot,
       "laterSameIdExposedEdible":edible,"realRootTerminal":layer.terminal,"waitingPhysicalDebris":layer.debris})
}
#[test]
#[ignore]
fn r145_real_basal_root_budget_and_recovery(){
    let cases=[raw_cutoff("stock",false),raw_cutoff("owned-root",false),raw_cutoff("no-soil-mineral-left",false),
         raw_cutoff("moved-ground",false),raw_cutoff("normal-expiry-control-clock",true)];
    fs_out(&json!({"actualNativeOwnedBody":cases,"experimentalOnly":true}));
}
fn fs_out(v:&serde_json::Value){std::fs::write(std::env::var("R145_RESULT").unwrap(),serde_json::to_vec(v).unwrap()).unwrap();}
