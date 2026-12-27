// Test-only passive gate census for the exact stock v330 field. No &mut
// Universe, no RNG call, no extra plant step, no production state.
use super::*;
use std::cell::{Cell as Flag,RefCell};
use std::collections::BTreeSet;
use serde::{Serialize};
use serde_json::{json,Value};
const MOTHERS:usize=100;
const TERM_BITS:[&str;10]=["temperature_not_suitable","light_below_minimum","not_mature","energy_below_12","vertical_boundary","below_not_plant","quarter_claim","overhead_not_open","column_day_schedule","phase_schedule"];
const SIDE_BITS:[&str;7]=["temperature_not_suitable","light_below_minimum","energy_below_65","no_spare_mineral","no_current_legal_target","not_mature_or_old","energy_below_seed_threshold"];
const SIDE_PREFIX:usize=0b1111; // actual deterministic prefix before original growth draw
const DAY:u32=9600;
thread_local!{
    static ENABLED:Flag<bool>=Flag::new(false);
    static DATA:RefCell<Option<Probe>>=RefCell::new(None);
}
#[derive(Clone,Copy)]
pub(crate) enum Event{TerminalEnter,YoungExtended,SideDrawPass,SideTargetSome,SideSeedEligible,SideSelectedSeed,SideSelectedPlant}
#[derive(Serialize,Clone)]
struct SeedReceipt{seed_id:usize,parent:usize,tick:u32,site:usize,terminal:bool,energy:u8,water:u8,mineral:u8}
struct Owner {
    terminal:Vec<u32>,side:Vec<u32>,term_e:u64,term_w:u64,term_n:u64,term_light:u64,
    term_w0:u32,term_n0:u32,term_root_contact:u32,term_temp_sum:i64,
    term_enter:u32,young_extended:u32,side_draw_pass:u32,side_target_some:u32,
    side_seed_eligible:u32,side_selected_seed:u32,side_selected_plant:u32,
    terminal_paid:u32,side_paid:u32,
    terminal_context:Option<(u32,usize,usize)>,side_context:Option<(u32,usize,usize)>,
    side_draw_seen:bool,side_target_seen:bool,side_seed_eligible_seen:bool,side_selected:Option<bool>,
}
impl Owner {
    fn new()->Self{Self{terminal:vec![0;1<<TERM_BITS.len()],side:vec![0;1<<SIDE_BITS.len()],
      term_e:0,term_w:0,term_n:0,term_light:0,term_w0:0,term_n0:0,term_root_contact:0,term_temp_sum:0,
      term_enter:0,young_extended:0,side_draw_pass:0,side_target_some:0,side_seed_eligible:0,side_selected_seed:0,side_selected_plant:0,terminal_paid:0,side_paid:0,
      terminal_context:None,side_context:None,side_draw_seen:false,side_target_seen:false,side_seed_eligible_seen:false,side_selected:None}}
}
struct Probe {start:u32,day:u32,last:u32,owners:Vec<Owner>,seed_receipts:Vec<SeedReceipt>,seen_seed_ids:BTreeSet<usize>}
fn owners()->Vec<Owner>{(0..MOTHERS).map(|_|Owner::new()).collect()}
pub(super) fn begin(start:u32,last:u32){assert!(last>0);DATA.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Probe{start,day:1,last,owners:owners(),seed_receipts:Vec::new(),seen_seed_ids:BTreeSet::new()});});enabled(true);}
pub(super) fn enabled(v:bool){ENABLED.with(|f|f.set(v));}
fn active()->bool{ENABLED.with(|f|f.get())}
fn day(p:&Probe,t:u32)->u32{assert!(t>p.start);(t-p.start-1)/DAY+1}
fn owner(u:&Universe,i:usize)->Option<usize>{
    assert_eq!(u.cells[i].species,Plant);
    let t=u.life_trial.as_ref().expect("active passive F0 observer requires native identities");
    let id=t.positions[i].expect("actual Plant identity");
    if id<MOTHERS{
        assert_eq!(t.records[id].species,Plant);assert!(t.records[id].ordinary_founder());Some(id)
    }else{None}
}
fn change(u:&Universe,i:usize,f:impl FnOnce(&mut Owner)){
    if !active(){return;}
    let Some(id)=owner(u,i)else{return;};
    DATA.with(|v|{let mut q=v.borrow_mut();let p=q.as_mut().unwrap();
        assert_eq!(day(p,u.simulation_ticks),p.day);assert!(p.day<=p.last);f(&mut p.owners[id]);});
}
fn mask(b:&[bool])->usize{b.iter().enumerate().fold(0usize,|a,(k,v)|a|(((!*v) as usize)<<k))}
pub(crate) fn terminal(u:&Universe,i:usize,suitable:bool,lit:bool,mature:bool,e:u8,a:u8,n:u8,light:u8,generous:bool,phase:usize){
    change(u,i,|o|{
        assert!(generous);assert!(!cfg!(feature="fertile-crown-seed"));
        let h=u.height as usize;let x=i/h;let y=i%h;
        assert_eq!(phase,(u.simulation_ticks/8) as usize);
        let valid=y>0&&y+1<h;
        // Bounds failure is recorded separately: never invent an above/below
        // material when the actual coordinate does not exist.
        let below=!valid||u.cells[i+1].species==Plant;
        let quarter=!valid||!botany::quarter_bridge::blocks_terminal(u,i-1);
        let overhead=!valid||matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas);
        let col=(x+(u.simulation_ticks/super::DAY_TICKS) as usize)%4==0;
        let slot=(phase+x*13)%96==0;
        let k=mask(&[suitable,lit,mature,e>=12,valid,below,quarter,overhead,col,slot]);
        o.terminal[k]+=1;o.terminal_context=Some((u.simulation_ticks,i,k));
        o.term_e+=e as u64;o.term_w+=a as u64;o.term_n+=n as u64;o.term_light+=light as u64;
        o.term_w0+=u32::from(a==0);o.term_n0+=u32::from(n==0);o.term_temp_sum+=u.temperatures[i] as i64;
        o.term_root_contact+=u32::from(y+1<h&&matches!(u.cells[i+1].species,Species::Soil|Species::Organic|Species::TreeRoot));
    });
}
pub(crate) fn side(u:&Universe,i:usize,suitable:bool,lit:bool,mature_or_old:bool,e:u8,n:u8,ns:&[Option<usize>;4],generous:bool){
    change(u,i,|o|{
        assert!(generous);
        // Actual current geometry observed without taking the real random
        // branch. On draws that do pass, original actual target/seed outcome
        // is counted separately. No projected RNG outcome.
        let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().any(|j|u.cells[j].species==Species::Empty&&!botany::quarter_bridge::blocks_whole(u,j));
        let k=mask(&[suitable,lit,e>=65,n>0,target,mature_or_old,e>=77]);
        let (tick,site,tm)=o.terminal_context.expect("actual terminal evaluation before side");
        assert_eq!((tick,site),(u.simulation_ticks,i));assert_ne!(tm,0);
        o.side[k]+=1;o.side_context=Some((u.simulation_ticks,i,k));
        o.side_draw_seen=false;o.side_target_seen=false;o.side_seed_eligible_seen=false;o.side_selected=None;
    });
}
pub(crate) fn event(u:&Universe,i:usize,event:Event){change(u,i,|o|{
   match event{
      Event::TerminalEnter|Event::YoungExtended=>{
         let (tick,site,m)=o.terminal_context.expect("actual terminal context");
         assert_eq!((tick,site),(u.simulation_ticks,i));
         if matches!(event,Event::TerminalEnter){assert_eq!(m,0);o.term_enter+=1;}
         else{assert_ne!(m,0);o.young_extended+=1;}
      },
      _=>{
         let (tick,site,m)=o.side_context.expect("actual side context");
         assert_eq!((tick,site),(u.simulation_ticks,i));
         match event{
           Event::SideDrawPass=>{assert_eq!(m&SIDE_PREFIX,0);assert!(!o.side_draw_seen);o.side_draw_seen=true;o.side_draw_pass+=1;},
           Event::SideTargetSome=>{assert!(o.side_draw_seen&&!o.side_target_seen);assert_eq!(m&(1<<4),0);o.side_target_seen=true;o.side_target_some+=1;},
           Event::SideSeedEligible=>{assert!(o.side_target_seen&&!o.side_seed_eligible_seen);assert_eq!(m&((1<<5)|(1<<6)),0);o.side_seed_eligible_seen=true;o.side_seed_eligible+=1;},
           Event::SideSelectedSeed=>{assert!(o.side_seed_eligible_seen&&o.side_selected.is_none());o.side_selected=Some(true);o.side_selected_seed+=1;},
           Event::SideSelectedPlant=>{assert!(o.side_target_seen&&o.side_selected.is_none());
             assert_eq!(o.side_seed_eligible_seen,m&((1<<5)|(1<<6))==0);o.side_selected=Some(false);o.side_selected_plant+=1;},
           _=>unreachable!()
         }
      }
   }
});}
pub(crate) fn seed_committed(u:&Universe,at:usize,terminal:bool){
    if !active(){return;}
    let t=u.life_trial.as_ref().unwrap();let id=t.positions[at].expect("actual committed Seed identity");
    let r=&t.records[id];assert_eq!(u.cells[at].species,Seed);assert_eq!(r.species,Seed);assert_eq!(r.birth,u.simulation_ticks);
    let p=r.parent.expect("actual committed true botanical parent");
    assert_eq!(t.records[p].species,Plant);if p>=MOTHERS{return;}
    let c=u.cells[at];
    DATA.with(|v|{let mut q=v.borrow_mut();let a=q.as_mut().unwrap();
      assert_eq!(day(a,u.simulation_ticks),a.day);assert!(a.day<=a.last);
      assert!(a.seen_seed_ids.insert(id),"same true seed counted twice");
      let o=&mut a.owners[p];
      if terminal{
         let (tick,site,k)=o.terminal_context.expect("actual committed terminal context");
         assert_eq!((tick,site,k),(u.simulation_ticks,at,0));o.terminal_paid+=1;
      }else{
         let (tick,site,k)=o.side_context.expect("actual committed side context");
         assert_eq!(tick,u.simulation_ticks);assert_eq!(k,0);
         assert_eq!(o.side_selected,Some(true));
         let h=u.height as usize;assert!((at+1==site&&at/h==site/h)||at.abs_diff(site)==h);
         o.side_paid+=1;
      }
      a.seed_receipts.push(SeedReceipt{seed_id:id,parent:p,tick:r.birth,site:at,terminal,
            energy:c.ra,water:botany::water(c.rb),mineral:botany::nutrient(c.rb)});
    });
}
fn hist(c:&[u32],bits:usize)->(Vec<[u32;2]>,Vec<u32>,Vec<u32>){
    let mut rows=Vec::new();let mut first=vec![0u32;bits+1];let mut all=vec![0u32;bits];
    for (m,&n) in c.iter().enumerate(){if n==0{continue;}rows.push([m as u32,n]);
      first[if m==0{0}else{m.trailing_zeros() as usize+1}]+=n;
      for bit in 0..bits{if m&(1<<bit)!=0{all[bit]+=n;}}}
    (rows,first,all)
}
pub(super) fn finish_day(d:u32)->Value {
    assert!(active());DATA.with(|v|{let mut q=v.borrow_mut();let p=q.as_mut().unwrap();
        assert_eq!(p.day,d);assert!(d<=p.last);
        let mut all_valid=true;let mut owners_json=Vec::with_capacity(MOTHERS);
        for (id,o) in p.owners.iter().enumerate(){
            let visits:u32 = o.terminal.iter().sum();
            let side_visits:u32=o.side.iter().sum();
            let before_rng:u32=o.side.iter().enumerate().filter(|(m,_)|*m&SIDE_PREFIX==0).map(|(_,n)|*n).sum();
            let (tm,tf,ta)=hist(&o.terminal,TERM_BITS.len());let (sm,sf,sa)=hist(&o.side,SIDE_BITS.len());
            let checks=[
               o.terminal[0]==o.term_enter,
               o.term_enter==o.terminal_paid, // stock; no quarter mechanism
               visits==o.term_enter+o.young_extended+side_visits,
               o.side_draw_pass<=before_rng,
               o.side_target_some<=o.side_draw_pass,
               o.side_seed_eligible<=o.side_target_some,
               o.side_selected_seed<=o.side_seed_eligible,
               o.side_selected_seed+o.side_selected_plant==o.side_target_some,
               o.side_paid==o.side_selected_seed,
               p.seed_receipts.iter().filter(|s|s.parent==id&&s.terminal).count()==o.terminal_paid as usize,
               p.seed_receipts.iter().filter(|s|s.parent==id&&!s.terminal).count()==o.side_paid as usize,
            ];all_valid &= checks.iter().all(|&v|v);
            owners_json.push(json!({"id":id,"terminal":{"visits":visits,"mask":tm,"first":tf,"all":ta,
                "entered":o.term_enter,"paid":o.terminal_paid,"energySum":o.term_e,"waterSum":o.term_w,"mineralSum":o.term_n,
                "lightSum":o.term_light,"temperatureSum":o.term_temp_sum,"zeroWater":o.term_w0,"zeroMineral":o.term_n0,
                "directRootContactVisits":o.term_root_contact},"youngExtended":o.young_extended,
                "side":{"visits":side_visits,"mask":sm,"first":sf,"all":sa,"deterministicPrefixEligible":before_rng,
                "originalGrowthDrawPassed":o.side_draw_pass,"originalGrowthDrawRejected":before_rng.checked_sub(o.side_draw_pass),
                "actualTargetSome":o.side_target_some,"actualTargetNoneAfterDraw":o.side_draw_pass.checked_sub(o.side_target_some),
                "actualSeedDrawEligible":o.side_seed_eligible,"actualSeedSelected":o.side_selected_seed,"actualPlantSelected":o.side_selected_plant,
                "actualSeedDrawRejected":o.side_seed_eligible.checked_sub(o.side_selected_seed),"paid":o.side_paid},
                "checks":checks}));
        }
        let result=json!({"day":d,"startTick":p.start+(d-1)*DAY,"endTick":p.start+d*DAY,
              "termBitNames":TERM_BITS,"sideBitNames":SIDE_BITS,"firstIndex0MeansNoDeterministicBlock":true,
              "sideMaskIncludesCurrentGeometryBeforeOriginalRng":true,"completeParentRows":owners_json,"actualSeedReceipts":p.seed_receipts,
              "allChecksValid":all_valid});
        p.day+=1;p.owners=owners();p.seed_receipts.clear();result
    })
}
pub(super) fn finish(last:u32){enabled(false);DATA.with(|v|{let mut q=v.borrow_mut();let p=q.take().unwrap();assert_eq!(p.last,last);assert_eq!(p.day,last+1);});}
