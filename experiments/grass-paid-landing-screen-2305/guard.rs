//! An atomic ordinary-seed release into an actual paid, reachable surface.
use super::{Outcome,Scenario,Trial};
use super::super::{botany,climate,lifecycle,shared_bed,Cell,Species,Universe,EMPTY_CELL};
use self::Species::{Empty,Plant,Seed,Soil,Wall,Water};
use std::cell::RefCell;

const ENERGY:u8=6;
const FALL:usize=8;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Site{side:usize,at:usize,donor:usize}
pub(crate) struct Ticket{
    origin:usize,stem:usize,stem_stamp:u16,time:u32,source_heat:i16,parent:usize,
    primary:Cell,site:Site,excess:u8,
}
#[derive(serde::Serialize)]
struct Paid {id:usize,parent:usize,primary:usize,tick:u32,origin:usize,side:usize,at:usize,
    donor:usize,w_before:u8,w_after:u8,n_before:u8,n_after:u8,
    excess:u8,heat:i16,stamp:u16,lower_own:bool,mother_alive:bool}
#[derive(Default)]
struct Queue{active:bool,pending:Vec<(Ticket,usize)>,actual:Vec<(usize,Site)>,
    trace:Vec<Paid>,heads:usize,can_energize:usize,reachable:usize,offers:usize,meals:[u64;6]}
pub(super) fn released()->usize {Q.with(|q|q.borrow().actual.len())}
pub(super) fn meal_types()->[u64;6]{Q.with(|q|q.borrow().meals)}
pub(crate) fn bite(species:Species){
    let i=match species {Plant=>0,Seed=>1,Species::Fungus=>2,Species::TreeLeaf=>3,Species::TreeSeed=>4,_=>5};
    Q.with(|q|q.borrow_mut().meals[i]+=1);
}
pub(super) fn print_receipt(u:&Universe){
    let t=u.life_trial.as_ref().unwrap();
    Q.with(|q|{
        let q=q.borrow();
        assert!(q.pending.is_empty());
        assert_eq!(q.trace.len(),q.actual.len());
        assert!(q.heads>=q.can_energize && q.can_energize>=q.reachable && q.reachable>=q.offers && q.offers>=q.actual.len());
        for p in &q.trace {
            let r=&t.records[p.id];let original=&t.records[p.primary];
            assert_eq!((r.species,r.birth,r.parent),(Seed,p.tick,Some(p.parent)));
            assert_eq!((original.species,original.birth,original.parent),(Seed,p.tick,Some(p.parent)));
            println!("LANDING_SCREEN_ROW {}",serde_json::json!({"pay":p,"seed_end":r.finish,"mother_end":t.records[p.parent].finish}));
        }
        println!("LANDING_SCREEN_COUNTS {}",serde_json::json!({
             "on":q.active,"heads":q.heads,"energy_eligible":q.can_energize,"reachable_precommit":q.reachable,
             "offered":q.offers,"paid":q.actual.len(),"aborted":q.offers-q.actual.len()}));
    });
}
thread_local!{static Q:RefCell<Queue>=RefCell::new(Queue::default());}
pub(super) fn configure(active:bool){Q.with(|q|*q.borrow_mut()=Queue{active,..Queue::default()});}
fn owner(u:&Universe,i:usize)->Option<usize>{u.life_trial.as_ref().and_then(|t|t.positions[i])}
fn side(u:&Universe,i:usize,right:bool)->Option<usize>{
    let h=u.height as usize;let x=i/h;
    if right{(x+1<u.width as usize).then(||i+h)}else{x.checked_sub(1).map(|_|i-h)}
}
fn route(u:&Universe,start:usize)->Option<Site>{
    let h=u.height as usize;
    for dy in 0..=FALL{
        let j=start+dy;
        if start%h+dy+1>=h || u.cells[j].species!=Empty || u.shared_bed.paid_landing_claim(j){return None;}
        let floor=j+1;let underneath=u.cells[floor];
        if underneath.species==Soil{
            if u.shared_bed.paid_landing_claim(floor)||u.temperatures[floor]<=0||underneath.ra<2||underneath.rb==0||
                !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[j]) {return None;}
            return Some(Site{side:start,at:j,donor:floor});
        }
        if underneath.species!=Empty{return None;}
    }
    None
}
pub(crate) fn offer(u:&Universe,i:usize,e:u8,w:u8,n:u8)->Option<Ticket>{
    Q.with(|q|q.borrow_mut().heads+=1);
    if e.saturating_sub(30)<ENERGY{return None;}
    Q.with(|q|q.borrow_mut().can_energize+=1);
    let h=u.height as usize;
    if i%h+1>=h || u.cells[i+1].species!=Plant || u.birth[i]!=u.birth[i+1] ||
        u.shared_bed.paid_landing_claim(i) {return None;}
    let reverse=((i/h)+(u.simulation_ticks/8) as usize)&1!=0;
    let site=[reverse,!reverse].iter()
        .copied().filter_map(|right|side(u,i,right)).find_map(|start|route(u,start))?;
    let on=Q.with(|q|{let mut q=q.borrow_mut();q.reachable+=1;q.active});
    if !on{return None;}
    Some(Ticket{origin:i,stem:i+1,stem_stamp:u.birth[i+1],time:u.simulation_ticks,source_heat:u.temperatures[i],parent:owner(u,i)?,
        primary:Cell{species:Seed,ra:e.min(30),rb:botany::pack(w,n),clock:u.generation.wrapping_add(1)},
        site,excess:e-e.min(30)})
}
pub(crate) fn acknowledge(u:&Universe,p:Option<Ticket>){
    let Some(p)=p else{return;};
    let primary=owner(u,p.origin).unwrap();
    let t=u.life_trial.as_ref().unwrap();
    assert_eq!((u.cells[p.origin],t.records[primary].parent),(p.primary,Some(p.parent)));
    Q.with(|q|{let mut q=q.borrow_mut();q.offers+=1;q.pending.push((p,primary));});
}
pub(crate) fn finish_scan(u:&mut Universe){
    let queued=Q.with(|q|std::mem::take(&mut q.borrow_mut().pending));
    for (p,primary) in queued {
        assert_eq!(p.time,u.simulation_ticks);
        if u.cells[p.origin]!=p.primary || u.temperatures[p.origin]!=p.source_heat
            || owner(u,p.origin)!=Some(primary) || u.birth[p.origin]!=lifecycle::stamp(p.time)
            || u.cells[p.stem].species!=Plant || u.birth[p.stem]!=p.stem_stamp
            || u.shared_bed.paid_landing_claim(p.origin) {continue;}
        if route(u,p.site.side)!=Some(p.site){continue;}
        let Site{at,donor,..}=p.site;
        assert!(owner(u,at).is_none());
        assert!(p.excess>=ENERGY);
        let before=u.cells[donor];
        let t=u.life_trial.as_mut().unwrap();
        let lower_own=t.positions[p.stem]==Some(p.parent);
        let mother_alive=t.records[p.parent].living();
        assert!(mother_alive,"actual mother must still be alive when the extra seed is paid");
        t.register(at,Seed,p.time,Some(p.parent));
        let id=t.positions[at].unwrap();assert_ne!(id,primary);
        u.cells[donor].ra-=1;
        u.cells[at]=Cell{species:Seed,ra:ENERGY,rb:0,clock:u.generation.wrapping_add(1)};
        // No transfer of heat; retain local air temperature at the landing.
        lifecycle::born(u,at);u.marks.write(at);
        Q.with(|q|{
            let mut q=q.borrow_mut();
            q.actual.push((id,p.site));
            q.trace.push(Paid{id,parent:p.parent,primary,tick:p.time,origin:p.origin,side:p.site.side,at,donor,
                w_before:before.rb,w_after:u.cells[donor].rb,n_before:before.ra,n_after:u.cells[donor].ra,
                excess:p.excess,heat:u.temperatures[at],stamp:u.birth[at],lower_own,mother_alive});
        });
    }
}

fn pair(dir:i32,kind:&str)->Scenario{
    let mut s=Scenario::new(11,14);let x=(4+dir) as usize;
    s.u.seed_initial_simulation(1913);
    s.set_with(4,2,Plant,if kind=="weak"{17}else{90},botany::pack(if kind=="weak"{0}else{2},0));
    s.set_with(4,4,Soil,4,3);s.set((4-dir) as usize,2,Wall);
    for y in 2..=12{let j=s.idx(x,y);s.u.temperatures[j]=18;}
    for y in [2,3,4]{let j=s.idx(4,y);s.u.temperatures[j]=if y==4{12}else{20};}
    let ground=if kind=="at_limit"{11}else if kind=="over_limit"{12}else{8};
    s.set_with(x,ground,Soil,if kind=="low_mineral"{1}else{5},if kind=="dry"{0}else{3});
    let soil=s.idx(x,ground);s.u.temperatures[soil]=if kind=="frozen"{-5}else{12};
    if kind=="cold_air"{s.u.temperatures[soil-1]=2;}
    if kind=="hard"{s.set(x,4,Wall);}
    if kind=="water"{s.set(x,4,Water);}
    Trial::start(&mut s.u,false);
    let i=s.idx(4,2);let stem=s.idx(4,3);
    lifecycle::born(&mut s.u,i);super::grow(&mut s.u,i,stem,Plant,false);
    s.set_with(4,3,Plant,48,0);
    s.u.birth[stem]=s.u.birth[i];s.u.temperatures[stem]=20;
    let start=4*super::DAY_TICKS;
    let tick=(start..start+super::DAY_TICKS).step_by(8)
      .find(|q|(q/8+52)%192==0 && climate::daylight(*q)>=75).unwrap();
    s.u.restore_simulation_ticks(tick);
    s
}

fn clear_pass(u:&mut Universe){u.marks.clear();u.generation=u.generation.wrapping_add(2);}
fn budget(u:&Universe)->Vec<u32>{u.ecology_stats()[25..=26].to_vec()}
fn count()->usize{Q.with(|q|q.borrow().actual.len())}

#[test]
fn grass_paid_landing_2253_guard(){
    let mut true_germ=0;
    for dir in [-1,1] {
        for kind in ["open","at_limit","over_limit","hard","water","frozen","dry","low_mineral","cold_air","weak"]{
            let x=(4+dir) as usize;let mut a=pair(dir,kind);let mut b=pair(dir,kind);
            let source=b.idx(4,2);let stem=source+1;let known=budget(&b.u);
            let parent=owner(&b.u,source).unwrap();
            configure(false);climate::step(&mut a.u);
            configure(true);climate::step(&mut b.u);
            assert_eq!(a.u.cells[source].species,Seed,"original terminal event missing");
            assert_eq!((a.u.cells[source],a.u.birth[source],a.u.temperatures[source]),
                       (b.u.cells[source],b.u.birth[source],b.u.temperatures[source]));
            assert_eq!((a.u.cells[stem],a.u.birth[stem],owner(&a.u,stem)),
                       (b.u.cells[stem],b.u.birth[stem],owner(&b.u,stem)));
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            assert_eq!(budget(&a.u),known);assert_eq!(budget(&b.u),known);
            a.u.life_trial.as_ref().unwrap().audit(&a.u);b.u.life_trial.as_ref().unwrap().audit(&b.u);
            if !matches!(kind,"open"|"at_limit"){
                assert_eq!(count(),0,"invalid landing {}",kind);
                assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.temperatures,b.u.temperatures);
                assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.life_trial,b.u.life_trial);
                continue;
            }
            assert_eq!(count(),1);
            let (new,site)=Q.with(|q|q.borrow().actual[0]);
            let target=b.idx(x,if kind=="at_limit"{10}else{7});
            assert_eq!(site,Site{side:b.idx(x,2),at:target,donor:target+1});
            assert_eq!(b.u.birth[target],b.u.birth[source]);
            assert_eq!(a.u.temperatures[target],b.u.temperatures[target]);
            assert_eq!(b.u.cells[target+1].ra+1,a.u.cells[target+1].ra);
            assert_eq!(b.u.cells[target+1].rb,a.u.cells[target+1].rb);
            assert_eq!((b.u.cells[target].species,b.u.cells[target].ra,b.u.cells[target].rb),(Seed,ENERGY,0));
            assert_eq!(owner(&b.u,target),Some(new));
            assert_eq!(b.u.life_trial.as_ref().unwrap().records[new].parent,Some(parent));
            assert_ne!(owner(&b.u,source),Some(new));
            for i in 0..a.u.cells.len(){
                if i!=target && i!=target+1 {assert_eq!(a.u.cells[i],b.u.cells[i]);}
            }
            for _ in 0..64{
                clear_pass(&mut b.u);b.u.simulation_ticks+=8;
                botany::step_cell(&mut b.u,x,target%b.h,100);
                if b.u.cells[target].species==Plant{break;}
            }
            assert_eq!(b.u.cells[target].species,Plant);
            let tr=b.u.life_trial.as_ref().unwrap();
            let c=owner(&b.u,target).unwrap();
            assert_ne!(c,new);assert_eq!(tr.records[c].parent,Some(new));
            assert_eq!(tr.records[new].finish.map(|z|z.1),Some(Outcome::Germinated));
            assert_eq!(budget(&b.u),known);tr.audit(&b.u);
            true_germ+=1;
        }
    }
    // Reservation itself creates nothing. If any segment closes, there is no debit.
    for dest in [4,7]{
        let mut p=pair(1,"open");configure(true);botany::step_cell(&mut p.u,4,2,100);
        let from=p.idx(4,2);let to=p.idx(5,7);let soil=p.idx(5,8);
        assert_eq!(p.u.cells[from].species,Seed);assert_eq!(p.u.cells[to].species,Empty);
        assert_eq!(Q.with(|q|q.borrow().pending.len()),1);
        let old=budget(&p.u);let n=p.u.cells[soil].ra;
        p.set(5,dest,Wall);finish_scan(&mut p.u);
        assert_eq!(count(),0);assert_eq!(budget(&p.u),old);assert_eq!(p.u.cells[soil].ra,n);
        assert_eq!(p.u.cells[to].species,if dest==7{Wall}else{Empty});
        p.u.life_trial.as_ref().unwrap().audit(&p.u);
    }
    // Real existing escrow, then a transiently emptied host pixel.
    let mut q=Scenario::new(11,14);
    q.set(5,1,Seed);q.set(5,2,Plant);q.set_with(5,3,Soil,5,3);
    Trial::start(&mut q.u,false);
    let source=q.idx(5,1);let host=q.idx(5,2);
    assert!(shared_bed::try_park(&mut q.u,source));
    let bank=q.u.shared_bed_checkpoint();assert!(!bank.is_empty());
    super::lost(&mut q.u,host,Outcome::Overwritten);
    q.u.cells[host]=EMPTY_CELL;lifecycle::clear(&mut q.u,host);
    q.u.temperatures[host]=18;q.u.temperatures[host+1]=12;
    assert!(route(&q.u,host).is_none());
    assert_eq!(bank,q.u.shared_bed_checkpoint());
    q.u.life_trial.as_ref().unwrap().audit(&q.u);
    println!("PAID_LANDING_MICRO {}",serde_json::json!({
        "real_paid_and_stock_germinated":true_germ,"max_air_fall":FALL,"false_geometry_or_budget_fixture_count":16,
        "stale_placement_preserved_budget":2,"held_seed_bank_untouched":true,
        "primary_stem_heat_original_birth_and_rng_match":true,"actual_mother_alive_at_payment":true,
        "no_new_particle_type_or_production_world":true
    }));
}
