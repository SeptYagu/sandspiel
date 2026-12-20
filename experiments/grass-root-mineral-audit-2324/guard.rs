//! Read-only stock mineral accounting. Units are whole stock mineral quanta.
use super::{Scenario,Trial,DAY_TICKS};
use super::super::{botany,lifecycle,Species,Universe};
use self::Species::{Plant,Seed,Soil};
use std::{cell::RefCell,collections::{BTreeMap,BTreeSet}};

#[derive(Default)]
struct Audit {
    on:bool,start:u32,f0:bool,
    debits:BTreeMap<(usize,usize),Uptake>,
    days:BTreeMap<u32,u64>,
    flow:BTreeMap<(usize,usize),u64>,
    terminals:Vec<Tip>,
    meals:[u64;6],
}
#[derive(serde::Serialize)]
struct Uptake{units:u64,first_tick:u32,last_tick:u32,first_donor_before:u8,last_donor_after:u8,
              original_donor_was_wet:bool,donor_was_dry_events:u64}
#[derive(serde::Serialize)]
struct Tip{
    owner:usize,place:usize,tick:u32,e:u8,w:u8,n:u8,root_parts:usize,deep_access:Vec<[usize;3]>,face_access:Vec<[usize;3]>,
}
thread_local!{static A:RefCell<Audit>=RefCell::new(Audit::default());}
pub(super) fn configure(on:bool,start:u32,f0:bool){A.with(|q|*q.borrow_mut()=Audit{on,start,f0,..Audit::default()});}
pub(super) fn meal_types()->[u64;6]{A.with(|q|q.borrow().meals)}
pub(crate) fn bite(s:Species){
    let k=match s{Plant=>0,Seed=>1,Species::Fungus=>2,Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    A.with(|q|q.borrow_mut().meals[k]+=1);
}
fn focal(t:&Trial,id:usize,start:u32,f0:bool)->bool{
    let r=&t.records[id];
    if r.species!=Plant||r.arrival{return false;}
    if f0{return r.parent.is_none()&&r.birth==start;}
    let Some(seed)=r.parent else{return false;};
    let z=&t.records[seed];
    z.species==Seed&&!z.arrival&&z.parent.is_none()&&z.birth==start
        && z.finish==Some((r.birth,lifecycle::Outcome::Germinated))
}
pub(crate) fn uptake(u:&Universe,owner_at:usize,soil_at:usize,before:u8,after:u8,plant_w:u8){
    let (on,start,f0)=A.with(|a|{let q=a.borrow();(q.on,q.start,q.f0)});
    if !on{return;}
    let Some(t)=u.life_trial.as_ref()else{return;};
    let id=t.positions[owner_at].unwrap();
    if !focal(t,id,start,f0){return;}
    assert_eq!(u.cells[soil_at].species,Soil);
    assert_eq!(u.cells[soil_at].ra,after);
    assert_eq!(after+1,before);assert!(u.temperatures[soil_at]>0&&plant_w>0);
    let wet=u.cells[soil_at].rb>0;
    let time=u.simulation_ticks;
    A.with(|a|{
        let mut q=a.borrow_mut();
        *q.days.entry((time-start)/DAY_TICKS).or_insert(0)+=1;
        let r=q.debits.entry((id,soil_at)).or_insert(Uptake{units:0,first_tick:time,last_tick:time,
            first_donor_before:before,last_donor_after:after,original_donor_was_wet:wet,donor_was_dry_events:0});
        r.units+=1;r.last_tick=time;r.last_donor_after=after;r.donor_was_dry_events+=u64::from(!wet);
    });
}
pub(crate) fn exchange(u:&Universe,from:usize,to:usize){
    let (on,start,f0)=A.with(|a|{let q=a.borrow();(q.on,q.start,q.f0)});
    if !on{return;}
    let Some(t)=u.life_trial.as_ref()else{return;};
    let a=t.positions[from].unwrap();let b=t.positions[to].unwrap();
    if focal(t,a,start,f0)||focal(t,b,start,f0){
        A.with(|q|*q.borrow_mut().flow.entry((a,b)).or_insert(0)+=1);
    }
}
fn edges(u:&Universe,i:usize)->[Option<usize>;4]{
    let h=u.height as usize;let(x,y)=(i/h,i%h);
    [(y+1<h).then(||i+1),x.checked_sub(1).map(|_|i-h),
     (x+1<u.width as usize).then(||i+h),y.checked_sub(1).map(|_|i-1)]
}
pub(crate) fn ripe(u:&Universe,i:usize,e:u8,w:u8,n:u8){
    let (on,start,f0)=A.with(|a|{let q=a.borrow();(q.on,q.start,q.f0)});
    if !on{return;}
    let Some(t)=u.life_trial.as_ref()else{return;};
    let id=t.positions[i].unwrap();
    if !focal(t,id,start,f0){return;}
    let h=u.height as usize;
    let mut roots=0;let mut surface=BTreeSet::new();let mut deeper=BTreeSet::new();
    for d in 0..=(5.min(h-i%h-1)){
        let j=i+d;
        if u.cells[j].species!=Plant || t.positions[j]!=Some(id){break;}
        roots+=1;
        for k in edges(u,j).iter().flatten().copied(){
            if u.cells[k].species!=Soil||u.temperatures[k]<=0{continue;}
            surface.insert(k);
            for steps in 1..=(3.min(h-k%h-1)){
                let x=k+steps;
                if u.cells[x].species!=Soil||u.temperatures[x]<=0{break;}
                deeper.insert(x);
            }
        }
    }
    let read=|k:usize|[k,u.cells[k].ra as usize,u.cells[k].rb as usize];
    let face_access=surface.iter().copied().map(read).collect();
    let deep_access=deeper.difference(&surface).copied().map(read).collect();
    A.with(|a|a.borrow_mut().terminals.push(Tip{owner:id,place:i,tick:u.simulation_ticks,e,w,n,root_parts:roots,deep_access,face_access}));
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    A.with(|a|{
        let q=a.borrow();
        let mut total=0;
        for (&(owner,donor),v) in &q.debits{
            assert!(focal(t,owner,q.start,q.f0));
            println!("MINERAL_STOCK_UPTAKE {}",serde_json::json!({"owner":owner,"donor":donor,"data":v}));
            total+=v.units;
        }
        assert_eq!(q.days.values().sum::<u64>(),total);
        let mut same=0;let mut incoming=0;let mut outgoing=0;let mut other=0;
        for (&(a,b),&n) in &q.flow {
            let fa=focal(t,a,q.start,q.f0);let fb=focal(t,b,q.start,q.f0);
            assert!(fa||fb);
            if a==b{same+=n;}else if !fa{incoming+=n;}else if !fb{outgoing+=n;}else{other+=n;}
            println!("MINERAL_STOCK_FLOW {}",serde_json::json!({"from":a,"to":b,"focal_from":fa,"focal_to":fb,"units":n}));
        }
        for v in &q.terminals{assert!(focal(t,v.owner,q.start,q.f0));println!("MINERAL_STOCK_TIP {}",serde_json::to_string(v).unwrap());}
        println!("MINERAL_STOCK_TOTAL {}",serde_json::json!({"on":q.on,"f0":q.f0,"uptake_units":total,
           "days":q.days,"owners_donors":q.debits.len(),"same_owner":same,"incoming_other":incoming,
           "outgoing_other":outgoing,"different_focal_owners":other,"flow_pairs":q.flow.len(),"ripe":q.terminals.len()}));
    });
}

#[test]
fn grass_root_mineral_2324_guard(){
    fn garden()->Scenario {
        let mut s=Scenario::new(9,8);s.u.seed_initial_simulation(915);
        s.set_with(3,3,Plant,92,botany::pack(1,0));
        s.set_with(3,5,Soil,6,4);s.set_with(4,3,Plant,58,botany::pack(2,3));
        s.set_with(4,4,Soil,6,0);let ice=s.idx(4,4);s.u.temperatures[ice]=-4;
        let soil=s.idx(3,5);s.u.temperatures[soil]=20;
        Trial::start(&mut s.u,false);
        let crown=s.idx(3,3);let root=s.idx(3,4);let alien=s.idx(4,3);
        lifecycle::born(&mut s.u,crown);lifecycle::born(&mut s.u,alien);
        super::grow(&mut s.u,crown,root,Plant,false);
        s.set_with(3,4,Plant,65,botany::pack(2,2));s.u.birth[root]=s.u.birth[crown];
        let tick=(DAY_TICKS..2*DAY_TICKS).step_by(8).find(|q|(q/8+39)%192==0).unwrap();
        s.u.restore_simulation_ticks(tick);
        s
    }
    let mut a=garden();let mut b=garden();
    let soil=a.idx(3,5);let ice=a.idx(4,4);
    // A Soil cell uses ra for mineral and rb for water; Plant packs
    // both reserves into rb. Check the unconverted fixture and real debit.
    let soil_budgets=|u:&Universe|((u.cells[soil].ra,u.cells[soil].rb),(u.cells[ice].ra,u.cells[ice].rb));
    assert_eq!(soil_budgets(&a.u),((6,4),(6,0)));
    assert_eq!(soil_budgets(&a.u),soil_budgets(&b.u));
    let pre=a.u.ecology_stats();
    configure(false,0,true);botany::transport(&mut a.u);botany::step_cell(&mut a.u,3,3,100);
    configure(true,0,true);botany::transport(&mut b.u);botany::step_cell(&mut b.u,3,3,100);
    assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.temperatures,b.u.temperatures);assert_eq!(a.u.birth,b.u.birth);
    assert_eq!(a.u.life_trial,b.u.life_trial);assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
    assert_eq!(&pre[25..=26],&b.u.ecology_stats()[25..=26]);
    assert_eq!(soil_budgets(&b.u),((5,3),(6,0)));
    let i=b.idx(3,3);assert_eq!(b.u.cells[i].species,Seed);
    A.with(|a|{
        let q=a.borrow();
        assert_eq!(q.debits.len(),1);
        assert_eq!(q.debits.values().next().unwrap().units,1);
        assert!(q.flow.iter().any(|(&(x,y),&n)|x==y&&n>=1));
        assert!(q.flow.iter().any(|(&(x,y),&n)|x!=y&&n>=1));
        assert_eq!(q.terminals.len(),1);
        assert!(q.terminals[0].face_access.iter().any(|v|v[0]==soil));
    });
    b.u.life_trial.as_ref().unwrap().audit(&b.u);
    println!("MINERAL_STOCK_MICRO {}",serde_json::json!({"observer_exact_a_a":true,"one_real_stock_soil_debit":true,
      "one_true_ripe_receipt":true,"distinct_owners_and_one_same_owner_path":true,"stock_w_n_closed":true}));
}
