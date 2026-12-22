use super::*;
use crate::{lifetime::Trial,scenarios::Scenario};
use serde_json::json;
const X:usize=3;
const Y:usize=4;
const T:u32=9672;

fn stem(active:bool,corrected:bool,stacked:bool)->Scenario {
    let mut s=Scenario::new(10,12);
    let bottom_y=if stacked {Y+2}else{Y+1};
    let bottom=s.idx(X,bottom_y);
    s.soil(0,bottom_y+1,10,11,4,4);
    for x in 0..10 {s.set(x,11,Species::Wall);}
    s.set_with(X,bottom_y,Species::Plant,40,botany::pack(2,0));
    Trial::start(&mut s.u,false);
    let owner=s.u.life_trial.as_ref().unwrap().positions[bottom].unwrap();
    lifecycle::born(&mut s.u,bottom);
    for y in (Y..bottom_y).rev(){
        let i=s.idx(X,y);
        // After real upward transport the middle must still have the original 4-unit payment.
        let fixture_w=if stacked&&y==Y+1 {5}else{4};
        s.set_with(X,y,Species::Plant,95,botany::pack(fixture_w,0));
        s.u.life_trial.as_mut().unwrap().attach(owner,i,Species::Plant);
        lifecycle::born(&mut s.u,i);
    }
    s.u.temperatures.fill(18);
    s.u.test_grains.enabled=active;
    s.u.test_grains.compact_terminal=corrected;
    s.u.seed_initial_simulation(53021);
    s.u.restore_simulation_ticks(T-8);
    s
}
fn state(u:&Universe)->serde_json::Value {
    json!({"time":u.simulation_ticks,"cells":u.cells,"heat":u.temperatures,"birth":u.birth,
      "weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),"shared":u.shared_bed_checkpoint(),
      "seed_births":u.grass_seed_birth_observation(),"trial":u.life_trial})
}
fn verify(s:&Scenario,budget:(u64,u64)){
    assert_eq!(stock_plus_small(&s.u),budget);
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
fn check_birth(s:&Scenario,p:usize,stock_seed:bool){
    let t=s.u.life_trial.as_ref().unwrap();
    if stock_seed{
        assert_eq!(s.u.cells[p].species,Species::Seed);
        let id=t.positions[p].unwrap();
        assert_eq!(t.records[id].species,Species::Seed);
        assert_eq!((t.records[id].birth,t.records[id].parent,t.records[id].arrival),(T,Some(0),false));
        return;
    }
    assert_eq!(s.u.cells[p].species,Species::Empty);
    let mut pairs=s.u.test_grains.born.iter().filter(|r|r.1==p);
    let row=pairs.next().unwrap();
    assert!(pairs.next().is_none());
    assert_eq!((row.0,row.2),(T,0));assert!(row.3>=4*GRAIN_E as usize);
    assert_eq!(row.4.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),4);
    for &i in &row.4{
        let d=&t.records[i];
        assert_eq!((d.species,d.birth,d.parent,d.arrival,d.parts),(Species::Seed,T,Some(0),false,[1,0,0]));
        let g:Vec<_>=s.u.test_grains.grains.iter().filter(|(_,g)|g.id==i).collect();
        assert_eq!(g.len(),1);
        assert_eq!((Kernel::grid(&s.u,*g[0].0),g[0].1.w,g[0].1.e),(p,1,GRAIN_E));
    }
}
#[test]
fn r78_real_native_same_pass_compact_head(){
    let mut a=stem(false,false,true);
    let mut b=stem(true,false,true);
    let mut c=stem(true,true,true);
    let mut off=stem(false,true,true);
    assert_eq!(state(&a.u),state(&b.u));assert_eq!(state(&a.u),state(&c.u));assert_eq!(state(&a.u),state(&off.u));
    let mat=stock_plus_small(&a.u);
    let top=a.idx(X,Y);let middle=a.idx(X,Y+1);let basal=a.idx(X,Y+2);
    for s in [&mut a,&mut b,&mut c,&mut off] {
        s.run(8);assert_eq!(s.u.simulation_ticks,T);verify(s,mat);
        assert_eq!(s.u.cells[basal].species,Species::Plant);
        assert_eq!(s.u.life_trial.as_ref().unwrap().positions[basal],Some(0));
        assert!(s.u.life_trial.as_ref().unwrap().records[0].finish.is_none());
    }
    assert_eq!(state(&off.u),state(&a.u));
    check_birth(&a,top,true);check_birth(&b,top,false);check_birth(&b,middle,false);check_birth(&c,top,false);
    assert!(a.u.test_grains.born.is_empty()&&a.u.test_grains.compact_blocks.is_empty());
    assert_eq!(b.u.test_grains.born.len(),2);assert!(b.u.test_grains.compact_blocks.is_empty());
    assert_eq!(c.u.test_grains.born.len(),1);assert_eq!(c.u.test_grains.compact_blocks,vec![(T,top)]);
    assert_eq!(a.u.cells[middle].species,Species::Plant);
    assert_eq!(b.u.cells[middle].species,Species::Empty);
    assert_eq!(c.u.cells[middle].species,Species::Plant);
    assert_eq!(c.u.life_trial.as_ref().unwrap().positions[middle],Some(0));
    let soil=basal+1;
    assert_eq!(c.u.cells[soil].species,Species::Soil);
    assert!(c.u.cells[soil].rb>0&&c.u.temperatures[soil]>0);
    let initial_c=(c.u.test_grains.born[0].1,c.u.test_grains.born[0].2,c.u.test_grains.born[0].3,c.u.test_grains.born[0].4);
    assert_eq!(initial_c,(b.u.test_grains.born[0].1,b.u.test_grains.born[0].2,b.u.test_grains.born[0].3,b.u.test_grains.born[0].4));

    let mut normal=stem(true,false,false);let mut fixed=stem(true,true,false);
    let control_mat=stock_plus_small(&normal.u);
    normal.run(8);fixed.run(8);
    verify(&normal,control_mat);verify(&fixed,control_mat);
    assert_eq!(state(&normal.u),state(&fixed.u));
    assert_eq!(normal.u.test_grains.grains,fixed.u.test_grains.grains);check_birth(&fixed,top,false);
    assert!(fixed.u.test_grains.compact_blocks.is_empty());
    normal.run(8);fixed.run(8);
    verify(&normal,control_mat);verify(&fixed,control_mat);
    assert_eq!(state(&normal.u),state(&fixed.u));
    assert_eq!(normal.u.test_grains.grains,fixed.u.test_grains.grains);
    assert_eq!(normal.u.test_grains.moves,fixed.u.test_grains.moves);
    assert!(!blocks_terminal_from_fresh_compact(&mut fixed.u,top));
    println!("R78_NATIVE {}",json!({"stockSingleSeed":1,"oldRealTinyBirths":8,"fixedRealTinyBirths":4,
        "sameNativePass":T,"actualBlockedLiveLowerHead":1,"rootedLivingOwnerRetained":true,
        "oneHeadControlSame":true,"onePhaseLaterSame":true,"disabledStateEqual":true,"worldMaterialClosed":true}));
}

fn phy_state_except_vigor(u:&Universe,indices:&[usize])->serde_json::Value {
    let mut x=state(u);
    for &i in indices {x["cells"][i]["ra"]=json!(0);}
    x
}
fn assert_native_stock_seedling() {
    let mut s=Scenario::new(9,10);
    s.soil(0,6,9,9,4,4);
    for x in 0..9{s.set(x,9,Species::Wall);}
    s.set_with(4,5,Species::Seed,GRAIN_E,botany::pack(1,0));
    let i=s.idx(4,5);
    s.u.seed_initial_simulation(53021);
    s.u.temperatures.fill(18);
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,i);
    s.u.restore_simulation_ticks(T-8);
    let bud=stock_plus_small(&s.u);
    for _ in 0..64{
        s.run(8);verify(&s,bud);
        if s.u.cells[i].species==Species::Plant{
            let t=s.u.life_trial.as_ref().unwrap();
            let new=t.positions[i].unwrap();
            assert_eq!(t.records[new].parent,Some(0));
            assert!(t.records[0].finish.is_some_and(|(_,z)|z==Outcome::Germinated));
            assert_eq!(s.u.cells[i].ra,botany::GRASS_EMERGENT_VIGOR);
            return;
        }
    }
    panic!("ordinary stock E19 seed never reached true paid emergence");
}
fn actual_rooted_owners(u:&Universe,children:&[usize])->[usize;2] {
    use std::collections::{BTreeSet,VecDeque};
    let h=u.height as usize;
    let t=u.life_trial.as_ref().unwrap();
    let children:BTreeSet<_>=children.iter().copied().collect();
    let adj=|i:usize| {
        [(i%h+1<h).then(||i+1),i.checked_sub(h),
         (i+h<u.cells.len()).then(||i+h),if i%h>0{Some(i-1)}else{None}]
    };
    let mut found=BTreeSet::new();
    let mut grazing=BTreeSet::new();
    let mut seen=vec![false;u.cells.len()];
    let mut queue=VecDeque::new();
    for (i,c) in u.cells.iter().enumerate(){
        let Some(id)=t.positions[i]else{continue;};
        if c.species==Species::Plant&&children.contains(&id)&&adj(i)[..3].iter().flatten()
            .any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)){
            queue.push_back(i);seen[i]=true;
        }
    }
    while let Some(i)=queue.pop_front(){
        let id=t.positions[i].unwrap();
        found.insert(id);
        let q=adj(i);
        if u.cells[i].ra>=46&&q.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Empty|Species::Mite|Species::Fungus)){
            grazing.insert(id);
        }
        for &j in q.iter().flatten(){
            if !seen[j]&&u.cells[j].species==Species::Plant&&t.positions[j]==Some(id) {
                queue.push_back(j);seen[j]=true;
            }
        }
    }
    [found.len(),grazing.len()]
}
#[test]
fn r80_normal_vigor_after_true_small_seed_germination(){
    assert_eq!(botany::GRASS_EMERGENT_VIGOR,55);
    assert_native_stock_seedling();
    let mut rows=Vec::new();
    for seed in [53021u32,44003,77903,157589] {
        let mut a=stem(true,true,false);
        let mut b=stem(true,true,false);
        a.u.seed_initial_simulation(seed);
        b.u.seed_initial_simulation(seed);
        b.u.test_grains.normal_emergent_vigor=true;
        let budget=stock_plus_small(&a.u);verify(&b,budget);
        let mut sites=Vec::new();
        let mut children=Vec::new();
        for _ in 0..64{
            a.run(8);b.run(8);
            verify(&a,budget);verify(&b,budget);
            assert_eq!(a.u.test_grains.born,b.u.test_grains.born);
            assert_eq!(a.u.test_grains.grains,b.u.test_grains.grains);
            assert_eq!(a.u.test_grains.husks,b.u.test_grains.husks);
            assert_eq!(a.u.test_grains.moves,b.u.test_grains.moves);
            assert_eq!(a.u.test_grains.settled,b.u.test_grains.settled);
            if a.u.test_grains.settled.is_empty(){assert_eq!(state(&a.u),state(&b.u));continue;}
            let born=a.u.test_grains.born[0];
            assert_eq!(born.2,0);assert!(born.3>=4*GRAIN_E as usize);
            check_tiny_receipts(&a,&b,&mut sites,&mut children,&born.4);
            break;
        }
        if children.is_empty(){
            rows.push(json!({"seed":seed,"germinations":0,"d1":[[0,0],[0,0]],"d7":[[0,0],[0,0]]}));
            continue;
        }
        let ms=a.u.simulation_ticks;
        let mut counts=Vec::new();
        let day=crate::climate::DAY_TICKS;
        for delta in [day,6*day]{
            a.run(delta);b.run(delta);
            verify(&a,budget);verify(&b,budget);
            counts.push([actual_rooted_owners(&a.u,&children),actual_rooted_owners(&b.u,&children)]);
        }
        assert_eq!(a.u.simulation_ticks,ms+7*day);
        assert_eq!(b.u.simulation_ticks,ms+7*day);
        rows.push(json!({"seed":seed,"germinations":children.len(),"d1":counts[0],"d7":counts[1]}));
    }
    assert!(rows.iter().any(|r|r["germinations"].as_u64().unwrap()>0),"no real physical tiny-seed emergence witness");
    let mut dry=stem(true,true,false);
    let mut dry55=stem(true,true,false);
    for s in [&mut dry,&mut dry55]{
        for c in &mut s.u.cells {if c.species==Species::Soil {c.ra=0;}}
    }
    dry55.u.test_grains.normal_emergent_vigor=true;
    let budget=stock_plus_small(&dry.u);
    for _ in 0..64 {
        dry.run(8);dry55.run(8);
        verify(&dry,budget);verify(&dry55,budget);
        assert_eq!(state(&dry.u),state(&dry55.u));
        assert_eq!(dry.u.test_grains.grains,dry55.u.test_grains.grains);
        assert_eq!(dry.u.test_grains.settled.len(),0);
        assert_eq!(dry55.u.test_grains.settled.len(),0);
    }
    assert!(!dry.u.test_grains.born.is_empty());
    println!("R80_NATIVE {}",json!({"stockSameActualVigor":55,"tinyLegacyVigor":19,"tinyStockVigor":55,
        "unchangedMaterialAndFirstTransition":true,"trueTinyWithoutMineralNoShortCircuit":true,
        "d1AndD7SameOwnerCases":rows}));
}
fn check_tiny_receipts(a:&Scenario,b:&Scenario,sites:&mut Vec<usize>,ids:&mut Vec<usize>,paid:&[usize;4]){
    let time=a.u.simulation_ticks;
    assert_eq!(time,b.u.simulation_ticks);
    let at=a.u.life_trial.as_ref().unwrap();
    let bt=b.u.life_trial.as_ref().unwrap();
    for &(seed,child,t,i,site,n_before,n_after,w_before,w_after) in &a.u.test_grains.settled {
        assert_eq!(t,time);
        assert!(paid.contains(&seed));sites.push(i);ids.push(child);
        assert_eq!((n_before-n_after,w_before-w_after),(1,1));
        assert_eq!((a.u.cells[site].ra,a.u.cells[site].rb),(b.u.cells[site].ra,b.u.cells[site].rb));
        for tr in [at,bt] {
            assert_eq!(tr.positions[i],Some(child));
            assert_eq!(tr.records[child].parent,Some(seed));
            assert_eq!((tr.records[child].species,tr.records[child].arrival,tr.records[child].birth),(Species::Plant,false,t));
            assert_eq!(tr.records[seed].parent,Some(0));
            assert_eq!(tr.records[seed].finish,Some((t,Outcome::Germinated)));
        }
        assert_eq!((a.u.cells[i].species,b.u.cells[i].species),(Species::Plant,Species::Plant));
        assert_eq!((a.u.cells[i].ra,b.u.cells[i].ra),(GRAIN_E,botany::GRASS_EMERGENT_VIGOR));
        assert_eq!((a.u.cells[i].rb,b.u.cells[i].rb),(botany::pack(2,0),botany::pack(2,0)));
    }
    assert_eq!(phy_state_except_vigor(&a.u,&*sites),phy_state_except_vigor(&b.u,&*sites));
    assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
}
