//! Test-only paired organic litter schedule. No artificial input in production.
use super::*;
use serde_json::json;

const SEEDS:[u32;6]=[211,223,229,233,239,251];
const FOUNDERS:[usize;4]=[6,14,22,30];
const PULSES:usize=4;
const SUPPLY:u32=(FOUNDERS.len()*PULSES) as u32;
const WATER:u8=2;
const MINERAL:u8=4;
const QUARTER:u32=DAY_TICKS/4;
const DAYS:u32=18;

fn position(x:usize,which:usize)->(usize,usize){
    [(x-1,17),(x+1,17),(x,16),(x+1,16)][which]
}
fn inventory(s:&Scenario,reserve:u32)->[u32;2] {
    let a=s.u.ecology_stats();
    [a[25] as u32+reserve*WATER as u32,a[26] as u32+reserve*MINERAL as u32]
}
fn place(s:&mut Scenario,which:usize,reserve:&mut u32)->(u32,u32){
    let mut placed=0;
    for x in FOUNDERS {
        let (a,b)=position(x,which);
        let i=s.idx(a,b);
        if s.u.cells[i].species!=Species::Empty {continue;}
        let old_heat=s.u.temperatures[i];
        s.set_with(a,b,Species::Organic,botany::pack(WATER,MINERAL),0);
        s.u.temperatures[i]=old_heat;
        *reserve-=1;
        placed+=1;
    }
    (placed,4-placed)
}

#[test]
fn scheduled_litter_moves_inventory_and_never_overwrites(){
    let mut s=Scenario::new(40,26);
    let (x,y)=position(FOUNDERS[0],0);
    s.set(x,y,Species::Wall);
    let mut reserve=SUPPLY;
    let initial=inventory(&s,reserve);
    assert_eq!(place(&mut s,0,&mut reserve),(3,1));
    assert_eq!(s.u.cells[s.idx(x,y)].species,Species::Wall);
    assert_eq!(inventory(&s,reserve),initial);
    assert_eq!(place(&mut s,0,&mut reserve),(0,4));
    assert_eq!(inventory(&s,reserve),initial);
}

fn fungus_with_food(s:&Scenario)->u32 {
    let t=s.u.life_trial.as_ref().unwrap();
    let mut eligible=std::collections::BTreeSet::new();
    for (i,c) in s.u.cells.iter().enumerate(){
        if c.species!=Fungus{continue;}
        let Some(id)=t.positions[i] else {continue;};
        let r=&t.records[id];
        if r.parent.is_some()||r.arrival{continue;}
        let x=i/s.h;let y=i%s.h;
        let near=[y.checked_sub(1).map(|b|s.idx(x,b)),(y+1<s.h).then(||s.idx(x,y+1)),
                  x.checked_sub(1).map(|a|s.idx(a,y)),(x+1<s.w).then(||s.idx(x+1,y))];
        if near.iter().flatten().copied().any(|j|{
            let a=s.u.cells[j];
            a.species==Species::Wood||(a.species==Species::Organic&&s.u.temperatures[j]>0&&a.rb<super::super::soil::DECAY_DONE)
        }){eligible.insert(id);}
    }
    eligible.len() as u32
}

#[test]
#[ignore]
fn compare_equal_litter_schedule() {
    let selected=std::env::var("SUPPLY_SEASON").ok().map(|s|s.parse::<usize>().unwrap());
    let age=std::env::var("SUPPLY_AGE").ok().map(|s|s.parse::<usize>().unwrap());
    for season in 0..4 {
      if selected.is_some_and(|x|x!=season){continue;}
      let start=season as u32*10*DAY_TICKS;
      for no_age in 0..2 {
       if age.is_some_and(|x|x!=no_age){continue;}
       for seed in SEEDS {
        let mut initial=seasonal_basin(seed,no_age==1,start);
        initial.u.life_trial=None;
        for x in FOUNDERS {
            assert_eq!(initial.u.cells[initial.idx(x,17)].species,Species::Empty);
            initial.set(x,17,Fungus);
        }
        Trial::start(&mut initial.u,no_age==1);
        let checkpoint:Vec<_>=initial.u.life_trial.as_ref().unwrap().records.iter().enumerate()
            .filter(|(_,r)|matches!(r.species,Fungus|Mite|Predator)).map(|(id,r)|(id,r.species)).collect();
        assert_eq!(checkpoint.len(),9);
        for arm in 0..3 {
          let mut s=seasonal_basin(seed,no_age==1,start);
          s.u.life_trial=None;
          for x in FOUNDERS {s.set(x,17,Fungus);}
          Trial::start(&mut s.u,no_age==1);
          assert_eq!(s.u.cells,initial.u.cells);
          assert_eq!(s.u.temperatures,initial.u.temperatures);
          assert_eq!(s.u.simulation_random_state(),initial.u.simulation_random_state());
          let (mut reserve,mut blocked)=(SUPPLY,0);
          let ledger=inventory(&s,reserve);
          let mut contact=Vec::new();
          let mut coexist=Vec::new();
          for q in 0..DAYS*4 {
            for which in 0..PULSES{
              let schedule=if arm==1{0}else{which as u32*3};
              if schedule!=q||arm==0{continue;}
              blocked+=place(&mut s,which,&mut reserve).1;
              assert_eq!(inventory(&s,reserve),ledger);
            }
            s.run(QUARTER);
            let t=s.u.life_trial.as_ref().unwrap();
            t.audit(&s.u);
            assert_eq!(inventory(&s,reserve),ledger);
            contact.push(fungus_with_food(&s));
            coexist.push([Fungus,Mite,Predator].map(|sp|t.records.iter().filter(|r|r.species==sp&&r.living()&&r.finish.is_none()).count()));
          }
          let t=s.u.life_trial.as_ref().unwrap();
          let rows:Vec<_>=checkpoint.iter().map(|&(id,sp)|{
            let r=&t.records[id];
            assert_eq!(r.species,sp); assert!(r.parent.is_none()&&!r.arrival);
            let (at,outcome)=r.finish.map_or((s.u.simulation_ticks,None),|(a,b)|(a,Some(b)));
            json!({"id":id,"species":format!("{sp:?}"),"ticks":at-r.birth,"outcome":outcome})
          }).collect();
          println!("SUPPLY_CLOCK {}",json!({"season":season,"age_off":no_age,"seed":seed,"arm":arm,"delivered":SUPPLY-reserve,"blocked":blocked,"contact":contact,"coexist":coexist,"founders":rows}));
        }
       }
      }
    }
}
