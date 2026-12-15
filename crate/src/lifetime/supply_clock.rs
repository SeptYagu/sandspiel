//! Test-only paired organic litter schedule. No artificial input in production.
use super::*;
use serde_json::json;

const SEEDS:[u32;6]=[211,223,229,233,239,251];
const FOUNDERS:[usize;4]=[6,14,22,30];
const SUPPLY:u32=FOUNDERS.len() as u32;
const WATER:u8=2;
const MINERAL:u8=4;
const QUARTER:u32=DAY_TICKS/4;
const DAYS:u32=18;

fn world(seed:u32,age_off:bool,start:u32)->Scenario {
    let mut s=seasonal_basin(seed,age_off,start);
    s.u.life_trial=None;
    for x in FOUNDERS {
        assert_eq!(s.u.cells[s.idx(x,17)].species,Species::Empty);
        s.set(x,17,Fungus);
    }
    Trial::start(&mut s.u,age_off);
    s
}
// Same deterministic target set for both treatment arms, chosen on a sham
// snapshot strictly from empty positions, never from survival or lineage.
fn paired_slots(at_start:&Scenario,after_sham:&Scenario)->Vec<(usize,usize)> {
    let mut used=Vec::new();
    for x in FOUNDERS {
        let Some(slot)=[(x-1,17),(x+1,17),(x,16),(x-1,16),(x+1,16),(x,15)].iter().copied()
            .find(|&(a,b)| !used.contains(&(a,b))
                && at_start.u.cells[at_start.idx(a,b)].species==Species::Empty
                && after_sham.u.cells[after_sham.idx(a,b)].species==Species::Empty) else {continue;};
        used.push(slot);
    }
    used
}
fn inventory(s:&Scenario,reserve:u32)->[u32;2] {
    let a=s.u.ecology_stats();
    [a[25] as u32+reserve*WATER as u32,a[26] as u32+reserve*MINERAL as u32]
}
fn place(s:&mut Scenario,slots:&[(usize,usize)],reserve:&mut u32) {
    for &(a,b) in slots {
        let i=s.idx(a,b);
        assert_eq!(s.u.cells[i].species,Species::Empty,"frozen paired slot changed before delivery");
        let old_heat=s.u.temperatures[i];
        s.set_with(a,b,Species::Organic,botany::pack(WATER,MINERAL),0);
        s.u.temperatures[i]=old_heat;
        *reserve-=1;
    }
}

#[test]
fn scheduled_litter_moves_inventory_and_never_overwrites(){
    let mut a=Scenario::new(40,26);
    let mut b=Scenario::new(40,26);
    a.set(5,17,Species::Wall);
    b.set(7,17,Species::Wall);
    let slots=paired_slots(&a,&b);
    assert_eq!(slots[0],(6,16));
    assert_eq!(slots.len(),4);
    let mut reserve_a=SUPPLY;let mut reserve_b=SUPPLY;
    let before_a=inventory(&a,reserve_a);let before_b=inventory(&b,reserve_b);
    place(&mut a,&slots,&mut reserve_a);place(&mut b,&slots,&mut reserve_b);
    assert_eq!(reserve_a,reserve_b);
    assert_eq!(inventory(&a,reserve_a),before_a);
    assert_eq!(inventory(&b,reserve_b),before_b);
    assert_eq!(a.u.cells[a.idx(5,17)].species,Species::Wall);
    assert_eq!(b.u.cells[b.idx(7,17)].species,Species::Wall);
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
fn compare_matched_delivered_litter() {
    let selected=std::env::var("SUPPLY_SEASON").ok().map(|s|s.parse::<usize>().unwrap());
    let age=std::env::var("SUPPLY_AGE").ok().map(|s|s.parse::<usize>().unwrap());
    for season in 0..4 {
      if selected.is_some_and(|x|x!=season){continue;}
      let start=season as u32*10*DAY_TICKS;
      for no_age in 0..2 {
       if age.is_some_and(|x|x!=no_age){continue;}
       for seed in SEEDS {
        let initial=world(seed,no_age==1,start);
        let mut preflight=world(seed,no_age==1,start);
        preflight.run(2*QUARTER);
        let slots=paired_slots(&initial,&preflight);
        let checkpoint:Vec<_>=initial.u.life_trial.as_ref().unwrap().records.iter().enumerate()
            .filter(|(_,r)|matches!(r.species,Fungus|Mite|Predator)).map(|(id,r)|(id,r.species)).collect();
        assert_eq!(checkpoint.len(),9);
        for arm in 0..3 {
          let mut s=world(seed,no_age==1,start);
          assert_eq!(s.u.cells,initial.u.cells);
          assert_eq!(s.u.temperatures,initial.u.temperatures);
          assert_eq!(s.u.simulation_random_state(),initial.u.simulation_random_state());
          let mut reserve=SUPPLY;
          let ledger=inventory(&s,reserve);
          let mut contact=Vec::new();
          let mut coexist=Vec::new();
          for q in 0..DAYS*4 {
            if (arm==1&&q==0)||(arm==2&&q==2) {
              if arm==2 {
                assert_eq!(s.u.cells,preflight.u.cells);
                assert_eq!(s.u.temperatures,preflight.u.temperatures);
                assert_eq!(s.u.simulation_random_state(),preflight.u.simulation_random_state());
              }
              place(&mut s,&slots,&mut reserve);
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
          assert_eq!(SUPPLY-reserve,if arm==0{0}else{slots.len() as u32});
          println!("SUPPLY_CLOCK {}",json!({"season":season,"age_off":no_age,"seed":seed,"arm":arm,"delivered":SUPPLY-reserve,"slots":slots,"unselected":SUPPLY-slots.len() as u32,"contact":contact,"coexist":coexist,"founders":rows}));
        }
       }
      }
    }
}
