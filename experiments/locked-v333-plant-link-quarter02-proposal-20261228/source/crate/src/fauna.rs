//! One-cell terrestrial consumers. ra = energy; rb = mineral:4 | water:4.
//! Local search, gravity, escape and reproduction, one update per eight ticks.
use super::{Cell,Species,Universe,EMPTY_CELL};
use super::lifecycle::{self,Stage,Outcome};
use super::botany::{water,nutrient,pack,MAX_WATER,MAX_RESERVE};
use rand::Rng;
// The 84-step arm improved both species in the three paired basins.
pub const MAINTENANCE_STRIDE:u32=84;
pub const SIGHT:i32=9;
pub const SEARCH_LIMIT:usize=48;
const PREY_ENERGY:u8=42;

// Keep native experiments on exactly the same defaults as gameplay.
#[inline]
fn sight(_u:&Universe)->i32 {
    #[cfg(test)]
    { _u.test_predator_sight }
    #[cfg(not(test))]
    { SIGHT }
}
#[inline]
fn parts_grass(_u:&Universe)->bool {
    #[cfg(test)]
    { _u.habitat.part_grass }
    #[cfg(not(test))]
    { true }
}
pub fn is_animal(s:Species)->bool {matches!(s,Species::Mite|Species::Predator)}
fn food(s:Species,t:Species)->bool {
    // Mites graze plants, seeds and fungal tissue: the colony's natural
    // consumer, so a bloom can be suppressed by animals rather than only by
    // erasing it.
    match s {
        Species::Mite=>matches!(t,Species::Plant|Species::Seed|Species::Fungus|Species::TreeSeed|Species::TreeLeaf),
        Species::Predator=>t==Species::Mite,_=>false
    }
}
#[cfg(feature="mite-paid-detrital-energy")]
fn paid_detrital_energy(u:&mut Universe,i:usize,x:i32,y:i32,offset:usize)->bool{
    let a=u.cells[i];
    if !u.generous_ecology()||a.species!=Species::Mite||a.ra>=72{return false;}
    let adjacent=||ADJ.iter().cycle().skip(offset).take(8).copied();
    if adjacent().filter_map(|(dx,dy)|index(u,x+dx,y+dy)).any(|j|food(Species::Mite,u.cells[j].species)){return false;}
    if water(a.rb)==0&&adjacent().filter_map(|(dx,dy)|index(u,x+dx,y+dy)).any(|j|drinkable(u,j)){return false;}
    let Some(j)=adjacent().filter_map(|(dx,dy)|index(u,x+dx,y+dy))
        .find(|&j|{let b=u.cells[j];b.species==Species::Organic&&u.temperatures[j]>0&&b.rb<=super::soil::DECAY_DONE-4})else{return false;};
    let b=u.cells[j];let n=nutrient(b.ra);let own=nutrient(a.rb);
    // Same actual four-unit unfinished organic decay cost as fungal digestion.
    // Optional spare N is separately paid by the real source's stored reserve.
    let take_n=u8::from(cfg!(feature="mite-paid-detrital-spare-mineral")&&own==0&&n>=2);
    u.cells[j].rb=b.rb+4;
    u.cells[j].ra=pack(water(b.ra),n-take_n);
    u.cells[i].ra=a.ra+8;
    u.cells[i].rb=pack(water(a.rb),own+take_n);
    #[cfg(test)] actual_detritus02::paid(u,i,j,a,b);
    true
}
// An already energetic, hydrated but mineral-deficient Mite can use the
// same one action to take stored mineral from real adjacent litter instead
// of destroying the actual selected low-reserve Plant or a real fine seed
// whose ordinary bite would add no mineral. No energy or water is granted.
// The donor retains its last mineral and a larger remainder when it is
// directly contacting living producer tissue. No new RNG draw or search
// outside the original eight-neighbor action radius.
#[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]
fn paid_litter_instead_producer(u:&mut Universe,i:usize,target:usize,x:i32,y:i32,offset:usize,mature:bool,quarter:bool)->bool{
    let a=u.cells[i];let b=u.cells[target];let t=u.temperatures[i];
    if u.test_quarters.mode!=1||!u.generous_ecology()||!mature||a.species!=Species::Mite||
        !(72..=79).contains(&a.ra)||water(a.rb)==0||nutrient(a.rb)!=0||
        !(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t){return false;}
    if quarter{
        let h=u.height as usize;
        if (i/h).abs_diff(target/h)+(i%h).abs_diff(target%h)!=1||
            !super::botany::quarter_bridge::blocks_whole(u,target){return false;}
        // The separate ready-appetite profile already declines this actual
        // hydrated quarter meal. Do not override that independent choice.
        if cfg!(feature="physical-quarter-mite-paid-need"){return false;}
    }else if b.species!=Species::Plant||b.ra>=46||u.shared_bed.has_claim(target){return false;}
    let root_contact=|u:&Universe,j:usize|{
        let h=u.height as usize;let (x,y)=((j/h)as i32,(j%h)as i32);
        ADJ[..4].iter().any(|&(dx,dy)|matches!(species(u,x+dx,y+dy),Species::Plant|Species::Seed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf|Species::TreeSeed))
    };
    let Some((j,contact))=ADJ.iter().cycle().skip(offset).take(8).filter_map(|&(dx,dy)|index(u,x+dx,y+dy))
        .find_map(|j|{
            let d=u.cells[j];
            if j==target||d.species!=Species::Organic||u.temperatures[j]<=0||nutrient(d.ra)<2||u.shared_bed.has_claim(j){return None;}
            let contact=root_contact(u,j);
            (nutrient(d.ra)>=if contact{3}else{2}).then_some((j,contact))
        })else{return false;};
    let d=u.cells[j];
    #[cfg(test)]
    let witness=u.life_trial.as_ref().map(|tr|{
        let mite=tr.positions[i].expect("real mineral-deficient Mite");
        let target_id=if quarter{None}else{tr.positions[target]};
        let grain=if quarter{Some(super::botany::quarter_bridge::actual_first_selected_quarter_identity(u,target).expect("actual selected fine-grain identity"))}else{None};
        (mite,target_id,grain,u.birth[i],u.birth[target],u.temperatures[target],u.simulation_random_state())
    });
    u.cells[j].ra=pack(water(d.ra),nutrient(d.ra)-1);
    u.cells[i].rb=pack(water(a.rb),1);
    #[cfg(test)]
    if let Some((mite,owner,grain,stamp,target_stamp,target_heat,rng))=witness{
        let tr=u.life_trial.as_ref().unwrap();let c=u.cells[i];let after=u.cells[j];
        assert_eq!((c.species,c.ra,c.rb,c.clock),(a.species,a.ra,pack(water(a.rb),1),a.clock));
        assert_eq!((after.species,after.rb,after.clock,after.ra),(d.species,d.rb,d.clock,pack(water(d.ra),nutrient(d.ra)-1)));
        assert_eq!(u.cells[target],b);assert_eq!((u.birth[i],u.birth[target],u.temperatures[target]),(stamp,target_stamp,target_heat));
        assert_eq!(u.simulation_random_state(),rng);assert_eq!(tr.positions[i],Some(mite));
        if quarter{assert_eq!(super::botany::quarter_bridge::actual_first_selected_quarter_identity(u,target),grain);}
        else{assert!(owner.is_some());assert_eq!(tr.positions[target],owner);}
        let h=u.height as usize;let (dx,dy)=((j/h)as i32,(j%h)as i32);
        let contacts=ADJ[..4].iter().map(|&(a,b)|species(u,dx+a,dy+b)).collect::<Vec<_>>();
        record_paid_litter_producer(serde_json::json!({"tick":u.simulation_ticks,"mite":mite,"miteSite":i,"miteStamp":stamp,"miteTemperature":t,"donorCardinalSpecies":contacts,
            "donorSite":j,"donorBefore":d,"donorAfter":after,"donorTemperature":u.temperatures[j],"donorContactsLivingProducer":contact,
            "before":a,"after":c,"targetSite":target,"targetBefore":b,"targetAfter":u.cells[target],"targetStamp":target_stamp,"targetTemperature":target_heat,
            "targetPlantOwner":owner,"targetQuarter":grain,"targetKind":if quarter{"Quarter"}else{"Plant"},"actualPaidMineral":1}));
    }
    true
}
#[cfg(all(test,feature="physical-quarter-mite-spare-litter-instead-producer"))]
thread_local!{
    static PAID_LITTER_PRODUCER: std::cell::RefCell<Option<Vec<serde_json::Value>>> = std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="physical-quarter-mite-spare-litter-instead-producer"))]
pub(crate) fn begin_paid_litter_producer_receipts(){PAID_LITTER_PRODUCER.with(|v|assert!(v.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="physical-quarter-mite-spare-litter-instead-producer"))]
pub(crate) fn take_paid_litter_producer_receipts()->Vec<serde_json::Value>{PAID_LITTER_PRODUCER.with(|v|v.borrow_mut().take().unwrap())}
#[cfg(all(test,feature="physical-quarter-mite-spare-litter-instead-producer"))]
fn record_paid_litter_producer(r:serde_json::Value){PAID_LITTER_PRODUCER.with(|v|if let Some(rows)=v.borrow_mut().as_mut(){rows.push(r);});}
fn hazard(s:Species)->bool {matches!(s,Species::Fire|Species::Lava|Species::Acid)}
fn cell(s:Species,e:u8,p:u8,g:u8)->Cell {Cell{species:s,ra:e,rb:p,clock:g}}
fn index(u:&Universe,x:i32,y:i32)->Option<usize> {
    if x<0||y<0||x>=u.width||y>=u.height {None}else{Some(u.get_index(x,y))}
}
fn species(u:&Universe,x:i32,y:i32)->Species {
    index(u,x,y).map(|i|u.cells[i].species).unwrap_or(Species::Wall)
}
const ADJ:[(i32,i32);8]=[(0,1),(-1,0),(1,0),(0,-1),(-1,1),(1,1),(-1,-1),(1,-1)];
fn comfortable(u:&Universe,x:i32,y:i32,i:usize)->bool {
    (0..=45).contains(&u.temperatures[i]) &&
        !ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy)))
}
fn safe(u:&Universe,x:i32,y:i32)->bool {
    index(u,x,y).map_or(false,|i|matches!(u.cells[i].species,Species::Empty|Species::Fungus)
        && comfortable(u,x,y,i))
}
fn support(u:&Universe,x:i32,y:i32)->bool {
    !matches!(species(u,x,y+1),Species::Empty|Species::Water|Species::Steam|Species::Cloud|Species::Gas|Species::Oil|Species::Acid)
}
fn die(u:&mut Universe,i:usize,_cause:Outcome) {
    #[cfg(test)]
    super::lifetime::lost(u,i,_cause);
    let c=u.cells[i];
    u.death_observation.record(u.simulation_ticks,c.species,_cause);
    lifecycle::clear(u,i);
    u.cells[i]=cell(Species::Organic,pack(water(c.rb),nutrient(c.rb)+1),0,u.generation);
}
// Keep the original surviving foliage floor (E46 minus a full 24E
// bite) if an already mineral/water supplied grazer can reach its
// real ordinary 72E brood threshold from a smaller genuine payment.
#[cfg(feature="mite-paid-low-plant-graze")]
fn paid_low_plant_bite(a:Cell,b:Cell)->Option<u8>{
    if a.species!=Species::Mite||b.species!=Species::Plant||!(23..46).contains(&b.ra)||nutrient(a.rb)==0||(water(a.rb)==0&&water(b.rb)==0){return None;}
    let bite=24u8.min(100u8.saturating_sub(a.ra)).min(b.ra-22);
    (bite>0&&a.ra+bite>=72).then_some(bite)
}
// An actual naturally Young shoot can start at the existing fine-seed
// minimum E12. If the original partial bite is unavailable, allow only a
// real smaller payment that retains at least that energy and structure,
// and that brings the grazer's real E/W/N to its original brood-reserve
// conditions. Before any actual birth the ordinary age/clock/roll/cost
// still apply. Never replace a currently paid ordinary adult bite.
#[cfg(feature="mite-paid-young-plant-minimum-graze")]
fn paid_young_plant_bite(u:&Universe,i:usize,j:usize)->Option<u8>{
    let a=u.cells[i];let b=u.cells[j];
    if !u.generous_ecology()||a.species!=Species::Mite||b.species!=Species::Plant||!(13..46).contains(&b.ra)||
        u.birth[j]==0||!matches!(lifecycle::stage_at(u,j),Stage::Young)||u.shared_bed.has_claim(j)||
        (water(a.rb)==0&&water(b.rb)==0)||(nutrient(a.rb)==0&&nutrient(b.rb)==0){return None;}
    let bite=24u8.min(100u8.saturating_sub(a.ra)).min(b.ra-12);
    (bite>0&&a.ra+bite>=72).then_some(bite)
}
#[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
thread_local!{
    static PAID_YOUNG_PLANT_GRAZES:std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
pub(crate) fn begin_paid_young_graze_receipts(){PAID_YOUNG_PLANT_GRAZES.with(|v|assert!(v.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
pub(crate) fn take_paid_young_graze_receipts()->Vec<serde_json::Value>{PAID_YOUNG_PLANT_GRAZES.with(|v|v.borrow_mut().take().unwrap())}
#[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
fn observe_young_plant_graze(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,bite:u8,birth:u16,temp:i16,rng:Vec<u32>){
    let eater=u.cells[i];let plant=u.cells[j];
    let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
    assert!(a.species==Species::Mite&&b.species==Species::Plant&&u.birth[j]!=0&&matches!(lifecycle::stage_at(u,j),Stage::Young));
    assert!(paid_low_plant_bite(a,b).is_none()&&bite>0&&b.ra-bite>=12&&a.ra+bite>=72);
    assert_eq!((eater.species,eater.ra,eater.rb,eater.clock),(a.species,a.ra+bite,pack(water(a.rb)+dw,nutrient(a.rb)+dn),a.clock));
    assert_eq!((plant.species,plant.ra,plant.rb,plant.clock),(b.species,b.ra-bite,pack(water(b.rb)-dw,nutrient(b.rb)-dn),b.clock));
    assert!(water(eater.rb)>0&&nutrient(eater.rb)>0);
    assert_eq!((u.birth[j],u.temperatures[j],u.simulation_random_state()),(birth,temp,rng));
    if let Some(t)=u.life_trial.as_ref(){
        let m=t.positions[i].expect("real paid grazer");let owner=t.positions[j].expect("real preserved Young Plant owner");
        assert_eq!((t.records[m].species,t.records[owner].species),(Species::Mite,Species::Plant));
        assert!(t.records[m].finish.is_none()&&t.records[owner].finish.is_none());
        PAID_YOUNG_PLANT_GRAZES.with(|v|if let Some(rows)=v.borrow_mut().as_mut(){rows.push(serde_json::json!({
            "tick":u.simulation_ticks,"mite":m,"plant":owner,"miteSite":i,"plantSite":j,"plantBirth":t.records[owner].birth_tick(),
            "miteBefore":a,"miteAfter":eater,"plantBefore":b,"plantAfter":plant,"plantStamp":birth,"plantTemperature":temp,"energyPaid":bite,"waterPaid":dw,"storedMineralPaid":dn
        }));});
    }
}
// Producer-first: an actual known-age basal Plant with a direct
// lower or side warm substrate contact can pay the existing E22-
// retaining finite bite even if a hydrated mineral-supplied Mite
// does not immediately reach the 72E brood reserve. Unrooted shoots,
// Young/expired tissue, dry or N0 consumers, and old payable bites
// are not changed. No extra structure, material, age, or RNG.
#[cfg(feature="mite-paid-direct-root-reserve-graze")]
fn paid_direct_root_bite(u:&Universe,i:usize,j:usize)->Option<(u8,usize)>{
    let a=u.cells[i];let b=u.cells[j];
    if !u.generous_ecology()||a.species!=Species::Mite||a.ra>79||water(a.rb)==0||nutrient(a.rb)==0||
        b.species!=Species::Plant||!(23..46).contains(&b.ra)||u.birth[j]==0||
        !matches!(lifecycle::stage_at(u,j),Stage::Mature|Stage::Old)||u.shared_bed.has_claim(j){return None;}
    let bite=24u8.min(100-a.ra).min(b.ra-22);
    if bite==0||a.ra+bite>=72{return None;}
    let h=u.height as usize;let w=u.width as usize;let (x,y)=(j/h,j%h);
    let root=[if y+1<h{Some(j+1)}else{None},j.checked_sub(h),if x+1<w{Some(j+h)}else{None}].iter().flatten().copied()
        .find(|&k|matches!(u.cells[k].species,Species::Soil|Species::Organic)&&u.temperatures[k]>0&&!u.shared_bed.has_claim(k))?;
    Some((bite,root))
}
#[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
thread_local!{
    static PAID_DIRECT_ROOT_GRAZES:std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
pub(crate) fn begin_paid_direct_root_grazes(){PAID_DIRECT_ROOT_GRAZES.with(|v|assert!(v.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
pub(crate) fn take_paid_direct_root_grazes()->Vec<serde_json::Value>{PAID_DIRECT_ROOT_GRAZES.with(|v|v.borrow_mut().take().unwrap())}
#[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
fn observe_direct_root_graze(u:&Universe,i:usize,j:usize,k:usize,a:Cell,b:Cell,bite:u8,bed:Cell,bed_temp:i16,stamp:u16,plant_temp:i16,rng:Vec<u32>){
    let eater=u.cells[i];let plant=u.cells[j];
    let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
    assert!(a.species==Species::Mite&&b.species==Species::Plant&&nutrient(a.rb)>0&&water(a.rb)>0&&u.birth[j]!=0);
    assert!(matches!(lifecycle::stage_at(u,j),Stage::Mature|Stage::Old)&&paid_low_plant_bite(a,b).is_none()&&a.ra+bite<72);
    assert_eq!((eater.species,eater.ra,eater.rb,eater.clock),(a.species,a.ra+bite,pack(water(a.rb)+dw,nutrient(a.rb)+dn),a.clock));
    assert_eq!((plant.species,plant.ra,plant.rb,plant.clock),(b.species,22,pack(water(b.rb)-dw,nutrient(b.rb)-dn),b.clock));
    assert_eq!((u.cells[k],u.temperatures[k],u.birth[j],u.temperatures[j],u.simulation_random_state()),(bed,bed_temp,stamp,plant_temp,rng));
    assert!(matches!(bed.species,Species::Soil|Species::Organic)&&bed_temp>0&&!u.shared_bed.has_claim(k));
    if let Some(t)=u.life_trial.as_ref(){
        let mite=t.positions[i].expect("real fed Mite");let owner=t.positions[j].expect("actual paid rooted Plant");
        assert_eq!((t.records[mite].species,t.records[owner].species),(Species::Mite,Species::Plant));
        assert!(t.records[mite].finish.is_none()&&t.records[owner].finish.is_none());
        PAID_DIRECT_ROOT_GRAZES.with(|v|if let Some(rows)=v.borrow_mut().as_mut(){rows.push(serde_json::json!({
            "tick":u.simulation_ticks,"mite":mite,"plant":owner,"miteSite":i,"plantSite":j,"plantBirth":t.records[owner].birth_tick(),
            "rootSite":k,"rootBed":bed,"rootBedTemperature":bed_temp,"miteBefore":a,"miteAfter":eater,
            "plantBefore":b,"plantAfter":plant,"plantStamp":stamp,"plantTemperature":plant_temp,
            "energyPaid":bite,"waterPaid":dw,"storedMineralPaid":dn
        }));});
    }
}
// Food is converted into reserves; overflow remains as litter.
pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {
    let a=u.cells[i];let b=u.cells[j];
    #[cfg(test)]
    {
        let metric=if a.species==Species::Predator {1}else{0};
        u.test_fauna_tally[metric]+=1;
    }
    #[cfg(test)]
    let grazes=u.test_partial_leaf_grazing;
    #[cfg(not(test))]
    let grazes=true;
    #[cfg(feature="mite-paid-low-plant-graze")] let small=if u.generous_ecology(){paid_low_plant_bite(a,b)}else{None};
    #[cfg(not(feature="mite-paid-low-plant-graze"))] let small:Option<u8>=None;
    #[cfg(feature="mite-paid-young-plant-minimum-graze")]
    let young=if grazes&&small.is_none(){paid_young_plant_bite(u,i,j)}else{None};
    #[cfg(not(feature="mite-paid-young-plant-minimum-graze"))]
    let young:Option<u8>=None;
    #[cfg(feature="mite-paid-direct-root-reserve-graze")]
    let root=if grazes&&small.is_none()&&young.is_none(){paid_direct_root_bite(u,i,j)}else{None};
    #[cfg(not(feature="mite-paid-direct-root-reserve-graze"))]
    let root:Option<(u8,usize)>=None;
    if grazes&&a.species==Species::Mite&&matches!(b.species,Species::Plant|Species::TreeLeaf)&&(b.ra>=46||small.is_some()||young.is_some()||root.is_some()) {
        // One tile is a patch of foliage. Take a finite bite from its
        // real reserves, preserving its structural mineral and its age.
        let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));
        let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
        // Only charge living foliage the energy actually received; the
        // original consumer cap and real water/mineral transfer are unchanged.
        #[cfg(feature="grazing-capacity-conservation")]
        let bite=24u8.min(100u8.saturating_sub(a.ra));
        #[cfg(not(feature="grazing-capacity-conservation"))]
        let bite=24;
        let bite=small.or(young).or(root.map(|(e,_)|e)).unwrap_or(bite);
        #[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
        let young_witness=young.map(|_|(u.birth[j],u.temperatures[j],u.simulation_random_state()));
        #[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
        let root_witness=root.map(|(_,k)|(k,u.cells[k],u.temperatures[k],u.birth[j],u.temperatures[j],u.simulation_random_state()));
        u.cells[i].rb=pack(water(a.rb)+dw,nutrient(a.rb)+dn);
        u.cells[i].ra=a.ra.saturating_add(bite).min(100);
        u.cells[j].rb=pack(water(b.rb)-dw,nutrient(b.rb)-dn);
        u.cells[j].ra=b.ra-bite;
        #[cfg(all(test,feature="mite-paid-low-plant-graze"))]
        if small.is_some(){fresh_low_graze::actual(u,i,j,a,b,bite);}
        #[cfg(all(test,feature="mite-paid-young-plant-minimum-graze"))]
        if let Some((stamp,temp,rng))=young_witness{observe_young_plant_graze(u,i,j,a,b,bite,stamp,temp,rng);}
        #[cfg(all(test,feature="mite-paid-direct-root-reserve-graze"))]
        if let Some((k,bed,bed_temp,stamp,temp,rng))=root_witness{observe_direct_root_graze(u,i,j,k,a,b,bite,bed,bed_temp,stamp,temp,rng);}
        return;
    }
    let bw=water(b.rb);let bn=nutrient(b.rb)+1;
    let take_w=bw.min(MAX_WATER-water(a.rb));
    let take_n=bn.min(MAX_RESERVE-nutrient(a.rb));
    u.cells[i].rb=pack(water(a.rb)+take_w,nutrient(a.rb)+take_n);
    u.cells[i].ra=a.ra.saturating_add(if a.species==Species::Predator {PREY_ENERGY}else{30}).min(100);
    #[cfg(test)]
    if u.habitat.measure_hunger && a.species==Species::Predator {
        u.habitat.meals.push((u.simulation_ticks,a.ra,u.cells[i].ra));
    }
    let left=pack(bw-take_w,bn-take_n);
    #[cfg(test)]
    if lifecycle::tracks_life(b.species) {super::lifetime::lost(u,j,Outcome::Eaten);}
    if a.species==Species::Predator && b.species==Species::Mite {
        u.death_observation.record(u.simulation_ticks,b.species,Outcome::Eaten);
    }
    lifecycle::clear(u,j);
    u.cells[j]=if left==0 {EMPTY_CELL}else{cell(Species::Organic,left,0,u.generation)};
    if left==0 {u.temperatures[j]=super::thermal::AMBIENT;}
}
// Reproduction is costly. Give each adult cohort one opportunity per
// interval instead of rolling again on every eight-tick movement update.
// Offset by the stored birth stamp, never position or render time. This
// survives movement, save/restore and speed changes without another grid.
fn brood_window(species:Species,birth:u16,tick:u32)->bool {
    let period=if species==Species::Predator {super::climate::DAY_TICKS/4}
        else {super::climate::DAY_TICKS/8};
    let offset=(birth.saturating_sub(1) as u32*37*8)%period;
    tick%period==offset
}

fn reproduce(u:&mut Universe,i:usize,j:usize) {
    let a=u.cells[i];let w=water(a.rb);let n=nutrient(a.rb);
    let share=if w>=2{1}else{0};
    let parent_cost=if u.generous_ecology(){36}else{45};
    u.cells[i].rb=pack(w-share,n-1);u.cells[i].ra-=parent_cost;
    #[cfg(test)]
    if let Some(trial) = &mut u.life_trial {
        trial.offspring(i, j, a.species, u.simulation_ticks);
    }
    u.marks.write(j);
    lifecycle::born(u,j);
    u.cells[j]=cell(a.species,35,pack(share,0),u.generation.wrapping_add(1));
    u.temperatures[j]=u.temperatures[i];
    u.birth_observation.record(u.simulation_ticks, a.species);
}
// Passive test-only receipt. Native and release biology both call the
// same original reproduce operation; the recorder has no influence on it.
#[cfg(all(test,feature="mite-old-normal-paid-brood"))]
thread_local!{
    static OLD_MITE_BROOD_RECEIPTS: std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="mite-old-normal-paid-brood"))]
pub(crate) fn begin_old_mite_brood_receipts(){
    OLD_MITE_BROOD_RECEIPTS.with(|v|assert!(v.borrow_mut().replace(Vec::new()).is_none()));
}
#[cfg(all(test,feature="mite-old-normal-paid-brood"))]
pub(crate) fn take_old_mite_brood_receipts()->Vec<serde_json::Value>{
    OLD_MITE_BROOD_RECEIPTS.with(|v|v.borrow_mut().take().unwrap())
}
#[cfg(all(test,feature="mite-old-normal-paid-brood"))]
fn actual_old_mite_paid_brood(u:&mut Universe,i:usize,j:usize){
    let a=u.cells[i];let target=u.cells[j];let tick=u.simulation_ticks;
    let stamp=u.birth[i];let tp=u.temperatures[i];let tj=u.temperatures[j];
    let x=(j/u.height as usize)as i32;let y=(j%u.height as usize)as i32;
    let bed=species(u,x,y+1);
    assert!(a.species==Species::Mite&&matches!(lifecycle::stage(a.species,tick,stamp),Stage::Old));
    assert!(u.generous_ecology()&&a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0&&brood_window(a.species,stamp,tick));
    assert!((super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&tp));
    assert!(target.species==Species::Empty&&safe(u,x,y)&&support(u,x,y));
    let own=u.life_trial.as_ref().map(|t|t.positions[i].expect("real old parent"));
    let random=u.simulation_random_state();
    reproduce(u,i,j);
    let share=u8::from(water(a.rb)>=2);let b=u.cells[i];let c=u.cells[j];
    assert_eq!((b.species,b.ra,b.rb,c.species,c.ra,c.rb),(Species::Mite,a.ra-36,pack(water(a.rb)-share,nutrient(a.rb)-1),Species::Mite,35,pack(share,0)));
    assert_eq!((u.birth[i],u.birth[j],u.temperatures[i],u.temperatures[j]),(stamp,lifecycle::stamp(tick),tp,tp));
    assert_eq!(u.simulation_random_state(),random);
    if let (Some(t),Some(parent))=(u.life_trial.as_ref(),own){
        let child=t.positions[j].expect("real paid old child");
        assert_eq!(t.positions[i],Some(parent));assert_eq!(t.records[child].parent,Some(parent));
        assert_eq!(t.records[child].birth_tick(),tick);
        assert!(t.records[parent].finish.is_none());
        OLD_MITE_BROOD_RECEIPTS.with(|v|{
            if let Some(rows)=v.borrow_mut().as_mut(){rows.push(serde_json::json!({
                "tick":tick,"parent":parent,"child":child,"parentBirth":t.records[parent].birth_tick(),
                "source":i,"target":j,"parentStamp":stamp,"childStamp":u.birth[j],
                "parentBefore":a,"parentAfter":b,"childAfter":c,"targetBefore":target,
                "parentTemperature":tp,"targetTemperatureBefore":tj,"childTemperature":u.temperatures[j],"targetSupport":bed,
                "actualOriginalWaterShare":share,"actualOriginalMineralDebit":1,"actualOriginalEnergyDebit":36
            }));}
        });
    }
}
// A true warm, hydrated, mature Mite with the existing required E
// but no N may fund the missing single brood mineral directly from a
// real adjacent warm moist Soil surplus. The actual original brood
// window, safe supported vacancy, odds and original reproduction
// costs all remain. Pay only if that actual roll succeeds, before a
// different hungry meal; no donor/failed roll -> no new mineral.
#[cfg(feature="mite-paid-soil-direct-brood")]
fn soil_direct_brood_context(u:&Universe,i:usize,x:i32,y:i32,offset:usize,mature:bool)->Option<(usize,usize,bool)>{
    let a=u.cells[i];
    if !u.generous_ecology()||!mature||a.species!=Species::Mite||a.ra<72||
        water(a.rb)==0||nutrient(a.rb)!=0||!(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&u.temperatures[i])||
        !brood_window(a.species,u.birth[i],u.simulation_ticks){return None;}
    let adjacent=||ADJ.iter().cycle().skip(offset).take(8).copied();
    let j=adjacent().filter(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy))
        .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|{
            if u.cells[j].species!=Species::Empty||u.shared_bed.has_claim(j){return false;}
            #[cfg(any(test,feature="physical-quarter-bank-runtime"))] if super::botany::quarter_bridge::blocks_whole(u,j){return false;}
            true
        })?;
    let h=u.height as usize;
    let (k,contact)=adjacent().filter(|&(dx,dy)|dx.abs()+dy.abs()==1)
        .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find_map(|k|{
            let b=u.cells[k];
            if b.species!=Species::Soil||b.rb==0||u.temperatures[k]<=0||u.shared_bed.has_claim(k){return None;}
            let (kx,ky)=((k/h)as i32,(k%h)as i32);
            let contact=ADJ[..4].iter().any(|&(dx,dy)|matches!(species(u,kx+dx,ky+dy),Species::Plant|Species::Seed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf|Species::TreeSeed));
            if b.ra<(if contact{4}else{3}){return None;}Some((k,contact))
        })?;
    Some((k,j,contact))
}
#[cfg(all(test,feature="mite-paid-soil-direct-brood"))]
thread_local!{
    static SOIL_DIRECT_BROOD_WITNESS:std::cell::RefCell<Option<Vec<serde_json::Value>>>=std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="mite-paid-soil-direct-brood"))]
pub(crate) fn begin_soil_direct_brood_receipts(){SOIL_DIRECT_BROOD_WITNESS.with(|v|assert!(v.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="mite-paid-soil-direct-brood"))]
pub(crate) fn take_soil_direct_brood_receipts()->Vec<serde_json::Value>{SOIL_DIRECT_BROOD_WITNESS.with(|v|v.borrow_mut().take().unwrap())}
#[cfg(feature="mite-paid-soil-direct-brood")]
fn try_soil_direct_brood(u:&mut Universe,i:usize,x:i32,y:i32,offset:usize,mature:bool)->bool{
    let Some((k,j,contact))=soil_direct_brood_context(u,i,x,y,offset,mature)else{return false;};
    let a=u.cells[i];let b=u.cells[k];let target=u.cells[j];
    #[cfg(test)]
    let before_rng=u.simulation_random_state();
    let odds=u.brood_interval(2);let roll=u.rng.gen_range(0..odds);let success=roll==0;
    #[cfg(test)]
    let after_rng=u.simulation_random_state();
    let h=u.height as usize;let (jx,jy)=((j/h)as i32,(j%h)as i32);
    #[cfg(test)]
    let witness=u.life_trial.as_ref().map(|t|{
        let id=t.positions[i].expect("actual candidate Mite");assert!(t.records[id].finish.is_none()&&t.records[id].species==Species::Mite);
        (id,u.birth[i],u.temperatures[i],u.temperatures[k],u.temperatures[j],species(u,jx,jy+1))
    });
    if success{
        u.cells[k].ra-=1;u.cells[i].rb=pack(water(a.rb),1);
        reproduce(u,i,j);
        #[cfg(test)]{
            let share=u8::from(water(a.rb)>=2);
            assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb,u.cells[i].clock),(Species::Mite,a.ra-36,pack(water(a.rb)-share,0),a.clock));
            assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Species::Mite,35,pack(share,0)));
            assert_eq!((u.cells[k].species,u.cells[k].ra,u.cells[k].rb,u.cells[k].clock),(Species::Soil,b.ra-1,b.rb,b.clock));
            assert_eq!(u.simulation_random_state(),after_rng);
        }
    }else{
        #[cfg(test)]assert_eq!((u.cells[i],u.cells[k],u.cells[j]),(a,b,target));
    }
    #[cfg(test)]
    if let Some((id,birth,temp,bed_temp,target_temp,child_support))=witness{
        let t=u.life_trial.as_ref().unwrap();let child=t.positions[j];
        assert_eq!(t.positions[i],Some(id));assert_eq!(u.birth[i],birth);
        if success{let c=child.expect("actual paid child");assert_eq!(t.records[c].parent,Some(id));assert_eq!(t.records[c].birth_tick(),u.simulation_ticks);}
        else{assert!(child.is_none());}
        let (kx,ky)=((k/h)as i32,(k%h)as i32);
        let root_contacts=ADJ[..4].iter().map(|&(dx,dy)|species(u,kx+dx,ky+dy)).collect::<Vec<_>>();
        SOIL_DIRECT_BROOD_WITNESS.with(|r|if let Some(rows)=r.borrow_mut().as_mut(){rows.push(serde_json::json!({
            "tick":u.simulation_ticks,"parent":id,"child":child,"parentSite":i,"donorSite":k,"targetSite":j,
            "parentBirth":t.records[id].birth_tick(),"parentStamp":birth,"parentTemperature":temp,"soilTemperature":bed_temp,
            "targetTemperatureBefore":target_temp,"targetSupport":child_support,"soilContactsLivingProducer":contact,"soilCardinalSpecies":root_contacts,
            "parentBefore":a,"parentAfter":u.cells[i],"donorBefore":b,"donorAfter":u.cells[k],"targetBefore":target,"targetAfter":u.cells[j],
            "odds":odds,"roll":roll,"actualPaidBirth":success,"actualMineralPaid":u8::from(success),"actualEnergyPaid":36*u8::from(success),
            "actualWaterPaid":u8::from(water(a.rb)>=2&&success),"rngBeforeRoll":before_rng,"rngAfterRoll":after_rng
        }));});
    }
    #[cfg(not(test))] let _=(contact,jx,jy,a,b,target);
    success
}
fn move_to(u:&mut Universe,i:usize,j:usize) {
    let displace=u.cells[j].species==Species::Fungus ||
        (u.cells[i].species==Species::Predator && parts_grass(u) && u.cells[j].species==Species::Plant);
    debug_assert!(displace||u.cells[j].species==Species::Empty);
    #[cfg(test)]
    if let Some(trial) = &mut u.life_trial {
        trial.transfer(i, j, displace);
    }
    #[cfg(feature="physical-plant-operation-links")] {u.plant_links.invalidate(i);u.plant_links.invalidate(j);}
    u.cells.swap(i,j);
    u.birth.swap(i,j);
    u.temperatures.swap(i,j);
    u.marks.write(j);
    u.cells[j].clock=u.generation.wrapping_add(1);
    if displace {
        u.cells[i].clock=u.generation.wrapping_add(1);
    } else {
        u.cells[i]=EMPTY_CELL;
        lifecycle::clear(u,i);
    }
}
fn nearest(u:&Universe,x:i32,y:i32,s:Species,threat:bool)->Option<(i32,i32)> {
    let mut best=None;let mut d=99;
    let radius=if s==Species::Predator&&!threat {sight(u)}else{4i32};
    for dx in -radius..=radius {
        let span=radius.min(d-1)-dx.abs();
        for dy in -span..=span {
            let dist=dx.abs()+dy.abs();
            if dist==0||dist>=d {continue;}
            let t=species(u,x+dx,y+dy);
            let found=if threat {t==Species::Predator||hazard(t)} else {food(s,t)};
            if found {d=dist;best=Some((x+dx,y+dy));}
        }
    }
    best
}
// Only a predator with local scent gets a route search. Match the actual
// one-cell motion and gravity/obstacle rules; targets behind a solid barrier
// must not attract it to a permanently blocked edge.
fn hunt_step(u:&Universe,x:i32,y:i32,offset:usize)->Option<usize> {
    if sight(u)==9 {return search::<9,19,181>(u,x,y,offset);}
    search::<7,15,113>(u,x,y,offset)
}

// A Manhattan ball contains 1 + 2r(r+1) cells. Reject visited positions
// before testing their temperature and all eight neighbours again.
fn search<const R:i32,const W:usize,const CAP:usize>(u:&Universe,x:i32,y:i32,offset:usize)->Option<usize> {
    let mut queue=[(0i32,0i32,usize::MAX);CAP];
    let mut visited=[[false;W];W];
    queue[0]=(x,y,usize::MAX);
    visited[R as usize][R as usize]=true;
    let mut head=0;
    let mut end=1;
    #[cfg(test)]
    let budget=u.habitat.budget;
    #[cfg(not(test))]
    let budget=SEARCH_LIMIT;
    while head<end {
        if budget>0 && head>=budget {break;}
        let (cx,cy,first)=queue[head];head+=1;
        if first!=usize::MAX&&ADJ.iter().any(|&(dx,dy)|species(u,cx+dx,cy+dy)==Species::Mite) {
            return Some(first);
        }
        let falling=safe(u,cx,cy+1)&&!support(u,cx,cy);
        for &(dx,dy) in ADJ.iter().cycle().skip(offset).take(8) {
            if falling&&(dx!=0||dy!=1){continue;}
            let (a,b)=(cx+dx,cy+dy);
            let (rx,ry)=(a-x,b-y);
            if rx.abs()+ry.abs()>R {continue;}
            let seen=&mut visited[(rx+R) as usize][(ry+R) as usize];
            if *seen {continue;}
            if dy<0&&!support(u,a,b)&&!support(u,cx,cy){continue;}
            let pass=safe(u,a,b);
            let pass=pass || (parts_grass(u) && species(u,a,b)==Species::Plant
                && comfortable(u,a,b,u.get_index(a,b)));
            // Temperature and hazards do not depend on approach direction.
            *seen=true;
            if !pass {continue;}
            let j=index(u,a,b).unwrap();
            queue[end]=(a,b,if first==usize::MAX{j}else{first});end+=1;
        }
    }
    None
}

fn drinkable(u:&Universe,i:usize)->bool {
    let c=u.cells[i];
    c.species==Species::Water||(c.species==Species::Soil&&c.rb>0&&u.temperatures[i]>0)
}

// Only an already-selected, real drink from moist warm Soil can carry
// stored mineral. Never search for a new soil or add resources to the map.
// The real soil retains two mineral units, or three when it currently
// contacts living producer tissue. One actual sip, no new RNG or energy.
#[cfg(feature="mite-paid-soil-drink-spare-mineral")]
fn soil_drink_spare_mineral(u:&Universe,i:usize,j:usize,mature:bool)->Option<bool>{
    let a=u.cells[i];let b=u.cells[j];
    if a.species!=Species::Mite||!mature||!u.generous_ecology()||
        !(super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&u.temperatures[i])||
        water(a.rb)>=2||nutrient(a.rb)!=0||b.species!=Species::Soil||b.rb==0||b.ra<3||
        u.temperatures[j]<=0||u.shared_bed.has_claim(j){return None;}
    let h=u.height as usize;let(x,y)=((j/h)as i32,(j%h)as i32);
    let contact=ADJ[..4].iter().any(|&(dx,dy)|matches!(species(u,x+dx,y+dy),Species::Plant|Species::Seed|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf|Species::TreeSeed));
    (b.ra>=if contact{4}else{3}).then_some(contact)
}
#[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
thread_local!{
    static PAID_MINERAL_SOIL_DRINKS:std::cell::RefCell<Option<Vec<serde_json::Value>>> = std::cell::RefCell::new(None);
}
#[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
pub(crate) fn begin_paid_soil_drink_receipts(){PAID_MINERAL_SOIL_DRINKS.with(|a|assert!(a.borrow_mut().replace(Vec::new()).is_none()));}
#[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
pub(crate) fn take_paid_soil_drink_receipts()->Vec<serde_json::Value>{PAID_MINERAL_SOIL_DRINKS.with(|a|a.borrow_mut().take().unwrap())}
#[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
fn record_paid_soil_drink(u:&Universe,i:usize,j:usize,a:Cell,b:Cell,contact:bool,birth:u16,rng:Vec<u32>){
    let c=u.cells[i];let d=u.cells[j];
    assert_eq!((c.species,c.ra,c.rb,c.clock),(Species::Mite,a.ra,pack(water(a.rb)+1,1),a.clock));
    assert_eq!((d.species,d.ra,d.rb,d.clock),(Species::Soil,b.ra-1,b.rb-1,b.clock));
    assert_eq!(u.birth[i],birth);assert_eq!(u.simulation_random_state(),rng);
    assert!(soil_drink_spare_mineral(u,i,j,true).is_none(),"real already paid recipient is no longer N-empty");
    if let Some(tr)=u.life_trial.as_ref(){
        let id=tr.positions[i].expect("real original Mite sip");
        assert!(tr.records[id].finish.is_none()&&tr.records[id].species==Species::Mite);
        let h=u.height as usize;let(x,y)=((j/h)as i32,(j%h)as i32);
        let contacts=ADJ[..4].iter().map(|&(dx,dy)|species(u,x+dx,y+dy)).collect::<Vec<_>>();
        PAID_MINERAL_SOIL_DRINKS.with(|v|if let Some(rows)=v.borrow_mut().as_mut(){rows.push(serde_json::json!({
            "tick":u.simulation_ticks,"mite":id,"miteSite":i,"miteBirth":tr.records[id].birth_tick(),"miteStamp":birth,"miteTemperature":u.temperatures[i],
            "miteBefore":a,"miteAfter":c,"soilSite":j,"soilBefore":b,"soilAfter":d,"soilTemperature":u.temperatures[j],
            "soilContactsLivingProducer":contact,"soilCardinalSpecies":contacts,"actualPaidWater":1,"actualPaidMineral":1
        }));});
    }
}
fn nearby_water(u:&Universe,x:i32,y:i32)->Option<(i32,i32)> {
    let mut nearest=None;
    let mut best=5;
    for dx in -4i32..=4 {
        for dy in -4i32..=4 {
            let distance=dx.abs()+dy.abs();
            if distance==0||distance>=best {continue;}
            let (a,b)=(x+dx,y+dy);
            let si=match index(u,a,b) {Some(i)=>i,None=>continue};
            if u.cells[si].species!=Species::Water {continue;}
            // A pool behind solid material or buried damp soil has no
            // adjacent walkable tile, so don't chase it through the ground.
            if !ADJ.iter().any(|&(ex,ey)|safe(u,a+ex,b+ey)&&support(u,a+ex,b+ey)) {continue;}
            nearest=Some((a,b));best=distance;
        }
    }
    nearest
}

// Maintenance and movement use different clocks. Spread the fractional
// surcharge over ten payments without storing a new per-animal register.
// Constant conditions cost exactly 10% more per degree outside 3..=42.
fn maintenance(t:i16,hydrated:bool,old:bool,payment:u32)->u8 {
    let base=(if hydrated {2u32}else{3u32})+u32::from(old);
    let excess=(super::botany::TEMP_MIN-t).max(t-super::botany::TEMP_MAX).max(0) as u32;
    let tenth=base*excess;
    let p=payment.wrapping_sub(1)%10;
    (base+(p+1)*tenth/10-p*tenth/10) as u8
}

// Test-only paired habitat interventions. Neither observer draws RNG.
#[cfg(test)]
fn enough_prey(u:&Universe,x:i32,y:i32)->bool {
    let r=sight(u);
    let mut count=0;
    for dx in -r..=r {
        let span=r-dx.abs();
        for dy in -span..=span {
            if species(u,x+dx,y+dy)==Species::Mite {
                count+=1;
                if count==2 {return true;}
            }
        }
    }
    false
}

#[cfg(test)]
fn hunger_state(u:&Universe,x:i32,y:i32,offset:usize)->usize {
    if ADJ.iter().any(|&(dx,dy)|species(u,x+dx,y+dy)==Species::Mite) {return 4;}
    if nearest(u,x,y,Species::Predator,false).is_some() {
        // A failed bounded search does not prove an impenetrable barrier.
        return if hunt_step(u,x,y,offset).is_some() {3}else{2};
    }
    usize::from(u.cells.iter().any(|c|c.species==Species::Mite))
}

// Contact with a natural bed buffers cold without heating the map.
// Re-evaluate support on each action, including after a thaw or an edit.
fn winter_bed(s:Species)->bool {
    matches!(s,Species::Soil|Species::Organic|Species::Wood|Species::Plant|
        Species::Fungus|Species::TreeRoot|Species::TreeStem|Species::TreeLeaf)
}

// A separately measured mild-cold brood may use only an actual naturally
// sheltered empty destination. No resource credit or extra reproduction
// window; parent still pays the original one mineral, energy and water share.
#[cfg(feature="mite-mild-sheltered-paid-brood")]
fn mild_sheltered_empty_target(u:&Universe,x:i32,y:i32)->Option<usize>{
    let k=index(u,x,y)?;
    if u.cells[k].species!=Species::Empty||!(-4..=45).contains(&u.temperatures[k])||
        !winter_bed(species(u,x,y+1))||ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))){return None;}
    Some(k)
}
#[cfg(feature="mite-mild-sheltered-paid-brood")]
fn mild_sheltered_target_count(u:&Universe,x:i32,y:i32)->usize{
    ADJ.iter().filter_map(|&(dx,dy)|mild_sheltered_empty_target(u,x+dx,y+dy)).count()
}
#[cfg(feature="mite-mild-sheltered-paid-brood")]
fn mild_sheltered_target(u:&Universe,x:i32,y:i32,offset:usize)->Option<usize>{
    ADJ.iter().cycle().skip(offset).take(8).find_map(|&(dx,dy)|mild_sheltered_empty_target(u,x+dx,y+dy))
}
#[cfg(feature="mite-mild-sheltered-paid-brood")]
fn paid_mild_sheltered_brood(u:&mut Universe,i:usize,j:usize){
    #[cfg(test)]
    let before=(u.cells[i],u.birth[i],u.temperatures[i],u.life_trial.as_ref().and_then(|t|t.positions[i]));
    reproduce(u,i,j);
    #[cfg(test)]
    {
        let (a,birth,temp,parent)=before;let p=u.cells[i];let c=u.cells[j];
        let share=u8::from(water(a.rb)>=2);
        assert_eq!((p.ra,p.rb,c.ra,c.rb),(a.ra-36,pack(water(a.rb)-share,nutrient(a.rb)-1),35,pack(share,0)));
        assert_eq!((p.species,c.species,u.birth[i],u.birth[j],u.temperatures[i],u.temperatures[j]),(Species::Mite,Species::Mite,birth,lifecycle::stamp(u.simulation_ticks),temp,temp));
        if let Some(t)=u.life_trial.as_ref(){let child=t.positions[j].unwrap();assert_eq!(t.positions[i],parent);assert_eq!(t.records[child].parent,parent);assert_eq!(crate::lifetime::r361_birth_tick(&t.records[child]),u.simulation_ticks);}
    }
}

fn update(u:&mut Universe,x:i32,y:i32) {
    let i=u.get_index(x,y);let c=u.cells[i];
    if !is_animal(c.species)||u.marks.skip(i,c.clock,u.generation){return;}
    lifecycle::ensure(u,i);
    let stage=lifecycle::stage_at(u,i);
    let mature=matches!(stage,Stage::Mature);
    #[cfg(test)]
    let mature=mature && match &mut u.life_trial {
        Some(t)=>t.adult_ready(i,u.simulation_ticks),
        None=>true,
    };
    if matches!(stage,Stage::Expired) {die(u,i,Outcome::Expired);return;}
    let t=u.temperatures[i];
    let bed=t<super::botany::TEMP_MIN && winter_bed(species(u,x,y+1));
    #[cfg(test)]
    let [buffer,rest]=u.habitat.winter.unwrap_or([true,true]);
    #[cfg(not(test))]
    let (buffer,rest)=(true,true);
    let floor=if bed && buffer {-12}else{-8};
    if t<floor || t>55 {die(u,i,Outcome::Temperature);return;}
    if ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))) {die(u,i,Outcome::Hazard);return;}
    let generous=u.generous_ecology();
    let stride=if generous {MAINTENANCE_STRIDE}else{40};
    #[cfg(test)]
    let stride=if u.test_animal_cost_stride>0 {u.test_animal_cost_stride}else{stride};
    let phase=u.simulation_ticks/8;
    let resting=bed && rest;
    let mut cost=if resting {
        lifecycle::dormant_cost(&stage,phase)
    } else if phase%stride==0 {
        maintenance(t,water(c.rb)>0,matches!(stage,Stage::Old),phase/stride)
    } else {0};

    // For a critically weak dry predator already dormant on a natural
    // bed in mild cold, ease alternate dormant payments. This doesn't
    // change rest entry, wake time, any movement/attack, severe cold,
    // or the expiry/hazard checks above. No RNG is consumed while dormant.
    let ease_mild_dormancy=c.species==Species::Predator && generous;
    #[cfg(test)]
    let ease_mild_dormancy=ease_mild_dormancy && u.test_dry_cost_grace;
    if ease_mild_dormancy && resting && cost>0 && (1..=12).contains(&c.ra)
        && water(c.rb)==0 && (-4..=2).contains(&t) {
        let daily=if matches!(stage,Stage::Old) {5} else {4};
        let period=super::climate::DAY_TICKS/8/daily;
        if phase/period%2==0 {
            cost=0;
            #[cfg(test)]
            {u.test_dry_grace_payments+=1;}
        }
    }
    #[cfg(test)]
    let consumer=usize::from(c.species==Species::Predator);
    #[cfg(test)]
    if u.habitat.measure_hunger && cost>0 {
        let flux=&mut u.habitat.water_flux[consumer];
        flux[2]+=1;
        flux[3]+=u32::from(water(c.rb)==0);
    }
    // The independently measured, opt-in lower mild hydrated Mite debit
    // uses the existing payment clock. No resource or energy is granted.
    #[cfg(feature="mite-mild-hydrated-maintenance")]
    if c.species==Species::Mite && !resting && water(c.rb)>0 &&
        (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t) &&
        phase%stride==0 && (phase/stride)%2==0 && cost>=2 {
        cost-=1;
    }
    u.cells[i].ra=c.ra.min(100).saturating_sub(cost);
    if u.cells[i].ra==0 {
        #[cfg(test)]
        {
            let metric=if c.species==Species::Predator {3}else{2};
            u.test_fauna_tally[metric]+=1;
        }
        #[cfg(test)]
        if u.habitat.measure_hunger && c.species==Species::Predator {
            // Probe without consuming RNG. Try every tie-break order at the
            // production search budget, including an immediate adjacent bite.
            let close=ADJ.iter().any(|&(dx,dy)|species(u,x+dx,y+dy)==Species::Mite);
            let visible=nearest(u,x,y,c.species,false).is_some();
            let route=close || (visible && (0..8).any(|k|hunt_step(u,x,y,k).is_some()));
            u.habitat.last_routes.push((u.simulation_ticks,visible,route));
        }
        die(u,i,Outcome::Exhausted);return;
    }
    // No hunting, drinking, brood or venting until the bed is lost or
    // the animal warms up. Expiry, hazards and exhaustion still apply.
    #[cfg(feature="mite-mild-sheltered-paid-brood")]
    let mild_cold_mature=generous&&mature&&c.species==Species::Mite&&(-4..=2).contains(&t);
    if resting {
        #[cfg(feature="mite-mild-sheltered-paid-brood")]
        if mild_cold_mature&&brood_window(c.species,u.birth[i],u.simulation_ticks){
            let a=u.cells[i];let ready=a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0;
            if ready&&mild_sheltered_target_count(u,x,y)>0{
                let offset=u.rng.gen_range(0u32..8)as usize;
                let odds=u.brood_interval(2);
                if u.rng.gen_range(0..odds)==0{
                    let j=mild_sheltered_target(u,x,y,offset).expect("previously checked mild natural shelter");
                    paid_mild_sheltered_brood(u,i,j);
                }
            }
        }
        return;
    }
    // skip() accepts usize, but sampling usize consumes a different
    // random stream on a native 64-bit runner than in wasm32.
    let offset=u.rng.gen_range(0u32..8) as usize;
    let adjacent=||ADJ.iter().cycle().skip(offset).take(8).copied();
    let flee=c.species==Species::Mite;
    #[cfg(test)]
    let flee=flee && !(phase%4==0 && u.life_trial.as_ref().map_or(false,|trial|trial.rest));
    if flee {
        if let Some((tx,ty))=nearest(u,x,y,c.species,true) {
            let distance=|a:i32,b:i32|(a-tx).abs()+(b-ty).abs();
            let mut best=None;let mut score=distance(x,y);
            for (dx,dy) in adjacent() {
                let (a,b)=(x+dx,y+dy);
                if safe(u,a,b)&&(dy>=0||support(u,a,b))&&distance(a,b)>score {best=index(u,a,b);score=distance(a,b);}
            }
            if let Some(j)=best {move_to(u,i,j);return;}
        }
    }
    #[cfg(feature="mite-paid-soil-direct-brood")]
    if try_soil_direct_brood(u,i,x,y,offset,mature){return;}
    // A kill consumes a whole mite. Leave it alive until the predator
    // can absorb the entire meal, while still allowing it to track prey.
    let meal_limit=if c.species==Species::Predator {100-PREY_ENERGY}else{79};
    #[cfg(test)]
    let meal_limit=if !generous || u.habitat.early_kill {79}else{meal_limit};
    let hungry=u.cells[i].ra<=meal_limit;
    if hungry {
        #[cfg(test)]
        if u.habitat.measure_hunger && c.species==Species::Predator {
            let state=hunger_state(u,x,y,offset);
            u.habitat.hunger_steps[state]+=1;
        }
        for (dx,dy) in adjacent() {
            if let Some(j)=index(u,x+dx,y+dy) {
                if food(c.species,u.cells[j].species) {
                    // Only the already selected actual living Plant bite can be
                    // substituted by a truly adjacent surplus fine grain. The
                    // ordinary other foods, hunger, native scan and RNG stay.
                    #[cfg(feature="physical-quarter-mite-needed-crowded-grain-instead-plant")]
                    if c.species==Species::Mite&&u.cells[j].species==Species::Plant&&!u.shared_bed.has_claim(j)&&nutrient(u.cells[i].rb)>0&&
                        (u.cells[i].ra<72||water(u.cells[i].rb)==0)&&u.test_quarters.mode==1{
                        for(dx,dy)in adjacent().filter(|&(dx,dy)|dx.abs()+dy.abs()==1){
                            if let Some(k)=index(u,x+dx,y+dy){
                                if super::botany::quarter_bridge::paid_needed_crowded_grain_instead_plant(u,i,j,k,mature){return;}
                            }
                        }
                    }
                    #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]
                    if paid_litter_instead_producer(u,i,j,x,y,offset,mature,false){return;}
                    // The existing quarter-meal readiness guard does not
                    // protect an adjacent living coarse producer. In the
                    // independent quarter mode only, a genuinely mature
                    // hydrated Mite with actual existing brood E/N reserves
                    // can leave this particular unclaimed Plant alone.
                    // All other foods, nutrient needs, ordinary hungry
                    // feeding, RNG, brood rules and ages are unchanged.
                    #[cfg(feature="physical-quarter-mite-ready-plant-appetite")]
                    if u.test_quarters.mode==1&&generous&&mature&&c.species==Species::Mite&&u.cells[j].species==Species::Plant&&
                        u.cells[i].ra>=72&&water(u.cells[i].rb)>0&&nutrient(u.cells[i].rb)>0&&!u.shared_bed.has_claim(j){
                        #[cfg(test)] super::botany::quarter_bridge::record_ready_plant_refusal(u,i,j);
                        continue;
                    }
                    if !super::shared_bed::consume(u,i,j){eat(u,i,j);}
                    return;
                }
            }
        }
        #[cfg(any(test,feature="physical-quarter-bank-runtime"))]
        if c.species==Species::Mite&&u.test_quarters.mode!=0{
            for(dx,dy)in adjacent(){if let Some(j)=index(u,x+dx,y+dy){
                #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]
                if paid_litter_instead_producer(u,i,j,x,y,offset,mature,true){return;}
                if super::botany::quarter_bridge::autonomous_bite(u,i,j){return;}
            }}
        }
        #[cfg(feature="mite-paid-detrital-energy")]
        if paid_detrital_energy(u,i,x,y,offset){return;}
    }
    if water(u.cells[i].rb)<2 {
        for (dx,dy) in adjacent() {
            if let Some(j)=index(u,x+dx,y+dy) {
                let p=u.cells[j];
                if drinkable(u,j) {
                    #[cfg(test)]
                    if u.habitat.measure_hunger {u.habitat.water_flux[consumer][0]+=1;}
                    #[cfg(feature="mite-paid-soil-drink-spare-mineral")]
                    let mineral=soil_drink_spare_mineral(u,i,j,mature);
                    #[cfg(not(feature="mite-paid-soil-drink-spare-mineral"))]
                    let mineral:Option<bool>=None;
                    #[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
                    let witness=(u.cells[i],u.birth[i],u.simulation_random_state());
                    if p.species==Species::Water {u.cells[j]=EMPTY_CELL;u.temperatures[j]=super::thermal::AMBIENT;}
                    else {u.cells[j].rb-=1;if mineral.is_some(){u.cells[j].ra-=1;}}
                    let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)+1,nutrient(a)+u8::from(mineral.is_some()));
                    #[cfg(all(test,feature="mite-paid-soil-drink-spare-mineral"))]
                    if let Some(contact)=mineral{record_paid_soil_drink(u,i,j,witness.0,p,contact,witness.1,witness.2);}
                    break;
                }
            }
        }
    }
    // A mite keeps one drink for one maintenance interval on average.
    // Keep independent draws so animals do not vent on the same tick.
    let retain=c.species==Species::Mite;
    #[cfg(test)]
    let retain=generous && u.habitat.retain_water.map_or(retain,|profile|profile[consumer]);
    let release_interval=if retain {MAINTENANCE_STRIDE as i32}else{12};
    if water(u.cells[i].rb)>0&&u.rng.gen_range(0..release_interval)==0 {
        if let Some(j)=adjacent().filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|u.cells[j].species==Species::Empty) {
            #[cfg(test)]
            if u.habitat.measure_hunger {u.habitat.water_flux[consumer][1]+=1;}
            let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)-1,nutrient(a));
            u.cells[j]=cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation);u.temperatures[j]=t;
        }
    }
    let a=u.cells[i];
    #[cfg(feature="mite-mild-sheltered-paid-brood")]
    let active_cold_ready=mild_cold_mature&&brood_window(c.species,u.birth[i],u.simulation_ticks)&&
        a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0&&mild_sheltered_target_count(u,x,y)>0;
    #[cfg(not(feature="mite-mild-sheltered-paid-brood"))]
    let active_cold_ready=false;
    let ready_reserves=((super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t)||active_cold_ready) &&
        a.ra>=(if generous{72}else{85}) && water(a.rb)>0 && nutrient(a.rb)>0;
    // An already old but not yet expired Mite can still reproduce in its
    // original paced, warm, paid window. This does not change earlier
    // food/water actions, age, old maintenance cost or expiry. The natural
    // stage check also excludes the test-only no-expiry extra lifetime.
    #[cfg(feature="mite-old-normal-paid-brood")]
    let old_brood=generous&&c.species==Species::Mite&&matches!(stage,Stage::Old)&&
        matches!(lifecycle::stage(c.species,u.simulation_ticks,u.birth[i]),Stage::Old)&&
        (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t)&&ready_reserves&&
        brood_window(c.species,u.birth[i],u.simulation_ticks)&&
        adjacent().filter(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy))
            .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).any(|j|u.cells[j].species==Species::Empty);
    #[cfg(not(feature="mite-old-normal-paid-brood"))]
    let old_brood=false;
    #[cfg(test)]
    let old_brood=old_brood&&match &mut u.life_trial{
        Some(trial)=>trial.adult_ready(i,u.simulation_ticks),
        None=>true,
    };
    let ready=(mature||old_brood)&&ready_reserves;
    // Preserve the historical profile's unpaced reproduction alongside
    // its old energy costs. Compare pacing alone in the unpaced trial.
    #[cfg(test)]
    let paced=generous && !u.habitat.unpaced;
    #[cfg(not(test))]
    let paced=true;
    let scheduled=ready && (!paced || brood_window(c.species,u.birth[i],u.simulation_ticks));
    #[cfg(test)]
    let scheduled=if scheduled && c.species==Species::Predator && u.habitat.prey_brood && !enough_prey(u,x,y) {
        u.habitat.deferred_broods+=1;
        false
    } else {scheduled};
    // More opportunities for the prey population to recover after a dry
    // spell. Keep the same cohort spacing and the full cost per offspring.
    let odds=if c.species==Species::Mite {2} else {3};
    if scheduled && u.rng.gen_range(0..if generous{u.brood_interval(odds)}else{8})==0 {
        #[cfg(feature="mite-mild-sheltered-paid-brood")]
        if active_cold_ready{
            let j=mild_sheltered_target(u,x,y,offset).expect("previously checked mild natural shelter");
            paid_mild_sheltered_brood(u,i,j);return;
        }
        // Only an adult leaving a cell behind can displace living tissue.
        if let Some(j)=adjacent().filter(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy))
            .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|u.cells[j].species==Species::Empty) {
            #[cfg(all(test,feature="mite-old-normal-paid-brood"))]
            if old_brood{actual_old_mite_paid_brood(u,i,j);return;}
            reproduce(u,i,j);return;
        }
    }
    if safe(u,x,y+1)&&!support(u,x,y) {
        let j=index(u,x,y+1).unwrap();move_to(u,i,j);return;
    }
    // Prefer food within sight. Only a dry animal without local forage
    // searches for an exposed puddle; damp soil can still be used when
    // adjacent, but does not draw a grazer away from its colony.
    // Suppress only deliberate pursuit. Drinking, reproduction, falling
    // and undirected movement remain available in both experimental arms.
    #[cfg(test)]
    let pursue=!(u.habitat.pause_pursuit && c.species==Species::Predator && !hungry);
    #[cfg(not(test))]
    let pursue=true;
    // The independently measured hydrated-sated arm changes deliberate
    // pursuit only; original feeding, thirst, wandering and brood remain.
    #[cfg(feature="mite-sated-wet-foraging")]
    let pursue=pursue&&!(c.species==Species::Mite&&!hungry&&water(a.rb)>0);
    let food_target=if pursue {nearest(u,x,y,c.species,false)} else {None};
    #[cfg(test)]
    if food_target.is_some() {
        let metric=if c.species==Species::Predator {5}else{4};
        u.test_fauna_tally[metric]+=1;
    }

    let thirsty=water(a.rb)==0&&a.ra>25;
    #[cfg(test)]
    let use_route=u.test_predator_route;
    #[cfg(not(test))]
    let use_route=true;
    let target=if use_route&&c.species==Species::Predator&&food_target.is_some() {
        if let Some(j)=hunt_step(u,x,y,offset) {
            #[cfg(test)]
            {
                u.habitat.routed+=1;
                if u.cells[j].species==Species::Plant {u.habitat.parted+=1;}
            }
            move_to(u,i,j);return;
        }
        if thirsty {nearby_water(u,x,y)}else{None}
    } else {
        food_target.or_else(||if thirsty {nearby_water(u,x,y)}else{None})
    };
    let mut best=None;let mut score=i32::MIN;
    for (dx,dy) in adjacent() {
        let (a,b)=(x+dx,y+dy);
        let pass=safe(u,a,b);
        #[cfg(test)]
        let pass=pass || (c.species==Species::Predator && u.habitat.roam_grass && parts_grass(u)
            && target.is_none() && hungry && species(u,a,b)==Species::Plant
            && comfortable(u,a,b,u.get_index(a,b)));
        if !pass||(dy<0&&!support(u,a,b)&&!support(u,x,y)){continue;}
        let mut value=if support(u,a,b){2}else{0};
        if let Some((tx,ty))=target {value+=4*((x-tx).abs()+(y-ty).abs()-(a-tx).abs()-(b-ty).abs());}
        if value>score {best=index(u,a,b);score=value;}
    }
    if let Some(j)=best {
        if target.is_some()||u.rng.gen_range(0..3)==0 {
            #[cfg(test)]
            if u.cells[j].species==Species::Plant {u.habitat.roam_steps+=1;}
            move_to(u,i,j);
        }
    }
}
pub fn step(u:&mut Universe) {
    step_rows(u,0..u.height);
}
pub(super) fn step_rows(u:&mut Universe,rows:std::ops::Range<i32>) {
    u.marks.clear();
    for y in rows.rev(){for k in 0..u.width {
        let x=if (u.thermal_tick/8)%2==0{k}else{u.width-1-k};update(u,x,y);
    }}
    u.marks.clear();
}
#[cfg(test)]
mod tests {
    use super::*;
    fn totals(u:&Universe)->(usize,usize) {
        u.cells.iter().fold((0,0),|(w,n),c|match c.species{
            Species::Water|Species::Ice|Species::Steam|Species::Cloud=>(w+1,n),
            Species::Soil=>(w+c.rb as usize,n+c.ra as usize),
            Species::Plant|Species::Seed|Species::Fungus|Species::Mite|Species::Predator=>(w+water(c.rb)as usize,n+1+nutrient(c.rb)as usize),
            Species::Organic=>(w+water(c.ra)as usize,n+nutrient(c.ra)as usize),_=>(w,n)
        })
    }
    #[test]
    fn mild_dry_dormancy_saves_alternate_payment_without_rng_or_free_resources() {
        for (kind,bed,temp,interval,wet,on,extended) in [
            (Species::Predator,Species::Soil,2,2,false,true,true),
            (Species::Predator,Species::Soil,-4,2,false,true,true),
            (Species::Predator,Species::Soil,2,2,false,false,false),
            (Species::Predator,Species::Soil,2,1,false,true,false),
            (Species::Predator,Species::Soil,2,2,true,true,false),
            (Species::Predator,Species::Soil,-5,2,false,true,false),
            (Species::Predator,Species::Wall,2,2,false,true,false),
            (Species::Mite,Species::Soil,2,2,false,true,false),
        ] {
            let mut u=Universe::new(1,2);
            u.cells[0]=cell(kind,1,u8::from(wet),0);
            u.cells[1]=cell(bed,0,0,0);
            u.temperatures[0]=temp;
            let dormant_period=crate::climate::DAY_TICKS/8/4;
            u.generation=2;u.simulation_ticks=8*dormant_period*interval;
            u.test_dry_cost_grace=on;
            let before=totals(&u);
            let random=u.simulation_random_state();
            update(&mut u,0,0);
            assert_eq!(u.test_dry_grace_payments,u32::from(extended));
            if extended {
                assert_eq!(u.cells[0].species,kind);
                assert_eq!(u.cells[0].ra,1);
                assert_eq!(u.simulation_random_state(),random);
                u.generation=4;
                u.simulation_ticks+=8*dormant_period;
                update(&mut u,0,0);
                assert_eq!(u.cells[0].species,Species::Organic,"unsheltered hunger is not turned off");
            }
            assert_eq!(totals(&u),before);
        }
    }

    #[test]
    fn natural_beds_protect_cold_animals_without_freezing_age_or_reserves() {
        for s in [Species::Mite,Species::Predator] {
            for (bed,temp,alive) in [(Species::Soil,-12,true),(Species::Wood,-13,false),
                (Species::Organic,-9,true),(Species::Wall,-9,false),(Species::Stone,-9,false)] {
                let mut u=Universe::new(1,2);
                u.cells[0]=cell(s,65,0,0);
                u.cells[1]=cell(bed,0,0,0);
                u.temperatures[0]=temp;
                u.generation=2;
                u.simulation_ticks=8;
                update(&mut u,0,0);
                assert_eq!(u.cells[0].species==s,alive);
                if !alive {continue;}
                let birth=u.birth[0];
                for phase in 2..=1200 {
                    u.simulation_ticks=phase*8;
                    update(&mut u,0,0);
                }
                assert_eq!(u.cells[0].ra,61);
                assert_eq!(u.birth[0],birth);
                assert_eq!(lifecycle::age(u.simulation_ticks,birth),8);
                u.cells[1]=EMPTY_CELL;
                update(&mut u,0,0);
                assert_eq!(u.cells[0].species,Species::Organic);
            }
        }
    }

    #[test]
    fn resting_predator_wakes_to_feed_and_remains_vulnerable() {
        for hazard in [false,true] {
            let mut u=Universe::new(2,2);
            u.cells[0]=cell(Species::Predator,40,0,0);
            u.cells[1]=cell(Species::Plant,60,0,0);
            u.cells[2]=cell(Species::Mite,30,0,0);
            u.temperatures[0]=2;
            u.simulation_ticks=8;
            u.generation=2;
            update(&mut u,0,0);
            assert_eq!(u.cells[2].species,Species::Mite);
            if hazard {u.cells[3]=cell(Species::Fire,60,0,0);}
            else {u.temperatures[0]=3;}
            u.simulation_ticks=16;
            update(&mut u,0,0);
            if hazard {assert_eq!(u.cells[0].species,Species::Organic);}
            else {
                assert_eq!(u.cells[0].ra,82);
                assert_eq!(u.cells[2].species,Species::Empty);
            }
        }
    }

    #[test]
    fn nonlethal_temperature_stress_is_gradual() {
        fn lifespan(t:i16)->u32 {
            let mut u=Universe::new(1,1);
            u.cells[0]=cell(Species::Predator,65,0,0);
            u.temperatures[0]=t;
            for _ in 0..2400 {
                u.simulation_ticks+=8;
                step(&mut u);
                if !is_animal(u.cells[0].species){return u.simulation_ticks;}
            }
            panic!("Unfed predator did not exhaust reserves at {}",t);
        }
        let curve:Vec<_>=(-2..=47).map(lifespan).collect();
        assert_eq!(curve[5],14784);
        assert!(curve[5..=44].iter().all(|&ticks|ticks==curve[5]));
        for delta in 1..=5 {
            assert_eq!(curve[5-delta],curve[44+delta]);
            assert!(curve[5-delta]<=curve[6-delta]);
        }
        assert!(curve[4]<curve[5] && curve[4]*3>=curve[5]*2);
        assert_eq!((lifespan(-9),lifespan(56)),(8,8));
        for temp in -8..=55 {
            let cost:u32=(1..=10).map(|k|maintenance(temp,true,true,k) as u32).sum();
            assert_eq!(cost,30+3*(3-temp).max(temp-42).max(0) as u32);
        }
        println!("TEMP_SWEEP -2..47 C: {:?}",curve);
    }
    #[test]
    fn grass_route_is_optional_and_keeps_tissue_identity() {
        let mut u=Universe::new(5,1);
        u.cells[0]=cell(Species::Predator,65,pack(1,0),0);
        u.cells[1]=cell(Species::Plant,73,pack(2,3),0);
        u.cells[3]=cell(Species::Mite,65,0,0);
        u.birth[0]=5;u.birth[1]=1;
        let before=totals(&u);
        assert_eq!(hunt_step(&u,0,0,0),Some(1));
        u.habitat.part_grass=false;
        assert_eq!(hunt_step(&u,0,0,0),None);
        u.habitat.part_grass=true;
        u.habitat.budget=1;
        assert_eq!(hunt_step(&u,0,0,0),None);
        u.habitat.budget=24;
        assert_eq!(hunt_step(&u,0,0,0),Some(1));
        move_to(&mut u,0,1);
        assert_eq!(u.cells[0].species,Species::Plant);
        assert_eq!(u.cells[0].rb,pack(2,3));
        assert_eq!(&u.birth[..2],&[1,5]);
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn moving_through_fungi_keeps_both_ages_and_reserves() {
        let mut u=Universe::new(4,1);
        u.cells[0]=cell(Species::Predator,65,pack(1,0),0);
        u.cells[1]=cell(Species::Fungus,54,pack(2,4),0);
        u.cells[2]=cell(Species::Mite,65,0,0);
        u.temperatures[0]=18;u.temperatures[1]=22;
        u.birth[0]=7;u.birth[1]=3;
        let before=totals(&u);
        let j=hunt_step(&u,0,0,0).unwrap();
        assert_eq!(j,1);
        move_to(&mut u,0,j);
        assert_eq!((u.cells[0].species,u.cells[0].ra,u.cells[0].rb),(Species::Fungus,54,pack(2,4)));
        assert_eq!(u.cells[1].species,Species::Predator);
        assert_eq!(&u.birth[..2],&[3,7]);
        assert_eq!(&u.temperatures[..2],&[22,18]);
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn grazing_bite_leaves_living_foliage_and_conserves_reserves() {
        let mut u=Universe::new(4,1);
        assert!(u.test_partial_leaf_grazing);
        u.cells[1]=cell(Species::Plant,72,pack(3,4),0);
        u.cells[2]=cell(Species::Mite,30,pack(1,1),0);
        lifecycle::born(&mut u,1);
        let birth=u.birth[1];
        let before=totals(&u);
        eat(&mut u,2,1);
        assert_eq!(u.cells[1],cell(Species::Plant,48,pack(2,3),0));
        assert_eq!(u.cells[2].ra,54);
        assert_eq!(u.birth[1],birth);
        assert_eq!(totals(&u),before);
    }


    // The explicit option removes only actual received energy from intact foliage.
    // Off retains the historical fixed debit and whole-food behavior.
    // The old whole/partial threshold, material transfer and consumer saturation
    // remain exactly the same; producers retain just formerly discarded energy.
    #[test]
    fn grazing_capacity_option_preserves_legacy_and_limits_only_actual_consumption() {
        for kind in [Species::Plant, Species::TreeLeaf] {
            for energy in [0u8,30,76,77,78,79,80,95,100] {
                for leaf_energy in [46u8,72,100] {
                    for (food_w,food_n,eater_w,eater_n) in [(0u8,0u8,0u8,0u8),(3,4,1,1),(6,14,6,14)] {
                        let mut u=Universe::new(3,1);
                        assert!(u.test_partial_leaf_grazing);
                        u.cells[0]=cell(kind,leaf_energy,pack(food_w,food_n),3);
                        u.cells[1]=cell(Species::Mite,energy,pack(eater_w,eater_n),3);
                        lifecycle::born(&mut u,0);lifecycle::born(&mut u,1);
                        let ages=u.birth.clone();let heat=u.temperatures.clone();let rng=u.simulation_random_state();
                        let budget=u.ecology_stats();let before=u.cells[0];
                        let old_consumer_energy=energy.saturating_add(24).min(100);
                        let actual_bite=if cfg!(feature="grazing-capacity-conservation") {old_consumer_energy-energy}else{24};
                        let dw=food_w.min(1).min(MAX_WATER-eater_w);
                        let dn=food_n.min(1).min(MAX_RESERVE-eater_n);
                        eat(&mut u,1,0);
                        assert_eq!(u.cells[1],cell(Species::Mite,old_consumer_energy,pack(eater_w+dw,eater_n+dn),3));
                        assert_eq!(u.cells[0],cell(kind,before.ra-actual_bite,pack(food_w-dw,food_n-dn),3));
                        assert_eq!(u.cells[0].ra-(before.ra-24),24-actual_bite);
                        assert_eq!(u.birth,ages);assert_eq!(u.temperatures,heat);assert_eq!(u.simulation_random_state(),rng);
                        let after=u.ecology_stats();assert_eq!(&after[25..27],&budget[25..27]);
                    }
                }
            }
        }
        // Whole low-energy food and historical no-partial controls still
        // follow the original indivisible material transfer/recycling path.
        for (kind,leaf_energy,partial) in [(Species::Plant,45u8,true),(Species::TreeLeaf,45,true),(Species::Plant,72,false),(Species::Seed,72,true)] {
            let mut u=Universe::new(3,1);u.test_partial_leaf_grazing=partial;
            u.cells[0]=cell(kind,leaf_energy,pack(1,1),3);
            u.cells[1]=cell(Species::Mite,79,pack(1,1),3);
            lifecycle::born(&mut u,0);lifecycle::born(&mut u,1);
            let budget=u.ecology_stats();
            eat(&mut u,1,0);
            if cfg!(feature="mite-paid-low-plant-graze")&&kind==Species::Plant&&leaf_energy==45&&partial {assert_eq!(u.cells[1],cell(Species::Mite,100,pack(2,2),3));assert_eq!(u.cells[0],cell(Species::Plant,24,pack(0,0),3));assert_eq!(u.birth[0],1);}else{assert_eq!(u.cells[1],cell(Species::Mite,100,pack(2,3),3));assert_eq!(u.cells[0],EMPTY_CELL);}
            let after=u.ecology_stats();assert_eq!(&after[25..27],&budget[25..27]);
        }
    }

    #[test]
    fn hunt_routes_around_cover_but_ignores_sealed_prey() {
        let mut u=Universe::new(12,6);
        for x in 0..12 {
            let i=u.get_index(x,5);u.cells[i]=cell(Species::Wall,0,0,0);
        }
        let place=|u:&mut Universe,x,y,s|{let i=u.get_index(x,y);u.cells[i]=cell(s,60,0,0);};
        place(&mut u,3,4,Species::Predator);place(&mut u,7,4,Species::Mite);
        place(&mut u,4,4,Species::Wall);
        let hop=hunt_step(&u,3,4,0).expect("predator should climb over the low obstacle");
        assert_eq!(hop,u.get_index(4,3));
        for y in 0..5 {place(&mut u,4,y,Species::Wall);}
        assert_eq!(hunt_step(&u,3,4,0),None);
    }

    #[test]
    fn moving_animal_keeps_its_age_and_natural_death_returns_resources(){
        let mut u=Universe::new(3,1);
        u.cells[0]=cell(Species::Mite,100,pack(3,4),0);
        lifecycle::born(&mut u,0);
        u.restore_simulation_ticks(64*lifecycle::TICKS_PER_PHASE);
        let ledger=totals(&u);
        move_to(&mut u,0,1);
        assert_eq!(lifecycle::age(u.simulation_ticks,u.birth[1]),64);
        assert_eq!(u.birth[0],0);
        u.generation=2;
        update(&mut u,1,0);
        assert_eq!(u.cells[1].species,Species::Organic);
        assert_eq!(u.birth[1],0);
        assert_eq!(totals(&u),ledger);
    }

    #[test]
    fn brood_windows_follow_age_stamps_across_days() {
        use super::super::climate::DAY_TICKS;
        for (species,n) in [(Species::Mite,8),(Species::Predator,4)] {
            for birth in [1,17,191,65535] {
                let times:Vec<_>=(0..2*DAY_TICKS).step_by(8)
                    .filter(|&tick|brood_window(species,birth,tick)).collect();
                assert_eq!(times.len(),n as usize*2);
                assert!(times.windows(2).all(|pair|pair[1]-pair[0]==DAY_TICKS/n));
            }
        }
    }

    #[test]
    fn young_mites_cannot_reproduce_with_full_reserves(){
        let offspring=|seed:u32,phase:u32| {
            // Fresh, identical chambers avoid accumulating exhaled steam
            // during artificial repeated fauna-only ticks. Only age and the
            // recorded test seed vary.
            let mut u=Universe::new(5,3);
            u.seed_initial_simulation(seed);
            for x in 0..5 {for y in [0,2] {
                let i=u.get_index(x,y);u.cells[i]=cell(Species::Wall,0,0,0);
            }}
            let start=u.get_index(2,1);
            u.cells[start]=cell(Species::Mite,100,pack(3,4),0);
            lifecycle::born(&mut u,start);
            u.restore_simulation_ticks(phase*lifecycle::TICKS_PER_PHASE);
            let before=totals(&u);
            update(&mut u,2,1);
            assert_eq!(totals(&u),before);
            let count=u.cells.iter().filter(|c|c.species==Species::Mite).count();
            if count==2 {
                assert!(u.birth.iter().any(|&a|a==lifecycle::stamp(u.simulation_ticks)));
            }
            count-1
        };
        let mut adults=0;
        for seed in 0..96 {
            assert_eq!(offspring(seed,1),0);
            adults+=offspring(seed,2);
        }
        assert!(adults>0);
    }

    #[test]
    fn dehydrated_mite_prefers_a_reachable_shoreline() {
        let mut u=Universe::new(12,3);
        for x in 0..12 {
            for y in [0,2] {
                let i=u.get_index(x,y);
                u.cells[i]=cell(Species::Wall,0,0,0);
            }
        }
        let place=|u:&mut Universe,x,s,e,r|{let i=u.get_index(x,1);u.cells[i]=cell(s,e,r,0);};
        place(&mut u,11,Species::Plant,70,0);
        place(&mut u,7,Species::Water,110,0);
        place(&mut u,4,Species::Mite,74,0);
        let before=totals(&u);
        update(&mut u,4,1);
        assert_eq!(species(&u,5,1),Species::Mite);
        u.generation=u.generation.wrapping_add(2);
        update(&mut u,5,1);
        assert_eq!(species(&u,6,1),Species::Mite);
        u.generation=u.generation.wrapping_add(2);
        update(&mut u,6,1);
        assert_ne!(species(&u,7,1),Species::Water);
        assert_eq!(totals(&u),before);
    }

    #[test]
    fn dehydration_does_not_make_mites_walk_toward_a_sealed_water_cell() {
        let mut u=Universe::new(12,3);
        for x in 0..12 {
            for y in [0,2] {
                let i=u.get_index(x,y);
                u.cells[i]=cell(Species::Wall,0,0,0);
            }
        }
        let place=|u:&mut Universe,x,s,e,r|{let i=u.get_index(x,1);u.cells[i]=cell(s,e,r,0);};
        place(&mut u,1,Species::Plant,70,0);
        place(&mut u,4,Species::Mite,74,0);
        place(&mut u,6,Species::Wall,0,0);
        place(&mut u,7,Species::Water,110,0);
        place(&mut u,8,Species::Wall,0,0);
        update(&mut u,4,1);
        assert_eq!(species(&u,3,1),Species::Mite);
        assert_eq!(species(&u,7,1),Species::Water);
    }

    #[test]
    fn grazing_predation_and_death_conserve_resources(){
        let mut u=Universe::new(3,1);
        u.cells[0]=cell(Species::Plant,45,pack(2,3),0);
        u.cells[1]=cell(Species::Mite,30,pack(1,2),0);
        u.cells[2]=cell(Species::Predator,20,0,0);
        let total=totals(&u);
        eat(&mut u,1,0);assert_eq!(u.cells[0].species,Species::Empty);assert_eq!(u.cells[1].ra,60);
        eat(&mut u,2,1);assert_eq!(u.cells[1].species,Species::Empty);assert_eq!(u.cells[2].ra,62);
        assert_eq!(totals(&u),total);die(&mut u,2,Outcome::Exhausted);assert_eq!(u.cells[2].species,Species::Organic);
        assert_eq!(totals(&u),total);
    }
    #[test]
    fn full_reserves_leave_litter_and_reproduction_costs_resources(){
        let mut u=Universe::new(3,1);
        u.cells[0]=cell(Species::Mite,95,pack(4,14),0);
        u.cells[1]=cell(Species::Plant,45,pack(3,14),0);
        let total=totals(&u);eat(&mut u,0,1);
        if cfg!(feature="mite-paid-low-plant-graze"){assert_eq!(u.cells[1],cell(Species::Plant,40,pack(2,14),0));assert_eq!(u.cells[0],cell(Species::Mite,100,pack(5,14),0));}else{assert_eq!(u.cells[1].species,Species::Organic);}assert_eq!(totals(&u),total);
        reproduce(&mut u,0,2);assert_eq!(u.cells[2].species,Species::Mite);assert_eq!(u.cells[0].ra,64);
        assert_eq!(u.cells[2].ra,35,"offspring must not receive more energy than the parent spent");
        assert_eq!(totals(&u),total);
    }
    #[test]
    fn natural_death_observation_tracks_committed_events_and_undo() {
        let mut u=Universe::new(9,9);
        let mite=u.get_index(2,2);
        let pred=u.get_index(3,2);
        let food=u.get_index(4,2);
        u.cells[mite]=cell(Species::Mite,45,pack(2,3),0);
        u.cells[pred]=cell(Species::Predator,30,pack(1,2),0);
        u.cells[food]=cell(Species::Plant,49,pack(4,3),0);
        u.push_undo();
        eat(&mut u,mite,food);
        assert_eq!(u.animal_death_observation(),vec![0;12]);
        eat(&mut u,pred,mite);
        die(&mut u,pred,Outcome::Exhausted);
        assert_eq!(u.animal_death_observation(),vec![0,0,0,0,0,0,1,0,1,0,0,0]);
        u.pop_undo_checkpoint();
        assert_eq!(u.animal_death_observation(),vec![0;12]);
        assert_eq!(u.cells[mite].species,Species::Mite);
        assert_eq!(u.cells[pred].species,Species::Predator);
    }
    #[test]
    fn natural_birth_observation_undoes_and_does_not_count_paint_or_movement() {
        let mut u=Universe::new(9,9);
        u.paint(4,4,1,Species::Predator);
        let i=u.get_index(2,2);
        let j=u.get_index(3,2);
        let k=u.get_index(4,2);
        u.cells[i]=cell(Species::Mite,95,pack(4,14),0);
        assert_eq!(u.animal_birth_observation(), vec![0,0,0,0]);
        u.push_undo();
        reproduce(&mut u,i,j);
        move_to(&mut u,j,k);
        assert_eq!(u.animal_birth_observation(), vec![0,0,1,0]);
        u.pop_undo_checkpoint();
        assert_eq!(u.animal_birth_observation(), vec![0,0,0,0]);
        let day=crate::climate::DAY_TICKS;
        u.restore_simulation_ticks(day);
        assert_eq!(u.animal_birth_observation(), vec![day,1,0,0]);
        u.cells[i]=cell(Species::Predator,95,pack(4,14),0);
        reproduce(&mut u,i,j);
        assert_eq!(u.animal_birth_observation(), vec![day,1,0,1]);
        u.reset();
        assert_eq!(u.animal_birth_observation(), vec![day,1,0,0]);
    }
    #[test]
    fn hunger_probe_separates_missing_distant_blocked_routed_and_adjacent_prey() {
        let mut u=Universe::new(12,1);
        u.cells[0]=cell(Species::Predator,40,0,0);
        let mite=cell(Species::Mite,30,0,0);
        assert_eq!(hunger_state(&u,0,0,0),0);
        u.cells[10]=mite;
        assert_eq!(hunger_state(&u,0,0,0),1);
        u.cells[9]=mite;
        u.cells[1]=cell(Species::Wall,0,0,0);
        assert_eq!(hunger_state(&u,0,0,0),2);
        assert!(!enough_prey(&u,0,0));
        u.cells[1]=EMPTY_CELL;
        assert_eq!(hunger_state(&u,0,0,0),3);
        u.cells[1]=mite;
        assert_eq!(hunger_state(&u,0,0,0),4);
        assert!(enough_prey(&u,0,0));
    }

    #[test]
    fn satiety_trials_separate_meal_capacity_from_pursuit() {
        assert!(!Universe::new(4,1).habitat.early_kill);
        for full in [false,true] {
            for pause in [false,true] {
                for energy in [58,59,79,80] {
                    for prey in [1,3] {
                        let mut u=Universe::new(4,1);
                        u.generation=2;
                        u.simulation_ticks=8;
                        u.habitat.early_kill=!full;
                        u.habitat.pause_pursuit=pause;
                        u.cells[0]=cell(Species::Predator,energy,0,0);
                        u.cells[prey]=cell(Species::Mite,30,0,0);
                        let ledger=totals(&u);
                        update(&mut u,0,0);
                        let hungry=energy<=if full {58}else{79};
                        let ate=hungry && prey==1;
                        assert_eq!(u.test_fauna_tally[1],u32::from(ate));
                        assert_eq!(u.test_fauna_tally[5],u32::from(!ate && (hungry || !pause)));
                        assert_eq!(totals(&u),ledger);
                    }
                }
            }
        }
    }
    #[test]
    fn predator_seeks_prey_and_unfed_animals_die(){
        let mut u=Universe::new(7,1);u.cells[1]=cell(Species::Predator,40,0,0);u.cells[5]=cell(Species::Mite,30,0,0);
        let total=totals(&u);
        for _ in 0..5 {
            u.generation=u.generation.wrapping_add(2);
            let x=u.cells.iter().position(|c|c.species==Species::Predator).unwrap() as i32;
            update(&mut u,x,0);if !u.cells.iter().any(|c|c.species==Species::Mite){break;}
        }
        assert!(!u.cells.iter().any(|c|c.species==Species::Mite));
        for _ in 0..100 {u.generation=u.generation.wrapping_add(2);step(&mut u);}
        assert!(!u.cells.iter().any(|c|is_animal(c.species)));assert_eq!(totals(&u),total);
    }
    #[test]
    fn actual_ticks_conserve_food_chain_water_and_minerals(){
        let (w,h)=(20usize,12usize);let mut u=Universe::new(w as i32,h as i32);
        for x in 0..w {
            u.cells[x*h+11]=cell(Species::Soil,7,3,0);
            if x%2==0{u.cells[x*h+10]=cell(Species::Plant,70,pack(1,1),0);}
        }
        u.cells[3*h+10]=cell(Species::Mite,65,pack(1,0),0);
        u.cells[9*h+10]=cell(Species::Mite,65,pack(1,0),0);
        u.cells[15*h+10]=cell(Species::Predator,65,pack(1,0),0);
        let total=totals(&u);
        for _ in 0..1200 {u.tick();assert_eq!(totals(&u),total);}
    }
    #[test]
    fn hydrated_sated_mite_opt_in_tracks_only_real_eligible_food() {
        for seed in [13u32,16,21,33,71,97,110,239] {
            for (label,species,energy,stored_water,food) in [
                ("wet-sated",Species::Mite,80u8,2u8,Some(Species::Plant)),
                ("dry-sated",Species::Mite,80,0,Some(Species::Plant)),
                ("wet-hungry",Species::Mite,79,2,Some(Species::Plant)),
                ("wet-no-food",Species::Mite,80,2,None),
                ("predator",Species::Predator,80,2,Some(Species::Mite)),
            ] {
                let mut u=Universe::new(9,9);
                u.generation=2;u.simulation_ticks=8;u.seed_initial_simulation(seed);u.temperatures.fill(20);
                u.cells.fill(cell(Species::Wall,0,0,0));
                for x in 2..=7{let i=u.get_index(x,4);u.cells[i]=EMPTY_CELL;}
                let i=u.get_index(5,4);let j=u.get_index(2,4);
                u.cells[i]=cell(species,energy,pack(stored_water,0),0);
                lifecycle::born(&mut u,i);
                if let Some(food)=food{u.cells[j]=cell(food,70,pack(1,1),0);lifecycle::born(&mut u,j);}
                let budget=totals(&u);
                let old_food=u.cells[j];
                update(&mut u,5,4);
                let suppressed=cfg!(feature="mite-sated-wet-foraging")&&label=="wet-sated";
                let expected=food.is_some()&&!suppressed;
                let tally=if species==Species::Mite {4}else{5};
                assert_eq!(u.test_fauna_tally[tally],u32::from(expected));
                assert_eq!(u.cells[j],old_food);assert_eq!(totals(&u),budget);
                println!("MITE_SATIETY_REAL_CASE {}",serde_json::json!({
                    "seed":seed,"case":label,"target":u.test_fauna_tally[tally],
                    "cells":u.cells,"birth":u.birth,"heat":u.temperatures,
                    "rng":u.simulation_random_state(),"material":totals(&u)
                }));
            }
        }
    }

    #[test]
    fn actual_mild_hydrated_mite_maintenance_feature_paid_real(){
        let enabled=cfg!(feature="mite-mild-hydrated-maintenance");
        for random in 1..=48 {
            for mode in 0..8 {
                let mut u=Universe::new(9,9);u.generation=2;
                u.seed_initial_simulation(random);u.temperatures.fill(if mode==2{-2}else if mode==3{45}else{20});
                u.cells.fill(cell(Species::Wall,0,0,0));
                let i=u.get_index(4,4);
                let s=if mode==6{Species::Predator}else{Species::Mite};
                let e=if mode==7{2}else{95};
                u.cells[i]=cell(s,e,pack(if mode==1{0}else{2},1),0);lifecycle::born(&mut u,i);
                let phase=if mode==4{MAINTENANCE_STRIDE*17}else if mode==5{MAINTENANCE_STRIDE*16+1}else{MAINTENANCE_STRIDE*16};
                u.simulation_ticks=phase*8;
                let ledger=u.ecology_stats()[25..=26].to_vec();let before=u.cells[i];
                update(&mut u,4,4);
                assert_eq!(&u.ecology_stats()[25..=26],ledger.as_slice());
                if mode==0 {
                    assert_eq!(u.cells[i].species,Species::Mite);
                    assert_eq!(u.cells[i].ra,if enabled{94}else{93});assert_eq!(u.cells[i].rb,before.rb);
                }
                if mode==7{
                    assert_eq!(u.cells[i].species,if enabled{Species::Mite}else{Species::Organic});
                    if enabled{assert_eq!(u.cells[i].ra,1);assert_eq!(u.cells[i].rb,before.rb);}
                }
                println!("MITE_MILD_MAINTENANCE_REAL_CASE {}",serde_json::json!({
                    "seed":random,"mode":mode,"phase":phase,"index":i,"before":before,
                    "cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"material":ledger
                }));
            }
        }
    }

}

#[cfg(all(test,feature="mite-paid-low-plant-graze"))]
#[test]
fn actual_paid_low_plant_graze_boundary_and_identity(){
    fn fixture(seed:u32,mode:u8)->(Universe,usize,usize){
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.generation=2;u.temperatures.fill(20);u.cells.fill(cell(Species::Wall,0,0,0));
        u.test_partial_leaf_grazing=mode!=10;u.test_generous_ecology=mode!=12;
        let i=u.get_index(4,4);let j=u.get_index(3,4);
        let e=match mode{0=>60,1=>70,2=>64,3=>79,4=>70,5=>48,6=>68,7=>79,8=>65,9=>65,10=>65,11=>100,_=>65};
        let food=match mode{0|4|5|6|9|10|11|12=>45,1=>32,2=>30,3=>23,7=>22,_=>46};
        let aw=if matches!(mode,1|6){0}else{1};let bw=if mode==6{0}else{2};let an=u8::from(mode!=4);
        u.cells[i]=cell(Species::Mite,e,pack(aw,an),0);lifecycle::born(&mut u,i);
        u.cells[j]=cell(if mode==9{Species::Seed}else{Species::Plant},food,pack(bw,1),0);lifecycle::born(&mut u,j);
        super::lifetime::Trial::start(&mut u,false);(u,i,j)
    }
    let(mut paid,mut original)=(0,0);
    for seed in 1..=48u32{for mode in 0..13u8{
        let(mut u,i,j)=fixture(seed,mode);let before=u.cells.clone();let matter=u.ecology_stats()[25..=26].to_vec();let rng=u.simulation_random_state();let birth=u.birth.clone();let heat=u.temperatures.clone();
        let owner=u.life_trial.as_ref().unwrap().positions[j];eat(&mut u,i,j);
        assert_eq!(&u.ecology_stats()[25..=26],matter.as_slice());assert_eq!(u.simulation_random_state(),rng);u.life_trial.as_ref().unwrap().audit(&u);
        if matches!(mode,0|1|2|3){
            paid+=1;assert_eq!(u.cells[j].species,Species::Plant);
            let bite=paid_low_plant_bite(before[i],before[j]).unwrap();assert_eq!(u.cells[i].ra,before[i].ra+bite);assert_eq!(u.cells[j].ra,before[j].ra-bite);
            assert!(u.cells[j].ra>=22&&u.cells[i].ra>=72&&water(u.cells[i].rb)>0&&nutrient(u.cells[i].rb)>0);assert_eq!(u.birth,birth);assert_eq!(u.temperatures,heat);
            assert_eq!(u.life_trial.as_ref().unwrap().positions[j],owner);assert_eq!(u.cells[j].clock,before[j].clock);
            let aw=water(before[i].rb);let bw=water(before[j].rb);let an=nutrient(before[i].rb);let bn=nutrient(before[j].rb);
            let dw=bw.min(1).min(MAX_WATER-aw);let dn=bn.min(1).min(MAX_RESERVE-an);
            assert_eq!(u.cells[i].rb,pack(aw+dw,an+dn));assert_eq!(u.cells[j].rb,pack(bw-dw,bn-dn));
        }else{
            original+=1;if mode==8{
                assert_eq!(u.cells[j].species,Species::Plant);
                let bite=if cfg!(feature="grazing-capacity-conservation"){24u8.min(100-before[i].ra)}else{24};
                assert_eq!(u.cells[j].ra,before[j].ra-bite);
                assert_eq!(u.life_trial.as_ref().unwrap().positions[j],owner);
            }else{assert!(matches!(u.cells[j].species,Species::Organic|Species::Empty));assert!(u.life_trial.as_ref().unwrap().positions[j].is_none());}
        }
        for p in 0..before.len(){if p!=i&&p!=j{assert_eq!(u.cells[p],before[p]);}}
    }}
    assert_eq!((paid,original),(192,432));
    let mut actual=0;for seed in 1..=48u32{
        let(mut u,i,j)=fixture(seed,0);let matter=u.ecology_stats()[25..=26].to_vec();update(&mut u,4,4);
        assert_eq!(&u.ecology_stats()[25..=26],matter.as_slice());u.life_trial.as_ref().unwrap().audit(&u);
        if u.cells[j].species==Species::Plant&&u.cells[j].ra<45{actual+=1;assert!(u.cells[j].ra>=22&&u.cells[i].ra>=72&&water(u.cells[i].rb)>0&&nutrient(u.cells[i].rb)>0);}
    }
    assert_eq!(actual,48);println!("ACTUAL_PAID_LOW_PLANT_OPTION pairs=624 actual_paid=192 original=432 actual_native_movement=48 material_and_identity_closed=true");
}

#[cfg(all(test,feature="physical-quarter-bank-runtime"))]
#[test]
fn actual_mite_ready_plant_appetite_preserves_native_other_food(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS,botany::quarter_bridge};
    fn fixture(seed:u32,mode:u8,quarters:bool)->(Scenario,usize,usize){
        let mut s=Scenario::new(9,9);s.u.seed_initial_simulation(seed);
        s.u.test_generous_ecology=mode!=6;s.u.temperatures.fill(20);
        s.u.cells.fill(cell(Species::Wall,0,0,0));let i=s.idx(4,4);let j=s.idx(3,4);
        let e=match mode{1=>79,2=>71,_=>72};let w=if mode==3{0}else{2};let n=if mode==4{0}else{1};
        s.set_with(4,4,Species::Mite,e,pack(w,n));
        s.set_with(3,4,if mode==8{Species::Seed}else{Species::Plant},if mode==1{20}else{70},pack(2,1));
        Trial::start(&mut s.u,false);lifecycle::born(&mut s.u,i);lifecycle::born(&mut s.u,j);
        let tick=if mode==5{8}else if mode==9{47*DAY_TICKS/8+8}else{DAY_TICKS+8};
        s.u.restore_simulation_ticks(tick);s.u.generation=s.u.generation.wrapping_add(2);s.u.marks.clear();
        let actual=lifecycle::stage_at(&s.u,i);
        assert!(match mode{5=>matches!(actual,Stage::Young),9=>matches!(actual,Stage::Old),_=>matches!(actual,Stage::Mature)});
        s.u.test_quarters.mode=if quarters&&mode!=7{1}else{0};
        (s,i,j)
    }
    let enabled=cfg!(feature="physical-quarter-mite-ready-plant-appetite");
    let(mut preserved,mut unchanged)=(0u32,0u32);
    for seed in 1..=32u32{for mode in 0..10u8{
        let(mut a,i,j)=fixture(seed,mode,false);let(mut b,i2,j2)=fixture(seed,mode,true);
        assert_eq!((i,j),(i2,j2));assert_eq!(a.u.cells,b.u.cells);
        let before=b.u.cells.clone();let stock=quarter_bridge::stock_plus_quarters(&a.u);
        let p=b.u.life_trial.as_ref().unwrap().positions[j].unwrap();
        update(&mut a.u,4,4);update(&mut b.u,4,4);
        assert_ne!(a.u.cells[j],before[j],"genuine original coarse food payment executed");
        let q=quarter_bridge::final_evidence(&b.u);
        let receipts=q.get("actualReadyPlantRefusalRows").and_then(|v|v.as_array()).map_or(0,|v|v.len());
        if enabled&&mode<2{
            preserved+=1;assert_eq!(b.u.cells[j],before[j]);assert_eq!(b.u.cells[i],before[i]);assert_eq!(receipts,1);
            assert_eq!(b.u.life_trial.as_ref().unwrap().positions[j],Some(p));
            assert!(b.u.life_trial.as_ref().unwrap().records[p].finish.is_none());
        }else{
            unchanged+=1;assert_eq!(receipts,0);assert_eq!(a.u.cells,b.u.cells);
            assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
        }
        for u in [&a.u,&b.u]{assert_eq!(quarter_bridge::stock_plus_quarters(u),stock);u.life_trial.as_ref().unwrap().audit(u);}
    }}
    assert_eq!((preserved,unchanged),if enabled{(64,256)}else{(0,320)});
    println!("ACTUAL_READY_PLANT_APPETITE pairs=320 preserved={} original={} true_resource_and_owner_closed=true",preserved,unchanged);
}

#[cfg(test)]
#[test]
fn r392_actual_optional_mild_sheltered_paid_brood_boundary(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS};
    let enabled=cfg!(feature="mite-mild-sheltered-paid-brood");
    let(mut resting_paid,mut active_paid,mut rows)=(0u32,0u32,Vec::new());
    for rng in 1..=32u32{for mode in 0..14u8{
        let mut s=Scenario::new(7,7);let i=s.idx(2,2);let j=s.idx(3,2);
        s.u.seed_initial_simulation(rng);s.u.test_generous_ecology=mode!=11;s.u.cells.fill(cell(Species::Wall,0,0,0));
        let actor=if mode==12{Species::Predator}else{Species::Mite};
        let(e,w,n)=match mode{4=>(71,2,2),5=>(90,0,2),6=>(90,2,0),_=>(90,2,2)};
        s.set_with(2,2,actor,e,pack(w,n));s.set_with(3,2,Species::Empty,0,0);
        if mode!=1{s.set_with(2,3,Species::Soil,4,3);}
        if mode!=9{s.set_with(3,3,Species::Soil,4,3);}
        if mode==13{s.set_with(4,2,Species::Acid,80,0);}
        s.u.temperatures.fill(if mode==2{18}else{-3});
        if mode==3{s.u.temperatures[i]=-5;}if mode==10{s.u.temperatures[j]=-5;}
        Trial::start(&mut s.u,false);let parent=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();lifecycle::born(&mut s.u,i);
        let tick=if mode==7{DAY_TICKS/8}else if mode==8{DAY_TICKS+8}else{DAY_TICKS};
        s.u.restore_simulation_ticks(tick);s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"ledger":u.ecology_stats()[25..=26]});
        let before=snap(&s.u);update(&mut s.u,2,2);let after=snap(&s.u);assert_eq!(before["ledger"],after["ledger"]);
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let children=t.records.iter().enumerate().filter(|(_,a)|a.parent==Some(parent)).map(|(i,_)|i).collect::<Vec<_>>();
        if mode<2{
            assert!(children.len()<=1);
            if !children.is_empty(){
                assert!(enabled);assert_eq!(t.positions[j],Some(children[0]));assert_eq!(t.positions[i],Some(parent));
                assert_eq!(crate::lifetime::r361_birth_tick(&t.records[children[0]]),tick);
                if mode==0{resting_paid+=1;}else{active_paid+=1;}
            }
        }
        rows.push(serde_json::json!({"rng":rng,"mode":mode,"actualParent":parent,"actualChildren":children,"before":before,"after":after}));
    }}
    assert_eq!((resting_paid,active_paid),if enabled{(19,16)}else{(0,0)});
    if let Ok(p)=std::env::var("R392_NATIVE_RECEIPT"){std::fs::write(p,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("R392_ACTUAL_OPTIONAL_MILD_SHELTERED_BROOD enabled={} restingPaid={} activePaid={} allActualControls=448 originalCostAndIdentity=true",enabled,resting_paid,active_paid);
}

#[cfg(test)]
#[test]
fn r392_actual_mild_sheltered_full_engine_native_witness(){
    let snap=|u:&Universe|serde_json::json!({"tick":u.simulation_ticks,"cells":u.cells.iter().flat_map(|c|[c.species as u8,c.ra,c.rb,c.clock]).collect::<Vec<_>>(),
        "birth":u.birth,"heat":u.temperatures,"burns":u.burns.iter().flat_map(|v|[v.dx,v.dy,v.pressure,v.density]).collect::<Vec<_>>(),"weather":u.weather_checkpoint(),"rng":u.simulation_random_state(),"stats":u.ecology_stats(),"actualSharedBed":u.shared_bed_checkpoint()});
    for seed in 1..=32u32{for mode in 0..10u8{
        let n=9usize;let i=4*n+4;let j=3*n+4;
        let mut u=Universe::new(n as i32,n as i32);u.reset();u.restore_simulation_random_state(seed,0,2);u.confirm_calm_wind();
        let tick=(if mode==9{8}else{9600})-1;u.restore_simulation_ticks(tick);u.test_shared_bed=true;
        u.cells.fill(cell(Species::Wall,0,0,0));u.birth.fill(0);u.temperatures.fill(if mode==2{18}else if mode==3{-10}else{-3});
        let (e,w,m)=match mode{4=>(65,2,1),5=>(90,0,1),6=>(90,2,0),_=>(90,2,1)};
        u.cells[i]=cell(Species::Mite,e,pack(w,m),0);u.birth[i]=1;
        u.cells[j]=EMPTY_CELL;
        if mode!=1{u.cells[i+1]=cell(Species::Soil,4,3,0);}
        if mode!=7{u.cells[j+1]=cell(Species::Soil,4,3,0);}
        if mode==8{u.cells[j-n]=cell(Species::Acid,80,0,0);}
        let before=snap(&u);u.tick();let after=snap(&u);assert_eq!(u.simulation_ticks,tick+1);
        assert_eq!(before["stats"][25],after["stats"][25]);assert_eq!(before["stats"][26],after["stats"][26]);
        println!("R392_MILD_BROOD_FULL_ENGINE {}",serde_json::json!({"seed":seed,"mode":mode,"index":i,"target":j,"before":before,"after":after}));
    }}
}

// Passive test-only observation of true existing low-energy paid graze.
// No eligibility, food or movement edits; inactive without explicit observer.
#[cfg(all(test,feature="mite-paid-low-plant-graze"))]
pub(crate) mod fresh_low_graze {
    use super::*;
    use std::cell::RefCell;
    use serde_json::{json,Value};
    thread_local!{static ROWS:RefCell<Option<Vec<Value>>>=RefCell::new(None);}
    pub(crate) fn begin(){ROWS.with(|q|{assert!(q.borrow().is_none());*q.borrow_mut()=Some(Vec::new());});}
    pub(crate) fn drain()->Vec<Value>{ROWS.with(|q|std::mem::take(q.borrow_mut().as_mut().expect("active low-graze observer")))}
    pub(crate) fn finish(){ROWS.with(|q|assert!(q.borrow_mut().take().unwrap().is_empty()));}
    fn cell4(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
    pub(super) fn actual(u:&Universe,i:usize,j:usize,before_eater:Cell,before_food:Cell,bite:u8){
        ROWS.with(|q|{
            let mut state=q.borrow_mut();let Some(rows)=state.as_mut()else{return;};
            let (a,b)=(before_eater,before_food);let (eat,food)=(u.cells[i],u.cells[j]);
            assert_eq!(paid_low_plant_bite(a,b),Some(bite));assert!(bite>0&&bite<=24);
            let tr=u.life_trial.as_ref().expect("real tracked ordinary field");
            let eater=tr.positions[i].expect("true current feeding mite");let plant=tr.positions[j].expect("true real paid foliage");
            assert_eq!(tr.records[eater].species,Species::Mite);assert_eq!(tr.records[plant].species,Species::Plant);
            assert!(tr.records[eater].finish.is_none()&&tr.records[plant].finish.is_none());
            let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
            assert_eq!(eat.ra,a.ra+bite);assert_eq!(food.ra,b.ra-bite);
            assert_eq!((water(eat.rb),nutrient(eat.rb)),(water(a.rb)+dw,nutrient(a.rb)+dn));
            assert_eq!((water(food.rb),nutrient(food.rb)),(water(b.rb)-dw,nutrient(b.rb)-dn));
            assert_eq!((eat.species,eat.clock,food.species,food.clock),(Species::Mite,a.clock,Species::Plant,b.clock));
            assert!(food.ra>=22&&eat.ra>=72&&water(eat.rb)>0&&nutrient(eat.rb)>0);
            rows.push(json!({"tick":u.simulation_ticks,"eater":eater,"plant":plant,"eaterSite":i,"plantSite":j,"eaterBefore":cell4(a),"eaterAfter":cell4(eat),"plantBefore":cell4(b),"plantAfter":cell4(food),"biteE":bite,"waterPaid":dw,"storedMineralPaid":dn,"eaterBirthStamp":u.birth[i],"plantBirthStamp":u.birth[j],"plantTemperature":u.temperatures[j]}));
        });
    }
}

// Test-only observer of an already-executed finite original detrital action.
#[cfg(all(test,feature="mite-paid-detrital-energy"))]
pub(crate) mod actual_detritus02 {
 use super::*;use serde_json::{Value,json};use std::cell::RefCell;
 thread_local!{static OBS:RefCell<Option<Vec<Value>>>=RefCell::new(None);}
 pub(crate) fn begin(){OBS.with(|r|assert!(r.borrow_mut().replace(Vec::new()).is_none()));}
 pub(crate) fn drain()->Vec<Value>{OBS.with(|r|std::mem::take(r.borrow_mut().as_mut().unwrap()))}
 pub(crate) fn finish(){OBS.with(|r|assert!(r.borrow_mut().take().unwrap().is_empty()));}
 fn c4(c:Cell)->[u8;4]{[c.species as u8,c.ra,c.rb,c.clock]}
 pub(super) fn paid(u:&Universe,i:usize,j:usize,a:Cell,b:Cell){
  OBS.with(|w|{let mut q=w.borrow_mut();let Some(v)=q.as_mut()else{return;};
   let tr=u.life_trial.as_ref().unwrap();let id=tr.positions[i].expect("actual native hungry mite");
   assert_eq!(tr.records[id].species,Species::Mite);assert!(tr.records[id].finish.is_none());
   let (consumer,donor)=(u.cells[i],u.cells[j]);assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));
   assert_eq!((consumer.species,consumer.ra,consumer.rb,consumer.clock),(Species::Mite,a.ra+8,a.rb,a.clock));
   assert_eq!((donor.species,donor.ra,donor.rb,donor.clock),(Species::Organic,b.ra,b.rb+4,b.clock));
   assert!(u.temperatures[j]>0&&b.rb<=crate::soil::DECAY_DONE-4&&a.ra<72);
   v.push(json!({"tick":u.simulation_ticks,"mite":id,"site":i,"donorSite":j,"miteBefore":c4(a),"miteAfter":c4(consumer),"donorBefore":c4(b),"donorAfter":c4(donor),"donorTemperature":u.temperatures[j],"existingWarmUnfinishedCeiling":crate::soil::DECAY_DONE,"existingSpareNCriterionOnly":nutrient(a.rb)==0&&nutrient(b.ra)>=2}));
  });
 }
}
// Actual original call. Distinct material, diet, hydrology, age-independent admission, and repeated finite original decay capacity controls.
#[cfg(all(test,feature="mite-paid-detrital-energy"))]
#[test]
fn actual_detritus02_original_finite_contract(){
 assert!(!cfg!(feature="mite-paid-detrital-spare-mineral"));assert_eq!(crate::soil::DECAY_DONE,96);
 let(mut paid,mut refused,mut repeat)=(0,0,0);
 for seed in 1..=32u32 {for mode in 0..13u8{
  let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.generation=2;u.temperatures.fill(20);u.cells.fill(cell(Species::Wall,0,0,0));
  u.test_generous_ecology=mode!=10;let i=u.get_index(4,4);let j=u.get_index(3,4);let l=u.get_index(4,5);
  let species=if mode==9{Species::Predator}else{Species::Mite};
  let e=match mode {4=>72,5=>71,12=>24,_=>50};
  let own=if mode==2{1}else{0};let wet=if matches!(mode,1|6|7){0}else{1};
  let n=match mode{0|11=>2,1|2=>1,_=>0};let decay=match mode{3=>93,11=>92,12=>88,_=>50};
  u.cells[i]=cell(species,e,pack(wet,own),0);lifecycle::born(&mut u,i);
  u.cells[j]=cell(if mode==8{Species::Stone}else{Species::Organic},pack(2,n),decay,0);
  match mode{6=>{u.cells[l]=cell(Species::Water,0,0,0);},7=>{u.cells[l]=cell(Species::Seed,30,pack(1,0),0);lifecycle::born(&mut u,l);},5=>{u.temperatures[j]=0;},_=>{}}
  super::lifetime::Trial::start(&mut u,false);let pre=u.cells.clone();let heat=u.temperatures.clone();let age=u.birth.clone();let rng=u.simulation_random_state();let sw=u.ecology_stats()[25..=26].to_vec();let owner=u.life_trial.as_ref().unwrap().positions[i];
  let ok=paid_detrital_energy(&mut u,i,4,4,(seed as usize)%8);let expected=matches!(mode,0|1|2|11|12);assert_eq!(ok,expected);
  if ok{paid+=1;assert_eq!((u.cells[j].rb,u.cells[j].ra,u.cells[i].ra,u.cells[i].rb),(decay+4,pre[j].ra,e+8,pre[i].rb));assert_eq!(u.cells[j].species,Species::Organic);}
  else{refused+=1;assert_eq!(u.cells,pre);}
  if mode==11{assert!(!paid_detrital_energy(&mut u,i,4,4,0));assert_eq!(u.cells[j].rb,96);repeat+=1;}
  if mode==12{assert!(paid_detrital_energy(&mut u,i,4,4,0));assert!(!paid_detrital_energy(&mut u,i,4,4,0));assert_eq!((u.cells[j].rb,u.cells[i].ra),(96,40));repeat+=1;}
  assert_eq!(&u.ecology_stats()[25..=26],&sw[..]);assert_eq!(u.birth,age);assert_eq!(u.temperatures,heat);assert_eq!(u.simulation_random_state(),rng);assert_eq!(u.life_trial.as_ref().unwrap().positions[i],owner);u.life_trial.as_ref().unwrap().audit(&u);
 }}
 assert_eq!((paid,refused,repeat),(160,256,64));println!("ACTUAL_DETRITUS02 cases=416 paid=160 refused=256 finite_repeat_controls=64 genuine_resource_transfer_no_new_N=true");
}

#[cfg(test)]
#[test]
fn actual_normal_old_mite_paid_brood_native_boundaries(){
    use crate::{scenarios::Scenario,lifetime::Trial};
    let enabled=cfg!(feature="mite-old-normal-paid-brood");
    let mut rows=Vec::new();let mut counts=[0u32;16];
    #[cfg(feature="mite-old-normal-paid-brood")] begin_old_mite_brood_receipts();
    for seed in 1..=64u32{for mode in 0..16usize{
        let mut s=Scenario::new(7,7);let i=s.idx(2,2);let j=s.idx(3,2);
        s.u.seed_initial_simulation(seed);s.u.cells.fill(cell(Species::Wall,0,0,0));s.u.temperatures.fill(20);
        s.u.test_generous_ecology=mode!=13;
        let actor=if mode==12{Species::Predator}else{Species::Mite};
        let (e,w,n)=match mode{7=>(90,0,2),8=>(90,2,0),9=>(71,2,2),15=>(75,2,2),_=>(90,2,2)};
        s.set_with(2,2,actor,e,pack(w,n));
        if mode!=11{s.set_with(3,2,Species::Empty,0,0);}
        if mode==15{s.set_with(3,2,Species::Plant,55,pack(2,2));}
        if mode==10{s.u.temperatures.fill(-3);}
        Trial::start(&mut s.u,mode==5);
        let parent=s.u.life_trial.as_ref().unwrap().positions[i].unwrap();
        lifecycle::born(&mut s.u,i);
        let tick=match mode{1=>9600,2=>42000,3=>61200,4|5=>62400,6=>43208,12=>100800,14=>1200,_=>43200};
        s.u.restore_simulation_ticks(tick);
        if mode!=14{
            assert!(s.u.life_trial.as_mut().unwrap().adult_ready(i,9600));
        }
        s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
        let before_stage=lifecycle::stage(actor,tick,s.u.birth[i]);
        match mode{1|2=>assert!(matches!(before_stage,Stage::Mature)),4|5=>assert!(matches!(before_stage,Stage::Expired)),14=>assert!(matches!(before_stage,Stage::Young)),_=>assert!(matches!(before_stage,Stage::Old))}
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"ledger":u.ecology_stats()[25..=26]});
        let before=snap(&s.u);update(&mut s.u,2,2);let after=snap(&s.u);
        assert_eq!(before["ledger"],after["ledger"]);
        let t=s.u.life_trial.as_ref().unwrap();t.audit(&s.u);
        let kids=t.records.iter().enumerate().filter(|(_,a)|a.parent==Some(parent)).map(|(k,_)|k).collect::<Vec<_>>();
        assert!(kids.len()<=1);
        if !kids.is_empty(){
            assert!(mode==1||mode==2||(enabled&&(mode==0||mode==3)));
            assert_eq!(t.positions[j],Some(kids[0]));assert_eq!(t.positions[i],Some(parent));
            assert_eq!(t.records[kids[0]].birth_tick(),tick);
            assert_eq!(s.u.cells[j].ra,35);assert!(s.u.cells[j].rb<=1);
            assert_eq!(nutrient(s.u.cells[i].rb),1);
            counts[mode]+=1;
        }
        if mode==4{assert_eq!(s.u.cells[i].species,Species::Organic);}
        if mode==5{
            let pos=t.positions.iter().position(|&v|v==Some(parent)).unwrap();
            assert!(matches!(lifecycle::stage_at(&s.u,pos),Stage::Old));
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"tick":tick,"parent":parent,"children":kids,"before":before,"after":after}));
    }}
    assert!(counts[1]>0&&counts[2]>0);
    assert!(if enabled{counts[0]>0&&counts[3]>0}else{counts[0]==0&&counts[3]==0});
    assert!(counts.iter().skip(4).all(|&n|n==0));
    #[cfg(feature="mite-old-normal-paid-brood")]
    assert_eq!(take_old_mite_brood_receipts().len(),(counts[0]+counts[3])as usize);
    if let Ok(path)=std::env::var("SAND_OLD_MITE_CONTROL_RECEIPTS"){
        std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();
    }
    println!("ACTUAL_NORMAL_OLD_MITE_BROOD enabled={} cases={} paidByMode={:?} originalAgeEnergyWaterMineralAndOwner=true",enabled,rows.len(),counts);
}

#[cfg(test)]
#[test]
fn actual_paid_litter_instead_producer_native_boundaries(){
    use crate::lifetime::{self,Trial};
    use crate::botany::quarter_bridge;
    let enabled=cfg!(feature="physical-quarter-mite-spare-litter-instead-producer");
    #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]begin_paid_litter_producer_receipts();
    let mut rows=Vec::new();let mut paid=[0u32;2];
    for seed in 1..=48u32{for kind in 0..2usize{for mode in 0..14usize{
        let quarter=kind==1;
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        u.test_generous_ecology=mode!=10;
        let i=u.get_index(4,2);let j=u.get_index(4,3);let donor=u.get_index(3,2);let contact=u.get_index(2,2);let low=u.get_index(4,4);
        let e=if mode==3{71}else if mode==12{80}else{75};let w=if mode==2{0}else{2};let n=if mode==1{1}else{0};
        u.cells[i]=cell(Species::Mite,e,pack(w,n),0);u.cells[donor]=cell(if mode==13{Species::Stone}else{Species::Organic},pack(2,if mode==4{1}else if mode==8{3}else{2}),50,0);
        if mode==5{u.temperatures[donor]=0;}
        if mode==7||mode==8{u.cells[contact]=cell(Species::Plant,51,pack(1,0),0);}
        if quarter {u.cells[low]=cell(Species::Plant,55,pack(1,0),0);u.cells[j]=EMPTY_CELL;}
        else{u.cells[j]=cell(Species::Plant,35,pack(2,0),0);}
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);
        if mode==7||mode==8{lifecycle::born(&mut u,contact);}
        if quarter{
            lifecycle::born(&mut u,low);lifetime::grow(&mut u,low,j,Species::Plant,false);
            u.cells[j]=cell(Species::Plant,90,pack(3,0),0);u.birth[j]=u.birth[low];
        }else{lifecycle::born(&mut u,j);}
        let tick=if mode==6{1200}else if mode==11{43200}else{9600};u.restore_simulation_ticks(tick);u.generation=2;u.marks.clear();
        u.test_quarters.mode=if mode==9{2}else{1};
        if quarter{assert!(quarter_bridge::offer(&mut u,j,3,0,90));}
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"ledger":quarter_bridge::stock_plus_quarters(u),"quarter":quarter_bridge::receipt(u)});
        let before=snap(&u);let prior=u.cells.clone();update(&mut u,4,2);let after=snap(&u);
        assert_eq!(before["ledger"],after["ledger"]);u.life_trial.as_ref().unwrap().audit(&u);
        let expected=enabled&&(mode==0||mode==8);
        if expected{
            assert_eq!((u.cells[i].ra,nutrient(u.cells[i].rb),water(u.cells[i].rb)),(prior[i].ra,1,water(prior[i].rb)));
            assert_eq!(u.cells[j],prior[j]);assert_eq!(u.cells[donor].ra,pack(water(prior[donor].ra),nutrient(prior[donor].ra)-1));
            assert_eq!(u.cells[donor].rb,prior[donor].rb);assert_eq!(before["quarter"],after["quarter"]);
            paid[kind]+=1;
        }
        rows.push(serde_json::json!({"seed":seed,"kind":kind,"mode":mode,"expectedNewPayment":expected,"before":before,"after":after}));
    }}}
    assert_eq!(paid,if enabled{[96,96]}else{[0,0]});
    #[cfg(feature="physical-quarter-mite-spare-litter-instead-producer")]assert_eq!(take_paid_litter_producer_receipts().len(),(paid[0]+paid[1])as usize);
    if let Ok(path)=std::env::var("SAND_PAID_LITTER_PRODUCER_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_PAID_LITTER_PRODUCER enabled={} cases={} plantAndQuarterPaid={:?} realMineralOnly=true",enabled,rows.len(),paid);
}

#[cfg(test)]
#[test]
fn actual_paid_spare_mineral_soil_drink_native_boundary(){
    use crate::lifetime::Trial;
    let enabled=cfg!(feature="mite-paid-soil-drink-spare-mineral");
    #[cfg(feature="mite-paid-soil-drink-spare-mineral")]begin_paid_soil_drink_receipts();
    let(mut rows,mut paid)=(Vec::new(),0u32);
    for seed in 1..=48u32{for mode in 0..16usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        u.test_generous_ecology=mode!=11;
        let i=u.get_index(4,4);let j=u.get_index(4,5);let contact=u.get_index(4,6);
        let animal=if mode==10{Species::Predator}else{Species::Mite};
        let en=match mode{1=>75,14=>40,_=>65};let w=if mode==12{2}else if mode==1{1}else{0};let n=u8::from(mode==2);
        u.cells[i]=cell(animal,en,pack(w,n),0);
        u.cells[j]=if mode==9{cell(Species::Water,110,0,0)}else{cell(Species::Soil,match mode{3=>2,4=>3,1|15=>4,_=>3},if mode==5{0}else{3},0)};
        if mode==1||mode==4{u.cells[contact]=cell(Species::Plant,50,pack(1,0),0);}
        if mode==15{u.cells[contact]=cell(Species::Seed,20,pack(1,0),0);}
        if mode==6{u.temperatures[j]=0;}
        if mode==13{u.temperatures[i]=2;}
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);
        if mode==1||mode==4||mode==15{lifecycle::born(&mut u,contact);}
        let tick=match mode{7=>1208,8=>43208,_=>9608};u.restore_simulation_ticks(tick);u.generation=2;u.marks.clear();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"ledger":u.ecology_stats()[25..=26]});
        let before=snap(&u);let a=u.cells[i];let b=u.cells[j];update(&mut u,4,4);let after=snap(&u);
        assert_eq!(before["ledger"],after["ledger"]);u.life_trial.as_ref().unwrap().audit(&u);
        let expected=enabled&&matches!(mode,0|1|14|15);
        if expected{
            assert_eq!((u.cells[i].species,u.cells[i].ra,nutrient(u.cells[i].rb)),(Species::Mite,a.ra,1));
            assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Species::Soil,b.ra-1,b.rb-1));
            assert_eq!(water(u.cells[i].rb),water(a.rb)+1);paid+=1;
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedNewMineral":expected,"before":before,"after":after}));
    }}
    assert_eq!(paid,if enabled{192}else{0});
    #[cfg(feature="mite-paid-soil-drink-spare-mineral")]assert_eq!(take_paid_soil_drink_receipts().len(),paid as usize);
    if let Ok(path)=std::env::var("SAND_PAID_SOIL_DRINK_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_PAID_SOIL_DRINK_MINERAL enabled={} cases={} paid={} originalDrinkAndMaterial=true",enabled,rows.len(),paid);
}

#[cfg(test)]
#[test]
fn actual_paid_young_plant_minimum_graze_native_boundaries(){
    use crate::lifetime::Trial;
    let enabled=cfg!(feature="mite-paid-young-plant-minimum-graze");
    #[cfg(feature="mite-paid-young-plant-minimum-graze")]begin_paid_young_graze_receipts();
    let mut rows=Vec::new();let mut paid=0u32;
    for seed in 1..=48u32{for mode in 0..18usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        u.test_generous_ecology=mode!=13;u.test_partial_leaf_grazing=mode!=14;
        let i=u.get_index(4,4);let j=u.get_index(5,4);
        let actor=if mode==15{Species::Predator}else{Species::Mite};
        let target=if mode==16{Species::Seed}else{Species::Plant};
        let (ae,aw,an,be,bw,bn)=match mode{
            0=>(65,1,1,19,3,0),1=>(70,1,0,16,3,2),2=>(64,1,0,28,3,2),3=>(61,1,1,23,2,0),4=>(72,0,1,13,2,0),
            5=>(72,1,1,12,2,1),6=>(50,1,1,18,2,1),7=>(70,0,0,20,0,1),8=>(70,1,0,20,2,0),9=>(70,1,1,35,2,1),
            12=>(65,1,1,46,2,1),17=>(75,1,0,12,2,1),_=>(65,1,1,19,2,1)
        };
        u.cells[i]=cell(actor,ae,pack(aw,an),0);
        u.cells[j]=if mode==10||mode==11{cell(target,be,pack(bw,bn),0)}else{EMPTY_CELL};
        Trial::start(&mut u,false);lifecycle::born(&mut u,i);
        if mode==10{lifecycle::born(&mut u,j);}
        u.restore_simulation_ticks(9608);
        if mode!=10&&mode!=11{
            u.paint(5,4,1,target);let clock=u.cells[j].clock;u.cells[j]=cell(target,be,pack(bw,bn),clock);
        }
        u.generation=2;u.marks.clear();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"stock":u.ecology_stats()[25..=26]});
        let before=snap(&u);let orig=u.cells.clone();update(&mut u,4,4);let after=snap(&u);
        assert_eq!(before["stock"],after["stock"]);u.life_trial.as_ref().unwrap().audit(&u);
        let expected=enabled&&mode<=4;
        if expected{
            paid+=1;let a=orig[i];let b=orig[j];let bite=24u8.min(100-a.ra).min(b.ra-12);
            let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
            assert_eq!((u.cells[i].species,u.cells[i].ra,u.cells[i].rb),(Species::Mite,ae+bite,pack(aw+dw,an+dn)));
            assert_eq!((u.cells[j].species,u.cells[j].ra,u.cells[j].rb),(Species::Plant,be-bite,pack(bw-dw,bn-dn)));assert_eq!(be-bite,12);
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedNewYoungBite":expected,"before":before,"after":after}));
    }}
    assert_eq!(paid,if enabled{240}else{0});
    #[cfg(feature="mite-paid-young-plant-minimum-graze")]assert_eq!(take_paid_young_graze_receipts().len(),paid as usize);
    if let Ok(path)=std::env::var("SAND_PAID_YOUNG_GRAZE_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_PAID_YOUNG_GRAZE enabled={} cases={} paid={} originalGrowthAndMaterial=true",enabled,rows.len(),paid);
}

#[cfg(all(test,feature="mite-paid-low-plant-graze"))]
#[test]
fn actual_paid_direct_root_reserve_graze_native_boundaries(){
    use crate::lifetime::Trial;
    let enabled=cfg!(feature="mite-paid-direct-root-reserve-graze");
    #[cfg(feature="mite-paid-direct-root-reserve-graze")]begin_paid_direct_root_grazes();
    let mut rows=Vec::new();let mut paid=0usize;
    for seed in 1..=48u32{for mode in 0..20usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        u.test_generous_ecology=mode!=17;u.test_partial_leaf_grazing=mode!=18;
        let i=u.get_index(4,4);let j=u.get_index(5,4);let bottom=u.get_index(5,5);let side=u.get_index(6,4);let above=u.get_index(5,3);
        let actor=if mode==15{Species::Predator}else{Species::Mite};let target=if mode==16{Species::Seed}else{Species::Plant};
        let (ae,aw,an,be,bw,bn)=match mode{
            0=>(30,1,1,45,2,0),1=>(50,2,2,35,1,1),2=>(40,1,3,23,0,0),3=>(60,1,1,30,1,2),
            4=>(20,1,1,45,2,0),5=>(45,1,1,35,1,0),9=>(30,1,0,45,2,0),10=>(30,0,1,45,2,0),
            11=>(70,1,1,40,1,0),12=>(30,1,1,35,1,0),13=>(30,1,1,22,1,0),14=>(30,1,1,46,1,0),
            _=>(30,1,1,45,2,0)
        };
        u.cells[i]=if mode==5{EMPTY_CELL}else{cell(actor,ae,pack(aw,an),0)};
        u.cells[j]=if mode==12{EMPTY_CELL}else{cell(target,be,pack(bw,bn),0)};
        let bed=if mode==1{side}else if mode==8{above}else{bottom};
        if mode!=6{u.cells[bed]=if mode==1{cell(Species::Organic,pack(3,3),50,0)}else{cell(Species::Soil,4,3,0)};}
        if mode==7{u.temperatures[bed]=0;}
        Trial::start(&mut u,false);
        if mode!=5{lifecycle::born(&mut u,i);}
        if mode!=12&&mode!=19{lifecycle::born(&mut u,j);}
        let tick=if mode==5{lifecycle::assigned_limit_ticks(Species::Plant,0)-1}else{2*crate::climate::DAY_TICKS};
        u.restore_simulation_ticks(tick);
        if mode==5{
            u.paint(4,4,1,actor);let c=u.cells[i].clock;u.cells[i]=cell(actor,ae,pack(aw,an),c);
            assert!(matches!(lifecycle::stage_at(&u,j),Stage::Old));
        }
        if mode==12{
            u.paint(5,4,1,target);let c=u.cells[j].clock;u.cells[j]=cell(target,be,pack(bw,bn),c);
            assert!(matches!(lifecycle::stage_at(&u,j),Stage::Young));
        }
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"stock":u.ecology_stats()[25..=26]});
        let before=snap(&u);let a=u.cells[i];let b=u.cells[j];let source=u.cells[bed];
        eat(&mut u,i,j);let after=snap(&u);
        assert_eq!(before["stock"],after["stock"]);u.life_trial.as_ref().unwrap().audit(&u);
        let expected=enabled&&mode<=5;
        if expected{
            let bite=24u8.min(100-a.ra).min(b.ra-22);let dw=water(b.rb).min(1).min(MAX_WATER-water(a.rb));let dn=nutrient(b.rb).min(1).min(MAX_RESERVE-nutrient(a.rb));
            assert!(a.ra+bite<72);
            assert_eq!(u.cells[i],cell(a.species,a.ra+bite,pack(water(a.rb)+dw,nutrient(a.rb)+dn),a.clock));
            assert_eq!(u.cells[j],cell(b.species,22,pack(water(b.rb)-dw,nutrient(b.rb)-dn),b.clock));
            assert_eq!(u.cells[bed],source);assert_eq!(before["birth"],after["birth"]);assert_eq!(before["trial"],after["trial"]);assert_eq!(before["rng"],after["rng"]);
            paid+=1;
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"expectedRootGraze":expected,"bed":bed,"miteSite":i,"plantSite":j,"before":before,"after":after}));
    }}
    assert_eq!(paid,if enabled{288}else{0});assert_eq!(rows.len(),960);
    #[cfg(feature="mite-paid-direct-root-reserve-graze")]assert_eq!(take_paid_direct_root_grazes().len(),paid);
    if let Ok(path)=std::env::var("SAND_PAID_DIRECT_ROOT_GRAZE_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_PAID_DIRECT_ROOT_RESERVE_GRAZE enabled={} cases=960 actualPaid={} ownStructureMaterialUnchanged=true",enabled,paid);
}

#[cfg(test)]
#[test]
fn actual_paid_soil_direct_brood_native_boundaries(){
    use crate::lifetime::Trial;
    let enabled=cfg!(feature="mite-paid-soil-direct-brood");
    #[cfg(feature="mite-paid-soil-direct-brood")]begin_soil_direct_brood_receipts();
    let mut rows=Vec::new();let(mut paid,mut expected_paid,mut eligible)=(0usize,0usize,0usize);
    for seed in 1..=48u32{for mode in 0..20usize{
        let mut u=Universe::new(9,9);u.seed_initial_simulation(seed);u.cells.fill(cell(Species::Wall,0,0,0));u.temperatures.fill(20);
        u.test_generous_ecology=mode!=17;
        let i=u.get_index(4,4);let child=u.get_index(5,4);
        let donor=if mode==3{u.get_index(3,4)}else{u.get_index(4,5)};
        let actor=if mode==18{Species::Predator}else{Species::Mite};
        let (e,w,n)=match mode{0=>(75,2,0),1=>(75,2,0),2=>(85,1,0),3=>(95,6,0),4=>(72,1,0),5=>(71,2,0),6=>(75,0,0),7=>(75,2,1),_=>(75,2,0)};
        if mode!=15{u.cells[i]=cell(actor,e,pack(w,n),0);}else{u.cells[i]=EMPTY_CELL;}
        let soil_n=match mode{8=>2,9=>3,1=>4,_=>3};
        u.cells[donor]=if mode==19{cell(Species::Organic,pack(3,3),50,0)}else{cell(Species::Soil,soil_n,if mode==13{0}else{3},0)};
        if mode==10{u.temperatures[donor]=0;}
        if mode==1||mode==9{let r=u.get_index(4,6);u.cells[r]=cell(Species::Plant,55,pack(1,0),0);}
        if mode!=11{u.cells[child]=EMPTY_CELL;}
        if mode==12{for y in 5..=6{let j=u.get_index(5,y);u.cells[j]=EMPTY_CELL;}}
        Trial::start(&mut u,false);if mode!=15{lifecycle::born(&mut u,i);}
        if mode==1||mode==9{let j=u.get_index(4,6);lifecycle::born(&mut u,j);}
        let tick=if mode==16{lifecycle::assigned_limit_ticks(Species::Mite,0)-lifecycle::TICKS_PER_PHASE}else if mode==14{2*crate::climate::DAY_TICKS+8}else{2*crate::climate::DAY_TICKS};
        u.restore_simulation_ticks(tick);
        if mode==15{
            u.paint(4,4,1,Species::Mite);assert_eq!(u.cells[i].species,Species::Mite);assert!(u.life_trial.as_ref().unwrap().positions[i].is_some());let clock=u.cells[i].clock;u.cells[i]=cell(Species::Mite,e,pack(w,n),clock);
            let period=crate::climate::DAY_TICKS/8;let due=(u.birth[i].saturating_sub(1)as u32*37*8)%period;
            u.restore_simulation_ticks(tick+due);
            assert!(matches!(lifecycle::stage_at(&u,i),Stage::Young));
            assert!(brood_window(Species::Mite,u.birth[i],u.simulation_ticks));
        }
        if mode==16{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Old));assert!(brood_window(Species::Mite,u.birth[i],u.simulation_ticks));}
        if mode<=4{assert!(matches!(lifecycle::stage_at(&u,i),Stage::Mature));assert!(brood_window(Species::Mite,u.birth[i],u.simulation_ticks));assert_ne!((u.simulation_ticks/8)%MAINTENANCE_STRIDE,0);}
        u.generation=2;u.marks.clear();
        let snap=|u:&Universe|serde_json::json!({"cells":u.cells,"birth":u.birth,"heat":u.temperatures,"rng":u.simulation_random_state(),"trial":u.life_trial,"stock":u.ecology_stats()[25..=26]});
        let before=snap(&u);
        let known=mode<=4;let odds=u.brood_interval(2);let mut oracle=u.rng.clone();let _offset=oracle.gen_range(0u32..8);let oracle_roll=oracle.gen_range(0..odds);
        let oracle_state=vec![oracle.position as u32,(oracle.position>>32)as u32,u.generation as u32];
        if known{eligible+=1;expected_paid+=usize::from(oracle_roll==0);}
        let parent=u.life_trial.as_ref().unwrap().positions[i].unwrap();
        update(&mut u,4,4);let after=snap(&u);assert_eq!(before["stock"],after["stock"]);u.life_trial.as_ref().unwrap().audit(&u);
        #[cfg(feature="mite-paid-soil-direct-brood")]
        let observed={let v=take_soil_direct_brood_receipts();begin_soil_direct_brood_receipts();v};
        #[cfg(not(feature="mite-paid-soil-direct-brood"))] let observed:Vec<serde_json::Value>=Vec::new();
        assert_eq!(observed.len(),usize::from(enabled&&known),"actual eligible seed {} mode {}",seed,mode);
        if enabled&&known{
            let v=&observed[0];assert_eq!((v["parent"].as_u64().unwrap()as usize,v["roll"].as_i64().unwrap(),v["actualPaidBirth"].as_bool().unwrap()),(parent,i64::from(oracle_roll),oracle_roll==0));
            assert_eq!(v["rngAfterRoll"],serde_json::json!(oracle_state));assert_eq!(v["donorBefore"]["rb"],v["donorAfter"]["rb"]);
            if oracle_roll==0{
                assert_eq!(v["actualMineralPaid"],1);assert_eq!(v["actualEnergyPaid"],36);assert_eq!(u.cells[donor].ra,soil_n-1);assert_eq!(u.cells[child].species,Species::Mite);
                let id=u.life_trial.as_ref().unwrap().positions[child].unwrap();assert_eq!(u.life_trial.as_ref().unwrap().records[id].parent,Some(parent));paid+=1;
            }else{assert_eq!(v["donorBefore"],v["donorAfter"]);assert_eq!(v["actualMineralPaid"],0);assert_eq!(v["targetBefore"],v["targetAfter"]);}
        }
        rows.push(serde_json::json!({"seed":seed,"mode":mode,"actualNewContextExpected":known,"oracleRoll":oracle_roll,"oracleAfterRoll":oracle_state,"actualNewAttempt":enabled&&known,"actualPaidBirth":enabled&&known&&oracle_roll==0,"witness":observed,"before":before,"after":after}));
    }}
    assert_eq!(rows.len(),960);assert_eq!(eligible,240);assert!(expected_paid>0&&expected_paid<eligible);
    assert_eq!(paid,if enabled{expected_paid}else{0});
    #[cfg(feature="mite-paid-soil-direct-brood")]assert!(take_soil_direct_brood_receipts().is_empty());
    if let Ok(path)=std::env::var("SAND_PAID_SOIL_DIRECT_BROOD_CONTROLS"){std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();}
    println!("ACTUAL_PAID_SOIL_DIRECT_BROOD enabled={} cases=960 eligible=240 actualPaid={} nativeExpected={} trueSourceAndRoll=true",enabled,paid,expected_paid);
}
