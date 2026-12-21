//! Exact integer cell-center test for a round straight material stroke.
//! The footprint is traversed once in x/y order, independent of drag direction.
const MAX_SIDE: i32 = 450;
const MAX_SIZE: i32 = 39;

pub(super) fn visit<F: FnMut(i32, i32) -> bool>(
    width: i32, height: i32, a: (i32,i32), b: (i32,i32), size: i32, mut f: F,
) -> bool {
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height)
        || !(1..=MAX_SIZE).contains(&size)
        || ![a,b].iter().all(|&(x,y)| (0..width).contains(&x) && (0..height).contains(&y)) {
        return false;
    }
    let (ax,ay) = (i64::from(a.0),i64::from(a.1));
    let (bx,by) = (i64::from(b.0),i64::from(b.1));
    let (vx,vy) = (bx-ax,by-ay);
    let len = vx*vx + vy*vy;
    let size2 = i64::from(size)*i64::from(size);
    let r = size/2;
    for x in (a.0.min(b.0)-r).max(0)..=(a.0.max(b.0)+r).min(width-1) {
        for y in (a.1.min(b.1)-r).max(0)..=(a.1.max(b.1)+r).min(height-1) {
            let (px,py) = (i64::from(x),i64::from(y));
            let (wx,wy) = (px-ax,py-ay);
            let along = wx*vx + wy*vy;
            let inside = if along <= 0 {
                4*(wx*wx+wy*wy) <= size2
            } else if along >= len {
                let (dx,dy) = (px-bx,py-by);
                4*(dx*dx+dy*dy) <= size2
            } else {
                let cross=wx*vy-wy*vx;
                4*cross*cross <= size2*len
            };
            if inside && f(x,y) { return true; }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Species,Universe};
    #[test]
    fn straight_material_exact_existing_state_and_single_undo() {
        use Species::{Empty,Plant,Wall};
        let mut u=Universe::new(15,12);
        u.paint(5,3,1,Plant);
        let before=(u.cells.clone(),u.temperatures.clone(),u.birth.clone(),
                   u.simulation_random_state(),u.shared_bed_checkpoint());
        assert!(!u.can_paint_straight(-1,3,8,3,1,Wall));
        assert!(!u.can_paint_straight(2,3,8,3,40,Wall));
        assert!(!u.can_paint_straight(2,3,4,3,1,Empty));
        assert!(u.can_paint_straight(2,3,8,3,1,Wall));
        assert_eq!((u.cells.clone(),u.temperatures.clone(),u.birth.clone(),
                    u.simulation_random_state(),u.shared_bed_checkpoint()),before);
        let checkpoint=u.push_undo();
        assert!(checkpoint>0);
        assert_eq!(u.paint_straight(2,3,8,3,1,Wall),6);
        for x in 0..15 { for y in 0..12 {
            let s=if y!=3 || !(2..=8).contains(&x) {Empty}
                else if x==5 {Plant}else{Wall};
            assert_eq!(u.species_at(x,y),s);
        }}
        let after=(u.cells.clone(),u.temperatures.clone(),u.birth.clone(),
                  u.simulation_random_state(),u.shared_bed_checkpoint());
        assert_eq!(u.undo_depth(),1);
        assert!(!u.can_paint_straight(2,3,8,3,1,Wall));
        assert_eq!(u.paint_straight(2,3,8,3,1,Wall),0);
        assert!(u.undo_edit_checkpoint()>0);
        assert_eq!((u.cells.clone(),u.temperatures.clone(),u.birth.clone(),
                    u.simulation_random_state(),u.shared_bed_checkpoint()),before);
        assert!(u.redo_edit_checkpoint()>0);
        assert_eq!((u.cells.clone(),u.temperatures.clone(),u.birth.clone(),
                    u.simulation_random_state(),u.shared_bed_checkpoint()),after);
        assert_eq!(u.paint_straight(2,3,8,3,1,Empty),7);
        assert_eq!(u.paint_straight(2,3,8,3,1,Empty),0);
        let footprint=|a,b,size| {
            let mut cells=vec![];
            visit(15,12,a,b,size,|x,y|{cells.push((x,y));false});
            cells
        };
        let diag=footprint((0,0),(11,11),1);
        assert_eq!(diag,(0..12).map(|i|(i,i)).collect::<Vec<_>>());
        assert_eq!(diag,footprint((11,11),(0,0),1));
        let edge=footprint((0,0),(0,0),3);
        assert_eq!(edge,vec![(0,0),(0,1),(1,0),(1,1)]);
        for size in [1,3,7,19,39] {
            let mut d=Universe::new(15,12);
            let mut original=Universe::new(15,12);
            d.restore_simulation_random_state(47,2,0);
            original.restore_simulation_random_state(47,2,0);
            d.paint_straight(1,1,1,1,size,Wall);
            original.paint(1,1,size,Wall);
            // Original dx/dy traversal and a zero-length line share ordering.
            assert_eq!(d.cells,original.cells);
            assert_eq!(d.simulation_random_state(),original.simulation_random_state());
        }
        println!("STRAIGHT_MATERIAL_NATIVE geometry_existing_brush_undo_redo_rng_noop");
    }
}
