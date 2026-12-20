//! Test-only stock Water -> Soil commit evidence. Not a whole-world tracer.
use super::{Cell, SandApi, Species, Universe};
use super::scenarios::Scenario;
use self::Species::{Empty, Organic, Plant, Soil, Stone, Wall, Water};
use serde_json::json;
use std::cell::RefCell;

type Receipt = [u32;10];
thread_local! {
    static EVENTS: RefCell<Option<Vec<Receipt>>> = RefCell::new(None);
}
fn capture(on:bool){EVENTS.with(|x|*x.borrow_mut()=if on{Some(Vec::new())}else{None});}
fn finish()->Vec<Receipt>{EVENTS.with(|x|x.borrow_mut().take().unwrap_or_default())}
pub(crate) fn observe(u:&Universe, dst:usize, src:usize, pre:(Cell,Cell)){
    EVENTS.with(|s|{
        let mut s=s.borrow_mut();let Some(out)=s.as_mut() else{return;};
        let (donor,soil)=pre;let (new_donor,new_soil)=(u.cells[src],u.cells[dst]);
        assert_eq!((donor.species,soil.species,new_donor.species,new_soil.species),(Water,Soil,Empty,Soil));
        assert_eq!((new_soil.ra, new_soil.rb),(soil.ra,soil.rb+1));
        let h=u.height as usize;
        let (sx,sy,dx,dy)=(src/h,src%h,dst/h,dst%h);
        let kind=if sx==dx&&sy+1==dy {0} else if sx.abs_diff(dx)==1&&sy==dy {1}
                 else {assert_eq!(sx,dx);assert!(sy+1<dy);2};
        out.push([u.simulation_ticks,kind,src as u32,dst as u32,soil.rb as u32,
            new_soil.rb as u32,soil.ra as u32,new_soil.ra as u32,donor.species as u32,new_donor.species as u32]);
    });
}
fn world(case:&str)->(Scenario,usize,usize){
    let mut s=Scenario::new(7,8);
    s.u.seed_initial_simulation(72049);
    let dst=s.idx(3,4);
    let (x,y)=match case{"side_left"=>(2,4),"side_right"=>(4,4),"pore"|"sealed_pore"=>(3,1),_=>(3,3)};
    let src=s.idx(x,y);
    s.set(x,y,Water);s.set_with(3,4,Soil,4,if case=="saturated"{6}else{2});
    s.set(3,5,Stone);
    if case=="saturated" {s.set(2,4,Wall);s.set(4,4,Wall);}
    if case=="frozen" {s.u.temperatures[dst]=0;}
    if case=="stone" {s.set(3,4,Stone);}
    if matches!(case,"pore"|"sealed_pore"){
        if case=="pore" {s.set_with(3,2,Organic,super::botany::pack(1,1),0);}else{s.set(3,2,Wall);}
        s.set_with(3,3,Plant,55,0);
    }
    (s,dst,src)
}
fn run(case:&str,s:&mut Scenario){
    if matches!(case,"pore"|"sealed_pore"){
        let i=s.idx(3,1);
        for attempt in 0..2{
            let drop=s.u.cells[i];
            assert_eq!(drop.species,Water);
            assert_eq!(super::porosity::flow(&mut SandApi{universe:&mut s.u,x:3,y:1},drop,0,1,false),case=="pore");
            if attempt==0 {assert_eq!(s.u.cells[i].species,Water);}
        }
    }else{
        super::soil::step_rows(&mut s.u,4..5);
    }
}
#[test]
fn map02_pond_soil_guard_1834_native(){
    for case in ["above","side_left","side_right","pore","frozen","saturated","stone","sealed_pore"]{
        let (mut a,dst,src)=world(case);let (mut b,d0,s0)=world(case);
        assert_eq!((dst,src),(d0,s0));assert_eq!(a.u.cells,b.u.cells);
        let st=a.u.ecology_stats();let rng=a.u.simulation_random_state();
        let w=a.u.cells[dst].rb;
        capture(false);run(case,&mut a);assert!(finish().is_empty());
        capture(true);run(case,&mut b);let rows=finish();
        assert!(a.u.cells==b.u.cells&&a.u.temperatures==b.u.temperatures&&a.u.birth==b.u.birth);
        assert!(a.u.simulation_random_state()==rng&&b.u.simulation_random_state()==rng);
        assert_eq!(a.u.weather_checkpoint(),b.u.weather_checkpoint());
        assert_eq!(a.u.simulation_ticks,b.u.simulation_ticks);
        assert_eq!(&a.u.ecology_stats()[25..27],&st[25..27]);
        assert_eq!(&b.u.ecology_stats()[25..27],&st[25..27]);
        assert_eq!(b.u.ecology_water_ledger().iter().sum::<u32>(),st[25]);
        let k=match case{"above"=>Some(0),"side_left"|"side_right"=>Some(1),"pore"=>Some(2),_=>None};
        if let Some(k)=k{
            assert_eq!(rows,vec![[b.u.simulation_ticks,k,src as u32,dst as u32,w as u32,w as u32+1,4,4,3,0]]);
            assert_eq!(b.u.cells[src].species,Empty);
            assert_eq!((b.u.cells[dst].species,b.u.cells[dst].rb),(Soil,w+1));
        }else{
            assert!(rows.is_empty());assert_eq!(b.u.cells[src].species,Water);
        }
        println!("POND_SOIL_GUARD {}",json!({"case":case,"receipts":rows,"actual_W":st[25],"actual_N":st[26],
            "same_stock_state_and_rng":true,"outside_fixture_attribution":false}));
    }
}

