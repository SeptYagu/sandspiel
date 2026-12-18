//! Early woody cohort prototype: a seed, root, stem and leaf retain their
//! own roles while sharing the founder's age. Growth transfers existing
//! water and minerals; nothing is minted by swapping soil for root tissue.
use super::{botany, lifecycle::{self,Stage,Outcome}, Cell, Species, Universe};
use botany::{pack,water,nutrient,MAX_RESERVE,MAX_WATER};
use rand::Rng;

pub fn tissue(s:Species)->bool {
    matches!(s,Species::TreeRoot|Species::TreeStem|Species::TreeLeaf)
}
pub fn germination_temp(t:i16)->bool {(5..=37).contains(&t)}
pub fn organism(s:Species)->bool {
    tissue(s)||s==Species::TreeSeed
}
fn cell(s:Species,e:u8,res:u8,clock:u8)->Cell {Cell{species:s,ra:e,rb:res,clock}}
fn edges(x:usize,y:usize,w:usize,h:usize)->[Option<usize>;4] {
    let i=x*h+y;
    [(y+1<h).then(||i+1),(x>0).then(||i-h),(x+1<w).then(||i+h),(y>0).then(||i-1)]
}
fn dead(u:&mut Universe,i:usize,_cause:Outcome) {
    #[cfg(test)]
    super::lifetime::lost(u,i,_cause);
    let c=u.cells[i];
    u.cells[i]=cell(Species::Organic,pack(water(c.rb),nutrient(c.rb)+1),0,u.generation);
    #[cfg(test)] super::litter_flux::born(u,i,c.species,Some(_cause),0);
    lifecycle::clear(u,i);
}
fn create_tissue(u:&mut Universe,parent:usize,j:usize,s:Species,e:u8,resources:u8) {
    #[cfg(test)]
    if organism(s) && u.cells[parent].species!=Species::TreeSeed {
        super::lifetime::grow(u,parent,j,s,s==Species::TreeSeed);
    }
    u.marks.write(j);
    u.cells[j]=cell(s,e,resources,u.generation.wrapping_add(1));
    u.temperatures[j]=u.temperatures[parent];
    u.birth[j]=u.birth[parent];
}
fn make_root(u:&mut Universe,parent:usize,target:usize) -> bool {
    let soil=u.cells[target];
    if soil.species!=Species::Soil||soil.ra==0||soil.rb==0||u.temperatures[target]<=0 {return false;}
    let temperature=u.temperatures[target];
    // Soil fertility is capped at 15; one unit now belongs to root structure.
    create_tissue(u,parent,target,Species::TreeRoot,30,pack(soil.rb,soil.ra-1));
    u.temperatures[target]=temperature;
    true
}
fn transport_pair(u:&mut Universe,source:usize,dest:usize,vertical:bool) {
    if !tissue(u.cells[source].species)||!tissue(u.cells[dest].species){return;}
    let (a,b)=(u.cells[source],u.cells[dest]);
    let (mut aw,mut bw)=(water(a.rb),water(b.rb));
    let (mut an,mut bn)=(nutrient(a.rb),nutrient(b.rb));
    // Sap and carbohydrate can move independently in opposite directions.
    // A bright leaf can send energy back to a stem while drawing water.
    let crown_sink=b.species==Species::TreeLeaf&&a.species!=Species::TreeLeaf;
    let other_crown_sink=a.species==Species::TreeLeaf&&b.species!=Species::TreeLeaf;
    let flow=|a:&mut u8,b:&mut u8,cap:u8| {
        if *b<cap&&(*a>=(*b).saturating_add(2)||((vertical||crown_sink)&&*a>*b)) {*a-=1;*b+=1;}
        else if !vertical&&*a<cap&&(*b>=(*a).saturating_add(2)||(other_crown_sink&&*b>*a)) {*a+=1;*b-=1;}
    };
    flow(&mut aw,&mut bw,MAX_WATER);
    flow(&mut an,&mut bn,MAX_RESERVE);
    u.cells[source].rb=pack(aw,an);u.cells[dest].rb=pack(bw,bn);
    let transfer=(a.ra as i16-b.ra as i16)/5;
    u.cells[source].ra=(a.ra as i16-transfer) as u8;
    u.cells[dest].ra=(b.ra as i16+transfer) as u8;
}

/// Caller already runs this at an ecology step. Connectivity storage is
/// derived; no persisting pointers or introducing a separate save register.
pub fn transport(u:&mut Universe) {
    let positions:Vec<_>=(0..u.cells.len()).filter(|&i|tissue(u.cells[i].species)).collect();
    transport_at(u,&positions);
}
pub(super) fn transport_at(u:&mut Universe,positions:&[usize]) {
    if positions.is_empty(){return;}
    let (w,h)=(u.width as usize,u.height as usize);
    // Grass has finished its flood fill, so the same workspace is free.
    let mut queue=std::mem::take(&mut u.root_queue);
    queue.clear();
    for &i in positions {
        let s=u.cells[i].species;
        if s==Species::TreeRoot&&edges(i/h,i%h,w,h).iter().flatten().any(|&j|
            matches!(u.cells[j].species,Species::Soil|Species::Organic)) {
            queue.push(i);
        }
    }
    let mut connected=std::mem::take(&mut u.rooted_plants);
    connected.resize(u.cells.len(),false);
    connected.fill(false);
    for &root in &queue{connected[root]=true;}
    let mut cursor=0;
    while cursor<queue.len() {
        let i=queue[cursor];cursor+=1;
        for j in edges(i/h,i%h,w,h).iter().flatten().copied() {
            if tissue(u.cells[j].species)&&!connected[j] {
                connected[j]=true;queue.push(j);
            }
        }
    }
    for &i in positions {
        if !connected[i]{dead(u,i,Outcome::Detached);continue;}
        let d=edges(i/h,i%h,w,h);
        if let Some(j)=d[3] {transport_pair(u,i,j,true);}
        if let Some(j)=d[2] {transport_pair(u,i,j,false);}
        if u.cells[i].species!=Species::TreeRoot{continue;}
        for j in d.iter().flatten().copied() {
            if u.cells[j].species!=Species::Soil||u.temperatures[j]<=0{continue;}
            let mut w=water(u.cells[i].rb);let mut n=nutrient(u.cells[i].rb);
            if w<MAX_WATER&&u.cells[j].rb>0 {u.cells[j].rb-=1;w+=1;}
            if w>0&&n<MAX_RESERVE&&u.cells[j].ra>0 {u.cells[j].ra-=1;n+=1;}
            u.cells[i].rb=pack(w,n);
        }
    }
    u.root_queue=queue;
    u.rooted_plants=connected;
}

fn mild_winter_young_root(species:Species,stage:&Stage,t:i16,ticks:u32,birth:u16,generous:bool)->bool {
    use super::climate::{season_at,Season};
    if !generous || species!=Species::TreeRoot || !matches!(stage,Stage::Young) ||
        !(-4..2).contains(&t) || season_at(ticks)!=Season::Winter {return false;}
    // Recover the cohort's phase on the current calendar, including across
    // the birth stamp wrap. A fall-born sapling keeps its original upkeep.
    let birth_phase=(ticks/lifecycle::TICKS_PER_PHASE)
        .saturating_sub(u32::from(lifecycle::age(ticks,birth)));
    season_at(birth_phase*lifecycle::TICKS_PER_PHASE)==Season::Winter
}

pub fn step(u:&mut Universe,x:usize,y:usize,light:u8) {
    let (w,h)=(u.width as usize,u.height as usize);
    let i=x*h+y;
    let c=u.cells[i];
    if !organism(c.species)||u.marks.skip(i,c.clock,u.generation){return;}
    lifecycle::ensure(u,i);
    let t=u.temperatures[i];
    let stage=lifecycle::stage_at(u,i);
    if matches!(stage,Stage::Expired){dead(u,i,Outcome::Expired);return;}
    if t>58||t < -23 {dead(u,i,Outcome::Temperature);return;}
    let d=edges(x,y,w,h);
    let phase=u.simulation_ticks/8;
    let generous=u.generous_ecology();
    if c.species==Species::TreeSeed {
        if germination_temp(t)&&super::sprout::cover_blocker(u,i,y)==0&&u.rng.gen_range(0..if generous{3}else{8})==0 {
            if let Some(j)=d[0] {
                if make_root(u,i,j) {
                    #[cfg(test)]
                    super::lifetime::germinate(u,i,Some(j));
                    u.cells[i]=cell(Species::TreeStem,58,c.rb,u.generation.wrapping_add(1));
                    lifecycle::born(u,i);u.birth[j]=u.birth[i];
                }
            }
        }
        return;
    }
    let (mut a,mut n)=(water(c.rb),nutrient(c.rb));
    // Below the stem growth threshold, stop investing in new roots,
    // shoots or fruit. Seedlings still have the normal upkeep burden.
    let dormant=t<2;
    let ordinary_cost=u8::from(phase%(if generous{24}else{16})==0);
    let cost=if mild_winter_young_root(c.species,&stage,t,u.simulation_ticks,u.birth[i],generous) {
        // Preserve the finite root reserve in mild winter dormancy.
        // Charge only on an existing maintenance tick, one payment in twelve.
        ordinary_cost*u8::from(phase%(24*12)==0)
    } else if dormant && !matches!(stage,Stage::Young) {
        lifecycle::dormant_cost(&stage,phase)
    } else {ordinary_cost};
    let mut e=c.ra.min(100).saturating_sub(cost);
    if e==0{dead(u,i,Outcome::Exhausted);return;}
    if dormant {u.cells[i].ra=e;return;}
    if c.species==Species::TreeRoot {
        if a>0&&e>=(if generous{56}else{66})&&u.rng.gen_range(0..if generous{12}else{32})==0 {
            if let Some(j)=d[..3].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Soil&&u.cells[j].ra>0&&u.cells[j].rb>0&&u.temperatures[j]>0){
                if make_root(u,i,j){e-=18;}
            }
        }
    } else if c.species==Species::TreeLeaf {
        if t>=4&&t<=44&&light>=33&&a>0&&e<=80 {
            if let Some(j)=d.iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty)
                .or_else(||super::climate::outlet(u,i,y)) {
                a-=1;e=(e+22).min(100);
                create_tissue(u,i,j,Species::Steam,110,super::climate::HUMID_VAPOR);
                lifecycle::clear(u,j);
            }
        }
        if matches!(stage,Stage::Mature)&&a>=2&&n>=2&&e>=(if generous{72}else{84})&&u.rng.gen_range(0..if generous{40}else{128})==0 {
            if let Some(j)=d[1..3].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty) {
                n-=1;a-=1;e-=36;
                create_tissue(u,i,j,Species::TreeSeed,25,pack(1,0));lifecycle::born(u,j);
            }
        }
    } else if (2..=45).contains(&t) &&
        !d[1..3].iter().flatten().any(|&j|u.cells[j].species==Species::TreeLeaf) &&
        super::sprout::extend(u,i,y,&mut a,&mut n,&mut e) {
        // Emergence consumes this stem's growth opportunity.
    } else if (2..=45).contains(&t)&&a>0&&n>0 {
        // Making the first leaf is cheaper. Before it exists, equalization
        // with the new roots can lower seed energy below the normal branch
        // threshold, yet it is still enough to start a small photosynthetic leaf.
        let have_leaf=d[1..3].iter().flatten().any(|&j|u.cells[j].species==Species::TreeLeaf);
        // Emergence splits the original seed budget across several stem
        // cells. An exposed juvenile tip can unfold a small first leaf
        // before it has the energy for a normal branch. Pay its entire
        // energy out of the tip; keep the central growing point intact.
        if !have_leaf && matches!(stage,Stage::Young) && (12..35).contains(&e) &&
            d[0].map_or(false,|j|u.cells[j].species==Species::TreeStem) &&
            d[3].map_or(false,|j|matches!(u.cells[j].species,
                Species::Empty|Species::Steam|Species::Cloud|Species::Gas)) {
            if let Some(j)=d[1..3].iter().flatten().copied().find(|&j|u.cells[j].species==Species::Empty) {
                let share=e/2;
                u.cells[i].ra=e-share;
                u.cells[i].rb=pack(a-1,n-1);
                create_tissue(u,i,j,Species::TreeLeaf,share,pack(1,0));
                return;
            }
        }
        let (minimum,cost)=if have_leaf {(50,28)}else{(35,20)};
        if e<minimum||u.rng.gen_range(0..if generous{u.growth_interval(5)}else{12})!=0 {
            u.cells[i].ra=e;u.cells[i].rb=pack(a,n);return;
        }
        // Prefer a small crown near the stem. Leave the central vertical
        // edge open until the trunk reaches the prototype's bounded height.
        let height=((y+1)..h).take_while(|yy|u.cells[x*h+yy].species==Species::TreeStem).count();
        // A passing vapor parcel must not force the first leaf to
        // replace the leading bud and permanently truncate the trunk.
        let options=if height>=5 {
            [(d[1],Species::TreeLeaf),(d[2],Species::TreeLeaf),(d[3],Species::TreeLeaf)]
        }else if !have_leaf {
            [(d[1],Species::TreeLeaf),(d[2],Species::TreeLeaf),(None,Species::TreeLeaf)]
        }else{
            [(d[3],Species::TreeStem),(d[1],Species::TreeLeaf),(d[2],Species::TreeLeaf)]
        };
        if let Some((j,s))=options.iter().filter_map(|&(j,s)|j.map(|j|(j,s))).find(|&(j,_)|u.cells[j].species==Species::Empty) {
            a-=1;n-=1;e-=cost;
            create_tissue(u,i,j,s,if have_leaf{48}else{36},pack(1,0));
        }
    }
    u.cells[i].ra=e;u.cells[i].rb=pack(a,n);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mild_winter_relief_preserves_other_organs_seasons_and_cold_limits() {
        let day=super::super::climate::DAY_TICKS;
        let born=lifecycle::stamp(30*day);
        for t in -6..=3 {
            assert_eq!(mild_winter_young_root(Species::TreeRoot,&Stage::Young,t,30*day,born,true),(-4..2).contains(&t));
        }
        for species in [Species::TreeSeed,Species::TreeStem,Species::TreeLeaf] {
            assert!(!mild_winter_young_root(species,&Stage::Young,0,30*day,born,true));
        }
        for when in [0,10,20,40] {
            assert!(!mild_winter_young_root(Species::TreeRoot,&Stage::Young,0,when*day,lifecycle::stamp(when*day),true));
        }
        assert!(!mild_winter_young_root(Species::TreeRoot,&Stage::Old,0,30*day,born,true));
        assert!(!mild_winter_young_root(Species::TreeRoot,&Stage::Young,0,30*day,born,false));
        let autumn=lifecycle::stamp(29*day);
        assert!(!mild_winter_young_root(Species::TreeRoot,&Stage::Young,0,30*day,autumn,true));
        let before=(u16::MAX as u32-1)*lifecycle::TICKS_PER_PHASE;
        let after=before+2*lifecycle::TICKS_PER_PHASE;
        assert!(mild_winter_young_root(Species::TreeRoot,&Stage::Young,0,after,lifecycle::stamp(before),true));
    }

    fn world() -> Universe {
        let mut u=Universe::new(22,22);
        for x in 0..22 {
            let floor=u.get_index(x,21);
            u.cells[floor]=cell(Species::Wall,0,0,0);
            for y in 15..21 {
                let i=u.get_index(x,y);
                u.cells[i]=cell(Species::Soil,8,5,0);
            }
        }
        u
    }
    #[test]
    fn first_leaf_draws_only_from_an_exposed_young_tip() {
        for (vigour,water,minerals,above,age,emerges) in [
            (17,1,1,Species::Empty,0,true),
            (12,1,1,Species::Steam,0,true),
            (11,1,1,Species::Empty,0,false),
            (17,0,1,Species::Empty,0,false),
            (17,1,0,Species::Empty,0,false),
            (17,1,1,Species::Wall,0,false),
            (17,1,1,Species::Empty,6,false),
        ] {
            let mut u=Universe::new(3,3);
            u.simulation_ticks=age*super::super::climate::DAY_TICKS+8;
            u.cells[3]=cell(above,0,0,0);
            u.cells[4]=cell(Species::TreeStem,vigour,pack(water,minerals),0);
            u.cells[5]=cell(Species::TreeStem,20,0,0);
            u.birth[4]=1;
            let before=u.ecology_stats()[25..=26].to_vec();
            step(&mut u,1,1,0);
            assert_eq!(u.ecology_stats()[25..=26],before);
            assert_eq!(u.cells[3].species,above);
            assert_eq!(u.cells[1].species==Species::TreeLeaf,emerges);
            if emerges {
                assert_eq!(u.cells[1].ra,vigour/2);
                assert_eq!(u.cells[1].ra+u.cells[4].ra,vigour);
                assert_eq!(u.cells[4].rb,0);
                assert_eq!(u.birth[1],u.birth[4]);
            } else {
                assert_eq!(u.cells[4].ra,vigour);
                assert_eq!(u.cells[4].rb,pack(water,minerals));
            }
        }
    }

    #[test]
    fn a_leaf_can_send_energy_back_while_receiving_sap() {
        let mut u=world();
        let stem=u.get_index(7,14);let leaf=u.get_index(8,14);
        u.cells[stem]=cell(Species::TreeStem,28,pack(3,3),0);
        u.cells[leaf]=cell(Species::TreeLeaf,85,pack(0,1),0);
        let baseline=u.ecology_stats()[25..=26].to_vec();
        transport_pair(&mut u,stem,leaf,false);
        assert_eq!(water(u.cells[leaf].rb),1);
        assert_eq!(nutrient(u.cells[leaf].rb),2);
        assert!(u.cells[stem].ra>28&&u.cells[leaf].ra<85);
        assert_eq!(baseline,u.ecology_stats()[25..=26]);
    }
    #[test]
    fn woody_seed_produces_root_and_foliage_without_new_resources() {
        let mut u=world();
        u.paint(11,13,1,Species::TreeSeed);
        let totals=u.ecology_stats()[25..=26].to_vec();
        let mut samples=vec![];
        for target in [160,640,1600,4800] {
            while u.simulation_ticks()<target{u.tick();}
            let stats=u.ecology_stats();
            let stem=u.cells.iter().find(|c|c.species==Species::TreeStem);
            samples.push((target,[stats[27],stats[28],stats[29],stats[30]],stem.map(|c|(c.ra,water(c.rb),nutrient(c.rb)))));
        }
        let species_count=|s|u.cells.iter().filter(|c|c.species==s).count();
        assert!(species_count(Species::TreeRoot)>0 && species_count(Species::TreeStem)>0,"{samples:?}");
        assert!(species_count(Species::TreeLeaf)>0,"roots grew without a living canopy: {samples:?}");
        assert_eq!(totals,u.ecology_stats()[25..=26]);
    }
    #[test]
    fn root_replacement_preserves_soil_inventory_and_detachment_returns_it() {
        let mut u=world();
        let stem=u.get_index(11,14);let root=u.get_index(11,15);let leaf=u.get_index(10,14);
        u.cells[stem]=cell(Species::TreeStem,60,pack(2,2),0);lifecycle::born(&mut u,stem);
        create_tissue(&mut u,stem,leaf,Species::TreeLeaf,60,pack(1,1));
        let before=u.ecology_stats()[25..=26].to_vec();
        assert!(make_root(&mut u,stem,root));
        assert_eq!(before,u.ecology_stats()[25..=26]);
        u.paint(11,15,1,Species::Empty); // separate mechanical edit
        let after_edit=u.ecology_stats()[25..=26].to_vec();
        transport(&mut u);
        assert_eq!(u.cells[stem].species,Species::Organic);
        assert_eq!(u.cells[leaf].species,Species::Organic);
        assert_eq!(after_edit,u.ecology_stats()[25..=26]);
    }
}
