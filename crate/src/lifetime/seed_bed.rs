//! Observational only. No random draws, cell writes, off-world lookups or new seed supply.
use serde::{Serialize,Deserialize};
use super::super::{botany,lifecycle,sprout,Species,Species::*,Universe};
use super::super::scenarios::Scenario;
#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Trace {
    pub(super) head:bool,
    #[serde(default)] shared:[bool;4],
    down:u32,up:u32,side:u32,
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
fn side_pocket(u:&Universe,i:usize,y:usize)->bool {
    let h=u.height as usize;let x=i/h;
    for dir in [-1isize,1] {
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
                    if gates(u,k,ny,danger).0==0 {return true;}
                    break;
                }
            }
        }
    }
    false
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
        serde_json::json!({"src":src,"shared":q.shared,"age":age,"assigned":lifecycle::assigned_limit_ticks(Seed,a.birth),"end":outcome,"child":child,
            "move":[q.down,q.up,q.side],"first":[q.first_bed,q.first_ready,q.first_side],"seen":[q.soil_touch,q.litter_touch,q.wet,q.fertile,q.soil_ready,q.litter_ready],"g":q.gates})
    }).collect()
}
pub(crate) fn observe(u:&mut Universe,i:usize,y:usize,danger:bool) {
    let Some(t)=u.life_trial.as_ref() else{return;}; if t.seed_trace_height==0 {return;}
    let id=t.positions[i].expect("untracked seed");
    let q=t.records[id].seed_trace.as_deref().unwrap();let age=u.simulation_ticks-t.records[id].birth;
    let (k,bed,w,n)=gates(u,i,y,danger);
    let sample=k!=0 && !danger && q.first_side.is_none() && age>=q.next_side;
    let side=sample && side_pocket(u,i,y);
    let low=super::shared_bed::low_bed(u,i);
    let wet=low.is_some_and(|host|{let c=u.cells[host+1];match c.species{
        Soil=>c.rb>0&&c.ra>0,Organic=>botany::water(c.ra)>0&&botany::nutrient(c.ra)>0,_=>false}});
    let warm=low.is_some_and(|host| (botany::TEMP_MIN..=botany::TEMP_MAX).contains(&u.temperatures[host])
        &&u.temperatures[host+1]>0 && sprout::cover_blocker(u,host,y+1)==0);
    let open=low.is_some_and(|host|{let h=u.height as usize;
        ![Some(host-1),Some(host+1),host.checked_sub(h),(host+h<u.cells.len()).then(||host+h)]
        .iter().flatten().any(|&j|matches!(u.cells[j].species,Fire|Lava))});
    let q=u.life_trial.as_mut().unwrap().records[id].seed_trace.as_deref_mut().unwrap();
    q.shared[0]|=low.is_some();q.shared[1]|=wet;q.shared[2]|=warm;q.shared[3]|=wet&&warm&&open;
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
