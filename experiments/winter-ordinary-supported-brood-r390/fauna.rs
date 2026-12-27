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
    true
}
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
// Food is converted into reserves; overflow remains as litter.
pub(super) fn eat(u:&mut Universe,i:usize,j:usize) {
    let a=u.cells[i];let b=u.cells[j];
    #[cfg(test)]
    let r385_receipt=super::botany::quarter_bridge::r385_actual_seed_meal_before(u,i,j);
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
    if grazes&&a.species==Species::Mite&&matches!(b.species,Species::Plant|Species::TreeLeaf)&&(b.ra>=46||small.is_some()) {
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
        let bite=small.unwrap_or(bite);
        u.cells[i].rb=pack(water(a.rb)+dw,nutrient(a.rb)+dn);
        u.cells[i].ra=a.ra.saturating_add(bite).min(100);
        u.cells[j].rb=pack(water(b.rb)-dw,nutrient(b.rb)-dn);
        u.cells[j].ra=b.ra-bite;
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
    #[cfg(test)]
    if let Some(row)=r385_receipt {super::botany::quarter_bridge::r385_actual_seed_meal_after(u,i,row);}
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
fn move_to(u:&mut Universe,i:usize,j:usize) {
    let displace=u.cells[j].species==Species::Fungus ||
        (u.cells[i].species==Species::Predator && parts_grass(u) && u.cells[j].species==Species::Plant);
    debug_assert!(displace||u.cells[j].species==Species::Empty);
    #[cfg(test)]
    if let Some(trial) = &mut u.life_trial {
        trial.transfer(i, j, displace);
    }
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

#[cfg(test)]
fn r388_cold_sheltered_empty_target(u:&Universe,x:i32,y:i32)->Option<usize>{
    let k=index(u,x,y)?;
    if u.cells[k].species!=Species::Empty||!(-4..=45).contains(&u.temperatures[k])||
        !winter_bed(species(u,x,y+1))||ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))){return None;}
    Some(k)
}
#[cfg(test)]
fn r390_cold_ordinary_supported_target(u:&Universe,x:i32,y:i32)->Option<usize>{
    let k=index(u,x,y)?;
    if u.cells[k].species!=Species::Empty||!(-4..=45).contains(&u.temperatures[k])||
        !support(u,x,y)||winter_bed(species(u,x,y+1))||ADJ.iter().any(|&(dx,dy)|hazard(species(u,x+dx,y+dy))){return None;}
    Some(k)
}
#[cfg(test)]
fn r390_cold_target_counts(u:&Universe,x:i32,y:i32)->(usize,usize,usize,usize,usize){
    let(mut natural,mut ordinary,mut empty,mut mild_safe)=(0,0,0,0);
    for(dx,dy)in ADJ{
        let(a,b)=(x+dx,y+dy);let Some(k)=index(u,a,b)else{continue;};
        if u.cells[k].species!=Species::Empty{continue;}
        empty+=1;
        if !(-4..=45).contains(&u.temperatures[k])||ADJ.iter().any(|&(ex,ey)|hazard(species(u,a+ex,b+ey))){continue;}
        mild_safe+=1;
        if r388_cold_sheltered_empty_target(u,a,b).is_some(){natural+=1;}
        else if r390_cold_ordinary_supported_target(u,a,b).is_some(){ordinary+=1;}
    }
    let selected=if natural>0{natural}else if u.test_quarters.r390_ordinary_support_fallback{ordinary}else{0};
    (natural,ordinary,empty,mild_safe,selected)
}
#[cfg(test)]
fn r388_cold_target(u:&Universe,x:i32,y:i32,offset:usize)->Option<usize>{
    let natural=ADJ.iter().cycle().skip(offset).take(8).find_map(|&(dx,dy)|r388_cold_sheltered_empty_target(u,x+dx,y+dy));
    if natural.is_some()||!u.test_quarters.r390_ordinary_support_fallback{return natural;}
    ADJ.iter().cycle().skip(offset).take(8).find_map(|&(dx,dy)|r390_cold_ordinary_supported_target(u,x+dx,y+dy))
}
#[cfg(test)]
fn r388_paid_original_cold_brood(u:&mut Universe,i:usize,j:usize,resting:bool){
    let before=super::botany::quarter_bridge::r388_cold_birth_before(u,i,j,resting);
    reproduce(u,i,j);
    super::botany::quarter_bridge::r388_cold_birth_after(u,i,j,before);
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
    #[cfg(test)]
    let r388_mild_mature=u.test_quarters.r388_mild_sheltered_mite_brood&&generous&&mature&&
        c.species==Species::Mite&&(-4..=2).contains(&t);
    // No hunting, drinking or venting until the bed is lost or the animal
    // warms up. Only the separately measured mild sheltered paid brood
    // can act on its original real window; old expiry and hazards apply.
    if resting {
        #[cfg(test)]
        if r388_mild_mature&&brood_window(c.species,u.birth[i],u.simulation_ticks){
            let a=u.cells[i];let ready=a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0;
            let counts=r390_cold_target_counts(u,x,y);let count=counts.4;
            super::botany::quarter_bridge::r388_actual_cold_brood_window(u,i,counts,true,ready);
            if ready&&count>0{
                let offset=u.rng.gen_range(0u32..8)as usize;
                let odds=u.brood_interval(2);
                if u.rng.gen_range(0..odds)==0{
                    let j=r388_cold_target(u,x,y,offset).expect("actual previously checked mild shelter");
                    r388_paid_original_cold_brood(u,i,j,true);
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
                    // Experimental appetite priority: only with the real ordinary
                    // brood resource conditions already satisfied, defer an actual
                    // grass seed (visible or truly parked). Other genuine foods,
                    // thirst, real payment, brood and movement remain available.
                    #[cfg(test)]
                    if u.test_quarters.r385_mite_ready_seed_wait&&generous&&mature&&c.species==Species::Mite&&
                        (super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t) {
                        let a=u.cells[i];
                        if a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0 {
                            let actual=if u.cells[j].species==Species::Seed {
                                Some((u.cells[j],u.life_trial.as_ref().and_then(|q|q.positions[j]),false))
                            }else{super::shared_bed::r385_actual_parked_seed(u,j).map(|(cell,id)|(cell,id,true))};
                            if let Some((seed,id,parked))=actual {
                                super::botany::quarter_bridge::r385_record_ready_seed_wait(u,i,seed,id,parked);
                                continue;
                            }
                        }
                    }
                    if !super::shared_bed::consume(u,i,j){eat(u,i,j);}
                    return;
                }
            }
        }
        #[cfg(test)]
        if c.species==Species::Mite&&u.test_quarters.mode!=0{
            for(dx,dy)in adjacent(){if let Some(j)=index(u,x+dx,y+dy){if super::botany::quarter_bridge::autonomous_bite(u,i,j){return;}}}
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
                    if p.species==Species::Water {u.cells[j]=EMPTY_CELL;u.temperatures[j]=super::thermal::AMBIENT;}
                    else {u.cells[j].rb-=1;}
                    let a=u.cells[i].rb;u.cells[i].rb=pack(water(a)+1,nutrient(a));break;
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
    #[cfg(test)]
    let r388_active_cold_ready=if r388_mild_mature&&brood_window(c.species,u.birth[i],u.simulation_ticks){
        let ready=a.ra>=72&&water(a.rb)>0&&nutrient(a.rb)>0;
        let counts=r390_cold_target_counts(u,x,y);let count=counts.4;
        super::botany::quarter_bridge::r388_actual_cold_brood_window(u,i,counts,false,ready);
        ready&&count>0
    }else{false};
    #[cfg(not(test))]
    let r388_active_cold_ready=false;
    let ready=mature && ((super::botany::TEMP_MIN..=super::botany::TEMP_MAX).contains(&t)||r388_active_cold_ready) &&
        a.ra>=(if generous{72}else{85}) && water(a.rb)>0 && nutrient(a.rb)>0;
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
        #[cfg(test)]
        if r388_active_cold_ready{
            let j=r388_cold_target(u,x,y,offset).expect("actual previously checked mild shelter");
            r388_paid_original_cold_brood(u,i,j,false);
            return;
        }
        // Only an adult leaving a cell behind can displace living tissue.
        if let Some(j)=adjacent().filter(|&(dx,dy)|safe(u,x+dx,y+dy)&&support(u,x+dx,y+dy))
            .filter_map(|(dx,dy)|index(u,x+dx,y+dy)).find(|&j|u.cells[j].species==Species::Empty) {reproduce(u,i,j);return;}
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

#[cfg(test)]
#[test]
fn r385_actual_ready_mite_visible_and_parked_grass_seed_appetite(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS};
    let(mut visible,mut parked,mut neutral)=(0u32,0u32,0u32);
    for rng in 1..=16u32{for mode in 0..12u8{
        let(mut a,mut b)=(Scenario::new(7,7),Scenario::new(7,7));
        let i=a.idx(2,2);let target=a.idx(3,2);let hidden=mode==1||mode==11;
        let source=if hidden{a.idx(3,1)}else{target};
        let mut seed_ids=Vec::new();
        for (s,enable) in [(&mut a,false),(&mut b,true)]{
            s.u.seed_initial_simulation(rng);s.u.test_generous_ecology=mode!=10;
            s.u.test_quarters.r385_mite_ready_seed_wait=enable;
            s.u.test_quarters.r385_measure_seed_appetite=true;
            let (e,w,n)=match mode{2=>(71,2,1),3|11=>(76,0,1),4=>(76,2,0),8=>(80,2,1),_=>(76,2,1)};
            s.set_with(2,2,Species::Mite,e,pack(w,n));s.set_with(2,3,Species::Soil,4,3);
            if hidden{
                s.set_with(3,1,Species::Seed,53,pack(1,1));s.set_with(3,2,Species::Plant,57,pack(2,1));s.set_with(3,3,Species::Soil,4,3);
            }else if mode==7{s.set_with(3,2,Species::Fungus,49,pack(1,1));}
            else{s.set_with(3,2,Species::Seed,53,pack(1,1));}
            s.u.temperatures.fill(18);
            if mode==6{s.u.temperatures[i]=2;}if mode==9{s.u.temperatures[i]=50;}
            Trial::start(&mut s.u,false);
            let owner=s.u.life_trial.as_ref().unwrap().positions[source].unwrap();seed_ids.push(owner);
            for j in [i,source,target]{if lifecycle::tracks_life(s.u.cells[j].species){lifecycle::born(&mut s.u,j);}}
            if hidden{assert!(super::shared_bed::try_park(&mut s.u,source));assert_eq!(super::shared_bed::r385_actual_parked_seed(&s.u,target).unwrap().1,Some(owner));}
            s.u.restore_simulation_ticks(if mode==5{8}else{DAY_TICKS+8});
            s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
            let before=s.u.ecology_stats()[25..=26].to_vec();
            update(&mut s.u,2,2);
            assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }
        assert_eq!(seed_ids[0],seed_ids[1]);
        let old=super::botany::quarter_bridge::r385_seed_appetite_receipts(&a.u);
        let new=super::botany::quarter_bridge::r385_seed_appetite_receipts(&b.u);
        if mode<2{
            assert_eq!(old["actualUniqueConsumedSeeds"].as_array().unwrap().len(),1);
            assert_eq!(new["actualUniqueConsumedSeeds"].as_array().unwrap().len(),0);
            assert_eq!(new["actualWaitEventCount"].as_u64(),Some(1));
            assert_eq!(new["actualWaitPairs"][0]["actualFirstWasRealParkedSeed"].as_bool(),Some(hidden));
            assert_eq!(new["actualWaitPairs"][0]["actualSeed"].as_u64(),Some(seed_ids[1] as u64));
            assert_eq!(a.u.life_trial.as_ref().unwrap().records[seed_ids[0]].finish,Some((DAY_TICKS+8,Outcome::Eaten)));
            assert!(b.u.life_trial.as_ref().unwrap().records[seed_ids[1]].finish.is_none());
            if hidden{
                assert_eq!(super::shared_bed::r385_actual_parked_seed(&b.u,target).unwrap().1,Some(seed_ids[1]));assert!(super::shared_bed::r385_actual_parked_seed(&a.u,target).is_none());parked+=1;
            }else{assert_eq!(b.u.cells[target].species,Species::Seed);visible+=1;}
        }else{
            assert_eq!(new["actualWaitEventCount"].as_u64(),Some(0));
            assert_eq!(old["actualUniqueConsumedSeeds"],new["actualUniqueConsumedSeeds"]);
            assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
            assert_eq!(a.u.shared_bed_checkpoint(),b.u.shared_bed_checkpoint());
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());neutral+=1;
        }
    }}
    assert_eq!((visible,parked,neutral),(16,16,160));
    println!("R385_ACTUAL_READY_MITE_SEED_APPETITE visibleTrueSeedWait=16 trueParkedSeedWait=16 nonReadyOtherFoodOldProfileNeutral=160 genuineSeedMealPaymentAndIdentity=true");
}

#[cfg(test)]
#[test]
fn r388_actual_mild_sheltered_mite_brood_original_payment_and_boundaries(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS};
    let(mut resting_paid,mut active_paid,mut neutral)=(0u32,0u32,0u32);
    for rng in 1..=32u32{for mode in 0..14u8{
        let(mut a,mut b)=(Scenario::new(7,7),Scenario::new(7,7));let i=a.idx(2,2);let j=a.idx(3,2);
        let(mut parent_ids,mut old_ledger)=(Vec::new(),None);
        for (s,enable) in [(&mut a,false),(&mut b,true)]{
            s.u.seed_initial_simulation(rng);s.u.test_generous_ecology=mode!=11;s.u.test_quarters.r385_mite_ready_seed_wait=true;
            s.u.test_quarters.r388_mild_sheltered_mite_brood=enable;
            s.u.cells.fill(cell(Species::Wall,0,0,0));
            let actor=if mode==12{Species::Predator}else{Species::Mite};
            let(e,w,n)=match mode{4=>(71,2,2),5=>(90,0,2),6=>(90,2,0),_=>(90,2,2)};
            s.set_with(2,2,actor,e,pack(w,n));s.set_with(3,2,Species::Empty,0,0);
            if mode!=1{s.set_with(2,3,Species::Soil,4,3);}
            if mode!=9{s.set_with(3,3,Species::Soil,4,3);}
            if mode==13{s.set_with(4,2,Species::Acid,80,0);}
            s.u.temperatures.fill(if mode==2{18}else{-3});
            if mode==3{s.u.temperatures[i]=-5;}if mode==10{s.u.temperatures[j]=-5;}
            Trial::start(&mut s.u,false);
            parent_ids.push(s.u.life_trial.as_ref().unwrap().positions[i].unwrap());
            lifecycle::born(&mut s.u,i);
            let tick=if mode==7{DAY_TICKS/8}else if mode==8{DAY_TICKS+8}else{DAY_TICKS};
            s.u.restore_simulation_ticks(tick);s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
            let before=s.u.ecology_stats()[25..=26].to_vec();
            if let Some(l)=&old_ledger{assert_eq!(&before,l);}else{old_ledger=Some(before.clone());}
            update(&mut s.u,2,2);
            assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }
        assert_eq!(parent_ids[0],parent_ids[1]);
        let old=super::botany::quarter_bridge::r388_cold_brood_receipts(&a.u);
        let new=super::botany::quarter_bridge::r388_cold_brood_receipts(&b.u);
        let paid=new["actualColdPaidBirths"].as_array().unwrap();
        assert!(old["actualColdPaidBirths"].as_array().unwrap().is_empty());
        if mode<2{
            assert_eq!(a.count(Species::Mite),1);assert!(paid.len()<=1);
            if let Some(r)=paid.first(){
                assert_eq!(b.count(Species::Mite),2);assert_eq!(r["actualParent"].as_u64(),Some(parent_ids[1]as u64));
                assert_eq!(r["actualChildCoordinate"].as_u64(),Some(j as u64));
                assert_eq!(r["actualWasResting"].as_bool(),Some(mode==0));
                if mode==0{resting_paid+=1;}else{active_paid+=1;}
            }else{assert_eq!(b.count(Species::Mite),1);}
        }else{
            assert!(paid.is_empty());
            assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());
            assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());neutral+=1;
        }
    }}
    assert!(resting_paid>0&&active_paid>0);
    assert_eq!(neutral,384);
    println!("R388_ACTUAL_MILD_MITE_PAID_BROOD restingActualPaid={} activeActualPaid={} actualNeutral384={} unchangedOriginalCostAndBirthIdentity=true",resting_paid,active_paid,neutral);
}

#[cfg(test)]
#[test]
fn r390_actual_mild_paid_brood_only_ordinary_support_fallback(){
    use crate::{scenarios::Scenario,lifetime::Trial,climate::DAY_TICKS};
    let(mut resting_paid,mut active_paid,mut neutral)=(0u32,0u32,0u32);
    for rng in 1..=32u32{for mode in 0..15u8{
        let(mut a,mut b)=(Scenario::new(7,7),Scenario::new(7,7));let i=a.idx(2,2);let j=a.idx(3,2);let mut parents=Vec::new();
        for (s,enable) in [(&mut a,false),(&mut b,true)]{
            s.u.seed_initial_simulation(rng);s.u.test_generous_ecology=mode!=12;
            s.u.test_quarters.r385_mite_ready_seed_wait=true;s.u.test_quarters.r388_mild_sheltered_mite_brood=true;
            s.u.test_quarters.r390_ordinary_support_fallback=enable;
            s.u.cells.fill(cell(Species::Wall,0,0,0));
            let actor=if mode==14{Species::Predator}else{Species::Mite};
            let(e,w,n)=match mode{7=>(90,0,2),8=>(90,2,0),9=>(71,2,2),_=>(90,2,2)};
            s.set_with(2,2,actor,e,pack(w,n));s.set_with(3,2,Species::Empty,0,0);
            if mode!=2{s.set_with(2,3,Species::Soil,4,3);}
            if mode==0||mode==3{s.set_with(3,3,Species::Soil,4,3);}
            if mode==3{s.set_with(1,2,Species::Empty,0,0);}
            if mode==4{s.set_with(3,3,Species::Empty,0,0);s.set_with(3,4,Species::Empty,0,0);}
            if mode==6{s.set_with(4,2,Species::Acid,80,0);}
            s.u.temperatures.fill(-3);if mode==5{s.u.temperatures[j]=-5;}if mode==13{s.u.temperatures[i]=-5;}
            Trial::start(&mut s.u,false);parents.push(s.u.life_trial.as_ref().unwrap().positions[i].unwrap());lifecycle::born(&mut s.u,i);
            let tick=if mode==11{DAY_TICKS/8}else if mode==10{DAY_TICKS+8}else{DAY_TICKS};
            s.u.restore_simulation_ticks(tick);s.u.generation=s.u.generation.wrapping_add(1);s.u.marks.clear();
            let before=s.u.ecology_stats()[25..=26].to_vec();update(&mut s.u,2,2);
            assert_eq!(&s.u.ecology_stats()[25..=26],before.as_slice());s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }
        assert_eq!(parents[0],parents[1]);
        let old=super::botany::quarter_bridge::r388_cold_brood_receipts(&a.u);let new=super::botany::quarter_bridge::r388_cold_brood_receipts(&b.u);
        let paid=new["actualColdPaidBirths"].as_array().unwrap();
        if mode==1||mode==2{
            assert!(old["actualColdPaidBirths"].as_array().unwrap().is_empty());assert!(paid.len()<=1);
            if let Some(r)=paid.first(){
                assert_eq!(b.count(Species::Mite),2);assert_eq!(r["actualParent"].as_u64(),Some(parents[1]as u64));
                assert_eq!(r["actualChildCoordinate"].as_u64(),Some(j as u64));assert_eq!(r["actualRealDestinationNaturalBed"].as_str(),Some("Wall"));
                assert_eq!(r["actualWasResting"].as_bool(),Some(mode==1));if mode==1{resting_paid+=1;}else{active_paid+=1;}
            }else{assert_eq!(b.count(Species::Mite),1);}
        }else{
            assert_eq!(a.u.cells,b.u.cells);assert_eq!(a.u.birth,b.u.birth);assert_eq!(a.u.temperatures,b.u.temperatures);
            assert_eq!(a.u.simulation_random_state(),b.u.simulation_random_state());assert_eq!(serde_json::to_vec(a.u.life_trial.as_ref().unwrap()).unwrap(),serde_json::to_vec(b.u.life_trial.as_ref().unwrap()).unwrap());neutral+=1;
        }
    }}
    assert!(resting_paid>0&&active_paid>0);assert_eq!(neutral,416);
    println!("R390_ACTUAL_ORDINARY_SUPPORT_FALLBACK restingPaid={} activePaid={} actualNeutral416={} naturalShelterFirstSameCostAndIdentity=true",resting_paid,active_paid,neutral);
}
