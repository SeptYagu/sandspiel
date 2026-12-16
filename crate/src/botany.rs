//! Resource-limited herbaceous plants and decomposers.
//! Living Plant/Seed/Fungus: ra = energy, rb = nutrient:4 | water:4.
//! Organic: ra holds total mineral units and stored water; rb is decay age.
//! Each living cell contains one structural nutrient unit in addition to its
//! reserves. No water/nutrient is created by growth, seed dispersal or decay.
use super::{Cell,Species,Universe};
use super::lifecycle::{self,Stage,Outcome};
use rand::Rng;
pub const MAX_WATER:u8=6;
pub const MAX_RESERVE:u8=14;
// Shared growth thresholds: the ecology step and the panel diagnosis must use
// the same numbers, otherwise the advice shown to the player can be wrong.
pub const LIGHT_MIN:u8=35;
// Game-balance experiment, test build only: a two-cell orthogonal path
// through a moist intermediate cell (never wall, air, or frozen ground).
#[cfg(test)]
fn test_existing_litter_reach(u:&Universe,x:usize,y:usize,w:usize,h:usize)->Option<usize>{
    for (dx,dy) in [(0isize,-1isize),(-1,0),(1,0),(0,1)] {
        let (bx,by)=(x as isize+dx,y as isize+dy);
        let (tx,ty)=(bx+dx,by+dy);
        if bx<0||by<0||tx<0||ty<0||bx>=w as isize||by>=h as isize||tx>=w as isize||ty>=h as isize {continue;}
        let b=bx as usize*h+by as usize;
        let j=tx as usize*h+ty as usize;
        let mid=u.cells[b];
        let damp=match mid.species {
            Species::Soil=>mid.rb>0,
            Species::Fungus=>water(mid.rb)>0,
            Species::Organic=>water(mid.ra)>0,
            _=>false,
        };
        if damp&&u.temperatures[b]>0&&u.temperatures[j]>0&&
            u.cells[j].species==Species::Organic&&u.cells[j].rb<super::soil::DECAY_DONE{return Some(j);}
    }
    None
}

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
fn move_reserves(u:&mut Universe,a:usize,b:usize,vertical:bool) {
    if u.cells[a].species!=Species::Plant||u.cells[b].species!=Species::Plant{return;}
    let (mut aw,mut an)=(water(u.cells[a].rb),nutrient(u.cells[a].rb));
    let (mut bw,mut bn)=(water(u.cells[b].rb),nutrient(u.cells[b].rb));
    // In vertical bonds, b is below a: favor upward delivery. Horizontal
    // bonds equalize. Energy equalizes in either direction.
    if bw>0 && aw<MAX_WATER && (if vertical {bw>=aw}else{bw>=aw+2}) {bw-=1;aw+=1;}
    else if !vertical&&aw>=bw+2&&bw<MAX_WATER {aw-=1;bw+=1;}
    if bn>0 && an<MAX_RESERVE && (if vertical {bn>=an}else{bn>=an+2}) {bn-=1;an+=1;}
    else if !vertical&&an>=bn+2&&bn<MAX_RESERVE {an-=1;bn+=1;}
    u.cells[a].rb=pack(aw,an);u.cells[b].rb=pack(bw,bn);
    let d=u.cells[a].ra as i16-u.cells[b].ra as i16;
    let e=(d/4) as i16;
    u.cells[a].ra=(u.cells[a].ra as i16-e) as u8;
    u.cells[b].ra=(u.cells[b].ra as i16+e) as u8;
}
pub fn transport(u:&mut Universe) {
    let plants:Vec<_>=(0..u.cells.len()).filter(|&i|u.cells[i].species==Species::Plant).collect();
    transport_at(u,&plants);
}
pub(super) fn transport_at(u:&mut Universe,plants:&[usize]) {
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
    if queue.len()!=plants.len() {
        // Detachment precedes resource delivery and growth. All severed
        // tissue becomes litter together, retaining its water and minerals.
        // New litter cannot support a different fragment in the same step.
        for &i in plants {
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
            if b<MAX_RESERVE && u.cells[j].ra>0 && b<4 && a>0 {u.cells[j].ra-=1;b+=1;}
            u.cells[i].rb=pack(a,b);
        }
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

/// A wet colony can work at 1–2°C on usable substrate rather than
/// immediately entering cold dormancy. Shares the spot report's exact
/// eligibility and never supplies resources or changes the aging rule.
fn fungus_mild_cold_blocker(u:&Universe,ns:&[Option<usize>;4],stored_water:u8)->u8 {
    let damp=stored_water>0||ns.iter().flatten().copied().any(|j|fungus_water_source(u,j));
    if !damp {return 1;}
    let substrate=ns.iter().flatten().copied().any(|j|
        u.cells[j].species==Species::Wood ||
        (u.cells[j].species==Species::Organic && u.temperatures[j]>0 &&
            (u.cells[j].rb<super::soil::DECAY_DONE || nutrient(u.cells[j].ra)>0)));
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

pub fn step_cell(u:&mut Universe,x:usize,y:usize,light:u8) {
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
    let danger=t < -12 || t>55 || ns.iter().flatten().any(|&j|
        matches!(u.cells[j].species,Species::Fire|Species::Lava));
    if danger {die(u,i,if t < -12 || t>55 {Outcome::Temperature}else{Outcome::Hazard});return;}
    let suitable=t>=TEMP_MIN&&t<=TEMP_MAX;
    let generous=u.generous_ecology();
    match c.species {
        Species::Seed=>{
            lifecycle::ensure(u,i);
            if matches!(lifecycle::stage_at(u,i),Stage::Expired) {die(u,i,Outcome::Expired);return;}
            // Seeds are dormant rather than consuming reserves in dry ground.
            // A moist, nutrient-bearing substrate is required directly below:
            // bare soil or the humid litter layer. Germination is staggered so
            // a small watering only sprouts part of the seed bank.
            if suitable&&y+1<h&&super::sprout::cover_blocker(u,i,y)==0 {
                let j=i+1;
                let substrate=match u.cells[j].species {
                    Species::Soil => u.cells[j].rb>0 && u.cells[j].ra>0,
                    Species::Organic => water(u.cells[j].ra)>0 && nutrient(u.cells[j].ra)>0,
                    _=>false
                };
                if substrate&&u.temperatures[j]>0&&u.rng.gen_range(0..if generous{2}else{4})==0 {
                    // Loaded seeds may already carry the maximum legal
                    // reserves. Leave any excess in the bed.
                    let dw=u8::from(water(c.rb)<MAX_WATER);
                    let dn=u8::from(nutrient(c.rb)<MAX_RESERVE);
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
                lifecycle::dormant_cost(&stage,phase as u32)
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
            // A ripe terminal shoot can set seed in place. Waiting for an
            // empty neighboring cell AND spare minerals prevented dense
            // meadows from ever renewing. Leave the stalk rooted below.
            if suitable && lit && matches!(stage,Stage::Mature) && e>=12 && y>0 && y+1<h &&
                u.cells[i+1].species==Species::Plant &&
                matches!(u.cells[i-1].species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas) &&
                // Stagger seed heads across the patch so some shoots
                // keep photosynthesizing while others ripen.
                (x+(u.simulation_ticks/super::climate::DAY_TICKS) as usize)%4==0 && (phase+x*13)%(if generous {96}else{192})==0 {
                #[cfg(test)]
                super::lifetime::seed_head(u,i);
                lifecycle::born(u,i);
                u.cells[i]=new_cell(Species::Seed,e.min(30),pack(a,n),u.generation.wrapping_add(1));
                return;
            }
            if suitable && matches!(stage,Stage::Young) && super::sprout::extend(u,i,y,&mut a,&mut n,&mut e) {
                u.cells[i].ra=e;u.cells[i].rb=pack(a,n);return;
            }
            if suitable&&light>=LIGHT_MIN&&e>=65&&n>0&&u.rng.gen_range(0..if generous{u.growth_interval(3)}else{6})==0 {
                // Grow upward first, then branch into an unoccupied side.
                let target=[ns[3],ns[1],ns[2]].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty);
                if let Some(j)=target {
                    // Some mature shoots disperse seeds instead of a branch.
                    // Short autumn days favour seed production over new shoots.
                    let seed_chance=(if generous {if season==super::climate::Season::Autumn{1}else{2}}else if season==super::climate::Season::Autumn{2}else{4})
                        * if matches!(stage,Stage::Old){2}else{1};
                    let mature=matches!(stage,Stage::Mature|Stage::Old);
                    let species=if mature&&e>=(if generous{77}else{85})&&u.rng.gen_range(0..seed_chance)==0{Species::Seed}else{Species::Plant};
                    n-=1;e-=30;
                    // The new shoot carries one unit of the parent's water so
                    // it does not start out already desiccated.
                    let mut w=0;
                    if a>0 {a-=1;w=1;}
                    // Shoots share the founder's age. Only a new seed
                    // begins a distinct cohort; growing a branch is not rejuvenation.
                    #[cfg(test)]
                    super::lifetime::grow(u,i,j,species,species==Species::Seed);
                    if species==Species::Plant {u.birth[j]=u.birth[i];} else {lifecycle::born(u,j);}
                    u.marks.write(j);
                    u.cells[j]=new_cell(species,30,pack(w,0),u.generation.wrapping_add(1));
                    u.temperatures[j]=t;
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
            // Test-only event observer: snapshot before mutation and never draw RNG.
            #[cfg(test)]
            let mut flux=super::lifetime::fungus_flux_owner(u,i).map(|owner|{
                let mut row=[0u32;super::lifetime::FLUX_DIM];
                row[0]=1;row[2]=u32::from(wt>0);
                row[3]=u32::from(ns.iter().flatten().copied().any(|j|fungus_water_source(u,j)));
                row[4]=u32::from(ns.iter().flatten().copied().any(|j|u.cells[j].species==Species::Wood));
                row[5]=u32::from(ns.iter().flatten().copied().any(|j|
                    u.cells[j].species==Species::Organic&&u.temperatures[j]>0&&u.cells[j].rb<super::soil::DECAY_DONE));
                (owner,row)
            });
            let suitable=suitable||((1..TEMP_MIN).contains(&t)&&fungus_mild_cold_blocker(u,&ns,wt)==0);
            #[cfg(test)]
            let original_suitable=suitable;
            #[cfg(test)]
            let arm=u.life_trial.as_ref().map_or(0,|trial|trial.fungus_cold_food_arm);
            #[cfg(test)]
            let relaxed=arm&1!=0&&!original_suitable&&(-8..TEMP_MIN).contains(&t)&&
                (wt>0||ns.iter().flatten().copied().any(|j|fungus_water_source(u,j)))&&
                y+1<h&&solid(u.cells[i+1].species);
            #[cfg(test)]
            let suitable=original_suitable||relaxed;
            #[cfg(test)]
            if let Some((_,r))=flux.as_mut(){r[1]=u32::from(suitable);}
            if suitable&&wt<MAX_WATER&&(phase+i)%2==0 {
                // Damp substrate means damp: soil pore water, the moisture in
                // litter, or a puddle edge. The unit is taken from that cell, so
                // no water appears from nowhere.
                if let Some(j)=ns.iter().flatten().copied().find(|&j|fungus_water_source(u,j)) {
                    #[cfg(test)]
                    if let Some((_,r))=flux.as_mut(){
                        let k=match u.cells[j].species {Species::Soil=>6,Species::Organic=>7,_=>8};
                        r[k]+=1;
                    }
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
            // Test-only: allow the same local litter already present at a
            // qualifying cold colony, down to the same mild-cold floor.
            let can_digest_temperature=|local_temp| {
                if local_temp>0{return true;}
                #[cfg(test)]
                if arm&4!=0 && relaxed && local_temp>=-8 {return true;}
                false
            };
            let normal_cost_gate=suitable;
            #[cfg(test)]
            let normal_cost_gate=original_suitable;
            let cost=if !normal_cost_gate {
                if t<=TEMP_MIN {if (phase+i)%32==0 {1}else{0}}else{2}
            } else if active {if !generous||(phase+i)%2==0 {1}else{0}}
                else if (phase+i)%(if generous{48}else{24})==0 {1} else {0};
            // Test-only intervention: reduce alternate, real base charges.
            // Never bypass fire, dehydration, senescence, or the old surcharge.
            #[cfg(test)]
            let cost={
                let measured=u.life_trial.as_ref().and_then(|t|t.fungus_cool_trial.as_ref()).is_some();
                let food=||ns.iter().flatten().copied().any(|j|{
                    let cell=u.cells[j];
                    let temp=u.temperatures[j];
                    cell.species==Species::Wood || cell.species==Species::Organic &&
                        ((can_digest_temperature(temp)&&cell.rb<super::soil::DECAY_DONE)||
                         (temp>0&&nutrient(cell.ra)>0))
                });
                let qualifies=measured&&cool_reserve_eligible(t,active,c.ra)&&!food();
                let period=if !normal_cost_gate {32} else if generous{2}else{1};
                let forego=qualifies&&cool_reserve_spare(cost,phase+i,period);
                if let Some(trial)=u.life_trial.as_mut().and_then(|t|t.fungus_cool_trial.as_mut()){
                    if qualifies {
                        // Split direct founder fragments from other colonies.
                        let owner=flux.as_ref().map(|(id,_)|*id);
                        let bucket=trial.counts.entry(owner).or_default();
                        bucket[0]+=1;
                        bucket[1]+=u64::from(forego);
                        bucket[2]+=u64::from(forego&&trial.enabled);
                    }
                    if forego&&trial.enabled {0}else{cost}
                }else{cost}
            };
            // Test-only entry sample after the legitimate uptake. This
            // makes joint conditions belong to a single cell visit.
            #[cfg(test)]
            let mut contact=flux.as_ref().map(|(_,row)|(
                usize::from(suitable)|usize::from(wt>0)<<1|(row[4] as usize)<<2|(row[5] as usize)<<3,
                [false;2],
            ));
            #[cfg(test)]
            let mut reached_litter=false;
            let maintenance=cost+if active&&normal_cost_gate&&matches!(stage,Stage::Old){1}else{0};
            let mut e=c.ra.min(100).saturating_sub(maintenance);
            if active {
                // Slow transpiration: mycelium loses moisture to the air, so a
                // colony only keeps working where the ground can replace it.
                // The unit becomes vapor rather than disappearing.
                if wt>1&&u.rng.gen_range(0..24)==0 {
                    if let Some(j)=around(x,y,w,h).iter().flatten().copied()
                        .find(|&j|u.cells[j].species==Species::Empty) {
                        wt-=1;
                        #[cfg(test)]
                        if let Some((_,r))=flux.as_mut(){r[9]=1;}
                        u.cells[j]=new_cell(Species::Steam,110,super::climate::HUMID_VAPOR,u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                    }
                }
                // Digestion: the log cell becomes litter, which is the only
                // route by which its minerals can re-enter the soil. The
                // colony gains usable energy from the breakdown; the four
                // mineral units stay in the litter, so nothing is duplicated.
                #[cfg(test)]
                if let Some((_,flags))=contact.as_mut(){flags[0]=ns.iter().flatten().copied().any(|j|u.cells[j].species==Species::Wood);}
                if u.rng.gen_range(0..8)==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Wood) {
                        // The unit of water the colony spent ends up in the
                        // fresh litter, so the water budget stays closed and
                        // the next generation finds a damp substrate.
                        let lw=if wt>0 {wt-=1;1}else{0};
                        u.cells[j]=new_cell(Species::Organic,pack(lw,4),0,u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                        #[cfg(test)]
                        if let Some((_,r))=flux.as_mut(){r[10]=1;r[11]=u32::from((100-e).min(26));}
                        e=(e+26).min(100);
                    }
                }
                // Colonising litter inherits its water and minerals, so the
                // substrate is used up rather than multiplied. Hyphae need a
                // full reserve of vigour to build a new cell, which is what
                // limits expansion once the litter is gone.
                if e>=45&&wt>=1&&u.rng.gen_range(0..if generous{4}else{8})==0 {
                    if let Some(j)=ns.iter().flatten().copied().find(|&j|
                        u.cells[j].species==Species::Organic&&u.temperatures[j]>0&&nutrient(u.cells[j].ra)>0) {
                        let p=u.cells[j].ra;
                        let (cw,cn)=(water(p),nutrient(p));
                        if cw==0 {wt-=1;}
                        // Mycelium entering the neighboring substrate is
                        // the same colony, not a reset of its lifespan.
                        #[cfg(test)]
                        super::lifetime::grow(u,i,j,Species::Fungus,false);
                        u.birth[j]=u.birth[i];
                        u.marks.write(j);
                        u.cells[j]=new_cell(Species::Fungus,20,pack(cw.max(1),cn-1),u.generation.wrapping_add(1));
                        u.temperatures[j]=t;e-=10;
                        #[cfg(test)]
                        if let Some((_,r))=flux.as_mut(){r[16]=10;}
                    }
                }
                // Slow in-place digestion advances decay without removing the
                // litter outright: a colony does not swallow the floor at once
                // and the minerals still return to the soil.
                let near_litter=|u:&Universe|ns.iter().flatten().copied().find(|&j|
                    u.cells[j].species==Species::Organic&&can_digest_temperature(u.temperatures[j])&&u.cells[j].rb<super::soil::DECAY_DONE);
                #[cfg(test)]
                let local=near_litter(u);
                #[cfg(test)]
                let distant=if arm&2!=0&&local.is_none()&&wt>0{test_existing_litter_reach(u,x,y,w,h)}else{None};
                #[cfg(test)]
                if let Some((_,flags))=contact.as_mut(){flags[1]=local.or(distant).is_some();}
                if u.rng.gen_range(0..4)==0 {
                    #[cfg(not(test))]
                    let target=near_litter(u);
                    #[cfg(test)]
                    let target=local.or(distant);
                    if let Some(j)=target {
                        #[cfg(test)]
                        {reached_litter=distant==Some(j);}
                        // Damp litter is digested in place: the cell stays where
                        // it is and slowly turns to soil, while the colony gains
                        // a steady trickle of energy. Digestion recycles its own
                        // moisture, so this does not drain the ground.
                        u.cells[j].rb=(u.cells[j].rb+4).min(super::soil::DECAY_DONE);
                        #[cfg(test)]
                        if let Some((_,r))=flux.as_mut(){r[12]=1;r[13]=u32::from((100-e).min(8));}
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
                        if let Some((_,r))=flux.as_mut(){r[17]=20;}
                        #[cfg(test)]
                        super::lifetime::grow(u,i,j,Species::Fungus,matches!(stage,Stage::Mature));
                        if matches!(stage,Stage::Mature){lifecycle::born(u,j);}else{u.birth[j]=u.birth[i];}
                        u.marks.write(j);
                        u.cells[j]=new_cell(Species::Fungus,30,pack(1,0),u.generation.wrapping_add(1));
                        u.temperatures[j]=t;
                    }
                }
            }
            #[cfg(test)]
            if let Some((owner,mut r))=flux{
                r[14]=u32::from(maintenance);r[15]=u32::from(c.ra.min(100).min(maintenance));
                let (mask,eligible)=contact.expect("contact observer paired with legacy visit");
                super::lifetime::fungus_flux_record(u,owner,r,mask,eligible,[relaxed,reached_litter]);
            }
            u.cells[i].ra=e;u.cells[i].rb=pack(wt,nt);
            if e==0 {die(u,i,Outcome::Exhausted);}
        },_=>{}
    }
}

/// Why a living cell here cannot grow. 0 means no blocker is detetected:
/// 1 dry soil, 2 no nutrients, 3 not enough light, 4 unsuitable temperature,
/// 5 no moist germination bed, 6 no decomposable substrate, 7 deep burial. Shares every
/// threshold with `step_cell` so the panel cannot give advice that contradicts
/// the simulation.
pub fn blocker(u:&Universe,x:usize,y:usize,light:u8)->u8 {
    let (w,h)=(u.width as usize,u.height as usize);
    if x>=w||y>=h {return 5;}
    let i=x*h+y;
    let c=u.cells[i];
    let t=u.temperatures[i];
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
        return fungus_mild_cold_blocker(u,&near(x,y,w,h),water(c.rb));
    }
    if t<TEMP_MIN||t>TEMP_MAX {return 4;}
    match c.species {
        Species::Seed=>{
            let blocked=super::sprout::cover_blocker(u,i,y);
            if blocked!=0 {return blocked;}
            if y+1>=h {return 5;}
            let j=i+1;
            match u.cells[j].species {
                Species::Soil|Species::Organic if u.temperatures[j]<=0=>4,
                Species::Soil if u.cells[j].rb>0&&u.cells[j].ra>0=>0,
                Species::Soil if u.cells[j].rb==0=>1,
                Species::Soil=>2,
                Species::Organic if water(u.cells[j].ra)>0&&nutrient(u.cells[j].ra)>0=>0,
                _=>5
            }
        },
        Species::Plant=>{
            if light<LIGHT_MIN {return 3;}
            let soil_food=near(x,y,w,h).iter().flatten().any(|&j|
                u.cells[j].species==Species::Soil&&u.cells[j].ra>0&&u.temperatures[j]>0);
            if water(c.rb)==0&&grass_root_water(u,x,y)<=0 {return 1;}
            if nutrient(c.rb)==0&&!soil_food {return 2;}
            0
        },
        Species::Fungus=>{
            // Decomposers need no light, but they do need water and something
            // to break down; report the actual missing input instead of the
            // generic "conditions suitable".
            let damp=water(c.rb)>0||near(x,y,w,h).iter().flatten().any(|&j|fungus_water_source(u,j));
            if !damp {return 1;}
            let substrate=near(x,y,w,h).iter().flatten().any(|&j|
                u.cells[j].species==Species::Wood || (u.cells[j].species==Species::Organic && u.temperatures[j]>0));
            if !substrate {return 6;}
            0
        },
        _=>0
    }
}

// This is an isolated gameplay fixture, not a production or aging setting.
#[cfg(test)]
fn cool_reserve_eligible(t:i16,active:bool,vigour:u8)->bool {
    active&&(1..TEMP_MIN).contains(&t)&&(1..=30).contains(&vigour)
}

#[cfg(test)]
fn cool_reserve_spare(cost:u8, phase:usize, charged_every:usize)->bool {
    cost==1&&phase%(2*charged_every)==charged_every
}

#[cfg(test)]
#[test]
fn sandbox_cool_reserve_keeps_half_of_each_existing_base_cadence() {
    for period in [1,2,32] {
        // Include the cold baseline that only charges once every 32 phases.
        let phases=(0..128).filter(|p|p%period==0);
        let charges=phases.clone().count();
        let spared=phases.filter(|&p|cool_reserve_spare(1,p,period)).count();
        assert_eq!(spared*2,charges);
        assert!((0..128).all(|p|!cool_reserve_spare(0,p,period)));
        assert!((0..128).all(|p|!cool_reserve_spare(2,p,period)));
    }
    assert!(cool_reserve_eligible(1,true,30));
    assert!(!cool_reserve_eligible(1,false,30));
    assert!(!cool_reserve_eligible(0,true,30));
    assert!(!cool_reserve_eligible(TEMP_MIN,true,30));
    assert!(!cool_reserve_eligible(1,true,31));
    assert!(!cool_reserve_eligible(1,true,0));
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
        let mut samples=0;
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
        assert!(samples>0);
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
        assert_eq!(u.birth[2],parent);
        assert_eq!(u.birth[1],lifecycle::stamp(u.simulation_ticks));
        assert_eq!(totals(&u),before);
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
        u.cells[i+1].rb=2;
        assert_eq!(blocker(&u,1,1,0),0);
        let before=totals(&u);
        // Germination is staggered, so allow several ecological steps.
        for _ in 0..128 {
            step_cell(&mut u,1,1,0);
            if u.cells[i].species==Species::Plant { break; }
        }
        assert_eq!(u.cells[i].species,Species::Plant);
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

