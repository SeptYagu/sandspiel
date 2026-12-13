//! Derived work for one ecology step. Rebuilt after movement and phase
//! changes, never cached across edits, undo, world replacement or ticks.
use super::{Universe, Species, soil, botany, woodland, climate, fauna};

#[derive(Default)]
pub(super) struct Work {
    plants:Vec<usize>,
    trees:Vec<usize>,
    ground:std::ops::Range<usize>,
    animals:std::ops::Range<usize>,
}

impl Work {
    fn scan(&mut self,u:&Universe) {
        self.plants.clear();
        self.trees.clear();
        let h=u.height as usize;
        self.ground=h..h;
        self.animals=h..h;
        if h==0 {return;}
        for (x,column) in u.cells.chunks_exact(h).enumerate() {
            for (y,c) in column.iter().enumerate() {
                let span=match c.species {
                    Species::Plant=>{self.plants.push(x*h+y);continue;}
                    Species::TreeRoot|Species::TreeStem|Species::TreeLeaf=>{
                        self.trees.push(x*h+y);continue;
                    }
                    Species::Soil|Species::Organic=>&mut self.ground,
                    Species::Mite|Species::Predator=>&mut self.animals,
                    _=>continue,
                };
                if span.start==h {span.end=y+1;}
                span.start=span.start.min(y);
                span.end=span.end.max(y+1);
            }
        }
    }
}

pub(super) fn step(u:&mut Universe) {
    let mut work=std::mem::take(&mut u.ecology_work);
    work.scan(u);
    #[cfg(test)] super::bench::mark("index");
    // Soil only moves water or converts litter in place. Transport can
    // detach tissue, never create a new stem/leaf/grass ahead of its pass.
    if !work.ground.is_empty() {
        soil::step_rows(u,work.ground.clone());
        #[cfg(test)] super::bench::mark("soil");
    }
    if !work.plants.is_empty() {
        botany::transport_at(u,&work.plants);
        #[cfg(test)] super::bench::mark("grass");
    }
    if !work.trees.is_empty() {
        woodland::transport_at(u,&work.trees);
        #[cfg(test)] super::bench::mark("trees");
    }
    climate::step(u);
    #[cfg(test)] super::bench::mark("climate");
    // No earlier ecology pass creates animals. Newborns and moved animals
    // are stamped for the next pass, including moves beyond the old span.
    if !work.animals.is_empty() {
        fauna::step_rows(u,work.animals.start as i32..work.animals.end as i32);
        #[cfg(test)] super::bench::mark("animals");
    }
    u.ecology_work=work;
}
