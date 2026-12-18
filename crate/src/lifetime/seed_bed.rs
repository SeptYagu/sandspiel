//! Observational only. No random draws, cell writes, off-world lookups or new seed supply.
use serde::{Serialize,Deserialize};
use super::super::{botany,lifecycle,sprout,Species,Species::*,Universe};
use super::super::scenarios::Scenario;
#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Trace {
    pub(super) head:bool,
    down:u32,up:u32,side:u32,departures:u32,
    gates:[u32;13], first_bed:Option<u32>, first_ready:Option<u32>,
    // Distinct IDs, not number of seed updates. Lookahead is a sampled lower bound.
    first_side:Option<u32>, next_side:u32, wet:bool, fertile:bool,
    soil_ready:bool,litter_ready:bool,soil_touch:bool,litter_touch:bool,
}
impl Trace {
    pub(super) fn moved(&mut self,src:usize,dst:usize,h:usize) {
        if dst%h>src%h {self.down+=1;} if dst%h<src%h {self.up+=1;}
        if dst/h!=src/h {self.side+=1;}
    }
}
pub(super) fn enable(u:&mut Universe) {
    let t=u.life_trial.as_mut().unwrap(); t.seed_trace_height=u.height as usize;
    for a in &mut t.records {if a.species==Seed {a.seed_trace=Some(Box::default());}}
}
// Reason partition at an actual botany update. Nos 1..6 are different unsupported sites;
// 7..12 are cumulative first failed gates on a real soil/litter bed.
fn gates(u:&Universe,i:usize,y:usize,danger:bool)->(usize,Species,bool,bool) {
    if y+1>=u.height as usize {return (1,Empty,false,false);}
    let c=u.cells[i+1];
    let (w,n)=match c.species {
        Soil=>(c.rb,c.ra), Organic=>(botany::water(c.ra),botany::nutrient(c.ra)),
        _=>{let k=match c.species {Empty|Fungus=>2,Plant|TreeRoot|TreeLeaf|TreeStem=>3,
                Seed|TreeSeed=>4,Water|Ice=>5,_=>6};return (k,c.species,false,false);}
    };
    let k=if danger{7}else if !(botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[i]){8}
        else if sprout::cover_blocker(u,i,y)!=0{9}else if u.temperatures[i+1]<=0{10}
        else if w==0{11}else if n==0{12}else{0};
    (k,c.species,w>0,n>0)
}
// For diagnosis only: at most 2 level cells sideways via EMPTY cells, then 0..=4 down
// via EMPTY cells to a valid bed under a still-empty, safe destination, never through a roof.
fn side_pocket(u:&Universe,i:usize,y:usize)->bool {open_column(u,i,y).is_some()}
fn open_column(u:&Universe,i:usize,y:usize)->Option<usize> {
    let h=u.height as usize;let x=i/h;
    let first=if (x+(u.simulation_ticks/64) as usize)%2==0 {1isize}else{-1};
    for dir in [first,-first] {
        for dist in 1..=2 {
            let nx=x as isize+dir*dist;
            if nx<0||nx>=u.width as isize {break;}
            let nx=nx as usize;
            if u.cells[nx*h+y].species!=Empty {break;}
            for dy in 0..=4 {
                let ny=y+dy;if ny+1>=h {break;}let k=nx*h+ny;
                if u.cells[k].species!=Empty {break;}
                if matches!(u.cells[k+1].species,Soil|Organic) {
                    let neighbors=[nx.checked_sub(1).map(|_|k-h),(nx+1<u.width as usize).then(||k+h),ny.checked_sub(1).map(|_|k-1),Some(k+1)];
                    let danger=neighbors.iter().flatten()
                        .any(|&a|matches!(u.cells[a].species,Fire|Lava));
                    if gates(u,k,ny,danger).0==0 {return Some(nx*h+y);}
                    break;
                }
            }
        }
    }
    None
}
pub(super) fn report(u:&Universe)->Vec<serde_json::Value> {
    let t=u.life_trial.as_ref().unwrap();let now=u.simulation_ticks;
    let mut kids=vec![None;t.records.len()];
    for a in t.records.iter().filter(|a|a.species==Plant) {
        if let Some(id)=a.parent {if t.records[id].species==Seed {
            assert!(kids[id].replace(a).is_none());
        }}
    }
    t.records.iter().enumerate().filter(|(_,a)|a.species==Seed).map(|(id,a)|{
        let q=a.seed_trace.as_deref().unwrap();
        let outcome=a.finish.map_or("alive".to_owned(),|v|format!("{:?}",v.1));
        let age=a.finish.map_or(now,|v|v.0)-a.birth;
        let child=kids[id].map(|k|[k.finish.map_or(now,|v|v.0)-k.birth,u32::from(k.finish.is_none())]);
        assert_eq!(child.is_some(),outcome=="Germinated");
        if child.is_some() {assert!(q.first_ready.is_some());}
        let src=if a.arrival{"arrival"}else if let Some(p)=a.parent {assert_eq!(t.records[p].species,Plant);if q.head{"head"}else{"offspring"}}else{"initial"};
        serde_json::json!({"src":src,"age":age,"assigned":lifecycle::assigned_limit_ticks(Seed,a.birth),"end":outcome,"child":child,
            "departures":q.departures,"move":[q.down,q.up,q.side],"first":[q.first_bed,q.first_ready,q.first_side],"seen":[q.soil_touch,q.litter_touch,q.wet,q.fertile,q.soil_ready,q.litter_ready],"g":q.gates})
    }).collect()
}
pub(crate) fn observe(u:&mut Universe,i:usize,y:usize,danger:bool) {
    let Some(t)=u.life_trial.as_ref() else{return;}; if t.seed_trace_height==0 {return;}
    let id=t.positions[i].expect("untracked seed");
    let q=t.records[id].seed_trace.as_deref().unwrap();let age=u.simulation_ticks-t.records[id].birth;
    let (k,bed,w,n)=gates(u,i,y,danger);
    let sample=k!=0 && !danger && q.first_side.is_none() && age>=q.next_side;
    let side=sample && side_pocket(u,i,y);
    let q=u.life_trial.as_mut().unwrap().records[id].seed_trace.as_deref_mut().unwrap();
    q.gates[k]+=1;
    if bed==Soil || bed==Organic {q.soil_touch|=bed==Soil;q.litter_touch|=bed==Organic;
        q.first_bed.get_or_insert(age);q.wet|=w;q.fertile|=n;}
    if k==0 {q.first_ready.get_or_insert(age);q.soil_ready|=bed==Soil;q.litter_ready|=bed==Organic;}
    if sample {q.next_side=age+64;}if side {q.first_side.get_or_insert(age);}
}

#[test]
fn seed_gate_fixture_cannot_cross_cover_or_fabricate_a_wet_mineral_bed() {
    let mut s=Scenario::new(7,10);let i=s.idx(3,4);
    s.set(3,4,Seed);s.set_with(3,5,Soil,3,3);
    assert_eq!(gates(&s.u,i,4,false).0,0);
    s.set_with(3,5,Soil,3,0);assert_eq!(gates(&s.u,i,4,false).0,11);
    s.set_with(3,5,Soil,0,3);assert_eq!(gates(&s.u,i,4,false).0,12);
    s.set_with(3,5,Soil,3,3);let below=s.idx(3,5);s.u.temperatures[below]=0;
    assert_eq!(gates(&s.u,i,4,false).0,10);s.u.temperatures[below]=18;
    s.u.temperatures[i]=2;assert_eq!(gates(&s.u,i,4,false).0,8);s.u.temperatures[i]=18;
    for y in 0..4 {s.set_with(3,y,Soil,2,2);}
    assert_eq!(gates(&s.u,i,4,false).0,9);s.set(3,3,Empty);
    s.set(3,5,Wall);s.set_with(5,7,Soil,3,3);
    assert!(side_pocket(&s.u,i,4));s.set(4,4,Wall);assert!(!side_pocket(&s.u,i,4));
    s.set(4,4,Empty);s.set(5,5,Wall);assert!(!side_pocket(&s.u,i,4));
}

fn canopy(s:Species)->bool {matches!(s,Plant|TreeStem|TreeLeaf|TreeRoot)}
fn another_held_seed(u:&Universe,x:usize,y:usize)->bool {
    let h=u.height as usize;let w=u.width as usize;
    for x2 in x.saturating_sub(2)..=(x+2).min(w-1) {
        for y2 in y.saturating_sub(2)..=(y+2).min(h-2) {
            let k=x2*h+y2;
            if (x2!=x||y2!=y)&&u.cells[k].species==Seed&&canopy(u.cells[k+1].species) {return true;}
        }
    }
    false
}
// Existing ripe seed only: no new mineral, seed, biomass, age stamp or feeding preference.
// Do not consume the sole seed on a canopy. Move through up to two empty horizontal
// cells to the lip of a real landing route. Let gravity settle it on subsequent ticks.
pub(crate) fn disperse(u:&mut Universe,i:usize,x:usize,y:usize)->bool {
    if y+1>=u.height as usize || !canopy(u.cells[i+1].species) || !another_held_seed(u,x,y) {return false;}
    let Some(j)=open_column(u,i,y) else{return false;};
    debug_assert_eq!(u.cells[j].species,Empty);
    if let Some(t)=u.life_trial.as_mut() {
        if let Some(trace)=t.positions[i].and_then(|id|t.records[id].seed_trace.as_deref_mut()) {trace.departures+=1;}
        t.transfer(i,j,false);
    }
    u.cells.swap(i,j);u.birth.swap(i,j);u.temperatures.swap(i,j);
    u.cells[j].clock=u.generation.wrapping_add(1);u.marks.write(j);
    u.cells[i]=super::super::EMPTY_CELL;lifecycle::clear(u,i);true
}
#[test]
fn only_redundant_canopy_seeds_relocate_to_open_air_preserving_age_and_resources() {
    let mut s=Scenario::new(8,10);s.set_with(3,4,Seed,22,botany::pack(2,1));s.set(3,5,Plant);
    s.set_with(5,7,Soil,3,3);let i=s.idx(3,4);let j=s.idx(5,4);
    assert!(!disperse(&mut s.u,i,3,4));
    s.set(2,4,Seed);s.set(2,5,Plant);
    super::Trial::start(&mut s.u,false);enable(&mut s.u);lifecycle::born(&mut s.u,i);
    let birth=s.u.birth[i];let old=s.u.cells[i];let id=s.u.life_trial.as_ref().unwrap().positions[i];
    s.set(4,4,Wall);assert!(!disperse(&mut s.u,i,3,4));s.set(4,4,Empty);
    assert!(disperse(&mut s.u,i,3,4));assert_eq!(s.u.cells[i].species,Empty);assert_eq!(s.u.cells[j].species,Seed);
    assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb,s.u.birth[j]),(old.ra,old.rb,birth));
    assert_eq!(s.u.life_trial.as_ref().unwrap().positions[j],id);assert!(!another_held_seed(&s.u,2,4));
    s.u.life_trial.as_ref().unwrap().audit(&s.u);
}
