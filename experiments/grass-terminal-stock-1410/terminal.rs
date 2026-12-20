//! Stock mature-head resource and placement receipts. Never emit a second seed.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,lifecycle,Cell,Species,Universe};
use self::Species::{Empty,Fungus,Organic,Plant,Seed,Soil,Wall,Water};
use serde::Serialize;
use std::cell::RefCell;

#[derive(Serialize)]
struct Exit {at:usize,below:usize,dest:String,banked:bool,lower_banked:bool,
    lower:String,lower_temp:i16,lower_water:u8,lower_mineral:u8,escape:bool}
#[derive(Serialize)]
pub(crate) struct Event {
    parent:usize,seed:Option<usize>,at:usize,tick:u32,parent_birth:u32,stamp:u16,
    own_stalk:bool,last_part:bool,pre:[u8;3],post:[u8;3],post_vigor:u8,
    exits:Vec<Exit>,estimated_extras:usize,
}
#[derive(Default)]
struct State {observe:bool,start:u32,records:Vec<Event>}
thread_local! {static DATA:RefCell<State>=RefCell::new(State::default());}
pub(super) fn configure(observe:bool,start:u32){
    DATA.with(|d|*d.borrow_mut()=State{observe,start,records:Vec::new()});
}
#[inline]
pub(crate) fn before(u:&Universe,i:usize,c:Cell,e:u8,w:u8,n:u8)->Option<Event>{
    let (on,origin)=DATA.with(|d|{let d=d.borrow();(d.observe,d.start)});
    if !on{return None;}
    let t=u.life_trial.as_ref()?;
    let parent=t.positions[i]?;
    let p=&t.records[parent];
    if p.species!=Plant || p.arrival || p.parent.is_some() || p.birth!=origin{return None;}
    let (width,h)=(u.width as usize,u.height as usize);let x=i/h;
    assert_eq!(c.species,Plant);assert!(i%h+1<h);
    let exits=[x.checked_sub(1).map(|_|i-h),(x+1<width).then(||i+h)]
        .iter().copied().flatten().map(|j|{
            let k=j+1;let Cell{species:lower,ra,rb,..}=u.cells[k];
            let banked=u.shared_bed.census_slot_at(j);let below_bank=u.shared_bed.census_slot_at(k);
            let heat=u.temperatures[k];
            let (water,mineral)=match lower {
               Soil=>(rb,ra),Organic=>(botany::water(ra),botany::nutrient(ra)),_=>(0,0)
            };
            let escape=u.cells[j].species==Empty&&!banked&&!below_bank &&
                (matches!(lower,Empty|Fungus)||matches!(lower,Soil|Organic)&&heat>0);
            Exit{at:j,below:k,dest:format!("{:?}",u.cells[j].species),
                banked,lower_banked:below_bank,lower:format!("{:?}",lower),lower_temp:heat,
                lower_water:water,lower_mineral:mineral,escape}
        }).collect::<Vec<_>>();
    let capacity=usize::from(e.min(30).saturating_sub(12)/6);
    let ceiling=exits.iter().filter(|x|x.escape).count().min(capacity).min(n as usize).min(2);
    Some(Event{parent,seed:None,at:i,tick:u.simulation_ticks,parent_birth:p.birth,stamp:u.birth[i],
        own_stalk:t.positions[i+1]==Some(parent),last_part:p.parts[0]==1,
        pre:[c.ra,botany::water(c.rb),botany::nutrient(c.rb)],post:[e.min(30),w,n],post_vigor:e,
        exits,estimated_extras:ceiling})
}
#[inline]
pub(crate) fn after(u:&Universe,p:Option<Event>){
    let Some(mut r)=p else{return;};
    let t=u.life_trial.as_ref().unwrap();let seed=t.positions[r.at].expect("real primary missing");
    let s=&t.records[seed];let c=u.cells[r.at];
    assert_eq!((s.species,s.parent,s.birth,c.species),(Seed,Some(r.parent),r.tick,Seed));
    assert_eq!([c.ra,botany::water(c.rb),botany::nutrient(c.rb)],r.post);
    assert_eq!(u.birth[r.at],lifecycle::stamp(r.tick));
    assert_eq!(t.records[r.parent].finish==Some((r.tick,Outcome::SeedSet)),r.last_part);
    r.seed=Some(seed);DATA.with(|d|d.borrow_mut().records.push(r));
}
pub(super) fn report(){
    DATA.with(|d|{
        let data=d.borrow();println!("TERM_COUNT {}",data.records.len());
        for e in &data.records{println!("TERM_HEAD {}",serde_json::to_string(e).unwrap());}
    });
}

// Only the ordinary primary can appear, even when the envelope reports two.
#[test]
fn grass_terminal_stock_1410_micro(){
    for kind in ["rich","dry","little_energy","no_space","no_escape","one_only"] {
        let mut s=Scenario::new(8,8);
        let head=s.idx(3,2);let neck=s.idx(3,3);
        let (e,w,n)=match kind{"dry"=>(80,2,0),"little_energy"=>(18,0,3),_=>(80,2,3)};
        s.set_with(3,2,Plant,e,botany::pack(w,n));
        s.set_with(3,4,Soil,5,4);
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,head);
        super::grow(&mut s.u,head,neck,Plant,false);
        s.set_with(3,3,Plant,55,botany::pack(1,1));s.u.birth[neck]=s.u.birth[head];
        for x in [2,4]{
            if kind=="no_space"||(kind=="one_only"&&x==2){s.set(x,2,Wall);}
            s.set_with(x,3,if kind=="no_escape"{Water}else{Soil},5,4);
        }
        // Existing exact mature condition: day1 x3, ecology phase1305 after
        // the original birth stamp at zero; (1305+3*13)%96 == 0.
        s.u.restore_simulation_ticks(10440);configure(true,0);
        let stats=s.u.ecology_stats();let rng=s.u.simulation_random_state();
        let parent=s.u.life_trial.as_ref().unwrap().positions[head].unwrap();
        botany::step_cell(&mut s.u,3,2,100);
        assert_eq!(s.u.cells[head].species,Seed);assert_eq!(s.u.cells[neck].species,Plant);assert_eq!(s.count(Seed),1);
        assert_eq!(&s.u.ecology_stats()[25..27],&stats[25..27]);
        assert_eq!(s.u.simulation_random_state(),rng);
        DATA.with(|d|{
            let data=d.borrow();assert_eq!(data.records.len(),1);
            let e=&data.records[0];assert_eq!(e.parent,parent);assert!(e.own_stalk&&!e.last_part);
            assert_eq!(e.estimated_extras,match kind{"rich"=>2,"one_only"=>1,_=>0});
        });
    }
}
