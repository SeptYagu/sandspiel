//! Resource-limited herbaceous plants and decomposers.
//! Living Plant/Seed/Fungus: ra = energy, rb = nutrient:4 | water:4.
//! Organic: ra holds total mineral units and stored water; rb is decay age.
//! Each living cell contains one structural nutrient unit in addition to its
//! reserves. No water/nutrient is created by growth, seed dispersal or decay.
#[allow(dead_code)]
mod primary_root;
use super::{Cell,Species,Universe};
use super::lifecycle::{self,Stage,Outcome};
use rand::Rng;
pub const MAX_WATER:u8=6;
pub const MAX_RESERVE:u8=14;
// Shared growth thresholds: the ecology step and the panel diagnosis must use
// the same numbers, otherwise the advice shown to the player can be wrong.
pub const LIGHT_MIN:u8=35;
pub const TEMP_MIN:i16=3;
pub const TEMP_MAX:i16=42;
pub fn water(p:u8)->u8 {p&15}
pub fn nutrient(p:u8)->u8 {p>>4}
pub fn pack(w:u8,n:u8)->u8 {(n<<4)|w}
pub fn initial_ra(s:Species)->Option<u8> {
    match s {
        Species::Soil=>Some(super::soil::INITIAL_FERTILITY),
        Species::Plant=>Some(55),
        Species::Seed|Species::TreeSeed=>Some(30),
        Species::TreeRoot|Species::TreeStem|Species::TreeLeaf=>Some(45),
        Species::Fungus=>Some(55),
        Species::Mite|Species::Predator=>Some(65),
        Species::Organic=>Some(pack(0,12)),
        _=>None
    }
}
fn new_cell(s:Species,energy:u8,resources:u8,g:u8)->Cell {Cell{species:s,ra:energy,rb:resources,clock:g}}
fn die(u:&mut Universe,i:usize,_cause:Outcome) {
    #[cfg(test)]
    super::lifetime::lost(u,i,_cause);
    let c=u.cells[i];
    super::lifecycle::clear(u,i);
    u.cells[i]=new_cell(Species::Organic,pack(water(c.rb),nutrient(c.rb)+1),0,u.generation);
}
pub(super) fn detached_parked_seed(u:&mut Universe,i:usize){die(u,i,Outcome::Detached);}
fn near(x:usize,y:usize,w:usize,h:usize)->[Option<usize>;4] {
    let i=x*h+y;
    [if y+1<h {Some(i+1)}else{None},if x>0 {Some(i-h)}else{None},
     if x+1<w {Some(i+h)}else{None},if y>0 {Some(i-1)}else{None}]
}
/// Count local water reachable from a plant's warm soil contacts. This
/// is a snapshot of accessible pore water, not the water in the tissue
/// or a promise that an uninterrupted route reaches distant roots.
pub fn grass_root_water(u:&Universe,x:usize,y:usize)->i32 {
    let (w,h)=(u.width as usize,u.height as usize);
    if x>=w||y>=h||u.cells[x*h+y].species!=Species::Plant {return -1;}
    let warm_soil=|i:usize|u.cells[i].species==Species::Soil&&u.temperatures[i]>0;
    let mut visited=[usize::MAX;16];
    let mut len=0;
    let mut water=0i32;
    let mut add=|j:usize| {
        if !visited[..len].contains(&j) {
            visited[len]=j;len+=1;water+=u.cells[j].rb as i32;
        }
    };
    for j in near(x,y,w,h).iter().flatten().copied().filter(|&j|warm_soil(j)) {
        add(j);
        if u.cells[j].rb==0 {
            for k in near(j/h,j%h,w,h)[..3].iter().flatten().copied().filter(|&k|warm_soil(k)) {
                add(k);
            }
        }
    }
    if len==0 {-1}else{water}
}

/// Ground a surface colony can rest on: anything that is not air or a fluid.
fn solid(s:Species)->bool {
    !matches!(s,Species::Empty|Species::Water|Species::Steam|Species::Cloud|Species::Gas|Species::Oil|Species::Acid)
}
/// Eight-neighbourhood, used only to find a gas exchange vent. Tissue packed
/// inside a clump can still transpire through a diagonal gap.
fn around(x:usize,y:usize,w:usize,h:usize)->[Option<usize>;8] {
    let i=x*h+y;
    [if y>0 {Some(i-1)}else{None},
     if y>0&&x+1<w {Some(i+h-1)}else{None},
     if x+1<w {Some(i+h)}else{None},
     if x+1<w&&y+1<h {Some(i+h+1)}else{None},
     if y+1<h {Some(i+1)}else{None},
     if x>0&&y+1<h {Some(i-h+1)}else{None},
     if x>0 {Some(i-h)}else{None},
     if x>0&&y>0 {Some(i-h-1)}else{None}]
}
// A surface contact is not itself a proven internal vascular connection.
// Preserve only the actual last mineral in a living warm hydrated lower
// root, when its actual local warm Soil/Organic sources cannot replenish
// it. All real operation-grown or atomically restored direct edges, all
// other transfers (including E/W), and ordinary substrate uptake remain.
#[cfg(feature="grass-unlinked-root-last-mineral")]
fn retain_unproven_root_last_mineral(u:&Universe,a:usize,b:usize)->Option<usize>{
    if b!=a+1||a%(u.height as usize)+1>=u.height as usize{return None;}
    let c=u.cells[b];let r=u.cells[a];
    if c.species!=Species::Plant||r.species!=Species::Plant||
       nutrient(c.rb)!=1||nutrient(r.rb)>1||water(c.rb)==0||c.ra==0||u.birth[b]==0||
       !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[b])||!u.rooted_plants[b]||
       matches!(lifecycle::stage(Species::Plant,u.simulation_ticks,u.birth[b]),Stage::Expired)||
       u.plant_links.proven_vertical_reserve_edge(a,b)||
       u.shared_bed.has_claim(a)||u.shared_bed.has_claim(b)||
       quarter_bridge::blocks_whole(u,a)||quarter_bridge::blocks_whole(u,b){return None;}
    let h=u.height as usize;let w=u.width as usize;
    let cells=near(b/h,b%h,w,h);
    if cells.iter().flatten().any(|&i|u.temperatures[i]>0&&
        ((u.cells[i].species==Species::Soil&&u.cells[i].ra>0)||
         (u.cells[i].species==Species::Organic&&nutrient(u.cells[i].ra)>0))){return None;}
    cells[..3].iter().flatten().copied().find(|&i|u.cells[i].species==Species::Soil&&
        u.cells[i].ra==0&&u.cells[i].rb>0&&u.temperatures[i]>0&&
        !u.shared_bed.has_claim(i)&&!quarter_bridge::blocks_whole(u,i))
}
#[cfg(all(test,feature="grass-unlinked-root-last-mineral"))]
thread_local!{
    // Repeated denied transfers retain the SAME last reserve; they are not
    // independent paid mineral units. Store first actual state, first/last
    // ticks and count for every distinct real owner/site-contact pair.
    static UNLINKED_LAST_WITNESS:std::cell::RefCell<Option<std::collections::BTreeMap<(usize,usize,usize,usize),serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="grass-unlinked-root-last-mineral"))]
pub(crate) fn begin_unlinked_last_witness(){UNLINKED_LAST_WITNESS.with(|r|assert!(r.borrow_mut().replace(std::collections::BTreeMap::new()).is_none()));}
#[cfg(all(test,feature="grass-unlinked-root-last-mineral"))]
pub(crate) fn take_unlinked_last_witness()->Vec<serde_json::Value>{UNLINKED_LAST_WITNESS.with(|r|r.borrow_mut().take().unwrap().into_values().collect())}
#[cfg(all(test,feature="grass-unlinked-root-last-mineral"))]
fn unlinked_last_witness(u:&Universe,a:usize,b:usize,bed:usize,first:Cell,second:Cell,aw:u8,bw:u8){
    // The reserve path contains no random event; this witness only sees
    // true resource decisions after the original native W/E exchange.
    assert_eq!((u.cells[a].rb,u.cells[b].rb),(pack(aw,nutrient(first.rb)),pack(bw,1)));
    assert_eq!((u.cells[a].species,u.cells[a].clock,u.cells[b].species,u.cells[b].clock),(first.species,first.clock,second.species,second.clock));
    let k=(first.ra as i16-second.ra as i16)/4;
    assert_eq!((u.cells[a].ra,u.cells[b].ra),((first.ra as i16-k)as u8,(second.ra as i16+k)as u8));
    if let Some(t)=u.life_trial.as_ref(){
      let x=t.positions[a].expect("real upper plant");let y=t.positions[b].expect("real lower root");
      assert!(t.records[x].finish.is_none()&&t.records[y].finish.is_none());
      UNLINKED_LAST_WITNESS.with(|r|if let Some(rows)=r.borrow_mut().as_mut(){
        let key=(a,b,x,y);
        if let Some(v)=rows.get_mut(&key){
            let count=v["actualDecisionCount"].as_u64().unwrap();v["actualDecisionCount"]=serde_json::json!(count+1);
            v["lastTick"]=serde_json::json!(u.simulation_ticks);
        }else{
            let h=u.height as usize;let w=u.width as usize;
            let neighbors=near(b/h,b%h,w,h).iter().map(|q|q.map(|j|(j,u.cells[j],u.temperatures[j],u.shared_bed.has_claim(j),quarter_bridge::blocks_whole(u,j)))).collect::<Vec<_>>();
            rows.insert(key,serde_json::json!({
                "firstTick":u.simulation_ticks,"lastTick":u.simulation_ticks,"actualDecisionCount":1,
                "upper":a,"lower":b,"upperOwner":x,"lowerOwner":y,"upperOwnerBirth":t.records[x].birth_tick(),"lowerOwnerBirth":t.records[y].birth_tick(),
                "upperBefore":first,"lowerBefore":second,"upperAfter":u.cells[a],"lowerAfter":u.cells[b],
                "upperStamp":u.birth[a],"lowerStamp":u.birth[b],"lowerTemperature":u.temperatures[b],
                "rootBed":bed,"rootBedCell":u.cells[bed],"rootBedTemperature":u.temperatures[bed],
                "lowerCardinal":neighbors,"actualDonorRooted":u.rooted_plants[b],
                "actualNoProvenVerticalLink":!u.plant_links.proven_vertical_reserve_edge(a,b),
                "actualNoPairOrBedConflicts":true,"actualNoMineralTransfer":true
            }));
        }
      });
    }
}
fn move_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool) {
    if u.cells[a].species!=Species::Plant||u.cells[b].species!=Species::Plant{return;}
    let (mut aw,mut an)=(water(u.cells[a].rb),nutrient(u.cells[a].rb));
    let (mut bw,mut bn)=(water(u.cells[b].rb),nutrient(u.cells[b].rb));
    // In vertical bonds, b is below a: favor upward delivery. Horizontal
    // bonds equalize. Energy equalizes in either direction.
    if bw>0 && aw<MAX_WATER && (if vertical {bw>=aw}else{bw>=aw+2}) {bw-=1;aw+=1;}
    else if !vertical&&aw>=bw+2&&bw<MAX_WATER {aw-=1;bw+=1;}
    #[cfg(feature="grass-unlinked-root-last-mineral")]
    let held_bed=if vertical&&bn==1&&an<=1{retain_unproven_root_last_mineral(u,a,b)}else{None};
    #[cfg(all(test,feature="grass-unlinked-root-last-mineral"))] let retained_before=(u.cells[a],u.cells[b]);
    #[cfg(feature="grass-unlinked-root-last-mineral")] let retained=held_bed.is_some();
    #[cfg(not(feature="grass-unlinked-root-last-mineral"))] let retained=false;
    if bn>0 && an<MAX_RESERVE && (if vertical {bn>=an}else{bn>=an+2}) && !retained {bn-=1;an+=1;}
    else if !vertical&&an>=bn+2&&bn<MAX_RESERVE {an-=1;bn+=1;}
    u.cells[a].rb=pack(aw,an);u.cells[b].rb=pack(bw,bn);
    let d=u.cells[a].ra as i16-u.cells[b].ra as i16;
    let e=(d/4) as i16;
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;
    #[cfg(all(test,feature="grass-unlinked-root-last-mineral"))]
    if let Some(bed)=held_bed{unlinked_last_witness(u,a,b,bed,retained_before.0,retained_before.1,aw,bw);}
}
#[cfg(feature="established-root-secondary-mineral")]
fn established_secondary_root_mineral(u:&mut Universe,i:usize,x:usize,y:usize,w:usize,h:usize){
    let c=u.cells[i];
    if water(c.rb)==0||nutrient(c.rb)!=0{return;}
    if matches!(lifecycle::stage_at(u,i),Stage::Young){
        #[cfg(not(feature="established-root-secondary-mineral-young-reserve"))]
        return;
        #[cfg(feature="established-root-secondary-mineral-young-reserve")]
        {
            let age=lifecycle::age(u.simulation_ticks,u.birth[i]);
            let seed_energy=if u.generous_ecology(){77}else{85};
            if age==0||c.ra>=seed_energy{return;}
        }
    }
    let edges=near(x,y,w,h);
    // Preserve ordinary direct access, even from warm soil currently dry.
    if edges.iter().flatten().any(|&j|u.cells[j].species==Species::Soil&&u.temperatures[j]>0&&u.cells[j].ra>0){return;}
    let route=edges[..3].iter().flatten().copied().filter(|&j|u.cells[j].species==Species::Soil&&u.cells[j].ra==0&&u.cells[j].rb>0&&u.temperatures[j]>0)
        .find_map(|j|near(j/h,j%h,w,h)[..3].iter().flatten().copied().find(|&k|u.cells[k].species==Species::Soil&&u.cells[k].ra>=2&&u.cells[k].rb>0&&u.temperatures[k]>0));
    let Some(k)=route else{return;};
    // One real mineral from a contiguous wet donor, retaining its last N.
    #[cfg(test)] actual_secondary02::before(u,i,k,x,y,w,h);
    u.cells[k].ra-=1;u.cells[i].rb=pack(water(c.rb),1);
    u.grass_mineral_flow.record(super::grass_mineral_flow::Event::SoilToReserve);
    #[cfg(test)] actual_secondary02::after(u,i,k);
}


// Extend the existing bounded secondary root reach by exactly one real
// contiguous face of wet mineral-depleted Soil. All ordinary real
// direct, secondary and organic transfers have priority. The actual
// fertile donor must lie three Manhattan edges away, and its mineral
// reserve (especially at another live producer) is never exhausted.
// No new root edge, source cell, water, energy, age or RNG is granted.
#[cfg(feature="grass-root-contiguous-third-mineral")]
fn actual_third_root_mineral_path(u:&Universe,i:usize,x:usize,y:usize,w:usize,h:usize)->Option<(usize,usize,usize,bool)>{
    let c=u.cells[i];
    if c.species!=Species::Plant||c.ra==0||water(c.rb)==0||nutrient(c.rb)!=0||u.birth[i]==0||
        !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[i])||!u.rooted_plants[i]||
        !matches!(lifecycle::stage(Species::Plant,u.simulation_ticks,u.birth[i]),Stage::Mature|Stage::Old)||
        u.shared_bed.has_claim(i)||quarter_bridge::blocks_whole(u,i){return None;}
    let dist=|q:usize|x.abs_diff(q/h)+y.abs_diff(q%h);
    let clear_wet_soil=|q:usize|u.cells[q].species==Species::Soil&&u.cells[q].rb>0&&u.temperatures[q]>0&&
        !u.shared_bed.has_claim(q)&&!quarter_bridge::blocks_whole(u,q);
    for j in near(x,y,w,h)[..3].iter().flatten().copied(){
        if !clear_wet_soil(j)||u.cells[j].ra!=0{continue;}
        for k in near(j/h,j%h,w,h)[..3].iter().flatten().copied(){
            if dist(k)!=2||!clear_wet_soil(k)||u.cells[k].ra!=0{continue;}
            for l in near(k/h,k%h,w,h)[..3].iter().flatten().copied(){
                if dist(l)!=3||!clear_wet_soil(l){continue;}
                let contacts=near(l/h,l%h,w,h);let contact=contacts.iter().flatten().any(|&p|matches!(
                    u.cells[p].species,Species::Plant|Species::Seed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf|Species::TreeSeed));
                if u.cells[l].ra>=(if contact{3}else{2}){return Some((j,k,l,contact));}
            }
        }
    }
    None
}
#[cfg(all(test,feature="grass-root-contiguous-third-mineral"))]
thread_local!{
    static THIRD_ROOT_MINERAL_WITNESS:std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="grass-root-contiguous-third-mineral"))]
pub(crate) fn begin_third_root_mineral_witness(){THIRD_ROOT_MINERAL_WITNESS.with(|r|assert!(r.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="grass-root-contiguous-third-mineral"))]
pub(crate) fn take_third_root_mineral_witness()->Vec<serde_json::Value>{THIRD_ROOT_MINERAL_WITNESS.with(|r|r.borrow_mut().take().unwrap())}
#[cfg(feature="grass-root-contiguous-third-mineral")]
fn draw_real_third_root_mineral(u:&mut Universe,i:usize,x:usize,y:usize,w:usize,h:usize){
    let Some((j,k,l,contact))=actual_third_root_mineral_path(u,i,x,y,w,h)else{return;};
    let a=u.cells[i];let donor=u.cells[l];
    #[cfg(test)] let via=(u.cells[j],u.cells[k],u.temperatures[j],u.temperatures[k],u.temperatures[l],u.temperatures[i],u.birth[i]);
    #[cfg(test)] let rng=u.simulation_random_state();
    u.cells[l].ra-=1;u.cells[i].rb=pack(water(a.rb),1);
    u.grass_mineral_flow.record(super::grass_mineral_flow::Event::SoilToReserve);
    #[cfg(test)]{
        assert_eq!((u.cells[j],u.cells[k]),(via.0,via.1));assert_eq!((u.cells[l].ra,u.cells[l].rb,u.cells[l].clock),(donor.ra-1,donor.rb,donor.clock));
        assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb,u.cells[i].clock),(Species::Plant,a.ra,pack(water(a.rb),1),a.clock));
        assert_eq!(u.birth[i],via.6);assert_eq!(u.simulation_random_state(),rng);
        if let Some(t)=u.life_trial.as_ref(){
            let owner=t.positions[i].expect("actual rooted living grass owner");assert!(t.records[owner].finish.is_none()&&t.records[owner].species==Species::Plant);
            let neighbors=near(l/h,l%h,w,h).iter().map(|q|q.map(|p|u.cells[p].species)).collect::<Vec<_>>();
            THIRD_ROOT_MINERAL_WITNESS.with(|r|if let Some(rows)=r.borrow_mut().as_mut(){rows.push(serde_json::json!({
                "tick":u.simulation_ticks,"owner":owner,"ownerBirth":t.records[owner].birth_tick(),"root":i,"first":j,"second":k,"donor":l,
                "rootBefore":a,"rootAfter":u.cells[i],"rootStamp":via.6,"rootTemperature":via.5,
                "firstBefore":via.0,"firstAfter":u.cells[j],"firstTemperature":via.2,
                "secondBefore":via.1,"secondAfter":u.cells[k],"secondTemperature":via.3,
                "donorBefore":donor,"donorAfter":u.cells[l],"donorTemperature":via.4,
                "donorCardinalSpecies":neighbors,"donorContactsLivingProducer":contact,"actualRootedAfterOriginalFlood":true,
                "actualNoSharedClaimsOrFineOccupancy":true,"actualMineralPaid":1,"actualWaterPaid":0,
                "rngBefore":rng,"rngAfter":u.simulation_random_state()
            }));});
        }
    }
    #[cfg(not(test))] let _=(j,k,contact,donor);
}

// One real lower corner can serve as a near root contact when the
// original face-connected anchoring has failed. A genuine adjacent Soil
// tile and a real unobstructed cardinal opening are both mandatory; a
// fine seed or a shared host blocks that path. Soil remains physical, and
// no additional graph edge or root object is inferred or created.
#[cfg(feature="grass-real-diagonal-soil-root")]
fn actual_diagonal_soil_contact(u:&Universe,i:usize,w:usize,h:usize)->Option<(usize,usize)>{
    let(x,y)=(i/h,i%h);
    if u.cells[i].species!=Species::Plant||y+1>=h||u.shared_bed.has_claim(i){return None;}
    let mut sides=[None,None];if x>0{sides[0]=Some(i-h);}if x+1<w{sides[1]=Some(i+h);}
    for side in sides.iter().flatten().copied(){
        let k=side+1;
        if u.cells[k].species!=Species::Soil||u.shared_bed.has_claim(k){continue;}
        if let Some(path)=[i+1,side].iter().copied().find(|&p|u.cells[p].species==Species::Empty&&
            !u.shared_bed.has_claim(p)&&!quarter_bridge::blocks_whole(u,p)){
            return Some((k,path));
        }
    }
    None
}
#[cfg(all(test,feature="grass-real-diagonal-soil-root"))]
#[derive(Default)]
struct DiagonalSoilRootWitness{
    anchors:std::collections::BTreeMap<(usize,usize,usize,usize),(u32,u32,u64,Cell,i16,Cell)>,
    payments:Vec<serde_json::Value>,
}
#[cfg(all(test,feature="grass-real-diagonal-soil-root"))]
thread_local!{
    static DIAGONAL_SOIL_ROOT_WITNESS:std::cell::RefCell<Option<DiagonalSoilRootWitness>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="grass-real-diagonal-soil-root"))]
pub(crate) fn begin_diagonal_soil_root_witness(){
    DIAGONAL_SOIL_ROOT_WITNESS.with(|r|assert!(r.borrow_mut().replace(DiagonalSoilRootWitness::default()).is_none()));
}
#[cfg(all(test,feature="grass-real-diagonal-soil-root"))]
pub(crate) fn take_diagonal_soil_root_witness()->serde_json::Value{
    DIAGONAL_SOIL_ROOT_WITNESS.with(|r|{
        let w=r.borrow_mut().take().unwrap();
        let anchors=w.anchors.into_iter().map(|((parent,root,soil,path),(first,last,visits,bed,temp,open))|
            serde_json::json!({"owner":parent,"root":root,"soil":soil,"path":path,"first":first,"last":last,"visits":visits,
                "firstSoil":bed,"firstSoilTemperature":temp,"firstPath":open})).collect::<Vec<_>>();
        serde_json::json!({"actualAnchorContexts":anchors,"actualWaterMineralPayments":w.payments})
    })
}
#[cfg(all(test,feature="grass-real-diagonal-soil-root"))]
fn observe_diagonal_root(u:&Universe,i:usize,k:usize,path:usize,a:Cell,b:Cell,dw:u8,dn:u8,rng:Vec<u32>,stamp:u16){
    assert!(u.rooted_plants[i]&&u.cells[i].species==Species::Plant&&u.cells[k].species==Species::Soil);
    assert_eq!(u.cells[path].species,Species::Empty);assert!(!u.shared_bed.has_claim(path)&&!quarter_bridge::blocks_whole(u,path));
    assert_eq!((u.cells[k].ra,u.cells[k].rb),(b.ra-dn,b.rb-dw));
    assert_eq!((u.cells[i].ra,u.cells[i].rb),(a.ra,pack(water(a.rb)+dw,nutrient(a.rb)+dn)));
    assert_eq!((u.birth[i],u.simulation_random_state()),(stamp,rng));
    if let Some(t)=u.life_trial.as_ref(){
        let owner=t.positions[i].expect("actual newly diagonally anchored Plant");
        assert!(t.records[owner].finish.is_none()&&t.records[owner].species==Species::Plant);
        let tick=u.simulation_ticks;
        DIAGONAL_SOIL_ROOT_WITNESS.with(|r|if let Some(w)=r.borrow_mut().as_mut(){
            let row=w.anchors.entry((owner,i,k,path)).or_insert((tick,tick,0,b,u.temperatures[k],u.cells[path]));
            row.1=tick;row.2+=1;
            if dw!=0||dn!=0{
                w.payments.push(serde_json::json!({"tick":tick,"owner":owner,"root":i,"soil":k,"path":path,
                    "rootBefore":a,"rootAfter":u.cells[i],"rootStamp":stamp,"soilBefore":b,"soilAfter":u.cells[k],"soilTemperature":u.temperatures[k],
                    "actualPath":u.cells[path],"waterPaid":dw,"mineralPaid":dn}));
            }
        });
    }
}
#[cfg(feature="grass-real-diagonal-soil-root")]
fn draw_diagonal_soil_contact(u:&mut Universe,i:usize,k:usize,path:usize){
    let a=u.cells[i];let b=u.cells[k];let(w,n)=(water(a.rb),nutrient(a.rb));
    let (mut dw,mut dn)=(0,0);
    #[cfg(test)] let witness=(u.simulation_random_state(),u.birth[i]);
    if u.temperatures[k]>0{
        if w<MAX_WATER&&b.rb>0{dw=1;}
        if w+dw>0&&n<4&&b.ra>=2{dn=1;}
        u.cells[k].rb-=dw;u.cells[k].ra-=dn;u.cells[i].rb=pack(w+dw,n+dn);
        if dn!=0{u.grass_mineral_flow.record(super::grass_mineral_flow::Event::SoilToReserve);}
    }
    #[cfg(test)] observe_diagonal_root(u,i,k,path,a,b,dw,dn,witness.0,witness.1);
}

// Only an otherwise unrooted isolated living Plant can fall one actual
// vertical cell onto a real warm, moist and mineral-bearing Soil bed.
// This is material transport, not a new root edge, free water, new
// tissue, lifetime reset or a claim that every detached fragment survives.
// Existing true face and diagonal roots have already been considered.
#[cfg(feature="grass-gravity-isolated-root-seat")]
fn isolated_gravity_root_site(u:&Universe,i:usize,w:usize,h:usize)->Option<usize>{
    let(x,y)=(i/h,i%h);
    if y+2>=h{return None;}
    let j=i+1;let k=i+2;let a=u.cells[i];let bed=u.cells[k];let t=u.temperatures[i];
    if a.species!=Species::Plant||a.ra==0||u.birth[i]==0||
        !(TEMP_MIN..=TEMP_MAX).contains(&t)||
        matches!(lifecycle::stage(Species::Plant,u.simulation_ticks,u.birth[i]),Stage::Expired)||
        u.cells[j].species!=Species::Empty||bed.species!=Species::Soil||
        bed.ra==0||bed.rb==0||u.temperatures[k]<=0{return None;}
    if [i,j,k].iter().any(|&q|u.shared_bed.has_claim(q)||quarter_bridge::blocks_whole(u,q)){return None;}
    let source=near(x,y,w,h);let landing=near(x,y+1,w,h);
    if source.iter().flatten().any(|&q|u.cells[q].species==Species::Plant)||
        landing.iter().flatten().any(|&q|q!=i&&u.cells[q].species==Species::Plant)||
        tissue_hazard(u,&source,t).is_some()||tissue_hazard(u,&landing,t).is_some()||
        source.iter().chain(landing.iter()).flatten().any(|&q|u.cells[q].species==Species::Acid){return None;}
    Some(j)
}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
#[derive(Default)]
struct GravityRootSeatWitness{
    moves:Vec<serde_json::Value>,payments:Vec<serde_json::Value>,
    pending:std::collections::BTreeMap<(usize,usize),(usize,u32,u16)>,
}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
thread_local!{
    static GRAVITY_ROOT_SEAT_WITNESS:std::cell::RefCell<Option<GravityRootSeatWitness>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
pub(crate) fn begin_gravity_root_seat_witness(){GRAVITY_ROOT_SEAT_WITNESS.with(|v|assert!(v.borrow_mut().replace(GravityRootSeatWitness::default()).is_none()));}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
pub(crate) fn take_gravity_root_seat_witness()->serde_json::Value{GRAVITY_ROOT_SEAT_WITNESS.with(|v|{
    let a=v.borrow_mut().take().unwrap();
    serde_json::json!({"actualGravitySeats":a.moves,"actualNextNativeDirectPayments":a.payments})
})}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
fn gravity_seat_retire_pending(tick:u32){
    GRAVITY_ROOT_SEAT_WITNESS.with(|v|if let Some(a)=v.borrow_mut().as_mut(){a.pending.retain(|_,v|v.1.saturating_add(8)>=tick);});
}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
fn gravity_seat_next_before(u:&Universe,i:usize,k:usize)->Option<(usize,u32,Cell,Cell,u16)>{
    GRAVITY_ROOT_SEAT_WITNESS.with(|v|{
        let g=v.borrow();let a=g.as_ref()?;let &(owner,t,stamp)=a.pending.get(&(i,k))?;
        if u.simulation_ticks!=t+8||u.cells[k].rb==0||u.birth[i]!=stamp||
            u.life_trial.as_ref()?.positions[i]!=Some(owner){return None;}
        Some((owner,t,u.cells[i],u.cells[k],u.birth[i]))
    })
}
#[cfg(all(test,feature="grass-gravity-isolated-root-seat"))]
fn gravity_seat_next_after(u:&Universe,i:usize,k:usize,v:(usize,u32,Cell,Cell,u16)){
    let(owner,t,a,b,stamp)=v;let c=u.cells[i];let d=u.cells[k];
    let dw=b.rb-d.rb;let dn=b.ra-d.ra;
    assert!(dw<=1&&dn<=1);assert_eq!(c.ra,a.ra);assert_eq!(c.rb,pack(water(a.rb)+dw,nutrient(a.rb)+dn));
    assert_eq!(u.birth[i],stamp);assert_eq!(u.life_trial.as_ref().unwrap().positions[i],Some(owner));
    GRAVITY_ROOT_SEAT_WITNESS.with(|r|if let Some(q)=r.borrow_mut().as_mut(){
        q.pending.remove(&(i,k));
        if dw!=0||dn!=0{q.payments.push(serde_json::json!({
            "owner":owner,"seatTick":t,"tick":u.simulation_ticks,"landing":i,"soil":k,
            "rootBefore":a,"rootAfter":c,"soilBefore":b,"soilAfter":d,
            "soilTemperature":u.temperatures[k],"rootStamp":stamp,"waterPaid":dw,"mineralPaid":dn
        }));}
    });
}
#[cfg(feature="grass-gravity-isolated-root-seat")]
fn fall_isolated_gravity_root(u:&mut Universe,i:usize,w:usize,h:usize)->Option<usize>{
    let j=isolated_gravity_root_site(u,i,w,h)?;let k=j+1;let(x,y)=(i/h,i%h);
    let a=u.cells[i];
    #[cfg(test)]
    let before=(u.cells[j],u.cells[k],u.birth[i],u.temperatures[i],u.temperatures[j],u.temperatures[k],u.simulation_random_state(),
        near(x,y,w,h).iter().map(|q|q.map(|p|u.cells[p].species)).collect::<Vec<_>>(),
        near(x,y+1,w,h).iter().map(|q|q.map(|p|u.cells[p].species)).collect::<Vec<_>>(),
        u.life_trial.as_ref().and_then(|t|t.positions[i]));
    #[cfg(test)] assert!(actual_diagonal_soil_contact(u,i,w,h).is_none());
    super::SandApi{x:x as i32,y:y as i32,universe:u}.move_to(0,1,a,false);
    #[cfg(test)]{
        assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(a.species,a.ra,a.rb));
        assert_eq!((u.cells[i].species,u.birth[i],u.cells[k],u.birth[j]),(Species::Empty,0,before.1,before.2));
        assert_eq!((u.temperatures[i],u.temperatures[j],u.temperatures[k]),(before.4,before.3,before.5));
        assert_eq!(u.simulation_random_state(),before.6);
        if u.life_trial.is_some(){assert!(before.9.is_some(),"actual gravity Plant identity");}
        if let Some(owner)=before.9{
            let t=u.life_trial.as_ref().unwrap();
            assert_eq!((t.positions[i],t.positions[j]),(None,Some(owner)));
            assert_eq!(t.records[owner].species,Species::Plant);assert!(t.records[owner].finish.is_none());
            GRAVITY_ROOT_SEAT_WITNESS.with(|r|if let Some(g)=r.borrow_mut().as_mut(){
                g.pending.insert((j,k),(owner,u.simulation_ticks,before.2));
                g.moves.push(serde_json::json!({
                    "tick":u.simulation_ticks,"owner":owner,"ownerBirth":t.records[owner].birth_tick(),
                    "source":i,"landing":j,"soil":k,"sourceStamp":before.2,"landingStamp":u.birth[j],
                    "sourceBefore":a,"sourceAfter":u.cells[i],"landingBefore":before.0,"landingAfter":u.cells[j],
                    "soilBefore":before.1,"soilAfter":u.cells[k],"sourceTemperature":before.3,
                    "landingTemperatureBefore":before.4,"sourceTemperatureAfter":u.temperatures[i],
                    "landingTemperatureAfter":u.temperatures[j],"soilTemperature":before.5,
                    "sourceCardinalSpecies":before.7,"landingCardinalSpecies":before.8,
                    "actualOldRootFloodUnrooted":true,"actualNoDiagonalContact":true,
                    "actualNoSharedClaimsOrFineOccupancy":true,"rngBefore":before.6,"rngAfter":u.simulation_random_state()
                }));
            });
        }
    }
    #[cfg(not(test))] let _=k;
    Some(j)
}

pub fn transport(u:&mut Universe) {
    let plants:Vec<_>=(0..u.cells.len()).filter(|&i|u.cells[i].species==Species::Plant).collect();
    transport_at(u,&plants);
}
pub(super) fn transport_at(u:&mut Universe,plants:&[usize]) {
    #[cfg(all(test,feature="grass-gravity-isolated-root-seat"))] gravity_seat_retire_pending(u.simulation_ticks);
    let (w,h)=(u.width as usize,u.height as usize);
    // Seed the flood fill with real substrate contacts. Explore only living
    // tissue reachable through face connections; a floating loop cannot keep
    // itself rooted. The reused scratch vectors are not persistent state.
    let mut rooted=std::mem::take(&mut u.rooted_plants);
    let mut queue=std::mem::take(&mut u.root_queue);
    rooted.resize(u.cells.len(),false);
    rooted.fill(false);
    queue.clear();
    for &i in plants {
        let (x,y)=(i/h,i%h);
        let edges=near(x,y,w,h);
        if edges[..3].iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            rooted[i]=true;
            queue.push(i);
        }
    }
    let mut head=0;
    while head<queue.len() {
        let i=queue[head];
        head+=1;
        for j in near(i/h,i%h,w,h).iter().flatten().copied() {
            if u.cells[j].species==Species::Plant&&!rooted[j] {
                rooted[j]=true;
                queue.push(j);
            }
        }
    }
    #[cfg(feature="grass-real-diagonal-soil-root")]
    let mut diagonal_roots=Vec::new();
    #[cfg(feature="grass-real-diagonal-soil-root")]
    if queue.len()!=plants.len(){
        // The original complete face flood above stays authoritative for
        // every already rooted cell. Only an otherwise unrooted real body
        // gains this actual local lower-corner anchor.
        for &i in plants{
            if !rooted[i]{
                if let Some((k,path))=actual_diagonal_soil_contact(u,i,w,h){
                    rooted[i]=true;queue.push(i);diagonal_roots.push((i,k,path));
                }
            }
        }
        while head<queue.len(){
            let i=queue[head];head+=1;
            for j in near(i/h,i%h,w,h).iter().flatten().copied(){
                if u.cells[j].species==Species::Plant&&!rooted[j]{rooted[j]=true;queue.push(j);}
            }
        }
    }
    #[cfg(feature="grass-gravity-isolated-root-seat")]
    if queue.len()!=plants.len(){
        for &i in plants{
            if !rooted[i]&&u.cells[i].species==Species::Plant{
                if let Some(j)=fall_isolated_gravity_root(u,i,w,h){
                    rooted[j]=true;queue.push(j);
                }
            }
        }
    }
    if queue.len()!=plants.len() {
        // Detachment precedes resource delivery and growth. All severed
        // tissue becomes litter together, retaining its water and minerals.
        // New litter cannot support a different fragment in the same step.
        for &i in plants {
            #[cfg(feature="grass-gravity-isolated-root-seat")] if u.cells[i].species!=Species::Plant{continue;}
            if !rooted[i] {die(u,i,Outcome::Detached);}
        }
    }
    let has_roots=!queue.is_empty();
    u.rooted_plants=rooted;
    u.root_queue=queue;
    if !has_roots {return;}
    for &i in plants {
        let (x,y)=(i/h,i%h);
        if u.cells[i].species!=Species::Plant {continue;}
        if y+1<h {move_reserves(u,i,i+1,true);}
        if x+1<w {move_reserves(u,i,i+h,false);}
        for j in near(x,y,w,h).iter().flatten().copied() {
            if u.cells[j].species!=Species::Soil||u.temperatures[j]<=0 {continue;}
            #[cfg(all(test,feature="grass-gravity-isolated-root-seat"))] let gravity_before=gravity_seat_next_before(u,i,j);
            let (mut a,mut b)=(water(u.cells[i].rb),nutrient(u.cells[i].rb));
            if a<MAX_WATER && u.cells[j].rb>0 {u.cells[j].rb-=1;a+=1;}
            else if a<=1&&u.cells[j].rb==0 {
                #[cfg(not(test))]
                let allow=true;
                #[cfg(test)]
                let allow=u.test_root_contiguous_reach;
                // A shallow root can reach one further contiguous moist
                // soil cell. The last unit must not be stranded behind the
                // general capillary gradient; walls and frozen soil stop it.
                if allow {
                    let available=near(j/h,j%h,w,h)[..3].iter().flatten().copied()
                        .filter(|&src|u.cells[src].species==Species::Soil&&u.temperatures[src]>0&&u.cells[src].rb>0)
                        .max_by_key(|&src|u.cells[src].rb);
                    if let Some(src)=available {u.cells[src].rb-=1;a+=1;}
                }
            }
            // Draw a small working reserve instead of stopping at two units, so
            // a shoot can build more than one tissue between root contacts.
            if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 {
                u.cells[j].ra-=1;b+=1;
                u.grass_mineral_flow.record(super::grass_mineral_flow::Event::SoilToReserve);
            }
            u.cells[i].rb=pack(a,b);
            #[cfg(all(test,feature="grass-gravity-isolated-root-seat"))] if let Some(v)=gravity_before{gravity_seat_next_after(u,i,j,v);}
        }
        #[cfg(feature="established-root-secondary-mineral")] established_secondary_root_mineral(u,i,x,y,w,h); #[cfg(feature="grass-root-organic-mineral")] root_organic_mineral::draw(u,i,x,y,w,h);
        #[cfg(feature="grass-root-contiguous-third-mineral")] draw_real_third_root_mineral(u,i,x,y,w,h);
    }
    #[cfg(feature="grass-real-diagonal-soil-root")]
    for(i,k,path)in diagonal_roots{
        // Ordinary rooted plants and the existing actual face uptake have
        // priority. A newly diagonal root can draw only the real remainder.
        if actual_diagonal_soil_contact(u,i,w,h)==Some((k,path)){draw_diagonal_soil_contact(u,i,k,path);}
    }
}
fn fungus_water_source(u:&Universe,j:usize)->bool {
    let c=u.cells[j];
    match c.species {
        Species::Soil=>c.rb>0 && u.temperatures[j]>0,
        Species::Organic=>water(c.ra)>0 && u.temperatures[j]>0,
        Species::Water=>true,
        _=>false,
    }
}

fn fungus_can_colonize_litter(u:&Universe,j:usize)->bool {
    let c=u.cells[j];
    c.species==Species::Organic && u.temperatures[j]>0 && nutrient(c.ra)>0
}

fn fungus_can_digest_litter(u:&Universe,j:usize)->bool {
    let c=u.cells[j];
    c.species==Species::Organic && u.temperatures[j]>0 && c.rb<super::soil::DECAY_DONE
}

/// A wet colony can work at 1–2°C on usable substrate. For the spot report
/// a finished, nutrient-free litter cell provides water but no substrate.
fn fungus_habitat_blocker(u:&Universe,ns:&[Option<usize>;4],stored_water:u8)->u8 {
    let damp=stored_water>0||ns.iter().flatten().copied().any(|j|fungus_water_source(u,j));
    if !damp {return 1;}
    let substrate=ns.iter().flatten().copied().any(|j|
        u.cells[j].species==Species::Wood || fungus_can_colonize_litter(u,j) ||
        fungus_can_digest_litter(u,j));
    if substrate {0}else{6}
}

// A grid unit is large. Stagger whole-unit water losses by leaf position
// and simulation time. A window spans one reduced photosynthesis cycle,
// then a successful vent replenishes enough energy to close it. Rotate
// which leaves are exposed in daylight instead of locking them to night.
const VENT_INTERVAL:usize=701;
pub(super) fn transpiration_window(i:usize,phase:usize)->bool {
    let offset=(i as u32).wrapping_mul(2654435761);
    (phase+(offset>>12) as usize)%VENT_INTERVAL<8
}

// At the last unit of tissue water, reduced gas exchange can cover
// maintenance but cannot keep refilling the entire growth reserve.
const DRY_CEILING:u8=56;
const DRY_MAINTENANCE_STRIDE:usize=8;

fn tissue_hazard(u:&Universe, ns:&[Option<usize>;4], t:i16)->Option<Outcome> {
    if t < -12 || t > 55 {Some(Outcome::Temperature)}
    else if ns.iter().flatten().any(|&j|matches!(u.cells[j].species,Species::Fire|Species::Lava)) {Some(Outcome::Hazard)}
    else {None}
}

#[repr(usize)]
#[derive(Clone,Copy,PartialEq,Eq)]
enum SeedSite { Ready=0, NoBed=1, Dry=2, NoMinerals=3, Temperature=4, Cover=5, Hazard=6, Expired=7 }

#[inline]
fn grass_seed_site(u:&Universe,i:usize,y:usize,suitable:bool,visible:bool)->SeedSite {
    if !suitable {return SeedSite::Temperature;}
    if y+1>=u.height as usize {return SeedSite::NoBed;}
    match super::sprout::cover_blocker(u,i,y) {
        0=>{},4=>return SeedSite::Temperature,_=>return SeedSite::Cover,
    }
    let j=i+1;
    let bed=u.cells[j];
    let (stored,minerals)=match bed.species {
        Species::Soil => (bed.rb,bed.ra),
        Species::Organic => (water(bed.ra),nutrient(bed.ra)),
        _=>return SeedSite::NoBed,
    };
    // A visible real seed can use its own carried water on nutrient-bearing
    // dry soil if it has the same actual open overhead as the proven
    // independent grain path. Constrain this extra route to the actual last
    // available dry-bed mineral, where existing physical survival is proven.
    // Zero still reaches the separate NoMinerals diagnosis below; never
    // makes a germination possible. No water is manufactured from dry soil.
    // Other stock wet
    // germination and its true payment remain identical.
    #[cfg(feature="carried-visible-seed")]
    let carried=stored==0&&visible&&bed.species==Species::Soil&&minerals<=1&&water(u.cells[i].rb)>0&&y>0&&
        matches!(u.cells[i-1].species,Species::Empty|Species::Gas|Species::Steam|Species::Cloud);
    #[cfg(not(feature="carried-visible-seed"))]
    let carried={let _=visible;false};
    if u.temperatures[j]<=0 {SeedSite::Temperature}
    else if stored==0&&!carried {SeedSite::Dry}
    else if minerals==0 {SeedSite::NoMinerals}
    else {SeedSite::Ready}
}

/// The current visible seed's gate. Match the plant pass: hard danger,
/// existing age expiry, and the ordinary direct seed bed gate, in that order.
/// Read-only and deliberately makes no random germination draw.
fn visible_grass_seed_condition(u:&Universe,i:usize)->SeedSite {
    let h=u.height as usize;
    let (x,y)=(i/h,i%h);
    let t=u.temperatures[i];
    match tissue_hazard(u,&near(x,y,u.width as usize,h),t) {
        Some(Outcome::Hazard)=>SeedSite::Hazard,
        Some(_)=>SeedSite::Temperature,
        None if matches!(lifecycle::stage_at(u,i),Stage::Expired)=>SeedSite::Expired,
        None=>grass_seed_site(u,i,y,(TEMP_MIN..=TEMP_MAX).contains(&t),true),
    }
}

/// Read-only look at the actual current seed-site gates. A ready site is
/// permission to try the ordinary germination draw, never a prediction.
pub(super) fn visible_seed_conditions(u:&Universe)->[u32;8] {
    let mut report=[0;8];
    for (i,c) in u.cells.iter().enumerate(){
        if c.species==Species::Seed {
            report[visible_grass_seed_condition(u,i) as usize]+=1;
        }
    }
    report
}

/// One unsigned byte per position, in native x-major order. Zero means
/// there is no visible seed at this location. The other values are the
/// existing deterministic first blockers (or ready), plus one.
pub(super) fn visible_seed_condition_map(u:&Universe)->Vec<u8> {
    u.cells.iter().enumerate().map(|(i,c)| {
        if c.species==Species::Seed {visible_grass_seed_condition(u,i) as u8+1} else {0}
    }).collect()
}

// At the next genuinely admitted ripe head, a pre-existing seed may descend
// through a contiguous air chute. The first physical bed must still have a
// real mineral left after the old seed's ordinary one-unit germination payment.
#[cfg(feature="fertile-crown-seed")]
fn ripe_head_chute(u:&Universe,src:usize,dx:i32)->Option<(usize,usize)> {
    use Species::*;
    let h=u.height as usize;let x=src/h;let sx=x.checked_add_signed(dx as isize)?;
    if sx>=u.width as usize{return None;}
    let j=sx*h+src%h;if u.cells[j].species!=Empty{return None;}
    let(mut k,limit)=(j,(sx+1)*h);
    while k<limit&&u.cells[k].species==Empty {
        if u.shared_bed.has_claim(k){return None;}
        k+=1;
    }
    if k>=limit||k<j+2||u.shared_bed.has_claim(k){return None;}
    let bed=u.cells[k];let wet=match bed.species {
        Soil=>bed.ra>0&&bed.rb>0,
        Organic=>water(bed.ra)>0&&nutrient(bed.ra)>0,
        _=>false,
    };
    let warm=|t:i16|(TEMP_MIN..=TEMP_MAX).contains(&t);
    (wet&&warm(u.temperatures[k-1])&&warm(u.temperatures[k])).then_some((j,k))
}
#[cfg(feature="fertile-crown-seed")]
fn ripe_head_open(u:&mut Universe,i:usize,x:usize)->bool {
    use Species::*;let src=i-1;let cap=u.cells[src];
    if matches!(cap.species,Empty|Steam|Cloud|Gas){return true;}
    if cap.species!=Seed{return false;}
    let cap_age=lifecycle::age(u.simulation_ticks,u.birth[src]);
    if cap_age==0||
        [i,src,i+1].iter().any(|&j|u.shared_bed.has_claim(j)){return false;}
    let sign=if (x+(u.simulation_ticks/8)as usize)%2==0{1}else{-1};
    let Some((dx,(_gap,bed)))=[sign,-sign].iter().copied().find_map(|dx|ripe_head_chute(u,src,dx).map(|g|(dx,g)))else{return false;};
    // Keep the original physical route order. After the ordinary one-unit
    // germination debit, a growing plant needs real mineral in its direct root
    // contacts. Prefer the first bed's remainder, but also admit a last unit
    // when the real landing cell has adjacent warm nutrient-bearing Soil.
    // Existing transport, not this guard, performs the actual later debit.
    let soil=u.cells[bed];let mineral=if soil.species==Soil{soil.ra}else{nutrient(soil.ra)};
    let h=u.height as usize;
    let side=if mineral>=2 {None}else{
        near((bed-1)/h,(bed-1)%h,u.width as usize,h)[1..3].iter().flatten().copied()
            .find(|&j|u.cells[j].species==Soil&&u.cells[j].ra>0&&u.temperatures[j]>0)
    };
    // Only a fully hydrated young cap can afford to wait for ordinary
    // movement first. A cap below its existing water capacity can use a
    // fertile chute now. Ordinary seed movement and germination are unchanged.
    if (mineral<2&&side.is_none())||
        (cfg!(feature="fertile-crown-seed-saturated-wait")&&water(cap.rb)>=MAX_WATER&&cap_age<4){return false;}
    #[cfg(test)] actual_crown02::before(u,i,src,_gap,bed,side);
    let y=(src%u.height as usize)as i32;
    super::SandApi{x:x as i32,y,universe:u}.move_to(dx,0,cap,false);
    true
}

// A visible germination has already paid the litter's actual remaining
// water and mineral. If that thin spent layer rests directly on firm soil,
// the same new hydrated seedling can occupy the former litter cell instead of losing
// support when the loose empty litter falls. Keep the litter and heat intact.
#[cfg(feature="firm-visible-root-seat-hydrated")]
fn seat_paid_visible_seedling(u:&mut Universe,i:usize,y:usize)->bool {
    let h=u.height as usize;
    if y+2>=h||u.cells[i].species!=Species::Plant||
        u.cells[i+1].species!=Species::Organic||u.cells[i+1].ra!=0||
        water(u.cells[i].rb)<MAX_WATER/2||u.shared_bed.has_claim(i)||u.shared_bed.has_claim(i+1){return false;}
    // This separate factor keeps the prior firm Soil destination and only
    // avoids moving a newly water-poor shoot. Ordinary paid germination lives
    // on its existing physical site; no new Organic destination is admitted.
    if u.cells[i+2].species!=Species::Soil{return false;}
    // A visible shoot must keep a real lateral emergence/food opening;
    // never create a sealed living shoot or move it next to actual fire.
    let x=i/h;let adjacent=near(x,y+1,u.width as usize,h);
    if !adjacent[1..=2].iter().flatten().any(|&j|u.cells[j].species==Species::Empty)||
        tissue_hazard(u,&adjacent,u.temperatures[i]).is_some(){return false;}
    let source=u.cells[i];
    super::SandApi{x:x as i32,y:y as i32,universe:u}.move_to(0,1,source,true);
    true
}

pub fn step_cell(u:&mut Universe,x:usize,y:usize,light:u8) {
    step_cell_impl(u,x,y,light,true);
}
pub(super) fn step_parked_seed(u:&mut Universe,x:usize,y:usize) {
    step_cell_impl(u,x,y,0,false);
}
fn step_cell_impl(u:&mut Universe,x:usize,y:usize,light:u8,observe_direct:bool) {
    let (w,h)=(u.width as usize,u.height as usize);
    let i=x*h+y;
    let c=u.cells[i];
    // The ecology step runs once every eight ticks, so any periodic rule has
    // to be phased on the step counter; `simulation_ticks % 4` would never
    // fire because the tick count advances in eights.
    let phase=(u.simulation_ticks/8) as usize;
    // New offspring must not grow again in the same ecology step.
    if u.marks.skip(i,c.clock,u.generation) {return;}
    let ns=near(x,y,w,h);
    let t=u.temperatures[i];
    if let Some(reason)=tissue_hazard(u,&ns,t){die(u,i,reason);return;}
    let suitable=t>=TEMP_MIN&&t<=TEMP_MAX;
    let generous=u.generous_ecology();
    match c.species {
        Species::Seed=>{
            lifecycle::ensure(u,i);
            if matches!(lifecycle::stage_at(u,i),Stage::Expired) {die(u,i,Outcome::Expired);return;}
            // Seeds are dormant rather than consuming reserves in dry ground.
            // Nutrients must be available directly below, with actual soil/litter
            // water or a visible open seed carrying its own water. Germination is staggered so
            // a small watering only sprouts part of the seed bank.
            if grass_seed_site(u,i,y,suitable,observe_direct)==SeedSite::Ready&&
                u.rng.gen_range(0..if generous{2}else{4})==0 {
                let j=i+1;
                // Loaded seeds may already carry the maximum legal
                // reserves. Leave any excess in the bed.
                #[cfg(feature="carried-visible-seed")]
                let dw={let stored=if u.cells[j].species==Species::Soil{u.cells[j].rb}else{water(u.cells[j].ra)};u8::from(water(c.rb)<MAX_WATER&&stored>0)};
                #[cfg(not(feature="carried-visible-seed"))]
                let dw=u8::from(water(c.rb)<MAX_WATER);
                let dn=u8::from(nutrient(c.rb)<MAX_RESERVE);
                #[cfg(feature="firm-visible-root-seat-hydrated")]
                let paid_litter=dw==1&&dn==1&&u.cells[j].species==Species::Organic;
                if u.cells[j].species==Species::Soil {
                    u.cells[j].rb-=dw;u.cells[j].ra-=dn;
                } else {
                    let p=u.cells[j].ra;
                    u.cells[j].ra=pack(water(p)-dw,nutrient(p)-dn);
                }
                #[cfg(test)]
                super::lifetime::germinate(u,i,None);
                lifecycle::born(u,i);
                u.cells[i]=new_cell(Species::Plant,55,pack(water(c.rb)+dw,nutrient(c.rb)+dn),u.generation.wrapping_add(1));
                if observe_direct {
                    u.grass_observation.record(u.simulation_ticks,false);
                    #[cfg(feature="firm-visible-root-seat-hydrated")]
                    if paid_litter {seat_paid_visible_seedling(u,i,y);}
                }
            }
        },
        Species::Plant=>{
            lifecycle::ensure(u,i);
            let stage=lifecycle::stage_at(u,i);
            if matches!(stage,Stage::Expired) {die(u,i,Outcome::Expired);return;}
            let (mut a,mut n)=(water(c.rb),nutrient(c.rb));
            let season=super::climate::season_at(u.simulation_ticks);
            // Cold, non-lethal weather triggers dormancy instead of a fixed
            // winter death date. Maintenance drops sharply, then photosynthesis
            // and growth resume as soon as spring warmth and light return.
            // A mild winter can still trigger germination. Newly emerged
            // shoots cannot conserve energy as well as established grass.
            let cold_dormant=t<TEMP_MIN;
            // Dark hours use a reduced respiration rate so a healthy plant
            // can survive a night; shade during daytime is still costly.
            // "Dark" means below the photosynthesis threshold, which covers
            // dusk and dawn instead of only the fully dark half-cycle.
            let lit=light>=LIGHT_MIN;
            let maintenance=if cold_dormant && !matches!(stage,Stage::Young) {
                #[cfg(feature="hydrated-mature-cold-rest")] {if generous&&a>0&&matches!(stage,Stage::Mature) {u8::from(phase%((super::climate::DAY_TICKS/8)as usize)==0)}else{lifecycle::dormant_cost(&stage,phase as u32)}} #[cfg(not(feature="hydrated-mature-cold-rest"))] {lifecycle::dormant_cost(&stage,phase as u32)}
            } else {
                let cost=if cold_dormant {u8::from(phase%32==0)}
                    else if !suitable {4}
                    else if lit {1}
                    else {u8::from(phase%40==0)};
                cost+u8::from(lit&&matches!(stage,Stage::Old))
            };
            #[cfg(test)]
            let maintenance=if lit&&suitable&&phase%u.test_plant_day_cost_stride.max(1)!=0 {0}else{maintenance};

            // Young/adult shoots can wait for rain without growing for free.
            // Dormant grass still consumes reserve and extreme heat kills it.
            let maintenance=if generous&&lit&&suitable&&a==0&&c.ra<=36
                &&!matches!(stage,Stage::Old) {if (phase+i)%DRY_MAINTENANCE_STRIDE==0{1}else{0}}
                else{maintenance};
            let mut e=c.ra.min(100).saturating_sub(maintenance);
            // Autumn leaf fall is cued by short days and mature tissue, not by
            // a calendar colour filter. Dead tissue becomes litter and keeps
            // its water and minerals for the decomposer loop.
            if season==super::climate::Season::Autumn&&super::climate::daylight(u.simulation_ticks)<55&&
                e>=70&&phase%240==0&&u.rng.gen_range(0..16)==0 {
                die(u,i,Outcome::LeafFall);return;
            }
            // Photosynthesis draws on sunlight and real absorbed water.
            // Transpiration creates exactly one cool-vapor particle per unit.
            if suitable&&light>=LIGHT_MIN&&e<=76 {
                if a>0 {
                    let vent=if transpiration_window(i,phase) {
                        around(x,y,w,h).iter().flatten().copied()
                            .find(|&j|u.cells[j].species==Species::Empty)
                            .or_else(||super::climate::outlet(u,i,y))
                    } else {None};
                    if let Some(j)=vent {
                        a-=1;e=(e+24).min(100);
                        u.cells[j]=new_cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                    } else {
                        // Closed stomata or no vent: no water is
                        // spent and carbon gain is reduced rather than zero.
                        // This keeps a crowded clump from dying of an
                        // algorithmic lack of adjacent air.
                        let ceiling=if a==1 {DRY_CEILING}else{100};
                        if e<ceiling { e=(e+8).min(ceiling); }
                    }
                }
            }
            if e==0 {die(u,i,Outcome::Exhausted);return;}
            // A separate research-only half-phase between two previous
            // opportunities on the SAME admitted day. Only an existing
            // strong real paid four-grain packet can use this extra window:
            // no cap chute motion and no ordinary coarse seed fallback.
            // Original terminal, photosynthesis, normal age and payment
            // paths below remain byte-for-byte unchanged.
            #[cfg(feature="physical-quarter-strong-half-phase")]
            if suitable&&lit&&(matches!(stage,Stage::Mature)||(cfg!(feature="old-terminal-paid-seed")&&matches!(stage,Stage::Old)))&&
                e>=76&&a>=2&&n==0&&y>0&&y+1<h&&u.cells[i+1].species==Species::Plant&&
                !quarter_bridge::blocks_terminal(u,i-1)&&
                (x+(u.simulation_ticks/super::climate::DAY_TICKS)as usize)%4==0&&
                (phase+x*13)%(if generous{96}else{192})==(if generous{48}else{96})&&
                matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas)&&
                quarter_bridge::offer(u,i,a,n,e){return;}
            // A ripe terminal shoot can set seed in place. Waiting for an
            // empty neighboring cell AND spare minerals prevented dense
            // meadows from ever renewing. Leave the stalk rooted below.
            if suitable && lit && (matches!(stage,Stage::Mature)||(cfg!(feature="old-terminal-paid-seed")&&matches!(stage,Stage::Old))) && e>=12 && y>0 && y+1<h &&
                u.cells[i+1].species==Species::Plant &&
                { #[cfg(any(test,feature="physical-quarter-bank-runtime"))] { !quarter_bridge::blocks_terminal(u,i-1) } #[cfg(not(any(test,feature="physical-quarter-bank-runtime")))] { true } } &&
                {
                    #[cfg(not(feature="fertile-crown-seed"))]
                    {
                        matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas) &&
                        (x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0
                    }
                    #[cfg(feature="fertile-crown-seed")]
                    {
                        (x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0 && ripe_head_open(u,i,x)
                    }
                } {
                #[cfg(any(test,feature="physical-quarter-bank-runtime"))]
                if quarter_bridge::offer(u,i,a,n,e) {return;}
                #[cfg(all(test,feature="old-terminal-paid-seed"))] if matches!(stage,Stage::Old){actual_old_terminal02::before(u,i,e,a,n);}
                #[cfg(test)]
                super::lifetime::seed_head(u,i);
                lifecycle::born(u,i);
                u.cells[i]=new_cell(Species::Seed,e.min(30),pack(a,n),u.generation.wrapping_add(1));
                u.grass_seed_birth_observation.record(u.simulation_ticks,false);
                #[cfg(all(test,feature="fertile-crown-seed"))] actual_crown02::settled(u,i,e,a,n);
                #[cfg(all(test,feature="old-terminal-paid-seed"))] if matches!(stage,Stage::Old){actual_old_terminal02::after(u,i);}
                return;
            }
            if suitable && matches!(stage,Stage::Young) && super::sprout::extend(u,i,y,&mut a,&mut n,&mut e) {
                u.cells[i].ra=e;u.cells[i].rb=pack(a,n);return;
            }
            if suitable&&light>=LIGHT_MIN&&e>=65&&n>0&&u.rng.gen_range(0..if generous{u.growth_interval(3)}else{6})==0 {
                // Grow upward first, then branch into an unoccupied side.
                let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|{
                    if u.cells[j].species!=Species::Empty{return false;}
                    #[cfg(any(test,feature="physical-quarter-bank-runtime"))] if quarter_bridge::blocks_whole(u,j){return false;}
                    true
                });
                if let Some(j)=target {
                    // Some mature shoots disperse seeds instead of a branch.
                    // Short autumn days favour seed production over new shoots.
                    let seed_chance=(if generous {if season==super::climate::Season::Autumn{1}else{2}}else if season==super::climate::Season::Autumn{2}else{4})
                        * if matches!(stage,Stage::Old){2}else{1};
                    let mature=matches!(stage,Stage::Mature|Stage::Old);
                    let species=if mature&&e>=(if generous{77}else{85})&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};
                    // The original native decision has ALREADY selected a
                    // genuine Seed. One actual maternal reserve mineral,
                    // one water and 48 E can fund four smaller bodies in
                    // the same real empty destination without sacrificing
                    // the mature source. If any extra guard fails, the
                    // original ordinary branch, RNG and payment continue.
                    #[cfg(feature="physical-quarter-reserve-branch-packet")]
                    if species==Species::Seed&&quarter_bridge::offer_reserve_branch(u,i,j,a,n,e){
                        u.grass_mineral_flow.record(super::grass_mineral_flow::Event::ReserveToSeed);
                        return;
                    }
                    n-=1;e-=30;
                    // The new shoot carries one unit of the parent's water so
                    // it does not start out already desiccated.
                    let mut w=0;
                    if a>0 {a-=1;w=1;}
                    // Shoots share the founder's age. Only a new seed
                    // begins a distinct cohort; growing a branch is not rejuvenation.
                    #[cfg(test)]
                    super::lifetime::grow(u,i,j,species,species==Species::Seed);
                    #[cfg(feature="physical-plant-operation-links")] if species==Species::Plant {u.plant_links.grown(i,j);}
                    if species==Species::Plant {u.birth[j]=u.birth[i];} else {lifecycle::born(u,j);}
                    u.marks.write(j);
                    u.cells[j]=new_cell(species,30,pack(w,0),u.generation.wrapping_add(1));
                    u.temperatures[j]=t;
                    if species==Species::Seed {
                        u.grass_mineral_flow.record(super::grass_mineral_flow::Event::ReserveToSeed);
                        u.grass_seed_birth_observation.record(u.simulation_ticks,true);
                    } else {
                        u.grass_mineral_flow.record(super::grass_mineral_flow::Event::ReserveToTissue);
                    }
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);
        },
        Species::Fungus=>{
            lifecycle::ensure(u,i);
            let stage=lifecycle::stage_at(u,i);
            if matches!(stage,Stage::Expired) {die(u,i,Outcome::Expired);return;}
            // Decomposers hold their own reserves like any living cell:
            // rb is water:4 | stored minerals:4. Damp soil nearby is not
            // moisture by itself -- a real unit has to be absorbed, so dry
            // ground cannot feed a colony for free.
            let (mut wt,mut nt)=(water(c.rb),nutrient(c.rb));
            let suitable=suitable||((1..TEMP_MIN).contains(&t)&&fungus_habitat_blocker(u,&ns,wt)==0);
            if suitable&&wt<MAX_WATER&&(phase+i)%2==0 {
                // Damp substrate means damp: soil pore water, the moisture in
                // litter, or a puddle edge. The unit is taken from that cell, so
                // no water appears from nowhere.
                if let Some(j)=ns.iter().flatten().copied().find(|&j|fungus_water_source(u,j)) {
                    match u.cells[j].species {
                        Species::Soil=>{u.cells[j].rb-=1;}
                        Species::Organic=>{let p=u.cells[j].ra;u.cells[j].ra=pack(water(p)-1,nutrient(p));}
                        _=>{u.cells[j]=super::EMPTY_CELL;u.temperatures[j]=super::thermal::AMBIENT;}
                    }
                    wt+=1;
                }
            }
            // Active mycelium respires every step. A dry or chilled colony goes
            // dormant and burns stored energy slowly, so drought kills it over
            // time instead of either pausing it forever or ignoring water.
            let active=suitable&&wt>0;
            let cost=if !suitable {
                if t<=TEMP_MIN {if (phase+i)%64==0 {1}else{0}}else{2}
            } else if active {if !generous||(phase+i)%2==0 {1}else{0}}
                else if (phase+i)%(if generous{48}else{24})==0 {1} else {0};
            let maintenance=cost+if active&&matches!(stage,Stage::Old){1}else{0};
            let mut e=c.ra.min(100).saturating_sub(maintenance);
            if active {
                // Slow transpiration: mycelium loses moisture to the air, so a
                // colony only keeps working where the ground can replace it.
                // The unit becomes vapor rather than disappearing.
                if wt>1&&u.rng.gen_range(0..24)==0 {
                    if let Some(j)=around(x,y,w,h).iter().flatten().copied()
                        .find(|&j|u.cells[j].species==Species::Empty) {
                        wt-=1;
                        u.cells[j]=new_cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                    }
                }
                // Digestion: the log cell becomes litter, which is the only
                // route by which its minerals can re-enter the soil. The
                // colony gains usable energy from the breakdown; the four
                // mineral units stay in the litter, so nothing is duplicated.
                if u.rng.gen_range(0..8)==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Wood) {
                        // The unit of water the colony spent ends up in the
                        // fresh litter, so the water budget stays closed and
                        // the next generation finds a damp substrate.
                        let lw=if wt>0 {wt-=1;1}else{0};
                        u.cells[j]=new_cell(Species::Organic,pack(lw,4),0,u.generation.wrapping_add(1));
                        u.temperatures[j]=t;e=(e+26).min(100);
                    }
                }
                // Colonising litter inherits its water and minerals, so the
                // substrate is used up rather than multiplied. Hyphae need a
                // full reserve of vigour to build a new cell, which is what
                // limits expansion once the litter is gone.
                if e>=45&&wt>=1&&u.rng.gen_range(0..if generous{4}else{8})==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|fungus_can_colonize_litter(u,j)) {
                        let p=u.cells[j].ra;
                        let (cw,cn)=(water(p),nutrient(p));
                        // The already eligible existing litter is used once.
                        // Opt-in independent daughters receive 10 more actual
                        // energy paid by the mature parent (post-pay >=35E).
                        // Combined energy and real W/N are unchanged.
                        #[cfg(feature="paid-fungal-litter-daughter")]
                        let independent=matches!(stage,Stage::Mature)&&e>=55;
                        #[cfg(not(feature="paid-fungal-litter-daughter"))]
                        let independent=false;
                        // Opt in separately: the already admitted mature daughter
                        // receives eight more real E only if the parent still pays
                        // from its own reserve and retains the original 35E and W.
                        #[cfg(feature="paid-fungal-litter-daughter-extra-energy")]
                        let extra=if independent&&e>=63&&wt>u8::from(cw==0){8}else{0};
                        #[cfg(not(feature="paid-fungal-litter-daughter-extra-energy"))]
                        let extra=0;
                        let cost=if independent{20+extra}else{10};let child_e=if independent{30+extra}else{20};
                        if cw==0 {wt-=1;}
                        // Ordinary vegetative tissue keeps its actual colony age.
                        #[cfg(test)]
                        super::lifetime::grow(u,i,j,Species::Fungus,independent);
                        if independent{lifecycle::born(u,j);}else{u.birth[j]=u.birth[i];}
                        u.marks.write(j);
                        u.cells[j]=new_cell(Species::Fungus,child_e,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));
                        u.temperatures[j]=t;e-=cost;
                    }
                }
                // Slow in-place digestion advances decay without removing the
                // litter outright: a colony does not swallow the floor at once
                // and the minerals still return to the soil.
                if u.rng.gen_range(0..4)==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|fungus_can_digest_litter(u,j)) {
                        // Damp litter is digested in place: the cell stays where
                        // it is and slowly turns to soil, while the colony gains
                        // a steady trickle of energy. Digestion recycles its own
                        // moisture, so this does not drain the ground.
                        u.cells[j].rb=(u.cells[j].rb+4).min(super::soil::DECAY_DONE);
                        e=(e+8).min(100);
                    }
                }
                // Hyphae can also extend onto nearby open ground. Only
                // mature tissue establishes an independent cohort there;
                // young/old vegetative growth inherits the colony's age.
                if e>=(if generous{68}else{80})&&nt>0&&wt>=2&&u.rng.gen_range(0..if generous{u.brood_interval(6)}else{16})==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|
                        u.cells[j].species==Species::Empty&&j%h+1<h&&solid(u.cells[j+1].species)) {
                        wt-=1;nt-=1;e-=20;
                        #[cfg(test)]
                        super::lifetime::grow(u,i,j,Species::Fungus,matches!(stage,Stage::Mature));
                        if matches!(stage,Stage::Mature){lifecycle::born(u,j);}else{u.birth[j]=u.birth[i];}
                        u.marks.write(j);
                        u.cells[j]=new_cell(Species::Fungus,30,pack(1,0),u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                    }
                }
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(wt,nt);
            if e==0 {die(u,i,Outcome::Exhausted);}
        },_=>{}
    }
}

/// Why a living cell here cannot grow. 0 means no blocker is detetected:
/// 1 dry soil, 2 no nutrients, 3 not enough light, 4 unsuitable temperature,
/// 5 no germination bed, 6 no decomposable substrate, 7 deep burial,
/// 8 adjacent fire/lava and 9 expiry for ordinary grass seeds. Shares every
/// threshold with `step_cell` so the panel cannot give advice that contradicts
/// the simulation.
pub fn blocker(u:&Universe,x:usize,y:usize,light:u8)->u8 {
    let (w,h)=(u.width as usize,u.height as usize);
    if x>=w||y>=h {return 5;}
    let i=x*h+y;
    let c=u.cells[i];
    let t=u.temperatures[i];
    if c.species==Species::Seed {
        return match visible_grass_seed_condition(u,i) {
            SeedSite::Ready=>0, SeedSite::Dry=>1, SeedSite::NoMinerals=>2,
            SeedSite::Temperature=>4, SeedSite::NoBed=>5, SeedSite::Cover=>7,
            SeedSite::Hazard=>8, SeedSite::Expired=>9,
        };
    }
    if c.species==Species::TreeSeed {
        // Share the actual tree germination checks rather than reporting
        // that bare/dry ground is suitable for an acorn.
        if !super::woodland::germination_temp(t) {return 4;}
        let blocked=super::sprout::cover_blocker(u,i,y);
        if blocked!=0 {return blocked;}
        if y+1>=h||u.cells[i+1].species!=Species::Soil {return 5;}
        if u.temperatures[i+1]<=0 {return 4;}
        if u.cells[i+1].rb==0 {return 1;}
        if u.cells[i+1].ra==0 {return 2;}
        return 0;
    }
    if c.species==Species::Fungus&&(1..TEMP_MIN).contains(&t) {
        return fungus_habitat_blocker(u,&near(x,y,w,h),water(c.rb));
    }
    if t<TEMP_MIN||t>TEMP_MAX {return 4;}
    match c.species {
        Species::Plant=>{
            if light<LIGHT_MIN {return 3;}
            let soil_food=near(x,y,w,h).iter().flatten().any(|&j|
                u.cells[j].species==Species::Soil&&u.cells[j].ra>0&&u.temperatures[j]>0);
            if water(c.rb)==0&&grass_root_water(u,x,y)<=0 {return 1;}
            if nutrient(c.rb)==0&&!soil_food {return 2;}
            0
        },
        Species::Fungus=>fungus_habitat_blocker(u,&near(x,y,w,h),water(c.rb)),
        _=>0
    }
}

#[cfg(test)]
mod tests {    use super::*;
    fn totals(u:&Universe)->(usize,usize) {
        u.cells.iter().fold((0,0),|(w,n),c|match c.species {
            Species::Water|Species::Ice|Species::Steam|Species::Cloud=>(w+1,n),
            Species::Soil=>(w+c.rb as usize,n+c.ra as usize),
            Species::Plant|Species::Seed|Species::Fungus=>(w+water(c.rb)as usize,n+1+nutrient(c.rb)as usize),
            Species::Organic=>(w+water(c.ra)as usize,n+nutrient(c.ra)as usize),
            _=>(w,n)
        })
    }
    #[test]
    fn warm_fungus_distinguishes_water_from_usable_litter() {
        let finished=super::super::soil::DECAY_DONE;
        for (reserve,kind,temp,resources,decay,expected,colonize,digest) in [
            (0,Species::Organic,12,pack(1,0),finished,6,false,false),
            (0,Species::Organic,12,pack(1,0),finished-1,0,false,true),
            (0,Species::Organic,12,pack(1,1),finished,0,true,false),
            (1,Species::Organic,0,pack(1,1),finished-1,6,false,false),
            (0,Species::Organic,12,pack(0,1),finished-1,1,true,true),
            (1,Species::Wood,12,0,0,0,false,false),
            (1,Species::Water,12,0,0,6,false,false),
        ] {
            let mut u=Universe::new(5,5);
            let i=2*5+2;let j=i+1;
            u.cells[i]=new_cell(Species::Fungus,60,pack(reserve,0),0);
            u.temperatures[i]=12;
            u.cells[j]=new_cell(kind,resources,decay,0);
            u.temperatures[j]=temp;
            assert_eq!(fungus_can_colonize_litter(&u,j),colonize);
            assert_eq!(fungus_can_digest_litter(&u,j),digest);
            assert_eq!(u.spot_report(2,2)[8],expected,"kind {kind:?}, decay {decay}, resources {resources}");
        }
    }

    #[test]
    fn mild_cold_fungus_readout_matches_real_activity_without_creating_resources(){
        for (t,reserve,adjacent,adj_temp,adj_resources,decay,expected,active) in [
            (1,1,Species::Wood,1,0,0,0,true),
            (2,0,Species::Organic,1,pack(1,2),0,0,true),
            (1,1,Species::Organic,1,pack(0,2),super::super::soil::DECAY_DONE,0,true),
            (1,1,Species::Organic,1,0,super::super::soil::DECAY_DONE,6,false),
            (2,1,Species::Organic,0,pack(1,1),0,6,false),
            (1,1,Species::Empty,1,0,0,6,false),
            (1,0,Species::Wood,1,0,0,1,false),
            (0,1,Species::Wood,1,0,0,4,false),
            (4,1,Species::Wood,4,0,0,0,true),
            (-15,1,Species::Wood,1,0,0,4,false),
        ] {
            let mut u=Universe::new(5,5);
            let i=2*5+2;let j=i+1;
            u.cells[i]=new_cell(Species::Fungus,18,pack(reserve,0),0);
            u.temperatures[i]=t;
            u.cells[j]=new_cell(adjacent,adj_resources,decay,0);
            u.temperatures[j]=adj_temp;
            u.generation=u.generation.wrapping_add(2);
            assert_eq!(u.spot_report(2,2)[8],expected);
            let before=u.ecology_stats()[25..=26].to_vec();
            let rng=u.simulation_random_state();
            step_cell(&mut u,2,2,100);
            assert_eq!(u.simulation_random_state()!=rng,active,"temperature {t}, expected blocker {expected}");
            assert_eq!(u.cells[i].species==Species::Fungus,t >= -12);
            assert_eq!(u.ecology_stats()[25..=26],before);
        }
    }

    #[test]
    fn severed_branch_returns_reserves_while_the_rooted_plant_survives(){
        let mut u=Universe::new(7,7);
        let idx=|x:usize,y:usize|x*7+y;
        let root=idx(2,4);
        let joint=idx(2,3);
        let detached=[idx(2,2),idx(3,2),idx(3,1),idx(2,1)];
        u.cells[idx(2,5)]=new_cell(Species::Soil,5,2,0);
        for i in [root,joint].iter().copied().chain(detached.iter().copied()){
            u.cells[i]=new_cell(Species::Plant,80,pack(2,3),0);
        }
        transport(&mut u);
        assert!(detached.iter().all(|&i|u.cells[i].species==Species::Plant));
        u.cells[joint]=super::super::EMPTY_CELL; // explicit edit is outside the natural ledger
        let after_cut=totals(&u);
        transport(&mut u);
        assert_eq!(u.cells[root].species,Species::Plant);
        assert!(detached.iter().all(|&i|u.cells[i].species==Species::Organic));
        assert_eq!(totals(&u),after_cut);
    }

    #[test]
    fn diagonal_contact_and_floating_loops_cannot_anchor_plant_tissue(){
        let mut u=Universe::new(4,4);
        u.cells[2]=new_cell(Species::Soil,12,6,0);
        for i in [4,5,8,9] {u.cells[i]=new_cell(Species::Plant,92,pack(2,4),0);}
        let before=totals(&u);
        transport(&mut u);
        assert!([4,5,8,9].iter().all(|&i|u.cells[i].species==Species::Organic));
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn tree_seed_diagnosis_tracks_its_real_germination_bed() {
        let mut u=Universe::new(3,4);
        let i=5;
        u.cells[i]=new_cell(Species::TreeSeed,30,0,0);
        assert_eq!(blocker(&u,1,1,100),5);
        u.cells[i+1]=new_cell(Species::Soil,5,0,0);
        assert_eq!(blocker(&u,1,1,100),1);
        u.cells[i+1].rb=2;
        u.temperatures[i+1]=0;
        assert_eq!(blocker(&u,1,1,100),4);
        u.temperatures[i+1]=15;
        assert_eq!(blocker(&u,1,1,100),0);
    }

    #[test]
    fn healthy_plant_survives_dark_half_cycle(){
        let mut u=Universe::new(1,1);
        u.cells[0]=new_cell(Species::Plant,90,0,0);
        for t in (2400..=7200).step_by(8) {
            u.restore_simulation_ticks(t);
            u.generation=u.generation.wrapping_add(2);
            step_cell(&mut u,0,0,0);
        }
        assert_eq!(u.cells[0].species,Species::Plant);
        assert!(u.cells[0].ra>=50 && u.cells[0].ra<90);
    }

    #[test]
    fn cold_dormant_plant_survives_and_recovers_when_warm(){
        let mut u=Universe::new(1,1);
        u.cells[0]=new_cell(Species::Plant,80,pack(2,1),0);
        u.temperatures[0]=0;
        let winter=3*super::super::climate::DAYS_PER_SEASON*super::super::climate::DAY_TICKS;
        for step in 0..64 {
            u.restore_simulation_ticks(winter+step*8);
            u.generation=u.generation.wrapping_add(2);
            step_cell(&mut u,0,0,100);
        }
        assert_eq!(u.cells[0].species,Species::Plant,"cold dormancy killed the plant");
        assert!(u.cells[0].ra>=70,"dormant maintenance was too expensive: {}",u.cells[0].ra);
        u.cells[0].ra=70;
        u.temperatures[0]=20;
        // Advance from this winter to the next spring. Jumping backward to
        // year zero leaves an already-grown plant with a future birth stamp.
        u.restore_simulation_ticks(super::super::climate::YEAR_TICKS);
        u.generation=u.generation.wrapping_add(2);
        step_cell(&mut u,0,0,100);
        assert_eq!(u.cells[0].species,Species::Plant);
        assert!(u.cells[0].ra>70,"plant did not resume photosynthesis: {}",u.cells[0].ra);
    }

    #[test]
    fn fungal_spread_checks_the_destination_row_and_frozen_litter() {
        for seed in 0..64 {
            let mut u=Universe::new(2,2);
            u.seed_initial_simulation(seed);
            u.cells[0]=new_cell(Species::Wall,0,0,0);
            u.cells[2]=new_cell(Species::Fungus,100,pack(3,4),0);
            // The only vacant neighbor is the final cell of the map.
            step_cell(&mut u,1,0,0);
            // An open gas outlet may receive vapor, never unsupported tissue.
            assert!(matches!(u.cells[3].species,Species::Empty|Species::Steam));
            u.cells[3]=new_cell(Species::Organic,pack(1,4),0,0);
            u.temperatures[3]=0;
            assert!(!fungus_water_source(&u,3));
            let frozen=u.cells[3];
            step_cell(&mut u,1,0,0);
            assert_eq!(u.cells[3],frozen);
            u.temperatures[3]=1;
            assert!(fungus_water_source(&u,3));
        }
    }

    #[test]
    fn only_mature_fungal_spread_starts_a_new_cohort() {
        let mut counts=[0usize;2];
        for age in 1..=2 {
            for seed in 0..96 {
                let mut u=Universe::new(5,3);
                u.seed_initial_simulation(seed);
                for x in 0..5{for y in [0,2]{
                    u.cells[x*3+y]=new_cell(Species::Wall,0,0,0);
                }}
                let i=7;
                u.cells[i]=new_cell(Species::Fungus,100,pack(3,4),0);
                lifecycle::born(&mut u,i);
                u.restore_simulation_ticks(age*lifecycle::TICKS_PER_PHASE);
                let before=totals(&u);
                step_cell(&mut u,2,1,LIGHT_MIN);
                assert_eq!(totals(&u),before);
                for j in [i-3,i+3] {
                    if u.cells[j].species!=Species::Fungus{continue;}
                    assert_eq!(u.birth[j],if age==1{u.birth[i]}else{lifecycle::stamp(u.simulation_ticks)});
                    counts[age as usize-1]+=1;
                }
            }
        }
        assert!(counts.iter().all(|&n|n>0));
    }

    #[test]
    fn mycelium_preserves_colony_age_and_dormancy_does_not_rejuvenate() {
        #[cfg(feature="paid-fungal-litter-daughter")] { super::actual_paid_fungal_litter_option_dormancy_and_assigned_expiry(); } #[cfg(not(feature="paid-fungal-litter-daughter"))] { let mut samples=0;
        for seed in 0..96 {
            let mut u=Universe::new(4,4);
            u.seed_initial_simulation(seed);
            let i=5;
            let litter=9;
            u.cells[i]=new_cell(Species::Fungus,95,pack(1,0),0);
            u.cells[litter]=new_cell(Species::Organic,pack(2,4),0,0);
            lifecycle::born(&mut u,i);
            u.restore_simulation_ticks(4*lifecycle::TICKS_PER_PHASE);
            let ledger=totals(&u);
            step_cell(&mut u,1,1,LIGHT_MIN);
            assert_eq!(totals(&u),ledger);
            if u.cells[litter].species!=Species::Fungus {continue;}
            assert_eq!(u.birth[i],u.birth[litter]);
            samples+=1;
            u.temperatures[litter]=0;
            u.restore_simulation_ticks(32*lifecycle::TICKS_PER_PHASE);
            u.generation=u.generation.wrapping_add(2);
            step_cell(&mut u,1,1,0);
            step_cell(&mut u,2,1,0);
            assert_eq!(u.cells[i].species,Species::Organic);
            assert_eq!(u.cells[litter].species,Species::Organic);
            assert_eq!(totals(&u),ledger);
        }
        assert!(samples>0); }
    }

    #[test]
    fn vegetative_shoots_share_the_parent_age_and_expired_cells_recycle() {
        let mut u=Universe::new(5,5);
        let i=12;
        u.cells[i]=new_cell(Species::Plant,100,pack(0,5),0);
        u.cells[i+1]=new_cell(Species::Soil,5,1,0);
        lifecycle::born(&mut u,i);
        u.restore_simulation_ticks(3*lifecycle::TICKS_PER_PHASE);
        for _ in 0..96 {
            u.generation=u.generation.wrapping_add(2);
            step_cell(&mut u,2,2,100);
            if u.cells[11].species==Species::Plant {break;}
        }
        assert_eq!(u.cells[11].species,Species::Plant);
        assert_eq!(u.birth[11],u.birth[i]);
        assert_eq!(lifecycle::age(u.simulation_ticks,u.birth[11]),3);
        assert!(!u.cells.iter().any(|c|c.species==Species::Seed));
        let before=totals(&u);
        u.restore_simulation_ticks(300*lifecycle::TICKS_PER_PHASE);
        u.generation=u.generation.wrapping_add(2);
        step_cell(&mut u,2,1,100);
        step_cell(&mut u,2,2,100);
        assert_eq!(u.cells[11].species,Species::Organic);
        assert_eq!(u.cells[i].species,Species::Organic);
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn dormant_seed_expires_without_leaking_reserves() {
        let mut u=Universe::new(3,3);
        let i=4;
        u.cells[i]=new_cell(Species::Seed,30,pack(2,3),0);
        super::super::lifecycle::born(&mut u,i);
        let before=totals(&u);
        u.restore_simulation_ticks(800*super::super::lifecycle::TICKS_PER_PHASE);
        step_cell(&mut u,1,1,0);
        assert_eq!(u.cells[i].species,Species::Organic);
        assert_eq!(totals(&u),before);
    }
    #[test]
    fn a_mature_crowded_shoot_can_set_seed_without_spare_minerals() {
        let mut u=Universe::new(1,4);
        u.cells[1]=new_cell(Species::Plant,40,pack(2,0),0);
        u.cells[2]=new_cell(Species::Plant,50,0,0);
        u.cells[3]=new_cell(Species::Soil,0,1,0);
        lifecycle::born(&mut u,1);
        lifecycle::born(&mut u,2);
        let parent=u.birth[2];
        u.restore_simulation_ticks(96*8*7);
        let before=totals(&u);
        step_cell(&mut u,0,1,100);
        assert_eq!(u.cells[1].species,Species::Seed);
        assert_eq!(u.cells[2].species,Species::Plant);
        assert_eq!(u.grass_seed_birth_observation(),vec![5376,1,1,0]);
        assert_eq!(u.birth[2],parent);
        assert_eq!(u.birth[1],lifecycle::stamp(u.simulation_ticks));
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn grass_seed_births_count_actual_paid_branch_not_clonal_growth_or_placed_seeds() {
        let mut seed_hit=false;
        let mut clone_hit=false;
        let mut noop_hit=false;
        for seed in 0..128 {
            let mut u=Universe::new(3,4);
            let i=5;
            u.seed_initial_simulation(seed);
            u.cells[i]=new_cell(Species::Plant,100,pack(2,3),0);
            u.cells[i+1]=new_cell(Species::Soil,2,1,0);
            // A placed seed outside the emitter's destinations is not a birth.
            u.cells[11]=new_cell(Species::Seed,30,0,0);
            lifecycle::born(&mut u,i);
            u.restore_simulation_ticks(5376);
            let before=totals(&u);
            assert_eq!(u.grass_seed_birth_observation(),vec![5376,1,0,0]);
            step_cell(&mut u,1,1,100);
            let emitted=u.cells[i-1].species;
            assert_eq!(u.cells[11].species,Species::Seed);
            assert_eq!(u.cells[i].species,Species::Plant);
            assert_eq!(totals(&u),before);
            assert_eq!(u.grass_seed_birth_observation(),vec![5376,1,0,u32::from(emitted==Species::Seed)]);
            seed_hit|=emitted==Species::Seed;
            clone_hit|=emitted==Species::Plant;
            noop_hit|=emitted==Species::Empty;
        }
        assert!(seed_hit&&clone_hit&&noop_hit);
    }

    #[test]
    fn a_full_seed_never_overdraws_its_bed_or_breaks_snapshot_limits() {
        for bed in [Species::Organic,Species::Soil] {
            for (w,n) in [(6,14),(5,14),(6,13)] {
                let mut u=Universe::new(1,2);
                u.cells[0]=new_cell(Species::Seed,30,pack(w,n),0);
                u.cells[1]=if bed==Species::Soil {new_cell(bed,6,4,0)}
                    else {new_cell(bed,pack(4,6),0,0)};
                let before=totals(&u);
                for _ in 0..128 {
                    step_cell(&mut u,0,0,0);
                    if u.cells[0].species==Species::Plant {break;}
                }
                assert_eq!(u.cells[0].species,Species::Plant);
                assert_eq!(u.cells[0].rb,pack(MAX_WATER,MAX_RESERVE));
                assert_eq!(totals(&u),before);
            }
        }
    }

    #[test]
    fn germination_requires_moist_fertile_ground_even_in_darkness(){
        let mut u=Universe::new(3,4);
        let i=5;
        u.cells[i]=new_cell(Species::Seed,30,0,0);
        u.cells[i+1]=new_cell(Species::Soil,4,0,0);
        step_cell(&mut u,1,1,100);assert_eq!(u.cells[i].species,Species::Seed);
        assert_eq!(u.grass_germination_observation(),vec![0,0,0,0]);
        u.cells[i+1].rb=2;
        assert_eq!(blocker(&u,1,1,0),0);
        let before=totals(&u);
        // Germination is staggered, so allow several ecological steps.
        for _ in 0..128 {
            step_cell(&mut u,1,1,0);
            if u.cells[i].species==Species::Plant { break; }
        }
        assert_eq!(u.cells[i].species,Species::Plant);
        assert_eq!(u.grass_germination_observation(),vec![0,0,1,0]);
        assert_eq!(u.grass_seed_birth_observation(),vec![0,0,0,0]);
        assert_eq!(totals(&u),before);
    }
    #[test]
    fn grass_probe_distinguishes_dry_direct_soil_and_reachable_water() {
        let mut u=Universe::new(5,5);
        let grass=u.get_index(2,1);
        let near=u.get_index(2,2);
        let wet=u.get_index(2,3);
        u.cells[grass]=new_cell(Species::Plant,42,0,0);
        assert_eq!(grass_root_water(&u,2,1),-1);
        u.cells[near]=new_cell(Species::Soil,1,0,0);
        u.cells[wet]=new_cell(Species::Soil,1,2,0);
        let before=totals(&u);
        assert_eq!(grass_root_water(&u,2,1),2);
        assert_eq!(u.spot_report(2,1)[11],2);
        assert_eq!(blocker(&u,2,1,100),0);
        u.temperatures[wet]=0;
        assert_eq!(grass_root_water(&u,2,1),0);
        assert_eq!(blocker(&u,2,1,100),1);
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn fungus_probe_includes_real_litter_and_puddle_water() {
        let mut u=Universe::new(3,3);
        u.cells[4]=new_cell(Species::Fungus,55,0,0);
        u.cells[5]=new_cell(Species::Organic,pack(3,6),0,0);
        assert_eq!(blocker(&u,1,1,0),0);
        u.cells[5].ra=pack(0,6);
        assert_eq!(blocker(&u,1,1,0),1);
        u.cells[7]=new_cell(Species::Water,110,0,0);
        assert_eq!(blocker(&u,1,1,0),0);
    }

    #[test]
    fn shallow_grass_root_uses_water_from_contiguous_moist_soil() {
        let mut u=Universe::new(5,5);
        let root=u.get_index(2,1);
        let direct=u.get_index(2,2);
        let next=u.get_index(2,3);
        u.cells[root]=new_cell(Species::Plant,42,pack(0,0),0);
        u.cells[direct]=new_cell(Species::Soil,0,0,0);
        u.cells[next]=new_cell(Species::Soil,0,1,0);
        u.temperatures[next]=-4;
        let ledger=totals(&u);
        transport(&mut u);
        assert_eq!(water(u.cells[root].rb),0);
        u.temperatures[next]=15;
        transport(&mut u);
        assert_eq!(water(u.cells[root].rb),1);
        assert_eq!(u.cells[next].rb,0);
        assert_eq!(totals(&u),ledger);
    }

    #[test]
    fn plant_transpires_grows_and_dies_without_losing_resources(){
        let mut u=Universe::new(3,4);
        let i=6;
        let open=(0..VENT_INTERVAL).find(|&phase|transpiration_window(i,phase)).unwrap();
        u.restore_simulation_ticks((open*8) as u32);
        u.cells[i]=new_cell(Species::Plant,70,pack(2,3),0);
        u.cells[i+1]=new_cell(Species::Soil,4,4,0);
        let before=totals(&u);
        step_cell(&mut u,1,2,100);
        assert!(u.cells.iter().any(|c|c.species==Species::Steam));
        for _ in 0..100{
            // Advance generation for independent ecological updates.
            u.generation=u.generation.wrapping_add(2);
            transport(&mut u);
            for x in 0..3 {for y in 0..4{
                if u.cells[x*4+y].species==Species::Plant{step_cell(&mut u,x,y,100);}
            }}
            assert_eq!(totals(&u),before);
            if u.cells.iter().filter(|c|c.species==Species::Plant).count()>1{break;}
        }
        assert!(u.cells.iter().filter(|c|c.species==Species::Plant).count()>1);
        // Advance through real dark maintenance phases (one cost per
        // 40 ecology steps), instead of replaying the same phase at noon.
        for _ in 0..(100*40+40){u.simulation_ticks+=8;u.generation=u.generation.wrapping_add(2);for x in 0..3{for y in 0..4{
            if u.cells[x*4+y].species==Species::Plant{step_cell(&mut u,x,y,0);}
        }}}
        assert!(!u.cells.iter().any(|c|c.species==Species::Plant));
        assert_eq!(totals(&u),before);
    }
    #[test]
    fn dead_plant_and_litter_return_to_soil(){
        let mut u=Universe::new(2,2);
        u.cells[0]=new_cell(Species::Plant,1,pack(1,3),0);
        u.cells[1]=new_cell(Species::Soil,4,1,0);
        let before=totals(&u);
        step_cell(&mut u,0,0,0);
        assert_eq!(u.cells[0].species,Species::Organic);
        // Litter must persist for days, not ticks: it only becomes soil after
        // the full decomposition budget, never on the first pass.
        for _ in 0..(super::super::soil::DECAY_DONE as usize - 1){super::super::soil::step(&mut u);}
        assert_eq!(u.cells[0].species,Species::Organic,"litter decayed far too fast");
        for _ in 0..8{super::super::soil::step(&mut u);}
        assert_eq!(u.cells[0].species,Species::Soil);
        assert_eq!(totals(&u),before);
    }
}

#[allow(dead_code)]
mod seed_packet_payment;

#[cfg(all(test,feature="carried-visible-seed"))]
mod visible_own_water_tests{
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    #[test]
    fn actual_visible_own_water_seed_pays_real_dry_soil_mineral_only(){
        // Ordinary visible dry soil; cold, dry ownless, no minerals, dry
        // Organic, covered seed and parked seed negative controls;
        // ordinary actual wet payment remains exactly the original. A dry
        // multi-mineral bed now keeps its original blocked path.
        for kind in 0..=8{
            let mut s=Scenario::new(7,7);let i=s.idx(3,2);let j=i+1;
            s.set_with(3,2,Species::Seed,30,pack(u8::from(kind!=1),0));
            if kind==4{s.set_with(3,3,Species::Organic,pack(0,1),27);}else{s.set_with(3,3,Species::Soil,if kind==8{2}else{u8::from(kind!=3)},u8::from(kind==7));}
            if kind==5{s.set_with(3,1,Species::Organic,pack(0,1),27);}
            s.u.temperatures.fill(18);if kind==2{s.u.temperatures[j]=0;}
            Trial::start(&mut s.u,false);let sid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();s.u.restore_simulation_ticks(9600);
            let before=s.u.ecology_stats();let expected=match kind{0|6|7=>SeedSite::Ready,1|4|5|8=>SeedSite::Dry,2=>SeedSite::Temperature,3=>SeedSite::NoMinerals,_=>unreachable!()};
            assert_eq!(visible_grass_seed_condition(&s.u,i) as u8,expected as u8);
            let statuses=s.u.grass_seed_conditions();
            assert_eq!(statuses[expected as usize],1);
            assert_eq!(statuses[..8].iter().sum::<u32>(),1);
            assert_eq!(statuses[8],0);
            assert_eq!(s.u.grass_seed_condition_map()[i],expected as u8+1);
            let code=[0,5,1,2,4,7,8,9][expected as usize];
            let report=s.u.spot_report(3,2);
            assert_eq!((report[0],report[8]),(Species::Seed as i32,code));
            let observed=s.u.grass_germination_observation();
            for _ in 0..128{
                if kind==6{step_parked_seed(&mut s.u,3,2);}else{step_cell(&mut s.u,3,2,100);}
                if s.u.cells[i].species!=Species::Seed{break;}
            }
            let after=s.u.ecology_stats();assert_eq!(&before[25..=26],&after[25..=26]);let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
            if kind==0||kind==7{
                assert_eq!(s.u.cells[i].species,Species::Plant);assert_eq!(s.u.cells[i].ra,55);
                assert_eq!(s.u.cells[i].rb,pack(1+u8::from(kind==7),1));
                assert_eq!((s.u.cells[j].ra,s.u.cells[j].rb),(0,0));
                let child=t.positions[i].unwrap();assert_eq!(t.records[child].parent,Some(sid));assert_eq!(t.records[sid].finish,Some((9600,Outcome::Germinated)));
                assert_eq!(&s.u.grass_germination_observation()[2..],&[1,0]);
            }else{
                assert_eq!(s.u.cells[i].species,Species::Seed);assert_eq!(t.positions[i],Some(sid));assert_eq!(s.u.grass_germination_observation(),observed);
            }
        }
    }
}

#[cfg(all(test,feature="fertile-crown-seed"))]
mod ripe_head_chute_tests {
    use super::*;
    use crate::{lifetime::{self,Trial},scenarios::Scenario};
    use Species::*;
    #[test]
    fn actual_old_crown_seed_moves_only_into_fertile_chute_and_true_new_seed_is_paid(){
        const DAY:u32=crate::climate::DAY_TICKS;
        for mode in 0..22 {
            let(x,y)=(4usize,2usize);let mut q=Scenario::new(9,6);let i=q.idx(x,y);let low=i+1;let src=i-1;
            q.u.seed_initial_simulation(103);q.set_with(x,y+1,Plant,50,0);
            // This supporting Soil is also the target landing's left neighbour:
            // preserve it for the left-mineral positive, exhaust it for other N1 controls.
            q.set_with(x,y+2,Soil,if mode<10{4}else{0},2);
            q.set(x-1,y-1,Wall);
            let bed=if matches!(mode,1|10|14){Organic}else{Soil};let n=if mode==4{0}else if (9..17).contains(&mode){1}else{4};let w=if mode==3{0}else{2};
            q.set_with(x+1,5,bed,if bed==Organic{pack(w,n)}else{n},if bed==Organic{0}else{w});
            if mode==2{q.set(x+1,3,Wall);}if mode==7{q.set(x,y-1,Stone);}
            if matches!(mode,11|12|13|14){q.set_with(x+2,4,Soil,u8::from(mode!=13),1);}
            if mode==15{q.set_with(x+2,4,Organic,pack(1,1),20);}
            q.u.temperatures.fill(18);Trial::start(&mut q.u,false);lifecycle::born(&mut q.u,low);
            lifetime::grow(&mut q.u,low,i,Plant,false);q.set_with(x,y,Plant,95,pack(2,0));q.u.birth[i]=q.u.birth[low];
            let owner=q.u.life_trial.as_ref().unwrap().positions[low].unwrap();
            let tick=(8*DAY..9*DAY).find(|t|*t%8==0&&((*t/8)as usize+x*13)%192==0).unwrap();
            if mode==6{q.u.restore_simulation_ticks(tick);}
            if mode>=17{q.u.restore_simulation_ticks(tick-(match mode{17|19=>3,18|20=>4,_=>1})*lifecycle::TICKS_PER_PHASE);}
            if mode!=7&&mode!=8{lifetime::grow(&mut q.u,i,src,Seed,true);q.set_with(x,y-1,Seed,26,pack(if matches!(mode,19|20){MAX_WATER}else if mode==21{0}else{2},1));lifecycle::born(&mut q.u,src);}
            q.u.temperatures.fill(18);if mode==5{let j=q.idx(x+1,4);q.u.temperatures[j]=0;}
            if mode==12{let j=q.idx(x+2,4);q.u.temperatures[j]=0;}
            let old=q.u.life_trial.as_ref().unwrap().positions[src];let oc=q.u.cells[src];let old_heat=q.u.temperatures[src];let old_stamp=q.u.birth[src];
            let target=q.idx(x+1,y-1);let land=q.idx(x+1,5);let land_cell=q.u.cells[land];
            q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);assert!(matches!(lifecycle::stage_at(&q.u,i),Stage::Mature));
            let side=q.idx(x+2,4);let side_cell=q.u.cells[side];let left=q.idx(x,4);let left_cell=q.u.cells[left];
            if mode>=9{assert_eq!((left_cell.species,left_cell.ra),(Soil,if mode==9{4}else{0}));}
            let before=q.u.ecology_stats()[25..=26].to_vec();let births=q.u.grass_seed_birth_observation();step_cell(&mut q.u,x,y,100);
            assert_eq!(q.u.cells[side],side_cell);assert_eq!(q.u.cells[left],left_cell);
            let t=q.u.life_trial.as_ref().unwrap();t.audit(&q.u);let moved=mode<2||matches!(mode,9|11|14|17|18|20|21)||
                (mode==19&&!cfg!(feature="fertile-crown-seed-saturated-wait"));let born=moved||mode==8;
            assert_eq!(q.u.cells[i].species==Seed,born,"mode {mode}");assert_eq!(&q.u.ecology_stats()[25..=26],before.as_slice());
            assert_eq!(q.u.cells[land],land_cell);assert_eq!(t.positions[low],Some(owner));assert!(t.records[owner].finish.is_none());
            if let Some(old)=old {
                assert!(t.records[old].finish.is_none());assert_eq!(t.records[old].parent,Some(owner));
                if moved {
                    assert_eq!(t.positions[target],Some(old));assert_eq!(t.positions[src],None);assert_eq!((q.u.cells[target].species,q.u.cells[target].ra,q.u.cells[target].rb),(Seed,oc.ra,oc.rb));
                    assert_eq!((q.u.temperatures[target],q.u.birth[target]),(old_heat,old_stamp));
                } else {assert_eq!(t.positions[src],Some(old));}
            }
            if born{let id=t.positions[i].unwrap();assert_ne!(Some(id),old);assert_eq!(t.records[id].parent,Some(owner));assert_eq!(t.records[id].birth_tick(),tick);assert_eq!(q.u.birth[i],lifecycle::stamp(tick));assert_eq!(q.u.grass_seed_birth_observation()[2],births[2]+1);}
            else{assert_eq!(q.u.grass_seed_birth_observation(),births);}
        }
    }
}

#[cfg(test)]
mod spent_litter_seat_tests {
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    #[test]
    fn visible_paid_germination_keeps_material_age_and_firm_ground(){
        for kind in 0..=16{
            let mut s=Scenario::new(7,7);let i=s.idx(3,2);let j=i+1;let k=i+2;
            let seed_water=match kind{0=>0,7=>MAX_WATER,15=>1,16=>MAX_WATER-1,_=>MAX_WATER/2-1};
            s.set_with(3,2,Species::Seed,30,pack(seed_water,0));
            let w=if kind==1{2}else if kind==6{0}else{1};let n=if kind==2{2}else{1};
            if kind==5{s.set_with(3,3,Species::Soil,n,w);}else{s.set_with(3,3,Species::Organic,pack(w,n),27);}
            match kind{3=>s.set_with(3,4,Species::Organic,pack(1,1),12),4=>s.set(3,4,Species::Stone),11|12|14|15=>s.set_with(3,4,Species::Organic,pack(0,1),0),13=>s.set_with(3,4,Species::Organic,0,0),_=>s.set_with(3,4,Species::Soil,4,3)};
            if matches!(kind,11|13|15){s.set_with(3,5,Species::Soil,4,3);}
            if kind==12{s.set_with(3,5,Species::Fungus,30,pack(1,0));}
            if kind==8{s.set(2,3,Species::Wall);s.set(4,3,Species::Wall);}
            if kind==9{s.set(2,3,Species::Fire);}
            s.u.temperatures.fill(18);s.u.temperatures[i]=17;s.u.temperatures[j]=14;
            Trial::start(&mut s.u,false);let sid=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
            s.u.restore_simulation_ticks(9600);
            let before=s.u.ecology_stats();let floor=s.u.cells[k];let source_temp=s.u.temperatures[i];let bed_temp=s.u.temperatures[j];
            let observed_before=s.u.grass_germination_observation();
            for _ in 0..128{
                step_cell(&mut s.u,3,2,100);
                if s.u.cells[i].species!=Species::Seed{break;}
            }
            assert_eq!(s.u.cells[k],floor);let now=s.u.ecology_stats();assert_eq!(&now[25..=26],&before[25..=26]);
            let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
            if kind==6 {assert_eq!(s.u.cells[i].species,Species::Seed);assert_eq!(s.u.grass_germination_observation(),observed_before);continue;}
            let seated=cfg!(feature="firm-visible-root-seat-hydrated")&&matches!(kind,10|16);let root=if seated{j}else{i};let child=t.positions[root].unwrap();assert_ne!(child,sid);assert_eq!(t.records[child].parent,Some(sid));
            assert_eq!(t.records[sid].finish,Some((9600,Outcome::Germinated)));assert_eq!(serde_json::to_value(&t.records[child]).unwrap()["birth"],serde_json::json!(9600));
            assert_eq!(s.u.cells[root].species,Species::Plant);assert_eq!(s.u.cells[root].ra,55);assert_eq!(s.u.birth[root],lifecycle::stamp(9600));assert_eq!(s.u.cells[root].rb,pack(seed_water+u8::from(seed_water<MAX_WATER),1));
            assert_eq!(s.u.temperatures[root],source_temp);
            let obs=s.u.grass_germination_observation();assert_eq!(&obs[2..],&[1,0]);
            if seated{
                assert!(t.positions[i].is_none());assert_eq!((s.u.cells[i].species,s.u.cells[i].ra,s.u.cells[i].rb),(Species::Organic,0,27));
                assert_eq!(s.u.temperatures[i],bed_temp);assert_eq!(s.u.cells[j].rb,pack(seed_water+1,1));
            }else{assert_eq!(s.u.temperatures[j],bed_temp);}
        }
    }
    #[cfg(feature="firm-visible-root-seat-hydrated")]
    #[test]
    fn spent_litter_seat_declines_existing_sparse_bed_claims(){
        // An explicit valid checkpoint retains its existing parked item even
        // if a later visible host edit no longer has the usual bed shape.
        for claim_at_destination in [false,true]{
            let mut u=Universe::new(5,6);let i=u.get_index(2,2);let j=i+1;
            u.cells[i]=new_cell(Species::Plant,55,pack(MAX_WATER/2,1),0);u.cells[j]=new_cell(Species::Organic,0,27,0);u.cells[j+1]=new_cell(Species::Soil,4,3,0);
            let host=if claim_at_destination{j}else{i};let word=u32::from_le_bytes([Species::Seed as u8,30,0,0]);
            let tmp=18u32|((u32::from(lifecycle::stamp(0)))<<16);
            assert!(u.restore_shared_bed_checkpoint(vec![host as u32,word,tmp]));
            let before=u.cells.clone();let heat=u.temperatures.clone();let birth=u.birth.clone();let checkpoint=u.shared_bed_checkpoint();
            assert!(!seat_paid_visible_seedling(&mut u,i,2));
            assert_eq!(u.cells,before);assert_eq!(u.temperatures,heat);assert_eq!(u.birth,birth);assert_eq!(u.shared_bed_checkpoint(),checkpoint);
        }
    }
}

// Independently verified portable quarter-grain storage helpers. They
// are opt-in for the explicit smaller collision physics; default is unchanged.
#[cfg(any(test,feature="physical-quarter-bank-runtime"))]
mod quarter_storage;
#[cfg(any(test,feature="physical-quarter-bank-runtime"))]
mod quarter_physical_dry_key;
#[cfg(any(test,feature="physical-quarter-bank-runtime"))]
pub(super) mod quarter_bridge;

#[cfg(all(test,feature="paid-fungal-litter-daughter"))]
mod paid_fungal_litter_option_tests{
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    #[test]
    fn actual_paid_fungal_litter_option_only_mature_real_independent_daughters(){
        let mut independent=[0u32;8];let mut vegetative=[0u32;8];
        for seed in 1..=96u32{for mode in 0..8u8{
            use Species::*;let mut s=Scenario::new(5,5);s.u.seed_initial_simulation(seed);
            for x in 0..5{for y in 0..5{s.set(x,y,Wall);}}
            s.set_with(2,2,Fungus,if mode==3{50}else{95},pack(2,0));
            s.set_with(1,2,if mode==7{Soil}else{Organic},if mode==7{3}else{pack(if mode==6{0}else{1},if mode==4{0}else if mode==6{1}else{2})},0);
            s.u.temperatures.fill(18);let j=s.idx(1,2);if mode==5{s.u.temperatures[j]=0;}
            let i=s.idx(2,2);lifecycle::born(&mut s.u,i);Trial::start(&mut s.u,false);
            let age=match mode{1=>1,2=>20,_=>3};s.u.restore_simulation_ticks(age*lifecycle::TICKS_PER_PHASE);
            assert!(match mode{1=>matches!(lifecycle::stage_at(&s.u,i),Stage::Young),2=>matches!(lifecycle::stage_at(&s.u,i),Stage::Old),_=>matches!(lifecycle::stage_at(&s.u,i),Stage::Mature)});
            let material=s.u.ecology_stats()[25..=26].to_vec();let before=s.u.cells[i];let p=s.u.cells[j];
            let phase=(s.u.simulation_ticks/8)as usize;let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();let stamp=s.u.birth[i];
            step_cell(&mut s.u,2,2,LIGHT_MIN);
            assert_eq!(&s.u.ecology_stats()[25..=26],material.as_slice());let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
            if s.u.cells[j].species==Fungus{
                assert_eq!(p.species,Organic);let child=tr.positions[j].unwrap();let after=s.u.cells[i];let c=s.u.cells[j];
                assert_eq!(water(before.rb)+water(p.ra),water(after.rb)+water(c.rb));
                assert_eq!(nutrient(c.rb)+1,nutrient(p.ra));
                let fixed_cost=u8::from((phase+i)%2==0)+u8::from(mode==2);
                assert_eq!(after.ra+c.ra,before.ra-fixed_cost+10);
                assert_eq!(tr.positions[i],Some(owner));assert_eq!(s.u.birth[i],stamp);
                if mode==0||mode==6{
                    independent[mode as usize]+=1;assert_ne!(child,owner);assert_eq!(tr.records[child].parent,Some(owner));
                    assert_eq!(s.u.birth[j],lifecycle::stamp(s.u.simulation_ticks));assert_eq!(c.ra,if cfg!(feature="paid-fungal-litter-daughter-extra-energy"){38}else{30});assert!(after.ra>=35);
                }else{
                    vegetative[mode as usize]+=1;assert_eq!(child,owner);assert_eq!(s.u.birth[j],stamp);assert_eq!(c.ra,20);
                }
            }
        }}
        assert_eq!(independent,[22,0,0,0,0,0,22,0]);assert_eq!(vegetative,[0,22,22,22,0,0,0,0]);
        println!("ACTUAL_PAID_FUNGAL_LITTER_OPTION cases=768 true_independent={:?} vegetative={:?} material_and_energy_closed=true",independent,vegetative);
    }

    // The new optional reserve is an additional real payment, not a new
    // birth or a change in the parent's minimum or the old feature.
    #[cfg(feature="paid-fungal-litter-daughter-extra-energy")]
    #[test]
    fn actual_extra_parent_energy_boundary_preserves_real_daughter_lineage(){
        let(mut extra,mut original,mut vegetative)=([0u32;8],[0u32;8],[0u32;8]);
        for seed in 1..=96u32{for mode in 0..8u8{
            use Species::*;let mut s=Scenario::new(5,5);s.u.seed_initial_simulation(seed);
            for x in 0..5{for y in 0..5{s.set(x,y,Wall);}}
            let e=match mode{1=>63,2=>62,5=>54,_=>95};let w=if mode==3{1}else{2};
            s.set_with(2,2,Fungus,e,pack(w,0));s.set_with(1,2,Organic,pack(if matches!(mode,3|4){0}else{1},2),0);
            s.u.temperatures.fill(18);let i=s.idx(2,2);let j=s.idx(1,2);
            lifecycle::born(&mut s.u,i);Trial::start(&mut s.u,false);let owner=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();let stamp=s.u.birth[i];
            let age=if mode==6{1}else if mode==7{20}else{3};let t=age*lifecycle::TICKS_PER_PHASE;
            let phase=(t/8)as usize;let delta=(1+2-(phase+i)%2)%2;s.u.restore_simulation_ticks(t+8*delta as u32);
            assert_eq!(((s.u.simulation_ticks/8)as usize+i)%2,1);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();let parent=s.u.cells[i];let litter=s.u.cells[j];
            step_cell(&mut s.u,2,2,LIGHT_MIN);assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());let tr=s.u.life_trial.as_ref().unwrap();tr.audit(&s.u);
            if s.u.cells[j].species!=Fungus{continue;}
            let child=tr.positions[j].unwrap();let a=s.u.cells[i];let b=s.u.cells[j];assert_eq!(tr.positions[i],Some(owner));assert_eq!(s.u.birth[i],stamp);
            assert_eq!(water(parent.rb)+water(litter.ra),water(a.rb)+water(b.rb));assert_eq!(nutrient(b.rb)+1,nutrient(litter.ra));
            assert_eq!(a.ra+b.ra,parent.ra+10-u8::from(mode==7));
            if matches!(mode,0|1|4){
                extra[mode as usize]+=1;assert_eq!(b.ra,38);assert!(a.ra>=35&&water(a.rb)>0);
                assert_ne!(child,owner);assert_eq!(tr.records[child].parent,Some(owner));assert_eq!(s.u.birth[j],lifecycle::stamp(s.u.simulation_ticks));
            }else if matches!(mode,2|3){
                original[mode as usize]+=1;assert_eq!(b.ra,30);assert_ne!(child,owner);assert_eq!(tr.records[child].parent,Some(owner));
                assert_eq!(s.u.birth[j],lifecycle::stamp(s.u.simulation_ticks));if mode==3{assert_eq!(water(a.rb),0);}
            }else{
                vegetative[mode as usize]+=1;assert_eq!(b.ra,20);assert_eq!(child,owner);assert_eq!(s.u.birth[j],stamp);
            }
        }}
        assert_eq!(extra,[22,22,0,0,22,0,0,0]);assert_eq!(original,[0,0,22,24,0,0,0,0]);assert!(vegetative[..5].iter().all(|&v|v==0)&&vegetative[5..].iter().all(|&v|v>0));
        println!("R349_ACTUAL_EXTRA_FUNGAL_PARENT_ENERGY_BOUNDARY extra={:?} original={:?} vegetative={:?} true_material_and_identity=true",extra,original,vegetative);
    }

}

// Supplemental actual ON semantics for the sole originally failing
// mature-litter inherited-stamp assertion; the production source is unaltered.
#[cfg(all(test,feature="paid-fungal-litter-daughter"))]
fn actual_paid_fungal_litter_option_dormancy_and_assigned_expiry(){
    use crate::lifetime::Trial;
    use Species::*;
    let mut samples=[0u32;2];
    for age in [1u32,4u32]{
        for seed in 0..96{
            let mut u=Universe::new(4,4);u.seed_initial_simulation(seed);
            let i=5;let j=9;
            u.cells[i]=new_cell(Fungus,95,pack(1,0),0);
            u.cells[j]=new_cell(Organic,pack(2,4),0,0);
            lifecycle::born(&mut u,i);Trial::start(&mut u,false);
            let founder=u.life_trial.as_ref().unwrap().positions[i].unwrap();
            let original_stamp=u.birth[i];
            let parent_limit=lifecycle::assigned_limit_ticks(Fungus,0);
            let birth_tick=age*lifecycle::TICKS_PER_PHASE;
            u.restore_simulation_ticks(birth_tick);
            assert!(if age==1{matches!(lifecycle::stage_at(&u,i),Stage::Young)}else{matches!(lifecycle::stage_at(&u,i),Stage::Mature)});
            let ledger=u.ecology_stats()[25..=26].to_vec();
            let base_cost=u8::from(!u.generous_ecology()||((u.simulation_ticks/8)as usize+i)%2==0);
            step_cell(&mut u,1,1,LIGHT_MIN);
            assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
            if u.cells[j].species!=Fungus{continue;}
            let child=u.life_trial.as_ref().unwrap().positions[j].unwrap();
            assert_eq!(u.life_trial.as_ref().unwrap().positions[i],Some(founder));
            assert_eq!(u.birth[i],original_stamp);
            assert_eq!(u.cells[i].ra+u.cells[j].ra,105-base_cost);
            assert_eq!(nutrient(u.cells[j].rb)+1,4);
            samples[if age==4{1}else{0}]+=1;
            let child_stamp=u.birth[j];
            if age==1{
                assert_eq!(child,founder);
                assert_eq!(child_stamp,original_stamp);
                assert_eq!(u.cells[j].ra,20);
            }else{
                assert_ne!(child,founder);
                assert_eq!(u.life_trial.as_ref().unwrap().records[child].parent,Some(founder));
                assert_eq!(child_stamp,lifecycle::stamp(birth_tick));
                assert_eq!(u.cells[j].ra,if cfg!(feature="paid-fungal-litter-daughter-extra-energy"){38}else{30});
            }
            u.temperatures[j]=0;
            u.restore_simulation_ticks(parent_limit);
            u.generation=u.generation.wrapping_add(2);
            assert!(matches!(lifecycle::stage_at(&u,i),Stage::Expired));
            if age==1{assert!(matches!(lifecycle::stage_at(&u,j),Stage::Expired));}
            else{assert!(!matches!(lifecycle::stage_at(&u,j),Stage::Expired));}
            step_cell(&mut u,1,1,0);step_cell(&mut u,2,1,0);
            assert_eq!(u.cells[i].species,Organic);
            assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
            u.life_trial.as_ref().unwrap().audit(&u);
            if age==1{
                assert_eq!(u.cells[j].species,Organic);
                assert_eq!(u.life_trial.as_ref().unwrap().records[founder].finish,Some((parent_limit,Outcome::Expired)));
            }else{
                assert_eq!(u.cells[j].species,Fungus);
                assert_eq!(u.birth[j],child_stamp);
                assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(child));
                assert_eq!(u.life_trial.as_ref().unwrap().records[founder].finish,Some((parent_limit,Outcome::Expired)));
                assert!(u.life_trial.as_ref().unwrap().records[child].finish.is_none());
                let child_limit=birth_tick+lifecycle::assigned_limit_ticks(Fungus,birth_tick);
                assert!(child_limit>parent_limit);
                u.restore_simulation_ticks(child_limit);
                u.generation=u.generation.wrapping_add(2);
                assert!(matches!(lifecycle::stage_at(&u,j),Stage::Expired));
                step_cell(&mut u,2,1,0);
                assert_eq!(u.cells[j].species,Organic);
                assert_eq!(u.life_trial.as_ref().unwrap().records[child].finish,Some((child_limit,Outcome::Expired)));
                assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
                u.life_trial.as_ref().unwrap().audit(&u);
            }
        }
    }
    assert!(samples.iter().all(|&n|n>0));
    println!("R325B_ACTUAL_OPTION_DORMANCY_AND_ASSIGNED_EXPIRY cases=192 vegetative_same_age={} paid_independent_own_age={} material_closed=true",samples[0],samples[1]);
}

#[cfg(test)]
#[test]
fn r384_actual_opt_in_generous_hydrated_mature_cold_paid_rest_only(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS};
    let(mut positive,mut negative)=(0u32,0u32);
    for seed in 1..=16u32{for mode in 0..8u8{
        let(temp,w,start,steps)=match mode{
            0=>(2i16,2u8,4*DAY_TICKS,4*DAY_TICKS/8),
            1=>(-5,3,4*DAY_TICKS,4*DAY_TICKS/8),
            2=>(2,0,4*DAY_TICKS,DAY_TICKS/8),
            3=>(2,2,30*DAY_TICKS,DAY_TICKS/8),
            4=>(2,2,0,DAY_TICKS/32),
            5=>(18,2,4*DAY_TICKS,DAY_TICKS/8),
            6=>(-13,2,4*DAY_TICKS,1),
            _=>(2,2,lifecycle::assigned_limit_ticks(Species::Plant,0),1),
        };
        let mut a=Scenario::new(9,9);let mut b=Scenario::new(9,9);
        a.u.test_generous_ecology=false;b.u.test_generous_ecology=true;
        let i=a.idx(4,4);
        for s in [&mut a,&mut b]{
            s.u.seed_initial_simulation(seed);
            s.set_with(4,4,Species::Plant,53,pack(w,0));
            s.set_with(4,5,Species::Soil,4,3);
            s.u.temperatures.fill(temp);
            Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            for k in 0..steps {
                s.u.restore_simulation_ticks(start+(k+1)*8);
                s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
                step_cell(&mut s.u,4,4,0);
            }
            assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }
        assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
        assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());
        if mode<2 {
            assert_eq!(a.u.cells[i].species,Species::Plant);assert_eq!(b.u.cells[i].species,Species::Plant);
            #[cfg(feature="hydrated-mature-cold-rest")]
            {
                assert_eq!((a.u.cells[i].ra,b.u.cells[i].ra),(37,49));
                assert_eq!(a.u.cells[i].rb,b.u.cells[i].rb);
                // Exactly 12 already-held reserves not respired; one real E
                // is still charged each cold day and no resource is generated.
                a.u.cells[i].ra=b.u.cells[i].ra;positive+=1;
            }
            #[cfg(not(feature="hydrated-mature-cold-rest"))]
            {assert_eq!((a.u.cells[i].ra,b.u.cells[i].ra),(37,37));negative+=1;}
        }else{
            if mode==6||mode==7{assert_eq!(a.u.cells[i].species,Species::Organic);}
            negative+=1;
        }
        assert_eq!(a.u.cells,b.u.cells);
    }}
    let enabled=cfg!(feature="hydrated-mature-cold-rest");
    assert_eq!((positive,negative),if enabled {(32,96)}else{(0,128)});
    println!("R384_REAL_OPTIONAL_GENEROUS_HYDRATED_COLD featureEnabled={} actualChangedRestedPaidFourDay={} actualUnchangedControls={} unchangedWaterMineralIdentityRng=true",enabled,positive,negative);
}

#[cfg(any(test,feature="grass-root-organic-mineral"))]
#[path="root_organic_mineral_research.rs"]
pub(super) mod root_organic_mineral;

#[cfg(all(test,feature="fertile-crown-seed"))]
pub(crate) mod actual_crown02 {
 use super::*;use serde_json::{json,Value};use std::cell::RefCell;
 struct Pending {tick:u32,head:usize,old:usize,mother:usize,row:Value}
 thread_local!{static STATE:RefCell<Option<(Vec<Value>,Option<Pending>)>>=RefCell::new(None);}
 pub(crate) fn begin(){STATE.with(|s|assert!(s.borrow_mut().replace((Vec::new(),None)).is_none()));}
 pub(crate) fn drain()->Vec<Value>{STATE.with(|s|{let mut z=s.borrow_mut();let (rows,pending)=z.as_mut().unwrap();assert!(pending.is_none());std::mem::take(rows)})}
 pub(crate) fn finish(){STATE.with(|s|{let(v,p)=s.borrow_mut().take().unwrap();assert!(v.is_empty()&&p.is_none());});}
 fn c4(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
 pub(super) fn before(u:&Universe,i:usize,src:usize,target:usize,bed:usize,side:Option<usize>){
  STATE.with(|s|{let mut bu=s.borrow_mut();let Some((_rs,p))=bu.as_mut()else{return;};assert!(p.is_none());
   let tr=u.life_trial.as_ref().unwrap();let old=tr.positions[src].unwrap();let mother=tr.positions[i].unwrap();
   assert_eq!(tr.records[old].species,Species::Seed);assert_eq!(tr.records[mother].species,Species::Plant);
   assert!(tr.records[old].finish.is_none()&&tr.records[mother].finish.is_none());
   assert_eq!(u.cells[target].species,Species::Empty);assert_eq!(u.cells[i+1].species,Species::Plant);
   let h=u.height as usize;assert_eq!(target%h,src%h);assert_eq!((target/h).abs_diff(src/h),1);assert!(bed>=target+2&&bed/h==target/h);
   for j in target..bed{assert_eq!(u.cells[j].species,Species::Empty);assert!(!u.shared_bed.has_claim(j));}
   assert!(!u.shared_bed.has_claim(bed));let b=u.cells[bed];let (w,n)=if b.species==Species::Soil{(b.rb,b.ra)}else{assert_eq!(b.species,Species::Organic);(water(b.ra),nutrient(b.ra))};
   assert!(w>0&&n>0);assert!((TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[bed])&&(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[bed-1]));
   if n<2 {let z=side.unwrap();assert_eq!(u.cells[z].species,Species::Soil);assert!(u.cells[z].ra>0&&u.temperatures[z]>0);}else{assert!(side.is_none());}
   *p=Some(Pending{tick:u.simulation_ticks,head:i,old,mother,row:json!({"tick":u.simulation_ticks,"headSite":i,"parent":mother,"oldCapSite":src,"oldSeed":old,"target":target,"landingBed":bed,"oldBefore":c4(u.cells[src]),"oldBirthStamp":u.birth[src],"oldTemp":u.temperatures[src],"bedBefore":c4(b),"bedW":w,"bedN":n,"bedLandingTemperature":u.temperatures[bed-1],"bedTemperature":u.temperatures[bed],"side":side.map(|j|json!({"site":j,"state":c4(u.cells[j]),"temperature":u.temperatures[j]}))})});
  });
 }
 pub(super) fn settled(u:&Universe,i:usize,e:u8,a:u8,n:u8){
  STATE.with(|s|{let mut bu=s.borrow_mut();let Some((rs,p))=bu.as_mut()else{return;};let Some(t)=p.take()else{return;};
   assert_eq!((t.tick,t.head),(u.simulation_ticks,i));
   let tr=u.life_trial.as_ref().unwrap();let fresh=tr.positions[i].unwrap();let target=t.row["target"].as_u64().unwrap() as usize;let bed=t.row["landingBed"].as_u64().unwrap()as usize;
   assert_ne!(fresh,t.old);assert_eq!(tr.positions[target],Some(t.old));assert_eq!(tr.records[fresh].parent,Some(t.mother));assert_eq!(tr.records[fresh].species,Species::Seed);assert_eq!(tr.records[fresh].birth_tick(),t.tick);
   assert_eq!(tr.positions[t.row["oldCapSite"].as_u64().unwrap()as usize],None);
   let old=u.cells[target];let old_before=t.row["oldBefore"].as_array().unwrap();assert_eq!([old.species as u8,old.ra,old.rb],[old_before[0].as_u64().unwrap()as u8,old_before[1].as_u64().unwrap()as u8,old_before[2].as_u64().unwrap()as u8]);
   assert_eq!(u.birth[target] as u64,t.row["oldBirthStamp"].as_u64().unwrap());assert_eq!(u.temperatures[target]as i64,t.row["oldTemp"].as_i64().unwrap());
   assert_eq!(json!(c4(u.cells[bed])),t.row["bedBefore"]);let c=u.cells[i];assert_eq!((c.species,c.ra,c.rb),(Species::Seed,e.min(30),pack(a,n)));
   let mut row=t.row;row["newSeed"]=json!(fresh);row["headAfter"]=json!(c4(c));row["actualPaidHeadBeforeEWN"]=json!([e,a,n]);row["oldAfter"]=json!(c4(old));rs.push(row);
  });
 }
}

#[cfg(all(test,feature="established-root-secondary-mineral"))]
pub(crate) mod actual_secondary02 {
 use super::*; use serde_json::{json,Value}; use std::cell::RefCell;
 thread_local!{static DATA:RefCell<Option<(Vec<Value>,Option<Value>)>>=RefCell::new(None);}
 pub(crate) fn begin(){DATA.with(|o|assert!(o.borrow_mut().replace((Vec::new(),None)).is_none()));}
 pub(crate) fn drain()->Vec<Value>{DATA.with(|o|{let mut z=o.borrow_mut();let(r,p)=z.as_mut().unwrap();assert!(p.is_none());std::mem::take(r)})}
 pub(crate) fn finish(){DATA.with(|o|{let(r,p)=o.borrow_mut().take().unwrap();assert!(r.is_empty()&&p.is_none());});}
 fn cell4(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
 pub(super) fn before(u:&Universe,i:usize,k:usize,x:usize,y:usize,w:usize,h:usize){
  DATA.with(|o|{let mut q=o.borrow_mut();let Some((_,p))=q.as_mut()else{return;};assert!(p.is_none());
   let c=u.cells[i];assert_eq!(c.species,Species::Plant);assert!(water(c.rb)>0&&nutrient(c.rb)==0);
   assert!(!matches!(lifecycle::stage_at(u,i),Stage::Young));assert!(!cfg!(feature="established-root-secondary-mineral-young-reserve"));
   let edges=near(x,y,w,h);assert!(!edges.iter().flatten().any(|&j|u.cells[j].species==Species::Soil&&u.temperatures[j]>0&&u.cells[j].ra>0));
   let (j,d)=edges[..3].iter().flatten().copied().filter(|&j|u.cells[j].species==Species::Soil&&u.cells[j].ra==0&&u.cells[j].rb>0&&u.temperatures[j]>0)
    .find_map(|j|near(j/h,j%h,w,h)[..3].iter().flatten().copied().find(|&d|u.cells[d].species==Species::Soil&&u.cells[d].ra>=2&&u.cells[d].rb>0&&u.temperatures[d]>0).map(|d|(j,d))).unwrap();
   assert_eq!(d,k);let tr=u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();assert_eq!(tr.records[owner].species,Species::Plant);assert!(tr.records[owner].finish.is_none());
   *p=Some(json!({"tick":u.simulation_ticks,"rootSite":i,"transitSite":j,"donorSite":k,"owner":owner,"rootBefore":cell4(c),"transit":cell4(u.cells[j]),"donorBefore":cell4(u.cells[k]),"transitTemperature":u.temperatures[j],"donorTemperature":u.temperatures[k],"rootBirth":u.birth[i]}));
  });
 }
 pub(super) fn after(u:&Universe,i:usize,k:usize){
  DATA.with(|o|{let mut q=o.borrow_mut();let Some((rows,p))=q.as_mut()else{return;};let mut v=p.take().unwrap();assert_eq!((v["tick"].as_u64().unwrap(),v["rootSite"].as_u64().unwrap(),v["donorSite"].as_u64().unwrap()),(u.simulation_ticks as u64,i as u64,k as u64));
   let j=v["transitSite"].as_u64().unwrap()as usize;let tr=u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[i].unwrap()as u64,v["owner"].as_u64().unwrap());assert_eq!(u.birth[i]as u64,v["rootBirth"].as_u64().unwrap());
   assert_eq!(json!(cell4(u.cells[j])),v["transit"]);let a=cell4(u.cells[i]);let b=cell4(u.cells[k]);let orig=v["rootBefore"].as_array().unwrap();let donor=v["donorBefore"].as_array().unwrap();
   assert_eq!(a,[orig[0].as_u64().unwrap()as u8,orig[1].as_u64().unwrap()as u8,orig[2].as_u64().unwrap()as u8+16,orig[3].as_u64().unwrap()as u8]);
   assert_eq!(b,[donor[0].as_u64().unwrap()as u8,donor[1].as_u64().unwrap()as u8-1,donor[2].as_u64().unwrap()as u8,donor[3].as_u64().unwrap()as u8]);assert!(b[1]>0);
   v["rootAfter"]=json!(a);v["donorAfter"]=json!(b);rows.push(v);
  });
 }
}

#[cfg(all(test,feature="established-root-secondary-mineral"))]
#[test]
fn actual_secondary02_locked_paid_soil_and_no_last_donor(){
 use crate::{lifetime::Trial,scenarios::Scenario}; use Species::*;
 assert!(!cfg!(feature="established-root-secondary-mineral-young-reserve"));let(mut yes,mut no,mut last)=(0usize,0usize,0usize);
 for seed in 1..=32u32 {for mode in 0..16u8 {
  let mut q=Scenario::new(9,9);q.u.seed_initial_simulation(seed);q.u.temperatures.fill(20);
  let i=q.idx(3,2);let j=q.idx(3,3);let k=q.idx(3,4);
  q.set_with(3,2,Plant,68,pack(u8::from(mode!=1),u8::from(mode==2)));lifecycle::born(&mut q.u,i);
  q.set_with(3,3,if mode==10{Organic}else{Soil},if mode==10{pack(1,0)}else{0},u8::from(mode!=5));
  q.set_with(3,4,if matches!(mode,11|12){Organic}else{Soil},if matches!(mode,11|12){pack(1,2)}else if mode==7{1}else if matches!(mode,14|15){2}else{4},u8::from(mode!=8));
  if mode==4{q.set_with(2,2,Soil,1,0);}
  if mode==6{q.u.temperatures[j]=0;}
  if mode==9{q.u.temperatures[k]=0;}
  let extra=q.idx(2,3);if mode==12{q.set_with(2,3,Soil,3,2);}
  if mode==13{q.set_with(2,2,Soil,0,2);q.set_with(2,3,Soil,6,2);}
  let root2=q.idx(5,4);
  if mode==15{q.set_with(5,4,Plant,50,pack(1,0));q.set_with(4,4,Soil,0,2);lifecycle::born(&mut q.u,root2);}
  Trial::start(&mut q.u,false);q.u.restore_simulation_ticks(if mode==3{1200}else{8*crate::climate::DAY_TICKS});
  assert_eq!(matches!(lifecycle::stage_at(&q.u,i),Stage::Young),mode==3);
  let cells=q.u.cells.clone();let stocks=q.u.ecology_stats()[25..=26].to_vec();let born=q.u.birth.clone();let temp=q.u.temperatures.clone();let rng=q.u.simulation_random_state();let owners=q.u.life_trial.as_ref().unwrap().positions.clone();
  established_secondary_root_mineral(&mut q.u,i,3,2,9,9);
  let paid=matches!(mode,0|12|13|14|15);
  if paid{yes+=1;let donor=if mode==12{extra}else{k};let mut expected=cells.clone();expected[donor].ra-=1;expected[i].rb+=16;assert_eq!(q.u.cells,expected);assert!(q.u.cells[donor].ra>0);}
  else{no+=1;assert_eq!(q.u.cells,cells);}
  if mode==14{let saved=q.u.cells.clone();established_secondary_root_mineral(&mut q.u,i,3,2,9,9);assert_eq!(q.u.cells,saved);last+=1;}
  if mode==15{let saved=q.u.cells.clone();assert_eq!(q.u.cells[k].ra,1);established_secondary_root_mineral(&mut q.u,root2,5,4,9,9);assert_eq!(q.u.cells,saved);last+=1;}
  assert_eq!(&q.u.ecology_stats()[25..=26],&stocks[..]);assert_eq!(q.u.birth,born);assert_eq!(q.u.temperatures,temp);assert_eq!(q.u.simulation_random_state(),rng);
  assert_eq!(q.u.life_trial.as_ref().unwrap().positions,owners);q.u.life_trial.as_ref().unwrap().audit(&q.u);
 }}
 assert_eq!((yes,no,last),(160,352,64));println!("ACTUAL_SECONDARY02 cases=512 paid=160 refused=352 repeat_last_reserve=64 realNstock_identity_closed=true");
}

#[cfg(all(test,feature="old-terminal-paid-seed"))]
pub(crate) mod actual_old_terminal02 {
 use super::*;use serde_json::{json,Value};use std::cell::RefCell;
 thread_local!{static DATA:RefCell<Option<(Vec<Value>,Option<Value>)>>=RefCell::new(None);}
 pub(crate) fn begin(){DATA.with(|r|assert!(r.borrow_mut().replace((Vec::new(),None)).is_none()));}
 pub(crate) fn drain()->Vec<Value>{DATA.with(|r|{let mut s=r.borrow_mut();let(rows,p)=s.as_mut().unwrap();assert!(p.is_none());std::mem::take(rows)})}
 pub(crate) fn finish(){DATA.with(|r|{let(rows,p)=r.borrow_mut().take().unwrap();assert!(p.is_none()&&rows.is_empty());});}
 fn c4(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
 pub(super) fn before(u:&Universe,i:usize,e:u8,a:u8,n:u8){
  DATA.with(|r|{let mut s=r.borrow_mut();let Some((_,p))=s.as_mut()else{return;};assert!(p.is_none());assert_eq!(u.test_quarters.mode,0);
   assert!(matches!(lifecycle::stage_at(u,i),Stage::Old));assert!(!matches!(lifecycle::stage(u.cells[i].species,u.simulation_ticks,u.birth[i]),Stage::Expired));
   assert!(e>=12&&u.cells[i+1].species==Species::Plant);let tr=u.life_trial.as_ref().unwrap();let mom=tr.positions[i].unwrap();assert_eq!(tr.records[mom].species,Species::Plant);assert!(tr.records[mom].finish.is_none());
   let h=u.height as usize;let x=i/h;assert_eq!((x+(u.simulation_ticks/crate::climate::DAY_TICKS)as usize)%4,0);assert_eq!(((u.simulation_ticks/8)as usize+x*13)%if u.generous_ecology(){96}else{192},0);
   assert!(matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas));
   *p=Some(json!({"tick":u.simulation_ticks,"site":i,"parent":mom,"parentOldBirthStamp":u.birth[i],"physicalAgePhases":lifecycle::age(u.simulation_ticks,u.birth[i]),"headBefore":c4(u.cells[i]),"paidHeadEWN":[e,a,n],"belowPlant":c4(u.cells[i+1]),"belowOwner":tr.positions[i+1],"aboveAdmitted":c4(u.cells[i-1]),"temperature":u.temperatures[i]}));
  });
 }
 pub(super) fn after(u:&Universe,i:usize){
  DATA.with(|r|{let mut s=r.borrow_mut();let Some((rows,p))=s.as_mut()else{return;};let Some(mut v)=p.take()else{return;};
   assert_eq!((v["tick"].as_u64().unwrap(),v["site"].as_u64().unwrap()),(u.simulation_ticks as u64,i as u64));let c=u.cells[i];let tr=u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();assert_eq!(tr.records[id].parent,Some(v["parent"].as_u64().unwrap()as usize));assert_eq!(tr.records[id].birth_tick(),u.simulation_ticks);assert_eq!(tr.records[id].species,Species::Seed);
   let q=v["paidHeadEWN"].as_array().unwrap();assert_eq!((c.species,c.ra,c.rb),(Species::Seed,(q[0].as_u64().unwrap()as u8).min(30),pack(q[1].as_u64().unwrap()as u8,q[2].as_u64().unwrap()as u8)));
   v["seedId"]=json!(id);v["seedAfter"]=json!(c4(c));rows.push(v);
  });
 }
}

#[cfg(test)]
#[test]
fn actual_old_terminal02_paid_head_stage_boundaries(){
 use crate::{lifetime::{self,Trial},scenarios::Scenario};use Species::*;
 let(mut npaid,mut nold,mut refused)=(0usize,0usize,0usize);
 for seed in 1..=24u32{for mode in 0..12u8 {
  let mut q=Scenario::new(9,8);q.u.seed_initial_simulation(seed);let (x,y)=(4usize,2usize);let i=q.idx(x,y);let low=i+1;let top=i-1;
  q.set_with(x,y+1,Plant,50,pack(1,0));if mode==2{q.set_with(x,y+1,Soil,0,3);}
  q.set_with(x,y+2,Soil,3,2);
  q.set(x-1,y-1,Wall);
  // Valid genuine fertile side chute only in the one Old-cap positive.
  if mode==11{q.set_with(x+1,6,Soil,3,2);}
  if mode==3{q.set(x,y-1,Stone);}
  Trial::start(&mut q.u,false);
  if mode!=2{
   lifecycle::born(&mut q.u,low);lifetime::grow(&mut q.u,low,i,Plant,false);
   q.set_with(x,y,Plant,if mode==4{10}else{52},pack(if matches!(mode,0|1|11){2}else{0},if mode==10{2}else{0}));q.u.birth[i]=q.u.birth[low];
  }else{
   // Root-only plant requires a true registered identity.
   lifetime::arrive(&mut q.u,i,Plant);q.set_with(x,y,Plant,52,0);lifecycle::born(&mut q.u,i);
  }
  q.u.temperatures.fill(18);if mode==6{q.u.temperatures[i]=1;}
  let birth=q.u.birth[i];let want=if mode==0{0}else if mode==7{1}else if mode==8{2}else{3};
  let stage_ok=|t|match (want,lifecycle::stage(Plant,t,birth)){(0,Stage::Mature)|(1,Stage::Young)|(2,Stage::Expired)|(3,Stage::Old)=>true,_=>false};
  let mut tick=(0u32..450000u32).step_by(8).find(|&t|stage_ok(t)&&(x+(t/crate::climate::DAY_TICKS)as usize)%4==0&&(t as usize/8+x*13)%192==0).unwrap();
  if mode==9{tick+=8;assert!(stage_ok(tick));}
  if mode==11{q.u.restore_simulation_ticks(tick-2*lifecycle::TICKS_PER_PHASE);lifetime::grow(&mut q.u,i,top,Seed,true);q.set_with(x,y-1,Seed,23,pack(1,0));lifecycle::born(&mut q.u,top);}
  q.u.restore_simulation_ticks(tick);q.u.marks.clear();q.u.generation=q.u.generation.wrapping_add(2);
  let tr=q.u.life_trial.as_ref().unwrap();let owner=tr.positions[i].unwrap();let old=tr.positions[top];let stock=q.u.ecology_stats()[25..=26].to_vec();let before=q.u.grass_seed_birth_observation();
  step_cell(&mut q.u,x,y,if mode==5{0}else{100});
  let on=cfg!(feature="old-terminal-paid-seed");let expected=mode==0||(on&&matches!(mode,1|10|11));assert_eq!(q.u.cells[i].species==Seed,expected,"old-stage mode {mode}, feature {on}");
  if expected{npaid+=1;nold+=usize::from(mode!=0);let tr=q.u.life_trial.as_ref().unwrap();let id=tr.positions[i].unwrap();assert_ne!(owner,id);assert_eq!(tr.records[id].parent,Some(owner));assert_eq!(tr.records[id].birth_tick(),tick);assert!(tr.records[owner].finish.is_none());assert_eq!(tr.positions[low],Some(owner));assert_eq!(q.u.grass_seed_birth_observation()[2],before[2]+1);}
  else{refused+=1;assert_eq!(q.u.grass_seed_birth_observation()[2],before[2]);}
  if mode==8{assert_ne!(q.u.cells[i].species,Plant);}
  if mode==11{let tr=q.u.life_trial.as_ref().unwrap();assert!(tr.records[old.unwrap()].finish.is_none());let pos=q.idx(x+1,y-1);assert_eq!(tr.positions[if on{pos}else{top}],old);}
  assert_eq!(&q.u.ecology_stats()[25..=26],&stock[..]);q.u.life_trial.as_ref().unwrap().audit(&q.u);
 }}
 let old=if cfg!(feature="old-terminal-paid-seed"){72}else{0};assert_eq!((npaid,nold,refused),(24+old,old,264-old));println!("ACTUAL_OLD_TERMINAL02 cases=288 original_mature=24 old_paid={} refused={} source_expiry_preserved=true",old,refused);
}

#[cfg(test)]
#[test]
fn actual_diagonal_soil_root_native_boundaries(){
    use crate::{lifetime::Trial,EMPTY_CELL};
    let enabled=cfg!(feature="grass-real-diagonal-soil-root");
    #[cfg(feature="grass-real-diagonal-soil-root")]begin_diagonal_soil_root_witness();
    let mut rows=Vec::new();let mut anchored=0u32;
    for seed in 1..=48u32{for mode in 0..14usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let i=u.get_index(4,4);let below=i+1;let left=i-9;let right=i+9;let dl=left+1;let dr=right+1;let top=i-1;
        let soil=if mode==1{dr}else{dl};
        u.cells[i]=new_cell(Species::Plant,70,if mode==12{0}else{pack(2,1)},0);
        if mode!=8&&mode!=9{
            u.cells[soil]=if mode==7{new_cell(Species::Organic,pack(3,5),0,0)}else{new_cell(Species::Soil,if mode==10{0}else if mode==12{1}else{5},if mode==3{0}else if mode==12{1}else{3},0)};
        }
        if mode==8{u.cells[left-1]=new_cell(Species::Soil,5,3,0);}
        if mode==4{u.temperatures[soil]=0;}
        match mode{
            1=>u.cells[right]=EMPTY_CELL,
            2|3|4|10|12=>u.cells[below]=EMPTY_CELL,
            5=>{u.cells[below]=new_cell(Species::Soil,5,3,0);u.cells[left]=EMPTY_CELL;},
            6=>{},
            13=>{u.cells[below]=new_cell(Species::Water,110,0,0);u.cells[left]=new_cell(Species::Stone,0,0,0);},
            _=>{u.cells[below]=EMPTY_CELL;u.cells[left]=EMPTY_CELL;},
        }
        if mode==11{u.cells[top]=new_cell(Species::Plant,66,pack(2,1),0);u.cells[left-1]=new_cell(Species::Soil,5,3,0);}
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);if mode==11{lifecycle::born(&mut u,top);}
        u.restore_simulation_ticks(9600);u.marks.clear();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"stock":quarter_bridge::stock_plus_quarters(u)});
        let prior=u.cells.clone();let before=snap(&u);transport(&mut u);let after=snap(&u);
        assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);u.life_trial.as_ref().unwrap().audit(&u);
        let eligible=matches!(mode,0|1|2|3|4|10|12);
        let saved=enabled&&eligible;
        if saved{
            anchored+=1;assert_eq!(u.cells[i].species,Species::Plant);assert!(u.rooted_plants[i]);
            let(dw,dn)=match mode{3=>(0,1),4=>(0,0),10|12=>(1,0),_=>(1,1)};
            assert_eq!((u.cells[soil].ra,u.cells[soil].rb),(prior[soil].ra-dn,prior[soil].rb-dw));
            assert_eq!(u.cells[i].rb,pack(water(prior[i].rb)+dw,nutrient(prior[i].rb)+dn));
            assert_eq!(u.cells[i].ra,prior[i].ra);
        }else if !matches!(mode,5|11){assert_eq!(u.cells[i].species,Species::Organic);}
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"saved":saved,"before":before,"after":after}));
    }}
    assert_eq!(anchored,if enabled{336}else{0});
    #[cfg(feature="grass-real-diagonal-soil-root")]{
        let v=take_diagonal_soil_root_witness();let contexts=v["actualAnchorContexts"].as_array().unwrap();
        assert_eq!(contexts.iter().map(|v|v["visits"].as_u64().unwrap()).sum::<u64>(),336);
        assert_eq!(v["actualWaterMineralPayments"].as_array().unwrap().len(),288);
    }
    if let Ok(path)=std::env::var("SAND_DIAGONAL_ROOT_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_DIAGONAL_SOIL_ROOT enabled={} cases={} actualNewRoot={} realPhysicalMaterialAndIdentity=true",enabled,rows.len(),anchored);
}
#[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
#[test]
fn actual_diagonal_soil_root_finegrain_blocked_negative(){
    use crate::{lifetime::Trial,EMPTY_CELL};
    for seed in 1..=48u32{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let i=u.get_index(4,4);let source=u.get_index(2,4);let target=u.get_index(3,4);
        u.cells[i]=new_cell(Species::Plant,70,pack(2,1),0);
        u.cells[source]=new_cell(Species::Plant,95,pack(3,1),0);
        u.cells[target]=EMPTY_CELL;u.cells[source+1]=new_cell(Species::Soil,5,3,0);u.cells[target+1]=new_cell(Species::Soil,5,3,0);
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);lifecycle::born(&mut u,source);
        let t=u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(9);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
        u.restore_simulation_ticks(9600);u.generation=2;u.marks.clear();
        u.test_quarters.mode=1;u.test_quarters.r374_require_operation_edge=true;u.test_quarters.r374_prefer_wet_upper_one=true;u.test_quarters.independent_runtime_link_decisions=true;
        assert!(quarter_bridge::offer_reserve_branch(&mut u,source,target,3,1,95));assert!(quarter_bridge::blocks_whole(&u,target));
        let ledger=quarter_bridge::stock_plus_quarters(&u);let rng=u.simulation_random_state();
        transport(&mut u);assert_eq!(u.cells[i].species,Species::Organic);assert_eq!(u.cells[source].species,Species::Plant);
        assert!(quarter_bridge::blocks_whole(&u,target));assert_eq!(quarter_bridge::stock_plus_quarters(&u),ledger);assert_eq!(u.simulation_random_state(),rng);
        u.life_trial.as_ref().unwrap().audit(&u);
    }
    println!("ACTUAL_DIAGONAL_REAL_QUARTER_BLOCK 48 genuine paid grain occupations prevent fabricated rooting");
}


#[cfg(test)]
#[test]
fn actual_gravity_isolated_root_seat_native_boundaries(){
    use crate::{lifetime::Trial,EMPTY_CELL,SandApi};
    let enabled=cfg!(feature="grass-gravity-isolated-root-seat");
    let mut rows=Vec::new();let(mut saved,mut paid)=(0usize,0usize);
    for seed in 1..=48u32{for mode in 0..23usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let y=if mode==20{7}else{4};let i=u.get_index(4,y);let j=i+1;let k=i+2;
        let(w,n,e)=match mode{0=>(0,0,70),1=>(2,1,75),2=>(6,4,80),3=>(0,0,60),4=>(1,0,65),16=>(2,0,0),_=>(2,1,70)};
        u.cells[i]=new_cell(Species::Plant,e,pack(w,n),0);u.cells[j]=EMPTY_CELL;
        if mode!=20{u.cells[k]=new_cell(Species::Soil,if mode==6{0}else{3},if mode==5{0}else{3},0);}
        match mode{
            7=>u.temperatures[k]=0,
            8=>u.cells[j]=new_cell(Species::Water,110,0,0),
            9=>u.cells[j]=new_cell(Species::Wall,0,0,0),
            10=>u.cells[k]=EMPTY_CELL,
            11=>u.cells[i-9]=new_cell(Species::Plant,60,pack(1,1),0),
            12=>u.cells[i-9]=new_cell(Species::Soil,4,3,0),
            13=>u.cells[j+9]=new_cell(Species::Soil,4,3,0),
            14=>{u.cells[j+9]=new_cell(Species::Plant,60,pack(1,1),0);u.cells[k+9]=new_cell(Species::Soil,4,3,0);},
            17=>u.temperatures[i]=2,
            18=>u.cells[j-9]=new_cell(Species::Fire,100,0,0),
            19=>{u.cells[i-1]=new_cell(Species::Seed,30,pack(1,1),0);u.cells[i-2]=EMPTY_CELL;u.cells[j]=new_cell(Species::Soil,4,3,0);u.cells[k+9]=EMPTY_CELL;u.test_shared_bed=true;},
            21=>u.cells[j]=new_cell(Species::Steam,110,crate::climate::HUMID_VAPOR,0),
            22=>u.cells[k]=new_cell(Species::Organic,pack(3,3),0,0),
            _=>{}
        }
        Trial::start(&mut u,false);
        for q in 0..u.cells.len(){if matches!(u.cells[q].species,Species::Plant|Species::Seed){lifecycle::born(&mut u,q);}}
        if mode==19{
            assert!(crate::shared_bed::try_park(&mut u,i-1));assert!(u.shared_bed.has_claim(i));
            let bed=u.cells[j];SandApi{x:4,y:y+1,universe:&mut u}.move_to(1,1,bed,false);
            assert_eq!(u.cells[j].species,Species::Empty);assert!(u.shared_bed.has_claim(i));assert_eq!(u.cells[k].species,Species::Soil);
        }
        let limit=lifecycle::assigned_limit_ticks(Species::Plant,0);
        let tick=match mode{3=>1200,4=>limit-1200,15=>limit,_=>9600};
        u.restore_simulation_ticks(tick);u.generation=2;u.marks.clear();
        if mode==3{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Young));}
        if mode==4{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Old));}
        if mode==15{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Expired));}
        #[cfg(feature="grass-gravity-isolated-root-seat")] begin_gravity_root_seat_witness();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"rooted":u.rooted_plants,"queue":u.root_queue,"shared":u.shared_bed.checkpoint(),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);let owner=u.life_trial.as_ref().unwrap().positions[i].unwrap();
        let body=u.cells[i];let bed=u.cells[k.min(u.cells.len()-1)];let source_stamp=u.birth[i];let source_heat=u.temperatures[i];
        transport(&mut u);let after=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        let allowed=mode<=4;
        if enabled&&allowed{
            saved+=1;
            assert_eq!((u.cells[i].species,u.cells[j].species,u.cells[j].ra,u.cells[j].rb,u.cells[k]),(Species::Empty,Species::Plant,body.ra,body.rb,bed));
            assert_eq!((u.birth[i],u.birth[j],u.temperatures[j]),(0,source_stamp,source_heat));assert!(u.rooted_plants[j]&&!u.rooted_plants[i]);
            assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(owner));
        }
        u.restore_simulation_ticks(tick+8);u.marks.clear();transport(&mut u);let after_next=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        assert_eq!(before["stock"],after_next["stock"]);assert_eq!(before["rng"],after_next["rng"]);
        #[cfg(feature="grass-gravity-isolated-root-seat")] let witness=take_gravity_root_seat_witness();
        #[cfg(not(feature="grass-gravity-isolated-root-seat"))] let witness=serde_json::json!({"actualGravitySeats":[],"actualNextNativeDirectPayments":[]});
        let mv=witness["actualGravitySeats"].as_array().unwrap();let py=witness["actualNextNativeDirectPayments"].as_array().unwrap();
        assert_eq!(mv.len(),usize::from(enabled&&allowed));
        if enabled&&allowed{
            let dw=u8::from(w<MAX_WATER);let dn=u8::from(n<4&&w+dw>0);
            assert_eq!(u.cells[j].rb,pack(w+dw,n+dn));assert_eq!((u.cells[k].ra,u.cells[k].rb),(bed.ra-dn,bed.rb-dw));
            assert_eq!(py.len(),usize::from(dw+dn>0));paid+=py.len();
            assert_eq!(u.life_trial.as_ref().unwrap().positions[j],Some(owner));assert_eq!(u.birth[j],source_stamp);
        }else{assert!(py.is_empty());}
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"source":i,"landing":j,"soil":k,"eligible":allowed,"moved":enabled&&allowed,"before":before,"after":after,"afterNext":after_next,"witness":witness}));
    }}
    assert_eq!(rows.len(),1104);assert_eq!(saved,if enabled{240}else{0});assert_eq!(paid,if enabled{192}else{0});
    if let Ok(path)=std::env::var("SAND_GRAVITY_ROOT_SEAT_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_GRAVITY_ISOLATED_ROOT_SEAT enabled={} cases=1104 actualMoved={} actualNextDirectPayments={} exactBodyAndSoil=true",enabled,saved,paid);
}

#[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
#[test]
fn actual_gravity_root_real_paid_finegrain_block(){
    use crate::{lifetime::Trial,EMPTY_CELL,SandApi};
    let mut rows=Vec::new();
    for seed in 1..=48u32{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let i=u.get_index(4,4);let j=i+1;let k=j+1;let donor=u.get_index(3,5);let away=u.get_index(2,5);
        u.cells[i]=new_cell(Species::Plant,70,pack(2,1),0);u.cells[j]=EMPTY_CELL;u.cells[k]=new_cell(Species::Soil,3,3,0);
        u.cells[donor]=new_cell(Species::Plant,95,pack(3,1),0);u.cells[donor+1]=new_cell(Species::Soil,5,3,0);
        u.cells[away]=EMPTY_CELL;u.cells[away+1]=new_cell(Species::Soil,5,3,0);
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);lifecycle::born(&mut u,donor);
        let t=u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(9);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
        u.restore_simulation_ticks(9600);u.generation=2;u.marks.clear();
        u.test_quarters.mode=1;u.test_quarters.r374_require_operation_edge=true;u.test_quarters.r374_prefer_wet_upper_one=true;u.test_quarters.independent_runtime_link_decisions=true;
        assert!(quarter_bridge::offer_reserve_branch(&mut u,donor,j,3,1,95));assert!(quarter_bridge::blocks_whole(&u,j));
        let c=u.cells[donor];SandApi{x:3,y:5,universe:&mut u}.move_to(-1,0,c,false);u.marks.clear();
        assert_eq!(u.cells[donor].species,Species::Empty);assert_eq!(u.cells[j].species,Species::Empty);assert_eq!(u.cells[k].species,Species::Soil);
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"rooted":u.rooted_plants,"queue":u.root_queue,"bank":quarter_bridge::physical_snapshot(u),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);transport(&mut u);let after=snap(&u);
        assert_eq!(u.cells[i].species,Species::Organic);assert_eq!(u.cells[away].species,Species::Plant);
        assert!(quarter_bridge::blocks_whole(&u,j));assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        assert_eq!(before["bank"],after["bank"]);u.life_trial.as_ref().unwrap().audit(&u);
        rows.push(serde_json::json!({"seed":seed,"source":i,"landing":j,"soil":k,"before":before,"after":after}));
    }
    if let Ok(path)=std::env::var("SAND_GRAVITY_ROOT_REAL_FINE_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_GRAVITY_ROOT_REAL_FINE_BLOCK 48 exact genuine paid quarter occupations stop gravity");
}


#[cfg(test)]
#[test]
fn actual_third_contiguous_root_mineral_native_boundaries(){
    use crate::{lifetime::Trial,EMPTY_CELL};
    let enabled=cfg!(feature="grass-root-contiguous-third-mineral");
    let mut rows=Vec::new();let mut paid=0usize;
    for seed in 1..=48u32{for mode in 0..25usize{
        let mut u=Universe::new(11,11);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let i=u.get_index(5,4);let j=i+1;let k=if mode==2{u.get_index(4,5)}else{i+2};let l=if mode==2{u.get_index(4,6)}else{i+3};
        let(w,n,e)=match mode{0=>(0,0,70),1=>(2,0,76),2=>(2,0,80),3=>(2,0,60),4=>(1,0,72),10|21=>(0,0,70),18=>(2,1,70),22=>(2,0,0),_=>(2,0,70)};
        u.cells[i]=new_cell(Species::Plant,e,pack(w,n),0);
        u.cells[j]=new_cell(Species::Soil,if mode==5{1}else{0},if mode==10{1}else if mode==21{0}else{3},0);
        u.cells[k]=new_cell(Species::Soil,match mode{6=>2,7=>1,_=>0},if mode==11||mode==21{0}else{3},0);
        u.cells[l]=new_cell(Species::Soil,match mode{8=>1,3=>3,_=>2},if mode==12{0}else{3},0);
        match mode{
            3|9=>{let q=u.get_index(6,7);u.cells[q]=new_cell(Species::Plant,65,pack(6,4),0);},
            13=>u.temperatures[j]=0,14=>u.temperatures[k]=0,15=>u.temperatures[l]=0,
            16=>u.cells[k]=new_cell(Species::Wall,0,0,0),
            17=>u.cells[l]=EMPTY_CELL,
            23=>{u.cells[l]=EMPTY_CELL;let q=u.get_index(6,7);u.cells[q]=new_cell(Species::Soil,3,3,0);},
            24=>{u.cells[i-1]=new_cell(Species::Seed,30,pack(1,1),0);u.cells[i-2]=EMPTY_CELL;u.test_shared_bed=true;},
            _=>{}
        }
        Trial::start(&mut u,false);
        for q in 0..u.cells.len(){if matches!(u.cells[q].species,Species::Plant|Species::Seed){lifecycle::born(&mut u,q);}}
        if mode==24{assert!(crate::shared_bed::try_park(&mut u,i-1));assert!(u.shared_bed.has_claim(i));}
        let limit=lifecycle::assigned_limit_ticks(Species::Plant,0);let tick=match mode{4=>limit-1200,19=>1200,20=>limit,_=>9600};
        u.restore_simulation_ticks(tick);u.generation=2;u.marks.clear();
        if mode==4{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Old));}
        if mode==19{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Young));}
        if mode==20{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Expired));}
        #[cfg(feature="grass-root-contiguous-third-mineral")] begin_third_root_mineral_witness();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
            "rooted":u.rooted_plants,"queue":u.root_queue,"shared":u.shared_bed.checkpoint(),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);transport(&mut u);let after=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        #[cfg(feature="grass-root-contiguous-third-mineral")] let witness=take_third_root_mineral_witness();
        #[cfg(not(feature="grass-root-contiguous-third-mineral"))] let witness:Vec<serde_json::Value>=Vec::new();
        let yes=enabled&&mode<=4;assert_eq!(witness.len(),usize::from(yes),"mode {} seed {}",mode,seed);
        if yes{
            let v=&witness[0];assert_eq!((v["root"].as_u64().unwrap()as usize,v["first"].as_u64().unwrap()as usize,v["second"].as_u64().unwrap()as usize,v["donor"].as_u64().unwrap()as usize),(i,j,k,l));
            assert_eq!(nutrient(u.cells[i].rb),1);assert_eq!(u.cells[l].ra,if mode==3{2}else{1});paid+=1;
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"root":i,"first":j,"second":k,"donor":l,"eligible":mode<=4,"applied":yes,"before":before,"after":after,"witness":witness}));
    }}
    assert_eq!(rows.len(),1200);assert_eq!(paid,if enabled{240}else{0});
    if let Ok(path)=std::env::var("SAND_THIRD_CONTIGUOUS_ROOT_MINERAL_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_THIRD_CONTIGUOUS_ROOT_MINERAL enabled={} cases=1200 actualPaid={} exactContiguousSoilMineral=true",enabled,paid);
}

#[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
#[test]
fn actual_third_root_mineral_real_paid_fine_block(){
    use crate::{lifetime::Trial,EMPTY_CELL,SandApi};
    let mut rows=Vec::new();
    for seed in 1..=48u32{
        let mut u=Universe::new(11,11);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let i=u.get_index(5,4);let j=i+1;let k=i+2;let l=i+3;let seed_parent=u.get_index(4,6);let away=u.get_index(3,6);let soilmove=u.get_index(6,6);
        u.cells[i]=new_cell(Species::Plant,70,pack(2,0),0);u.cells[j]=new_cell(Species::Soil,0,3,0);u.cells[k]=EMPTY_CELL;u.cells[l]=new_cell(Species::Soil,3,3,0);
        u.cells[seed_parent]=new_cell(Species::Plant,95,pack(3,1),0);u.cells[seed_parent+1]=new_cell(Species::Soil,5,3,0);
        u.cells[away]=EMPTY_CELL;u.cells[away+1]=new_cell(Species::Soil,5,3,0);u.cells[soilmove]=new_cell(Species::Soil,0,3,0);
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);lifecycle::born(&mut u,seed_parent);
        let t=u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(11);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
        u.restore_simulation_ticks(9600);u.generation=2;u.marks.clear();
        u.test_quarters.mode=1;u.test_quarters.r374_require_operation_edge=true;u.test_quarters.r374_prefer_wet_upper_one=true;u.test_quarters.independent_runtime_link_decisions=true;
        assert!(quarter_bridge::offer_reserve_branch(&mut u,seed_parent,k,3,1,95));assert!(quarter_bridge::blocks_whole(&u,k));
        let c=u.cells[seed_parent];SandApi{x:4,y:6,universe:&mut u}.move_to(-1,0,c,false);
        let soil=u.cells[soilmove];SandApi{x:6,y:6,universe:&mut u}.move_to(-1,0,soil,false);u.marks.clear();
        assert_eq!(u.cells[k].species,Species::Soil);assert_eq!(u.cells[k].ra,0);assert!(quarter_bridge::blocks_whole(&u,k));
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
            "rooted":u.rooted_plants,"queue":u.root_queue,"bank":quarter_bridge::physical_snapshot(u),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);transport(&mut u);let after=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        assert_eq!(nutrient(u.cells[i].rb),0);assert_eq!(u.cells[l].ra,3);assert!(quarter_bridge::blocks_whole(&u,k));
        assert_eq!(before["bank"],after["bank"]);assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        rows.push(serde_json::json!({"seed":seed,"root":i,"first":j,"second":k,"donor":l,"before":before,"after":after}));
    }
    if let Ok(path)=std::env::var("SAND_THIRD_CONTIGUOUS_ROOT_REAL_FINE_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_THIRD_ROOT_REAL_FINE_BLOCK 48 genuine paid fine occupations stop the third soil route");
}

// Isolated true native reserve transfer controls. All source/matter setup is
// explicit; linked controls create the actual native operation, never a
// forged identity-based link or unrelated artificial stock.
#[cfg(all(test,feature="physical-quarter-bank-runtime"))]
#[test]
fn actual_unlinked_last_root_native_boundaries(){
    use crate::{lifetime::Trial,EMPTY_CELL,SandApi};
    let enabled=cfg!(feature="grass-unlinked-root-last-mineral");
    let mut rows=Vec::new();let(mut held,mut linked,mut restored)=(0,0,0);
    for seed in 1..=48u32{for mode in 0..21usize{
        let mut u=Universe::new(11,11);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let a=if mode==19{u.get_index(4,4)}else{u.get_index(5,4)};
        let b=if mode==19{u.get_index(5,4)}else{a+1};
        let bed=if mode==2{b+11}else{b+1};
        let n=match mode{5=>2,6=>0,_=>1};
        let an=match mode{1=>1,7=>2,_=>0};
        u.cells[b]=new_cell(Species::Plant,if mode==13{0}else{88},pack(if mode==12{0}else{3},n),0);
        u.cells[a]=new_cell(Species::Plant,40,pack(1,an),0);
        u.cells[bed]=new_cell(Species::Soil,if mode==8{1}else{0},if mode==9{0}else{3},0);
        if mode==10{u.temperatures[bed]=0;}
        if mode==11{u.cells[b+11]=new_cell(Species::Organic,pack(2,2),0,0);}
        if mode==14{u.temperatures[b]=2;}
        if mode==16{u.cells[a]=new_cell(Species::Soil,1,2,0);}
        if mode==17||mode==18{
            // Real shared-bed low_bed requires both a rooted lower host
            // and a genuine open above or side of the actual Seed.
            u.cells[a]=new_cell(Species::Seed,26,pack(1,1),0);
            u.cells[a-1]=EMPTY_CELL;u.test_shared_bed=true;
        }
        if mode==18{
            // Independent actual upper plant starts at a separate rooted
            // site. After real parking it can physically occupy a again.
            u.cells[a-11]=new_cell(Species::Plant,40,pack(1,0),0);
            u.cells[b-11]=new_cell(Species::Soil,0,3,0);
        }
        if mode==20{u.cells[bed]=new_cell(Species::Wall,0,0,0);u.cells[a-11]=new_cell(Species::Soil,0,3,0);}
        Trial::start(&mut u,false);
        for j in 0..u.cells.len(){if matches!(u.cells[j].species,Species::Plant|Species::Seed){lifecycle::born(&mut u,j);}}
        let tr=u.life_trial.as_mut().unwrap();tr.r373_enable_direct_vertical_proof(11);tr.r376_enable_atomic_host_restore();tr.r377_enable_operation_graph();
        let limit=lifecycle::assigned_limit_ticks(Species::Plant,0);
        // The genuine restore resets physical operation links. Do this
        // first; create the real native links at an actual Young time.
        let tick=match mode{3|16|17=>1200,4=>limit-1200,15=>limit,_=>9600};
        u.restore_simulation_ticks(tick);u.generation=2;u.marks.clear();
        if mode==16||mode==17{
            assert!(matches!(lifecycle::stage_at(&u,b),Stage::Young));
            if mode==17{assert!(crate::shared_bed::try_park(&mut u,a));assert_eq!(u.cells[a],EMPTY_CELL);u.cells[a]=new_cell(Species::Soil,1,2,0);}
            let(mut w,mut nr,mut e)=(3,1,88);
            assert!(crate::sprout::extend(&mut u,b,b%11,&mut w,&mut nr,&mut e));u.cells[b].ra=e;u.cells[b].rb=pack(w,nr);
            assert!(u.plant_links.direct(a)&&u.plant_links.graph_path(a).is_some());
            if mode==17{
                u.temperatures[b]=-13;crate::shared_bed::step(&mut u);u.temperatures[b]=20;
                assert!(u.plant_links.direct(a)&&u.plant_links.graph_path(a).is_none());
                restored+=1;
            }else{linked+=1;}
        }
        if mode==18{
            let before_stock=quarter_bridge::stock_plus_quarters(&u);
            assert!(crate::shared_bed::try_park(&mut u,a));assert_eq!(u.cells[a].species,Species::Empty);
            assert!(u.shared_bed.has_claim(b));
            let source=a-11;let c=u.cells[source];let owner=u.life_trial.as_ref().unwrap().positions[source];
            let birth=u.birth[source];let temp=u.temperatures[source];
            SandApi{x:4,y:4,universe:&mut u}.move_to(1,0,c,false);
            assert_eq!((u.cells[a].species,u.cells[a].ra,u.cells[a].rb,u.birth[a],u.temperatures[a]),(c.species,c.ra,c.rb,birth,temp));
            assert_eq!(u.life_trial.as_ref().unwrap().positions[a],owner);
            assert!(u.shared_bed.has_claim(b));assert_eq!(quarter_bridge::stock_plus_quarters(&u),before_stock);
        }
        #[cfg(feature="grass-unlinked-root-last-mineral")]
        if mode==16||mode==17{assert!(u.plant_links.proven_vertical_reserve_edge(a,b));}
        #[cfg(feature="grass-unlinked-root-last-mineral")]
        if mode!=16&&mode!=17{assert!(!u.plant_links.proven_vertical_reserve_edge(a,b));}
        u.marks.clear();
        assert_eq!(u.cells[a].species,Species::Plant);assert_eq!(u.cells[b].species,Species::Plant);
        let t=u.life_trial.as_ref().unwrap();
        if mode==16||mode==17{assert_eq!(t.positions[a],t.positions[b]);}else{assert_ne!(t.positions[a],t.positions[b]);}
        #[cfg(feature="grass-unlinked-root-last-mineral")] begin_unlinked_last_witness();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
            "rooted":u.rooted_plants,"queue":u.root_queue,"shared":u.shared_bed.checkpoint(),"graph":crate::plant_links::audit(u),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);transport(&mut u);let after=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        #[cfg(feature="grass-unlinked-root-last-mineral")] let witness=take_unlinked_last_witness();
        #[cfg(not(feature="grass-unlinked-root-last-mineral"))] let witness:Vec<serde_json::Value>=Vec::new();
        let yes=enabled&&mode<=4;assert_eq!(witness.len(),usize::from(yes),"mode {} seed {}",mode,seed);
        if yes{assert_eq!(nutrient(u.cells[b].rb),1);assert_eq!(nutrient(u.cells[a].rb),an);held+=1;}
        assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"upper":a,"lower":b,"bed":bed,"eligible":mode<=4,"retained":yes,"before":before,"after":after,"witness":witness}));
    }}
    assert_eq!(rows.len(),1008);assert_eq!((held,linked,restored),(if enabled{240}else{0},48,48));
    if let Ok(path)=std::env::var("SAND_UNLINKED_LAST_ROOT_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_UNLINKED_LAST_ROOT enabled={} cases=1008 retained={} realGrowth=48 realAtomicRestored=48",enabled,held);
}
#[cfg(all(test,feature="physical-quarter-self-funded-native-branch"))]
#[test]
fn actual_unlinked_last_root_real_paid_fine(){
    use crate::{lifetime::Trial,EMPTY_CELL,SandApi};
    let mut rows=Vec::new();
    for seed in 1..=48u32{
        let mut u=Universe::new(11,11);u.seed_initial_simulation(seed);u.cells.fill(new_cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        let a=u.get_index(5,4);let b=a+1;let bed=b+1;let giver=u.get_index(4,4);let away=u.get_index(3,4);let moving=u.get_index(6,4);
        u.cells[b]=new_cell(Species::Plant,88,pack(3,1),0);u.cells[bed]=new_cell(Species::Soil,0,3,0);u.cells[a]=EMPTY_CELL;
        u.cells[giver]=new_cell(Species::Plant,95,pack(3,1),0);u.cells[giver+1]=new_cell(Species::Soil,5,3,0);
        u.cells[moving]=new_cell(Species::Plant,40,pack(1,0),0);u.cells[moving+1]=new_cell(Species::Soil,0,3,0);
        u.cells[away]=EMPTY_CELL;u.cells[away+1]=EMPTY_CELL;
        Trial::start(&mut u,false);for j in (0..u.cells.len()).filter(|&j|u.cells[j].species==Species::Plant).collect::<Vec<_>>(){lifecycle::born(&mut u,j);}
        let t=u.life_trial.as_mut().unwrap();t.r373_enable_direct_vertical_proof(11);t.r376_enable_atomic_host_restore();t.r377_enable_operation_graph();
        u.restore_simulation_ticks(9600);u.generation=2;u.marks.clear();
        u.test_quarters.mode=1;u.test_quarters.r374_require_operation_edge=true;u.test_quarters.r374_prefer_wet_upper_one=true;u.test_quarters.independent_runtime_link_decisions=true;
        assert!(quarter_bridge::offer_reserve_branch(&mut u,giver,a,3,1,95));
        let c=u.cells[giver];SandApi{x:4,y:4,universe:&mut u}.move_to(-1,0,c,false);
        // Move the same actual fertile bed with its original payer;
        // otherwise the lower independent root would refill naturally
        // from the previous adjacent bed after its genuine N transfer.
        let rich=u.cells[giver+1];let heat=u.temperatures[giver+1];
        let before_stock=quarter_bridge::stock_plus_quarters(&u);
        SandApi{x:4,y:5,universe:&mut u}.move_to(-1,0,rich,false);
        let moved=u.cells[away+1];let vacant=u.cells[giver+1];
        // The real particle move preserves its species, pore water,
        // mineral and heat but writes the standard next generation clock.
        assert_eq!((moved.species,moved.ra,moved.rb,moved.clock,u.temperatures[away+1]),(rich.species,rich.ra,rich.rb,u.generation.wrapping_add(1),heat));
        assert_eq!((vacant.species,vacant.ra,vacant.rb),(Species::Empty,0,0));
        assert_eq!(quarter_bridge::stock_plus_quarters(&u),before_stock);
        let c=u.cells[moving];SandApi{x:6,y:4,universe:&mut u}.move_to(-1,0,c,false);u.marks.clear();
        assert_eq!(u.cells[a].species,Species::Plant);assert!(quarter_bridge::blocks_whole(&u,a));
        #[cfg(feature="grass-unlinked-root-last-mineral")] begin_unlinked_last_witness();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,
            "rooted":u.rooted_plants,"queue":u.root_queue,"graph":crate::plant_links::audit(u),"bank":quarter_bridge::physical_snapshot(u),"stock":quarter_bridge::stock_plus_quarters(u)});
        let before=snap(&u);transport(&mut u);let after=snap(&u);u.life_trial.as_ref().unwrap().audit(&u);
        #[cfg(feature="grass-unlinked-root-last-mineral")] assert!(take_unlinked_last_witness().is_empty());
        assert_eq!(nutrient(u.cells[a].rb),1);assert_eq!(nutrient(u.cells[b].rb),0);
        assert_eq!(before["bank"],after["bank"]);assert_eq!(before["stock"],after["stock"]);assert_eq!(before["rng"],after["rng"]);
        rows.push(serde_json::json!({"seed":seed,"upper":a,"lower":b,"bed":bed,"before":before,"after":after}));
    }
    if let Ok(path)=std::env::var("SAND_UNLINKED_LAST_ROOT_FINE_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_UNLINKED_LAST_ROOT_FINE 48 actual paid fine occupied contact kept original transfer");
}
