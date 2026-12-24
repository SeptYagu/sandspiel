//! Reusable paid wet primary-root and sheltered energy-sharing policies.
//!
//! These policies are retained from the real R277 and R282 native studies.
//! They are deliberately not enabled by the current default botany update.
//! The second policy recognizes physically sheltered same-age tissue, not
//! exclusively the new roots; keep those scopes separate during validation.
use super::{Cell,Species,Universe,pack,new_cell,MAX_RESERVE,MAX_WATER,TEMP_MIN,TEMP_MAX};
const ROOT_ENERGY:u8=18;

fn paid_cells(parent:Cell,bed:Cell,clock:u8)->Option<(Cell,Cell)> {
    if parent.species!=Species::Plant||parent.ra<ROOT_ENERGY||
       bed.species!=Species::Soil||bed.rb<4||bed.rb>MAX_WATER||
       bed.ra==0||bed.ra>MAX_RESERVE+1{return None;}
    Some((Cell{ra:parent.ra-ROOT_ENERGY,..parent},
          new_cell(Species::Plant,ROOT_ENERGY,pack(bed.rb,bed.ra-1),clock)))
}

/// One actual wet, fertile, sheltered soil cell becomes a primary root after
/// a genuine visible germination. Caller must invoke only once for a new
/// plant. The new same-age tissue receives actual source energy and existing
/// bed resources, without changing the ordinary germination payment.
pub(super) fn grow_paid_wet_primary_root(u:&mut Universe,i:usize,y:usize)->bool {
    let h=u.height as usize;let w=u.width as usize;
    if i>=u.cells.len()||i%h!=y||y+2>=h{return false;}
    let x=i/h;if x==0||x+1>=w{return false;}
    let j=i+1;let k=i+2;let parent=u.cells[i];let bed=u.cells[j];let deep=u.cells[k];
    let Some((source,root))=paid_cells(parent,bed,u.generation.wrapping_add(1))else{return false;};
    if deep.species!=Species::Soil||deep.rb==0||deep.ra==0||
       !(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[j])||!(TEMP_MIN..=TEMP_MAX).contains(&u.temperatures[k])||
       ![j-h,j+h].iter().all(|&v|matches!(u.cells[v].species,Species::Soil|Species::Stone))||
       u.shared_bed.has_claim(i)||u.shared_bed.has_claim(j){return false;}
    #[cfg(test)]
    super::super::lifetime::grow(u,i,j,Species::Plant,false);
    u.cells[i]=source;
    u.marks.write(j);
    u.cells[j]=root;u.birth[j]=u.birth[i];
    u.grass_mineral_flow.record(super::super::grass_mineral_flow::Event::CoverToTissue);
    true
}

pub(super) fn bounded_downward_share(ordinary:i16,lower_energy:u8,ceiling:u8)->i16{
    if ordinary>0{ordinary.min((i16::from(ceiling)-i16::from(lower_energy)).max(0))}else{ordinary}
}

/// Returns the exact alternative energy transfer for physically sheltered,
/// same-age vertical grass tissue. The caller still pays/adds this transfer
/// from/to the original cells, and controls whether to adopt the policy.
/// It does not alter any water/mineral transfers or normal outward/upward
/// branches and does not imply that a same-age tissue is a new paid root.
pub(super) fn sheltered_bond(u:&Universe,a:usize,b:usize,vertical:bool,ordinary:i16)->bool {
    if !vertical||ordinary<=0||a>=u.cells.len()||b>=u.cells.len()||
       u.cells[a].species!=Species::Plant||u.cells[b].species!=Species::Plant{return false;}
    let h=u.height as usize;let w=u.width as usize;let x=b/h;let y=b%h;
    b==a+1&&x>0&&x+1<w&&y+1<h&&u.birth[a]!=0&&u.birth[a]==u.birth[b]&&
       u.cells[b+1].species==Species::Soil&&
       [b-h,b+h].iter().all(|&j|matches!(u.cells[j].species,Species::Soil|Species::Stone))
}

pub(super) fn sheltered_energy_share(u:&Universe,a:usize,b:usize,vertical:bool,ordinary:i16,ceiling:u8)->i16 {
    if sheltered_bond(u,a,b,vertical,ordinary){bounded_downward_share(ordinary,u.cells[b].ra,ceiling)}else{ordinary}
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{botany,lifetime::Trial,scenarios::Scenario};
    use serde::Deserialize;
    #[derive(Deserialize)]
    struct RootReceipt{source_before:Cell,bed_before:Cell,source_after:Cell,root_after:Cell}
    #[derive(Deserialize)]
    struct EnergyReceipt{before:[u8;2],after:[u8;2],ordinary:i16,actual:i16}
    #[derive(Deserialize)]
    struct Archive{r277_wet:Vec<RootReceipt>,r277_dry:Vec<RootReceipt>,r282_wet:Vec<RootReceipt>,energy:Vec<EnergyReceipt>}
    #[test]
    fn actual_archived_root_and_energy_receipts(){
        let archive:Archive=serde_json::from_str(include_str!("primary_root_receipts.json")).unwrap();
        assert_eq!((archive.r277_wet.len(),archive.r277_dry.len(),archive.r282_wet.len(),archive.energy.len()),(91,93,91,8));
        for r in archive.r277_wet.iter().chain(&archive.r282_wet){
            assert_eq!(paid_cells(r.source_before,r.bed_before,r.root_after.clock),Some((r.source_after,r.root_after)));
            assert_eq!(r.source_before.ra,r.source_after.ra+r.root_after.ra);
            assert_eq!(botany::water(r.root_after.rb),r.bed_before.rb);assert_eq!(botany::nutrient(r.root_after.rb)+1,r.bed_before.ra);
        }
        for r in &archive.r277_dry {assert!(paid_cells(r.source_before,r.bed_before,r.root_after.clock).is_none());}
        for r in archive.energy{
            assert_eq!(bounded_downward_share(r.ordinary,r.before[1],ROOT_ENERGY),r.actual);
            assert_eq!(i16::from(r.before[0])-r.actual,i16::from(r.after[0]));
            assert_eq!(i16::from(r.before[1])+r.actual,i16::from(r.after[1]));
        }
        for a in 0u8..=100{for b in 0u8..=100{
            let ordinary=(a as i16-b as i16)/4;let e=bounded_downward_share(ordinary,b,ROOT_ENERGY);
            assert!(ordinary<=0&&e==ordinary||ordinary>0&&(0..=ordinary).contains(&e));
            let (rear,lower)=(a as i16-e,b as i16+e);assert!((0..=100).contains(&rear)&&(0..=100).contains(&lower));assert_eq!(rear+lower,a as i16+b as i16);
            let gentler=bounded_downward_share(ordinary,b,46);
            assert!(ordinary<=0&&gentler==ordinary||ordinary>0&&(e..=ordinary).contains(&gentler));
            assert_eq!((a as i16-gentler)+(b as i16+gentler),a as i16+b as i16);
        }}
    }
    fn fixture(kind:usize)->Scenario{
        let mut s=Scenario::new(7,7);s.soil(2,3,5,6,5,8);s.set(3,2,Species::Seed);
        if kind==1{s.set(3,4,Species::Stone);}
        if kind==2{s.set(2,3,Species::Empty);}
        if kind==3{s.set_with(3,3,Species::Soil,1,4);}
        if kind==4{s.set_with(3,3,Species::Soil,5,1);}
        if kind==5{let deep=s.idx(3,4);s.u.temperatures[deep]=0;}
        if kind==6{let j=s.idx(3,3);let stale=u32::from_le_bytes([Species::Organic as u8,botany::pack(1,1),0,0]);assert!(s.u.restore_shared_bed_checkpoint(vec![j as u32,stale,20]));}
        if kind==7{s.set_with(3,3,Species::Soil,5,3);}
        Trial::start(&mut s.u,false);s
    }
    #[test]
    fn actual_germination_wet_root_payment_and_sheltered_energy_boundary(){
        for kind in 0..=7{
            let mut a=fixture(kind);let init=a.u.ecology_stats();let claim=a.u.shared_bed_checkpoint();let i=a.idx(3,2);let j=i+1;
            for _ in 0..64{botany::step_cell(&mut a.u,3,2,100);if a.u.cells[i].species==Species::Plant{break;}}
            assert_eq!(a.u.cells[i].species,Species::Plant);
            assert_eq!(grow_paid_wet_primary_root(&mut a.u,i,2),kind==0);
            let e=a.u.ecology_stats();assert_eq!((e[25],e[26]),(init[25],init[26]));assert_eq!(a.u.shared_bed_checkpoint(),claim);
            if kind==0{
                assert_eq!(a.u.cells[j].species,Species::Plant);assert_eq!((a.u.cells[i].ra,a.u.cells[j].ra),(37,18));
                assert_eq!(a.u.life_trial.as_ref().unwrap().positions[i],a.u.life_trial.as_ref().unwrap().positions[j]);
                assert_eq!(a.u.birth[i],a.u.birth[j]);
                assert_eq!(sheltered_energy_share(&a.u,i,j,true,4,ROOT_ENERGY),0);
                assert_eq!(sheltered_energy_share(&a.u,i,j,true,4,46),4);
                assert_eq!(sheltered_energy_share(&a.u,i,j,true,-4,ROOT_ENERGY),-4);
                assert_eq!(sheltered_energy_share(&a.u,i,j,false,4,ROOT_ENERGY),4);
                a.set(2,3,Species::Empty);
                assert_eq!(sheltered_energy_share(&a.u,i,j,true,4,ROOT_ENERGY),4);
                // Actual original disabled transport remains the same exposed case.
                botany::transport(&mut a.u);assert_eq!((a.u.cells[i].ra,a.u.cells[j].ra),(33,22));
            }else{assert_eq!(a.u.cells[j].species,Species::Soil);assert_eq!(a.u.cells[i].ra,55);}
            a.u.life_trial.as_ref().unwrap().audit(&a.u);
        }
    }
}
