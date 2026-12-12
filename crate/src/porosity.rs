//! Tissue stays anchored. Fluid crosses a continuous pore only when the
//! far end can accept the whole parcel. No extra grid or per-tick allocation.
use super::{soil, Cell, SandApi, Species, Universe};

#[inline]
pub fn porous(s: Species) -> bool {
    use super::Species::*;
    matches!(s, Plant | Seed | TreeSeed | TreeRoot | TreeStem | TreeLeaf |
        Wood | Organic | Fungus | Mite | Predator)
}

// Water normally uses rb=0..6 for horizontal momentum. Reserve the upper
// two bits for a waiting direction, the low six for elapsed pore time.
// Save/undo therefore keep the delay without a new field. Recheck the path
// every visit. Narrow mats cost one tick/layer, deep mats slow the flux
// further without running out of counter space at 450 layers.
fn delay(cell: &mut Cell, dx: i32, depth: usize) -> bool {
    let direction = match dx { -1 => 64, 0 => 128, _ => 192 };
    let elapsed = if cell.rb & 192 == direction { cell.rb & 63 } else { 0 };
    let ticks = depth.min(16) + depth.saturating_sub(16).div_ceil(10);
    if elapsed as usize + 1 < ticks.min(64) {
        cell.rb = direction | (elapsed + 1);
        true
    } else {
        cell.rb = 0;
        false
    }
}

#[inline]
pub fn clear_wait(c: &mut Cell) {
    if c.species == Species::Water && c.rb >= 64 { c.rb = 0; }
}

fn exit(u: &Universe, x: i32, y: i32, dx: i32, dy: i32) -> Option<(usize,usize)> {
    debug_assert_eq!(dx.abs()+dy.abs(),1);
    let (mut a,mut b) = (x+dx,y+dy);
    let mut depth = 0;
    while a>=0 && b>=0 && a<u.width && b<u.height {
        let j = u.get_index(a,b);
        if !porous(u.cells[j].species) {
            return (depth>0).then_some((j,depth));
        }
        a+=dx;
        b+=dy;
        depth+=1;
    }
    None
}

// Flow is axial so a sealed corner never leaks. Gas is free to diffuse,
// but a drop has to wait for sufficient time in contact with the mat.
// Wind may carry a drop across one layer, never advance its delay.
pub fn flow(api:&mut SandApi, mut cell:Cell, dx:i32, dy:i32, wind:bool) -> bool {
    use super::Species::*;
    if dx.abs()+dy.abs()!=1 { return false; }
    let u=&mut *api.universe;
    let src=u.get_index(api.x,api.y);
    let Some((dst,depth))=exit(u,api.x,api.y,dx,dy) else {return false;};
    let target=u.cells[dst].species;
    let liquid=cell.species==Water;
    let absorb=liquid && dy==1 && target==Soil && u.temperatures[dst]>0 &&
        u.cells[dst].rb<soil::CAPACITY;
    let vent=liquid && dy==1 && matches!(target,Gas|Steam|Cloud);
    if target!=Empty && !absorb && !vent {return false;}
    if liquid {
        if wind && depth>1 {return false;}
        if delay(&mut cell,dx,depth) {
            u.cells[src].rb=cell.rb;
            return true;
        }
    }
    if absorb {
        soil::absorb(u,dst,src);
    } else {
        // Neither endpoint has a biological identity. Avoid calling set()
        // beyond its two-cell neighborhood. Mirror move_to's heat and marks.
        let clock=u.generation.wrapping_add(1);
        u.cells[src]=Cell{clock,..u.cells[dst]};
        u.cells[dst]=Cell{clock,..cell};
        u.temperatures.swap(src,dst);
        u.birth.swap(src,dst);
        u.marks.write(dst);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{scenarios::Scenario,Species::*};
    const MIX:[Species;11]=[Plant,TreeRoot,Organic,Mite,TreeLeaf,Seed,TreeSeed,Wood,Fungus,TreeStem,Predator];

    #[test]
    fn mixed_columns_keep_age_reserves_and_heat() {
        for fluid in [Water,Steam,Cloud,Gas] {
            let mut s=Scenario::new(1,13);
            for (k,&kind) in MIX.iter().enumerate() {
                s.set(0,k+1,kind);
                s.u.birth[k+1]=if super::super::lifecycle::tracks_life(kind) {17} else {0};
            }
            let (src,dst,dy)=if fluid==Water {(0,12,1)}else{(12,0,-1)};
            s.set(0,src,fluid);
            s.u.temperatures[src]=31;
            let cells=s.u.cells.clone();
            let birth=s.u.birth.clone();
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            for t in 1..=11 {
                let c=s.u.cells[src];
                assert!(flow(&mut SandApi{x:0,y:src as i32,universe:&mut s.u},c,0,dy,false));
                if fluid!=Water || t==11 {break;}
                assert_eq!(s.u.cells[src].species,Water);
                assert_eq!(s.u.cells[dst].species,Empty);
            }
            assert_eq!(s.u.cells[dst].species,fluid);
            assert_eq!(s.u.temperatures[dst],31);
            assert_eq!(s.u.cells[1..12],cells[1..12]);
            assert_eq!(s.u.birth,birth);
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
        }
    }

    #[test]
    fn passage_rechecks_obstructions_and_thawed_capacity() {
        for (floor,temp,reserve,allowed) in [(Wall,20,0,false),(Stone,20,0,false),
            (Soil,0,4,false),(Soil,20,6,false),(Soil,20,5,true)] {
            let mut s=Scenario::new(1,4);
            s.set(0,0,Water);s.set(0,1,TreeRoot);s.set(0,2,Organic);
            let c=s.u.cells[0];
            c.update(SandApi{x:0,y:0,universe:&mut s.u});
            assert_eq!(s.u.cells[0].species,Water);
            s.set_with(0,3,floor,6,reserve);
            s.u.temperatures[3]=temp;
            let ledger=s.u.ecology_stats()[25..=26].to_vec();
            let c=s.u.cells[0];
            c.update(SandApi{x:0,y:0,universe:&mut s.u});
            assert_eq!(s.u.cells[0].species==Empty,allowed);
            assert_eq!(s.u.cells[3].rb,reserve+u8::from(allowed));
            assert_eq!(s.u.ecology_stats()[25..=26],ledger);
        }
    }

    #[test]
    fn every_tissue_filters_one_percent_and_has_a_vapor_exit() {
        for kind in MIX {
            let mut s=Scenario::new(1,52);
            for y in 1..51 {s.set(0,y,kind);}
            assert_eq!(s.u.light_field()[51],61,"{kind:?}");
            assert_eq!(s.u.spot_report(0,51)[1],61);
            assert_eq!(super::super::climate::outlet(&s.u,51,51),Some(0));
            s.set(0,27,Stone);
            assert_eq!(s.u.light_field()[51],0);
            assert_eq!(super::super::climate::outlet(&s.u,51,51),None);
        }
    }
}
