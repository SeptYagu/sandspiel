use super::*;
use serde_json::{json,Value};
use std::{cell::RefCell,env,fs};
const SIX:u8=6;
mod field;
pub(crate) fn observed_meal(a:Species,b:Species){field::meal(a,b);}
#[derive(Default)]
struct Trace {on:bool, paid:Vec<Value>}
thread_local!{static DEMO:RefCell<Option<Trace>>=const{RefCell::new(None)};}

pub(crate) fn exchange(u:&mut Universe,f:usize,t:i16,neighbors:&[Option<usize>;4],fw:u8,fnut:&mut u8,fe:&mut u8){
    DEMO.with(|slot|{
        let mut q=slot.borrow_mut();
        let Some(trace)=q.as_mut() else{return;};
        if (!trace.on && !field::active()) || !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&t) || fw<2 ||
            *fnut<2 || !(20..=94).contains(fe){return;}
        let h=u.height as usize;let d=u.cells.len();
        let Some(g)=neighbors.iter().flatten().copied().find(|&i|{
          let c=u.cells[i];
          if c.species!=Plant || c.ra<85 || botany::nutrient(c.rb)!=0 || botany::water(c.rb)<2
             || !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i])
             || !matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature|lifecycle::Stage::Old)
             || i%h+1>=h{return false;}
          let bed=u.cells[i+1];
          if bed.species!=Species::Soil||bed.ra!=0||bed.rb==0||u.temperatures[i+1]<=0{return false;}
          let exits=[if i%h>0{Some(i-1)}else{None},i.checked_sub(h),if i+h<d{Some(i+h)}else{None}];
          exits.iter().flatten().all(|&j|!matches!(u.cells[j].species,Species::Fire|Species::Lava))
             && exits.iter().flatten().any(|&j|u.cells[j].species==Species::Empty)
        }) else {return;};
        field::potential(u,g,f,trace.on);
        if !trace.on{return;}
        let before=u.cells[g];
        let original_fungus=(*fnut,*fe);
        let gp=botany::water(before.rb);
        *fnut-=1;
        *fe+=SIX;
        u.cells[g].ra-=SIX;
        u.cells[g].rb=botany::pack(gp,1);
        let after=u.cells[g];
        assert_eq!((u16::from(original_fungus.1)+u16::from(before.ra),
                    u16::from(original_fungus.0)+u16::from(botany::nutrient(before.rb))),
                   (u16::from(*fe)+u16::from(after.ra),u16::from(*fnut)+u16::from(botany::nutrient(after.rb))));
        assert_eq!(gp,botany::water(after.rb));assert!(fw>=2 && *fnut>=1 && after.ra>=79);
        let tr=u.life_trial.as_ref().expect("isolated actual individual tracker");
        let gf=tr.positions[g].expect("real grass partner");let ff=tr.positions[f].expect("real fungus partner");
        assert_ne!(gf,ff);assert_eq!(tr.records[gf].species,Plant);assert_eq!(tr.records[ff].species,Fungus);
        trace.paid.push(json!({"tick":u.simulation_ticks,"fungus":ff,"grass":gf,"fungusCell":f,"grassCell":g,
            "fW":fw,"gW":gp,"fNBefore":original_fungus.0,"fNAfter":*fnut,"gNAfter":botany::nutrient(after.rb),
            "fEBefore":original_fungus.1,"fEAfter":*fe,"gEBefore":before.ra,"gEAfter":after.ra}));
    });
}
fn state(s:&Scenario)->Value{
    let u=&s.u;
    json!({"cells":u.cells,"heat":u.temperatures,"birth":u.birth,"state":u.life_trial,
       "rng":u.simulation_random_state(),"bed":u.shared_bed_checkpoint(),"weather":u.weather_checkpoint(),
       "flora":u.grass_seed_birth_observation(),"clock":u.simulation_ticks,
       "water":u.ecology_stats()[25],"N":u.ecology_stats()[26]})
}
fn fixture(tag:&str,rng:u32,on:bool,then_grass:bool)->(Value,Vec<Value>,usize,usize){
    let w=6;let h=5;let mut s=Scenario::new(w,h);
    s.u.seed_initial_simulation(rng);
    for x in 0..w{for y in 0..h {s.set(x,y,Species::Wall);}}
    let (x,y)=(3,2);
    let g=s.idx(x,y);let f=s.idx(x-1,y);let slot=s.idx(x,y-1);
    s.set_with(x,y,Plant,if tag=="low-energy"{82}else{94},botany::pack(2,0));
    s.set_with(x,y+1,Species::Soil,if tag=="available-soil"{2}else{0},4);
    s.set(x,y-1,Species::Empty);
    let n=if tag=="fungus-last-mineral"{1}else{3};
    if tag!="separated"{s.set_with(x-1,y,Fungus,75,botany::pack(if tag=="fungus-dry"{0}else{3},n));}
    else{s.set_with(x-2,y,Fungus,75,botany::pack(3,n));}
    s.u.temperatures.fill(23);
    if tag=="fungus-cold"{s.u.temperatures[f]=2;}
    Trial::start(&mut s.u,false);
    lifecycle::born(&mut s.u,g);
    let f=if tag=="separated"{s.idx(x-2,y)}else{f};
    lifecycle::born(&mut s.u,f);
    s.u.restore_simulation_ticks(5376);
    let before=s.u.ecology_stats()[25..=26].to_vec();
    DEMO.with(|q|*q.borrow_mut()=Some(Trace{on,paid:Vec::new()}));
    botany::step_cell(&mut s.u,f/h,f%h,100);
    let raw=DEMO.with(|q|q.borrow_mut().take().unwrap().paid);
    if then_grass{botany::step_cell(&mut s.u,x,y,100);}
    assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
    let tr=s.u.life_trial.as_ref().unwrap();
    let offspring=if s.u.cells[slot].species==Seed {
        let id=tr.positions[slot].expect("real Seed count only after native branch");
        assert_eq!(tr.records[id].parent,tr.positions[g]);
        assert_ne!(tr.records[id].parent,Some(id));
        assert_eq!(tr.records[id].birth,5376);
        assert_eq!(s.u.cells[slot].rb,botany::pack(1,0));
        1
    }else{0};
    (state(&s),raw,offspring,f)
}
#[test]
#[ignore]
fn r154_native_reciprocal_root_food(){
    let (base,none,_,_)=fixture("positive",1,false,false);
    let (new,items,_,f)=fixture("positive",1,true,false);
    assert!(none.is_empty());assert_eq!(items.len(),1);
    assert_ne!(base,new);assert_eq!(items[0]["fungusCell"],f);
    assert_eq!(base["rng"],new["rng"]);
    assert_eq!(base["N"],new["N"]);assert_eq!(base["water"],new["water"]);
    let mut negative=Vec::new();
    for k in ["low-energy","available-soil","fungus-last-mineral","fungus-dry","fungus-cold","separated"]{
        let (a,n,none,_)=fixture(k,7,false,true);
        let (b,m,more,_)=fixture(k,7,true,true);
        assert_eq!(a,b);assert!(n.is_empty()&&m.is_empty());assert_eq!(none,0);assert_eq!(more,0);
        negative.push(k);
    }
    let mut paid=0;let mut actual_children=0;
    for rng in 0..128 {
        let (_,old,children,_)=fixture("positive",rng,false,true);
        let (_,new,real,_)=fixture("positive",rng,true,true);
        assert!(old.is_empty());assert_eq!(children,0);assert_eq!(new.len(),1);
        paid+=new.len();actual_children+=real;
    }
    assert!(actual_children>=4 && actual_children<128);
    let proof=json!({"actualPhysicalExchange":items,"genuineOriginalIndependentSeedsStock":0,
        "genuineNewIndependentSeedsAfterExchange":actual_children,"truePairedReceipts":paid,"negativeExact":negative,
        "notOrdinaryEcosystem":true,"notRelease":true});
    fs::write(env::var("R154_RESULT").unwrap(),serde_json::to_vec(&proof).unwrap()).unwrap();
}
