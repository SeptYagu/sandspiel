//! Private test draft: native material, conditional RNG and true plant identity.
use super::{botany,lifecycle,Scenario,Trial,DAY_TICKS};
use super::super::{climate,shared_bed,Cell,Species,Universe,EMPTY_CELL};
use self::Species::{Empty,Gas,Plant,Seed,Soil,Stone,Wall};
use std::cell::RefCell;
#[derive(Default)]
struct Observed{
    on:bool,watch:bool,attempts:Vec<Attempt>,commits:usize,
    start:Option<u32>,paid:Vec<Paid>,meals:[u64;6],precip:[u64;2],
}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
struct Paid{attempt:Attempt,seed:usize}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
struct Attempt{
    src:usize,dst:usize,donor:usize,tick:u32, vigor:u8,wet:u8,
    mineral:u8,donor_w:u8,owner:usize,win:bool,
}
thread_local!{static O:RefCell<Observed>=RefCell::new(Observed::default());}
fn arm(on:bool,watch:bool){O.with(|c|*c.borrow_mut()=Observed{on,watch,..Observed::default()});}
pub(crate) fn enabled()->bool{O.with(|c|c.borrow().on)}
pub(crate) fn observing()->bool{O.with(|c|c.borrow().watch)}
fn log()->(Vec<Attempt>,usize){O.with(|c|{let o=c.borrow();(o.attempts.clone(),o.commits)})}
pub(super) fn configure(on:bool,start:u32){
    O.with(|q|*q.borrow_mut()=Observed{on,watch:true,start:Some(start),..Observed::default()});
}
pub(super) fn meal_types()->[u64;6]{O.with(|q|q.borrow().meals)}
pub(super) fn climate_bodies()->[u64;2]{O.with(|q|q.borrow().precip)}
pub(crate) fn rain(frozen:bool){O.with(|q|{let mut x=q.borrow_mut();if x.start.is_some(){x.precip[usize::from(frozen)]+=1;}});}
pub(crate) fn bite(s:Species){
    use self::Species::{Fungus,TreeLeaf,TreeSeed};
    let k=match s{Plant=>0,Seed=>1,Fungus=>2,TreeLeaf=>3,TreeSeed=>4,_=>5};
    O.with(|q|{let mut x=q.borrow_mut();if x.start.is_some(){x.meals[k]+=1;}});
}
pub(super) fn print_receipt(u:&Universe){
    use std::collections::BTreeSet;
    O.with(|q|{
        let o=q.borrow();let start=o.start.unwrap();
        let t=u.life_trial.as_ref().unwrap();
        let all=o.attempts.iter().map(|x|x.owner).collect::<BTreeSet<_>>();
        let wins=o.attempts.iter().filter(|x|x.win).collect::<Vec<_>>();
        let paid=o.paid.iter().map(|x|x.seed).collect::<BTreeSet<_>>();
        assert_eq!(paid.len(),o.paid.len());assert_eq!(o.commits,o.paid.len());
        assert_eq!(o.paid.len(),if o.on{wins.len()}else{0});
        for p in &o.paid{
            let child=&t.records[p.seed];let mother=&t.records[p.attempt.owner];
            assert_eq!((child.species,child.parent,child.birth,child.arrival),
               (Seed,Some(p.attempt.owner),p.attempt.tick,false));
            assert!(mother.finish.is_none_or(|k|k.0>=child.birth));
        }
        println!("R61_FIELD_TOTAL {}",serde_json::json!({"on":o.on,"start":start,"end":u.simulation_ticks,
           "attempts":o.attempts.len(),"attempt_owners":all.len(),"wins":wins.len(),"committed":paid.len(),
           "first":o.paid.first().map(|x|x.attempt.tick),"first_winning":wins.first()}));
        for x in &o.paid{println!("R61_FIELD_PAID {}",serde_json::to_string(x).unwrap());}
    });
}

fn root(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().unwrap().positions[i]}
fn ledger(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn image(u:&Universe)->(Vec<Cell>,Vec<i16>,Vec<u16>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Trial){
  (u.cells.clone(),u.temperatures.clone(),u.birth.clone(),u.simulation_random_state(),ledger(u),
   u.grass_seed_birth_observation(),u.shared_bed_checkpoint(),u.life_trial.as_ref().unwrap().clone())
}
pub(crate) fn opportunity(u:&Universe,i:usize,j:usize,d:usize,win:bool,energy:u8,w:u8){
    if !observing(){return;}
    let owner=root(u,i).unwrap();
    let donor=u.cells[d];
    assert_eq!(donor.species,Soil);
    assert!(donor.ra>=2&&donor.rb>0&&energy>=77&&w>=1);
    assert_eq!(u.cells[j].species,Empty);
    assert_eq!(botany::nutrient(u.cells[i].rb),0);
    assert!(matches!(lifecycle::stage_at(u,i),lifecycle::Stage::Mature));
    O.with(|c|{
        let mut a=c.borrow_mut();
        assert!(a.attempts.len()<200000,"excessive observations: fail closed, never truncate");
        a.attempts.push(Attempt{src:i,dst:j,donor:d,tick:u.simulation_ticks,wet:w,vigor:energy,
          mineral:donor.ra,donor_w:donor.rb,owner,win});
    });
}
pub(crate) fn committed(u:&Universe,i:usize,j:usize,d:usize,e:u8,w:u8){
    if !observing(){return;}
    O.with(|c|{
        let mut o=c.borrow_mut();
        assert!(o.on);
        let a=o.attempts.last().unwrap();
        assert_eq!((i,j,d,u.simulation_ticks,true),(a.src,a.dst,a.donor,a.tick,a.win));
        let (t,k)=(u.life_trial.as_ref().unwrap(),root(u,j).unwrap());
        assert_eq!((t.records[k].species,t.records[k].parent,t.records[k].birth,t.records[k].arrival),
                   (Seed,Some(a.owner),a.tick,false));
        assert!(t.records[a.owner].living());
        assert_eq!(u.birth[j],lifecycle::stamp(u.simulation_ticks));
        assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Seed,30,botany::pack(1,0)));
        assert_eq!((u.cells[d].species,u.cells[d].ra,u.cells[d].rb),(Soil,a.mineral-1,a.donor_w));
        assert_eq!((e,w),(a.vigor-30,a.wet-1));
        let paid=Paid{attempt:a.clone(),seed:k};
        o.paid.push(paid);
        o.commits+=1;
    });
}
const X:usize=4;const Y:usize=6;
fn garden(rng:u32,kind:usize)->Scenario{
    let mut s=Scenario::new(10,12);
    s.u.seed_initial_simulation(rng);
    s.u.test_generous_ecology=kind!=6;s.u.test_shared_bed=true;
    s.set_with(X,Y,Plant,if kind==4{72}else{85},botany::pack(if kind==4{1}else{2},if kind==5{1}else{0}));
    if kind!=9{s.set(X,Y-1,Gas);}
    s.set(X-1,Y,Wall);
    if kind==8{s.set(X+1,Y,Wall);}
    s.set_with(X,Y+1,Soil,0,4);
    s.set_with(X,Y+2,Soil,if kind==2{1}else{5},if kind==3{0}else{4});
    s.set(X,Y+3,Wall);
    s.set_with(X+1,Y+1,Soil,6,5);s.set(X+1,Y+2,Wall);
    if kind==1{s.set(X,Y+1,Stone);}
    if kind==11{s.set(X,Y+2,Empty);}
    if kind==12 {
        s.set_with(X+1,Y-1,Seed,30,botany::pack(1,0));
        s.set_with(X+1,Y,Plant,55,botany::pack(1,0));
    }
    s.u.temperatures.fill(20);
    if kind==10{let d=s.idx(X,Y+2);s.u.temperatures[d]=0;}
    let i=s.idx(X,Y);
    let at=(DAY_TICKS..2*DAY_TICKS).step_by(8).find(|&t|climate::daylight(t)>=95&&
        !botany::transpiration_window(i,(t/8) as usize)).unwrap();
    if kind==7{s.u.restore_simulation_ticks(at);}
    Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
    if kind!=7{s.u.restore_simulation_ticks(if kind==13{at+28*DAY_TICKS}else{at});}
    if kind==12 {
        let seed=s.idx(X+1,Y-1);let host=s.idx(X+1,Y);
        lifecycle::born(&mut s.u,seed);lifecycle::born(&mut s.u,host);
        assert!(shared_bed::try_park(&mut s.u,seed));
        super::lost(&mut s.u,host,lifecycle::Outcome::Detached);
        lifecycle::clear(&mut s.u,host);
        s.u.cells[host]=EMPTY_CELL;
        assert!(shared_bed::is_claimed(&s.u,host));
        s.u.life_trial.as_ref().unwrap().audit(&s.u);
    }
    s
}
fn step(s:&mut Scenario,on:bool){
    arm(on,true);
    let light=climate::light_at(&s.u,X,Y);
    assert!(light>=botany::LIGHT_MIN);
    botany::step_cell(&mut s.u,X,Y,light);
}
#[derive(Debug,serde::Serialize)]
struct Follow{
    germinated:bool,shoot_id:Option<usize>,first_visible:Option<usize>,
    first_rooted:Option<u32>,end_reason:Option<(u32,lifecycle::Outcome)>,
    rooted_end:bool,alive_end:bool,parent_foot_initial:Species,
    seed_foot_initial:Species,parent_foot_lost:Option<u32>,seed_foot_lost:Option<u32>,
}
fn follow(s:&mut Scenario,child:usize,dest:usize,mother:usize,mom_pos:usize)->Follow {
    arm(false,false);
    let t0=s.u.simulation_ticks;
    let initial=ledger(&s.u);
    let w=s.w;let h=s.h;
    let mut trace=Follow{germinated:false,shoot_id:None,first_visible:None,
        first_rooted:None,end_reason:None,rooted_end:false,alive_end:false,
        parent_foot_initial:s.u.cells[mom_pos+1].species,
        seed_foot_initial:s.u.cells[dest+1].species,
        parent_foot_lost:None,seed_foot_lost:None};
    assert_eq!(trace.parent_foot_initial,Soil);
    assert_eq!(trace.seed_foot_initial,Soil);
    let plane=|p:usize|[if p%h+1<h{Some(p+1)}else{None},
        p.checked_sub(h),(p+h<w*h).then(||p+h)];
    for _ in 0..320 {
        s.run(1);
        let u=&s.u;let age=u.simulation_ticks-t0;
        if u.cells[mom_pos+1].species!=Soil {trace.parent_foot_lost.get_or_insert(age);}
        if u.cells[dest+1].species!=Soil {trace.seed_foot_lost.get_or_insert(age);}
        let tr=u.life_trial.as_ref().unwrap();
        assert_eq!(tr.records[child].parent,Some(mother));
        if trace.shoot_id.is_none(){
            trace.shoot_id=tr.records.iter().position(|x|x.parent==Some(child)&&x.species==Plant);
        }
        if let Some(id)=trace.shoot_id {
            let mut positions=tr.positions.iter().enumerate().filter(|&(_,&x)|x==Some(id));
            if let Some((i,_))=positions.next(){trace.first_visible.get_or_insert(i);}
            trace.rooted_end=tr.positions.iter().enumerate().any(|(k,&x)|x==Some(id)&&
                plane(k).iter().flatten().any(|&j|matches!(u.cells[j].species,Soil|Species::Organic)));
            if trace.rooted_end {trace.first_rooted.get_or_insert(age);}
            trace.alive_end=tr.records[id].living();
            trace.end_reason=tr.records[id].finish;
        }
    }
    let tr=s.u.life_trial.as_ref().unwrap();
    trace.germinated=tr.records[child].finish.map(|f|f.1)==Some(lifecycle::Outcome::Germinated);
    assert_eq!(ledger(&s.u),initial);tr.audit(&s.u);
    trace
}

#[test]
fn grass_commit_paid_root_r61_guard(){
    let mut winners=Vec::new();let mut decline=None;
    for rng in 1..=256{
        let mut a=garden(rng,0);
        step(&mut a,true);
        let (tr,c)=log();assert_eq!(tr.len(),1);
        if c==1 && winners.len()<2{winners.push(rng);}
        if c==0{decline=Some(rng);}
        if winners.len()==2&&decline.is_some(){break;}
    }
    assert_eq!(winners.len(),2);
    let mut reproduced_detachment=0;
    for rng in winners{
        let mut a=garden(rng,0);let mut b=garden(rng,0);
        assert_eq!(image(&a.u),image(&b.u));
        let i=a.idx(X,Y);let j=a.idx(X+1,Y);let donor=a.idx(X,Y+2);
        let original=ledger(&a.u);let actual_stock_rng=a.u.simulation_random_state();let mother=root(&a.u,i).unwrap();
        let a_start=a.u.cells[donor];
        step(&mut a,false);
        let (shadow,zero)=log();assert_eq!((shadow.len(),zero),(1,0));
        assert!(shadow[0].win);
        assert_eq!(a.u.simulation_random_state(),actual_stock_rng);
        assert_eq!(a.u.cells[j].species,Empty);
        assert_eq!(a.u.cells[donor],a_start);
        step(&mut b,true);
        let (real,one)=log();assert_eq!(shadow,real);assert_eq!(one,1);
        let child=root(&b.u,j).unwrap();
        assert_eq!(a.u.cells[i].ra-b.u.cells[i].ra,30);
        assert_eq!(botany::water(a.u.cells[i].rb)-botany::water(b.u.cells[i].rb),1);
        assert_eq!((b.u.cells[i].species,root(&b.u,i),b.u.birth[i]),(Plant,Some(mother),a.u.birth[i]));
        assert_eq!((b.u.cells[donor].ra,b.u.cells[donor].rb),(a_start.ra-1,a_start.rb));
        assert_eq!((b.u.cells[j].ra,b.u.cells[j].rb),(30,botany::pack(1,0)));
        assert_eq!(ledger(&a.u),original);assert_eq!(ledger(&b.u),original);
        assert_eq!(b.u.grass_seed_birth_observation()[3],1);
        // All bytes outside the only donor, mother and emitted tile,
        // plus their legitimate mark bookkeeping, are still ordinary.
        for pos in 0..a.u.cells.len(){
            if pos!=i&&pos!=j&&pos!=donor{
                assert_eq!((a.u.cells[pos],a.u.temperatures[pos],a.u.birth[pos]),
                           (b.u.cells[pos],b.u.temperatures[pos],b.u.birth[pos]));
            }
        }
        assert_ne!(b.u.simulation_random_state(),actual_stock_rng);
        for k in 1..=13{
            let mut x=garden(rng,k);let mut y=garden(rng,k);
            step(&mut x,false);step(&mut y,true);
            assert_eq!(image(&x.u),image(&y.u),"unexpected native change on negative {}",k);
        }
        // Replicate the identical actual seed purchase, then close only the
        // lower-right empty diagonal through which drier Soil can slip.
        // The original unconfined fixture is preserved and still measured.
        let mut c=garden(rng,0);
        step(&mut c,true);
        assert_eq!(image(&b.u),image(&c.u));
        let one_wall=c.idx(X+2,Y+2);
        assert_eq!(c.u.cells[one_wall].species,Empty);
        let temperature=c.u.temperatures[one_wall];
        c.set(X+2,Y+2,Wall);
        c.u.temperatures[one_wall]=temperature;
        assert_eq!(ledger(&c.u),original);
        let open=follow(&mut b,child,j,mother,i);
        let supported=follow(&mut c,child,j,mother,i);
        println!("R61_DAUGHTER_FOLLOW {}",serde_json::json!({"rng":rng,"unconfined":&open,"closed_right_foot":&supported}));
        assert!(open.germinated && supported.germinated,"both independent seeds genuinely germinate");
        assert!(supported.alive_end&&supported.rooted_end&&supported.first_visible==Some(j)&&
          supported.seed_foot_lost.is_none(),"physically protected bed must retain a live actual rooted daughter at +320");
        if !open.alive_end {
            let (at,why)=open.end_reason.expect("missing exact fate for old unconfined daughter");
            assert_eq!(why,lifecycle::Outcome::Detached,"unconfined former failure has a different cause");
            assert!(open.first_visible==Some(j));
            assert!(open.seed_foot_lost.into_iter().chain(open.parent_foot_lost).any(|t|t<=at-real[0].tick),
                "actual loss of observed soil must precede true detachment");
            reproduced_detachment+=1;
        }
    }
    assert!(reproduced_detachment>=1,"must retain and diagnose the actual original negative");
    let mut x=garden(decline.unwrap(),0);let mut y=garden(decline.unwrap(),0);
    step(&mut x,false);let ref_log=log();
    step(&mut y,true);assert_eq!(ref_log,log());
    assert_eq!(image(&x.u),image(&y.u),"declined branch must be wholly state/RNG neutral");
    println!("R61_MICRO exact_same_shadow_rng_whole_debit_two_real_living_roots thirteen_precluded_modes anchored_confirmation_keeps_original_negative");
}
