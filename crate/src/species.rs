use super::utils::*;
use Cell;
use SandApi;
use Wind;
use EMPTY_CELL;
use super::porosity::{self,porous};

// use std::cmp;
use wasm_bindgen::prelude::*;
// use web_sys::console;

#[wasm_bindgen]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test,derive(serde::Serialize,serde::Deserialize))]
pub enum Species {
    Empty = 0,
    Wall = 1,
    Sand = 2,
    Water = 3,
    // X = 21,
    Stone = 13,
    Ice = 9,
    Gas = 4,
    Cloner = 5,
    // Sink = 10,
    Mite = 15,
    Wood = 7,
    Plant = 11,
    Fungus = 18,
    Seed = 19,
    Fire = 6,
    Lava = 8,
    Acid = 12,
    Dust = 14,
    Oil = 16,
    Rocket = 17,
    Steam = 20,
    Cloud = 21,
    Soil = 22,
    Organic = 23,
    Predator = 24,
    TreeSeed = 25,
    TreeRoot = 26,
    TreeStem = 27,
    TreeLeaf = 28,
}

impl Species {
    fn from_id(id: u8) -> Option<Self> {
        use self::Species::*;
        Some(match id {
            0=>Empty, 1=>Wall, 2=>Sand, 3=>Water, 4=>Gas, 5=>Cloner,
            6=>Fire, 7=>Wood, 8=>Lava, 9=>Ice, 11=>Plant, 12=>Acid,
            13=>Stone, 14=>Dust, 15=>Mite, 16=>Oil, 17=>Rocket, 18=>Fungus,
            19=>Seed, 20=>Steam, 21=>Cloud, 22=>Soil, 23=>Organic, 24=>Predator,
            25=>TreeSeed, 26=>TreeRoot, 27=>TreeStem, 28=>TreeLeaf,
            _=>return None,
        })
    }

    pub fn update(&self, cell: Cell, api: SandApi) {
        match self {
            Species::Empty => {}
            Species::Wall => {}
            Species::Sand => update_sand(cell, api),
            Species::Dust => update_dust(cell, api),
            Species::Water => update_water(cell, api),
            Species::Stone => update_stone(cell, api),
            Species::Gas => update_gas(cell, api),
            Species::Steam => update_steam(cell, api),
            Species::Cloud => update_cloud(cell, api),
            Species::Soil => update_soil(cell, api),
            Species::Organic => update_organic(cell, api),
            Species::Cloner => update_cloner(cell, api),
            Species::Rocket => update_rocket(cell, api),
            Species::Fire => update_fire(cell, api),
            Species::Wood => update_wood(cell, api),
            Species::Lava => update_lava(cell, api),
            Species::Ice => update_ice(cell, api),
            // Species::Snow => update_ice(cell, api),
            //lightning
            // Species::Sink => update_sink(cell, api),
            Species::Plant => update_plant(cell, api),
            Species::Acid => update_acid(cell, api),
            Species::Mite | Species::Predator => {}, // fauna pass
            Species::Oil => update_oil(cell, api),
            Species::Fungus => update_fungus(cell, api),
            Species::Seed | Species::TreeSeed => update_seed(cell, api),
            Species::TreeRoot | Species::TreeStem | Species::TreeLeaf => {},
            // Species::X => update_x(cell, api),
        }
    }
}

// A thin mat lets fluid through an open pore. In a thicker mat the
// moving cell displaces one tuft at a time. Never probe beyond the
// adjacent tuft and its exit, or overwrite a second occupied cell.
pub(super) fn permeate(api: &mut SandApi, cell: Cell, dx: i32, dy: i32) {
    if api.get(dx*2,dy*2).species==Species::Empty {
        api.move_to(dx*2,dy*2,cell,false);
    } else {
        api.move_to(dx,dy,cell,true);
    }
}

pub fn update_sand(cell: Cell, mut api: SandApi) {
    let dx = api.rand_dir_2();

    let nbr = api.get(0, 1);
    if nbr.species == Species::Empty {
        api.move_to(0, 1, cell, false);
    } else if nbr.species == Species::Fungus {
        api.move_to(0, 1, cell, true);
    } else if api.get(dx, 1).species == Species::Empty {
        api.move_to(dx, 1, cell, false);
    } else if nbr.species == Species::Water
        || nbr.species == Species::Gas
        || nbr.species == Species::Steam
        || nbr.species == Species::Cloud
        || nbr.species == Species::Oil
        || nbr.species == Species::Acid
    {
        api.move_to(0, 1, cell, true);
    } else {
        api.set(0, 0, cell);
    }
}

pub fn update_soil(cell: Cell, mut api: SandApi) {
    let below = api.get(0, 1).species;
    if matches!(below, Species::Empty | Species::Water | Species::Steam | Species::Cloud | Species::Fungus) {
        api.move_to(0, 1, cell, true);
    } else if cell.rb == 0 {
        let dx = api.rand_dir_2();
        if api.get(dx, 1).species == Species::Empty { api.move_to(dx, 1, cell, false); }
    }
}

pub fn update_organic(cell: Cell, mut api: SandApi) {
    // Litter can settle through loose mycelium to the soil below.
    if matches!(api.get(0,1).species,Species::Empty|Species::Fungus) {
        api.move_to(0,1,cell,true);
    }
}

pub fn update_dust(cell: Cell, mut api: SandApi) {
    let dx = api.rand_dir();
    let fluid = api.get_fluid();

    if fluid.pressure > 120 {
        api.set(
            0,
            0,
            Cell {
                species: Species::Fire,
                ra: (150 + (cell.ra / 10)) as u8,
                rb: 0,
                clock: 0,
            },
        );
        api.set_fluid(Wind {
            dx: 0,
            dy: 0,
            pressure: 80,
            density: 5,
        });
        return;
    }

    let nbr = api.get(0, 1);
    if nbr.species == Species::Empty {
        api.move_to(0, 1, cell, false);
    } else if matches!(nbr.species, Species::Water | Species::Fungus) {
        api.move_to(0, 1, cell, true);
    } else if api.get(dx, 1).species == Species::Empty {
        api.move_to(dx, 1, cell, false);
    } else {
        api.set(0, 0, cell);
    }
}

pub fn update_stone(cell: Cell, mut api: SandApi) {
    if api.get(-1, -1).species == Species::Stone && api.get(1, -1).species == Species::Stone {
        return;
    }
    let fluid = api.get_fluid();

    if fluid.pressure > 120 && api.rand_int(1) == 0 {
        api.set(
            0,
            0,
            Cell {
                species: Species::Sand,
                ra: cell.ra,
                rb: 0,
                clock: 0,
            },
        );
        return;
    }

    let nbr = api.get(0, 1);
    let nbr_species = nbr.species;
    if nbr_species == Species::Empty {
        api.move_to(0, 1, cell, false);
    } else if nbr_species == Species::Fungus
        || nbr_species == Species::Water
        || nbr_species == Species::Gas
        || nbr_species == Species::Steam
        || nbr_species == Species::Cloud
        || nbr_species == Species::Oil
        || nbr_species == Species::Acid
    {
        api.move_to(0, 1, cell, true);
    } else {
        api.set(0, 0, cell);
    }
}

pub fn update_water(mut cell: Cell, mut api: SandApi) {
    let mut dx = api.rand_dir();
    let below = api.get(0, 1);
    let dx1 = api.get(dx, 1);
    if below.species==Species::Fungus {
        permeate(&mut api,cell,0,1);
        return;
    }
    if porous(below.species) && porosity::flow(&mut api,cell,0,1,false) {return;}
    //fall down
    if matches!(below.species, Species::Empty | Species::Gas | Species::Oil | Species::Steam | Species::Cloud) {
        let mut ra = cell.ra;
        if api.once_in(20) {
            //randomize direction when falling sometimes
            ra = 100 + api.rand_int(50) as u8;
        }
        api.move_to(0, 1, Cell { ra, ..cell }, true);

        return;
    } else if matches!(dx1.species, Species::Empty | Species::Gas | Species::Oil | Species::Steam | Species::Cloud) {
        //fall diagonally
        api.move_to(dx, 1, cell, true);
        return;
    } else if matches!(api.get(-dx, 1).species, Species::Empty | Species::Gas | Species::Steam | Species::Cloud) {
        api.move_to(-dx, 1, cell, true);
        return;
    }
    let left = cell.ra % 2 == 0;
    dx = if left { 1 } else { -1 };
    let dx0 = api.get(dx, 0);
    let dxd = api.get(dx * 2, 0);

    if dx0.species==Species::Fungus && matches!(dxd.species,Species::Empty|Species::Fungus) {
        permeate(&mut api,cell,dx,0);
    } else if porous(dx0.species) && porosity::flow(&mut api,cell,dx,0,false) {
        return;
    } else if dx0.species == Species::Empty && dxd.species == Species::Empty {
        // scoot double
        api.move_to(2 * dx, 0, Cell { rb: 6, ..cell }, true);
        let (dx, dy) = api.rand_vec_8();
        let nbr = api.get(dx, dy);

        // spread opinion
        if nbr.species == Species::Water {
            if nbr.ra % 2 != cell.ra % 2 {
                api.set(
                    dx,
                    dy,
                    Cell {
                        ra: cell.ra,
                        rb: if cell.rb>=64 || nbr.rb>=64 {nbr.rb} else {cell.rb},
                        ..cell
                    },
                )
            }
        }
    } else if matches!(dx0.species, Species::Empty | Species::Oil | Species::Steam | Species::Cloud) {
        api.move_to(dx, 0, Cell { rb: 3, ..cell }, true);
        let (dx, dy) = api.rand_vec_8();
        let nbr = api.get(dx, dy);
        if nbr.species == Species::Water {
            if nbr.ra % 2 != cell.ra % 2 {
                api.set(
                    dx,
                    dy,
                    Cell {
                        ra: cell.ra,
                        rb: if cell.rb>=64 || nbr.rb>=64 {nbr.rb} else {cell.rb},
                        ..cell
                    },
                )
            }
        }
    } else if api.get(-dx,0).species==Species::Fungus && matches!(api.get(-2*dx,0).species,Species::Empty|Species::Fungus) {
        permeate(&mut api,cell,-dx,0);
    } else if porous(api.get(-dx,0).species) && porosity::flow(&mut api,cell,-dx,0,false) {
        return;
    } else if cell.rb>=64 {
        porosity::clear_wait(&mut cell);
        api.set(0,0,cell);
    } else if cell.rb == 0 {
        if api.get(-dx, 0).species == Species::Empty {
            // bump
            api.set(
                0,
                0,
                Cell {
                    ra: ((cell.ra as i32) + dx) as u8,
                    ..cell
                },
            );
        }
    } else {
        // become less certain (more bumpable)
        api.set(
            0,
            0,
            Cell {
                rb: cell.rb - 1,
                ..cell
            },
        );
    }
    // if api.once_in(8) {
    //     let (dx, dy) = api.rand_vec_8();
    //     let nbr = api.get(dx, dy);
    //     if nbr.species == Species::Water {
    //         if nbr.ra % 2 != cell.ra % 2 {
    //             api.set(0, 0, Cell { ra: nbr.ra, ..cell })
    //         }
    //     }
    // }

    // let (dx, dy) = api.rand_vec_8();
    // let nbr = api.get(dx, dy);
    // if nbr.species == Species::Water {
    //     if nbr.ra % 2 != cell.ra % 2 && api.once_in(2) {
    //         api.set(0, 0, Cell { ra: nbr.ra, ..cell })
    //     }
    // }

    // {

    // if api.get(-dx, 0).species == Species::Empty {
    //     api.set(0, 0, EMPTY_CELL);
    //     api.set(-dx, 0, cell);
    // }
}

pub fn update_oil(cell: Cell, mut api: SandApi) {
    let rb = cell.rb;
    let (dx, dy) = api.rand_vec();

    let mut new_cell = cell;
    let nbr = api.get(dx, dy);
    if rb == 0 && nbr.species == Species::Fire
        || nbr.species == Species::Lava
        || (nbr.species == Species::Oil && nbr.rb > 1 && nbr.rb < 20)
    {
        new_cell = Cell {
            species: Species::Oil,
            ra: cell.ra,
            rb: 50,
            clock: 0,
        };
    }

    if rb > 1 {
        new_cell = Cell {
            species: Species::Oil,
            ra: cell.ra,
            rb: rb - 1,
            clock: 0,
        };
        api.set_fluid(Wind {
            dx: 0,
            dy: 10,
            pressure: 10,
            density: 180,
        });
        if rb % 4 != 0 && nbr.species == Species::Empty && nbr.species != Species::Water {
            let ra = 20 + api.rand_int(30) as u8;
            api.set(
                dx,
                dy,
                Cell {
                    species: Species::Fire,
                    ra,
                    rb: 0,
                    clock: 0,
                },
            );
        }
        if nbr.species == Species::Water {
            new_cell = Cell {
                species: Species::Oil,
                ra: 50,
                rb: 0,
                clock: 0,
            };
        }
    } else if rb == 1 {
        api.set(
            0,
            0,
            Cell {
                species: Species::Empty,
                ra: cell.ra,
                rb: 90,
                clock: 0,
            },
        );
        return;
    }

    let below=api.get(0, 1).species;
    if below==Species::Fungus {
        permeate(&mut api,new_cell,0,1);
    } else if below==Species::Empty {
        api.move_to(0, 1, new_cell, false);
    } else if api.get(dx, 1).species == Species::Empty {
        api.move_to(dx, 1, new_cell, false);
    } else if api.get(-dx, 1).species == Species::Empty {
        api.move_to(-dx, 1, new_cell, false);
    } else if api.get(dx, 0).species == Species::Empty {
        api.move_to(dx, 0, new_cell, false);
    } else if api.get(-dx, 0).species == Species::Empty {
        api.move_to(-dx, 0, new_cell, false);
    } else {
        api.set(0, 0, new_cell);
    }
}

pub fn update_steam(cell: Cell, mut api: SandApi) {
    let dx = api.rand_dir_2();
    if api.get(0,-1).species==Species::Fungus {
        permeate(&mut api,cell,0,-1);
        return;
    }
    if porous(api.get(0,-1).species) && porosity::flow(&mut api,cell,0,-1,false) {return;}
    // Evaporated moisture lingers in the boundary layer and drifts sideways
    // before it climbs; hot steam from fire keeps rising at full speed. Without
    // this the plume leaves the ground block within a few ticks and the surface
    // air never reads as humid.
    if cell.rb == super::climate::HUMID_VAPOR && !api.once_in(3) {
        for x in [dx, -dx].iter().cloned() {
            if api.get(x, 0).species == Species::Empty {
                api.move_to(x, 0, cell, false);
                return;
            }
        }
    }
    for (x, y) in [(0, -1), (dx, -1), (-dx, -1), (dx, 0), (-dx, 0)].iter().cloned() {
        if api.get(x, y).species == Species::Empty {
            api.move_to(x, y, cell, false);
            return;
        }
    }
}

// Suspended cloud droplets drift gently, with faster motion in the wind pass.
pub fn update_cloud(cell: Cell, mut api: SandApi) {
    if !api.once_in(4) { return; }
    let dx = api.rand_dir_2();
    for x in [dx, -dx].iter().cloned() {
        if porous(api.get(x,0).species) && porosity::flow(&mut api,cell,x,0,false) {return;}
        if api.get(x, 0).species == Species::Empty {
            api.move_to(x, 0, cell, false);
            return;
        }
    }
}

pub fn update_gas(cell: Cell, mut api: SandApi) {
    let (dx, dy) = api.rand_vec();

    let nbr = api.get(dx, dy);
    if nbr.species==Species::Fungus {
        permeate(&mut api,cell,dx,dy);
        return;
    }
    if porous(nbr.species) && porosity::flow(&mut api,cell,dx,dy,false) {return;}
    // api.set_fluid(Wind {
    //     dx: 0,
    //     dy: 0,
    //     pressure: 5,
    //     density: 0,
    // });
    if cell.rb == 0 {
        api.set(0, 0, Cell { rb: 5, ..cell });
    }

    if nbr.species == Species::Empty {
        if cell.rb < 3 {
            //single molecule
            api.move_to(dx, dy, cell, false);
        } else {
            api.set(0, 0, Cell { rb: 1, ..cell });
            api.set(
                dx,
                dy,
                Cell {
                    rb: cell.rb - 1,
                    ..cell
                },
            );
        }
    } else if (dx != 0 || dy != 0) && nbr.species == Species::Gas && nbr.rb < 4 {
        // if (cell.rb < 2) {
        api.set(0, 0, EMPTY_CELL);
        // }
        api.set(
            dx,
            dy,
            Cell {
                rb: nbr.rb + cell.rb,
                ..cell
            },
        );
    }
}
// pub fn update_x(cell: Cell, mut api: SandApi) {
//     let (dx, dy) = api.rand_vec_8();

//     let nbr = api.get(dx, dy);

//     if nbr.species == Species::X {
//         let opposite = api.get(-dx, -dy);
//         if opposite.species == Species::Empty {
//             api.set(0, 0, EMPTY_CELL);
//             api.set(-dx, -dy, cell);
//         }
//     }
// }

pub fn update_cloner(cell: Cell, mut api: SandApi) {
    let mut clone_species = match Species::from_id(cell.rb) {
        Some(species) => species,
        None => return,
    };
    let g = api.universe.generation;
    for dx in [-1, 0, 1].iter().cloned() {
        for dy in [-1, 0, 1].iter().cloned() {
            if cell.rb == 0 {
                let nbr_species = api.get(dx, dy).species;
                if nbr_species != Species::Empty
                    && nbr_species != Species::Cloner
                    && nbr_species != Species::Wall
                {
                    clone_species = nbr_species;
                    api.set(
                        0,
                        0,
                        Cell {
                            species: cell.species,
                            ra: 200,
                            rb: clone_species as u8,
                            clock: 0,
                        },
                    );

                    break;
                }
            } else {
                if api.rand_int(100) > 90 && api.get(dx, dy).species == Species::Empty {
                    let ra = super::botany::initial_ra(clone_species).unwrap_or_else(|| 80 + api.rand_int(30) as u8 + ((g % 127) as i8 - 60).abs() as u8);
                    api.set(
                        dx,
                        dy,
                        Cell {
                            species: clone_species,
                            ra,
                            rb: 0,
                            clock: 0,
                        },
                    );
                    break;
                }
            }
        }
    }
}

pub fn update_rocket(cell: Cell, mut api: SandApi) {
    // rocket has complicated behavior that is staged piecewise in ra.
    // it would be awesome to diagram the ranges of values and their meaning

    if cell.rb == 0 {
        //initialize
        api.set(
            0,
            0,
            Cell {
                ra: 0,
                rb: 100,
                ..cell
            },
        );
        return;
    }

    let clone_species = if cell.rb == 100 {
        Species::Sand
    } else {
        match Species::from_id(cell.rb) {
            Some(species) => species,
            None => return,
        }
    };

    let (sx, sy) = api.rand_vec();
    let sample = api.get(sx, sy);

    if cell.rb == 100 //the type is unset
        && sample.species != Species::Empty
        && sample.species != Species::Rocket
        && sample.species != Species::Wall
        && sample.species != Species::Cloner
    {
        api.set(
            0,
            0,
            Cell {
                ra: 1,
                rb: sample.species as u8, //store the type
                ..cell
            },
        );
        return;
    }

    let ra = cell.ra;

    if ra == 0 {
        //falling (dormant)
        let dx = api.rand_dir();
        let nbr = api.get(0, 1);
        if nbr.species == Species::Empty {
            api.move_to(0, 1, cell, false);
        } else if api.get(dx, 1).species == Species::Empty {
            api.move_to(dx, 1, cell, false);
        } else if nbr.species == Species::Water
            || nbr.species == Species::Gas
        || nbr.species == Species::Steam
        || nbr.species == Species::Cloud
            || nbr.species == Species::Oil
            || nbr.species == Species::Acid
        {
            api.move_to(0, 1, cell, true);
        } else {
            api.set(0, 0, cell);
        }
    } else if ra == 1 {
        //launch
        api.set(0, 0, Cell { ra: 2, ..cell });
    } else if ra == 2 {
        let (mut dx, mut dy) = api.rand_vec_8();
        let nbr = api.get(dx, dy);
        if nbr.species != Species::Empty {
            dx *= -1;
            dy *= -1;
        }
        api.set(
            0,
            0,
            Cell {
                ra: 100 + join_dy_dx(dx, dy),
                ..cell
            },
        );
    } else if ra > 50 {
        let (dx, dy) = split_dy_dx(cell.ra - 100);

        let nbr = api.get(dx, dy * 2);

        if nbr.species == Species::Empty
            || nbr.species == Species::Fire
            || nbr.species == Species::Rocket
        {
            let a=api.fresh_cell(clone_species);
            let b=api.fresh_cell(clone_species);
            api.set(0, 0, a);
            api.set(0, dy, b);

            let (ndx, ndy) = match api.rand_int(100) % 5 {
                0 => adjacency_left((dx, dy)),
                1 => adjacency_right((dx, dy)),
                // 2 => adjacency_right((dx, dy)),
                _ => (dx, dy),
            };
            api.set(
                dx,
                dy * 2,
                Cell {
                    ra: 100 + join_dy_dx(ndx, ndy),
                    ..cell
                },
            );
        } else {
            //fizzle
            api.set(0, 0, EMPTY_CELL);
        }
    }
}

pub fn update_fire(cell: Cell, mut api: SandApi) {
    let ra = cell.ra;
    let mut degraded = cell.clone();
    degraded.ra = ra.saturating_sub((2 + api.rand_dir()) as u8);

    let (dx, dy) = api.rand_vec();

    api.set_fluid(Wind {
        dx: 0,
        dy: 150,
        pressure: 1,
        density: 120,
    });
    if api.get(dx, dy).species == Species::Gas || api.get(dx, dy).species == Species::Dust {
        api.set(
            dx,
            dy,
            Cell {
                species: Species::Fire,
                ra: (150 + (dx + dy) * 10) as u8,
                rb: 0,
                clock: 0,
            },
        );
        api.set_fluid(Wind {
            dx: 0,
            dy: 0,
            pressure: 80,
            density: 40,
        });
    }
    if ra < 5 || api.get(dx, dy).species == Species::Water {
        api.set(0, 0, EMPTY_CELL);
    } else if api.get(dx, dy).species == Species::Empty {
        api.move_to(dx, dy, degraded, false);
    } else {
        api.set(0, 0, degraded);
    }
}

pub fn update_lava(cell: Cell, mut api: SandApi) {
    api.set_fluid(Wind {
        dx: 0,
        dy: 10,
        pressure: 0,
        density: 60,
    });
    let (dx, dy) = api.rand_vec();

    if api.get(dx, dy).species == Species::Gas || api.get(dx, dy).species == Species::Dust {
        api.set(
            dx,
            dy,
            Cell {
                species: Species::Fire,
                ra: (150 + (dx + dy) * 10) as u8,
                rb: 0,
                clock: 0,
            },
        );
    }
    if api.get(0, 1).species == Species::Empty {
        api.move_to(0, 1, cell, false);
    } else if api.get(dx, 1).species == Species::Empty {
        api.move_to(dx, 1, cell, false);
    } else if api.get(dx, 0).species == Species::Empty {
        api.move_to(dx, 0, cell, false);
    } else {
        api.set(0, 0, cell);
    }
}

pub fn update_wood(cell: Cell, mut api: SandApi) {
    let rb = cell.rb;

    let (dx, dy) = api.rand_vec();

    let nbr_species = api.get(dx, dy).species;
    if rb == 0 && nbr_species == Species::Fire || nbr_species == Species::Lava {
        api.set(
            0,
            0,
            Cell {
                species: Species::Wood,
                ra: cell.ra,
                rb: 90,
                clock: 0,
            },
        );
    }

    if rb > 1 {
        api.set(
            0,
            0,
            Cell {
                species: Species::Wood,
                ra: cell.ra,
                rb: rb - 1,
                clock: 0,
            },
        );

        if rb % 4 == 0 && nbr_species == Species::Empty {
            let ra = 30 + api.rand_int(60) as u8;
            api.set(
                dx,
                dy,
                Cell {
                    species: Species::Fire,
                    ra,
                    rb: 0,
                    clock: 0,
                },
            )
        }
        if nbr_species == Species::Water {
            api.set(
                0,
                0,
                Cell {
                    species: Species::Wood,
                    ra: 50,
                    rb: 0,
                    clock: 0,
                },
            );
            api.set_fluid(Wind {
                dx: 0,
                dy: 0,
                pressure: 0,
                density: 220,
            });
        }
    } else if rb == 1 {
        api.set(
            0,
            0,
            Cell {
                species: Species::Empty,
                ra: cell.ra,
                rb: 90,
                clock: 0,
            },
        );
    }
}
pub fn update_ice(cell: Cell, mut api: SandApi) {
    // A frozen drop (including snow and old saves) still has weight.
    // Ice floats on water and rests on ground; it does not flow sideways.
    if matches!(api.get(0,1).species,Species::Empty|Species::Steam|Species::Cloud|Species::Gas) {
        api.move_to(0,1,cell,true);
    }
}

pub fn update_plant(_cell: Cell, _api: SandApi) {
    // Photosynthesis, growth and death are driven by the climate step.
}

// A smaller effective seed collision uses only an existing open lateral and
// lower-diagonal path; the ordinary whole Seed and existing move stay intact.
#[cfg(any(feature="seed-open-side-clearance",feature="seed-canopy-open-side-clearance"))]
fn release_blocked_seed_side(cell: Cell,api:&mut SandApi,protect_claims:bool)->bool {
    if protect_claims && api.universe.shared_bed.has_claim(api.universe.get_index(api.x,api.y)){return false;}
    let order=if api.universe.thermal_tick%2==0{[-1,1]}else{[1,-1]};
    for dx in order.iter().copied(){
        let side=api.get(dx,0);let target=api.get(dx,1);
        if matches!(side.species,Species::Empty|Species::Fungus)&&
           matches!(target.species,Species::Empty|Species::Fungus){
            if protect_claims{
                let flank=api.universe.get_index(api.x+dx,api.y);
                let dst=api.universe.get_index(api.x+dx,api.y+1);
                if api.universe.shared_bed.has_claim(flank)||api.universe.shared_bed.has_claim(dst){continue;}
            }
            api.move_to(dx,1,cell,true);return true;
        }
    }
    false
}

pub fn update_seed(cell: Cell, mut api: SandApi) {
    let below=api.get(0,1).species;
    #[cfg(feature="seed-open-side-clearance")]
    if cell.species==Species::Seed&&below==Species::Seed&&release_blocked_seed_side(cell,&mut api,false){return;}
    #[cfg(test)] let enabled=api.universe.test_shared_bed;
    #[cfg(not(test))] let enabled=true;
    if enabled&&cell.species==Species::Seed&&below==Species::Plant {
        let src=api.universe.get_index(api.x,api.y);
        if super::shared_bed::try_park(api.universe,src){return;}
        // Respect the real single-layer shared bed first. Only a loose
        // whole grass seed with an actual open side and lower diagonal
        // can slide around a canopy that did not accept its claim.
        #[cfg(feature="seed-canopy-open-side-clearance")]
        if release_blocked_seed_side(cell,&mut api,true){return;}
    }
    // A seed can lodge on a compatible bed. A stone or wall under
    // standing water must not pin a loose seed to the bottom.
    // Keep the normal downward pass through air and porous fungus.
    // Embedded seeds stay in place in a living canopy. Only liquid and
    // hard floors lack a grip under a continuous layer of water.
    let loose=matches!(below,Species::Water|Species::Stone|Species::Wall|Species::Ice) ||
        (below==Species::Organic && cell.species==Species::TreeSeed);
    if loose && api.get(0,-1).species==Species::Water {
        api.move_to(0,-1,cell,true);
    } else if matches!(below,Species::Empty|Species::Fungus) {
        api.move_to(0,1,cell,true);
    }
}

pub fn update_fungus(cell: Cell, mut api: SandApi) {
    if api.get(0,1).species==Species::Empty { api.move_to(0,1,cell,false); }
    // Local decomposer metabolism is handled by botany::step_cell.
}

pub fn update_acid(cell: Cell, mut api: SandApi) {
    let dx = api.rand_dir();

    let ra = cell.ra;
    let mut degraded = cell.clone();
    degraded.ra = ra - 60;
    // i = api.rand_int(100);
    if degraded.ra < 80 {
        degraded = EMPTY_CELL;
    }
    if api.get(0, 1).species == Species::Empty {
        api.move_to(0, 1, cell, false);
    } else if api.get(dx, 0).species == Species::Empty {
        api.move_to(dx, 0, cell, false);
    } else if api.get(-dx, 0).species == Species::Empty {
        api.move_to(-dx, 0, cell, false);
    } else {
        if api.get(0, 1).species != Species::Wall && api.get(0, 1).species != Species::Acid {
            api.move_to(0, 1, degraded, false);
        } else if api.get(dx, 0).species != Species::Wall && api.get(dx, 0).species != Species::Acid
        {
            api.move_to(dx, 0, degraded, false);
        } else if api.get(-dx, 0).species != Species::Wall
            && api.get(-dx, 0).species != Species::Acid
        {
            api.move_to(-dx, 0, degraded, false);
        } else if api.get(0, -1).species != Species::Wall
            && api.get(0, -1).species != Species::Acid
            && api.get(0, -1).species != Species::Empty
        {
            api.move_to(0, -1, degraded, false);
        } else {
            api.set(0, 0, cell);
        }
    }
}


#[cfg(all(test,feature="seed-open-side-clearance"))]
mod seed_open_side_clearance_tests {
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    #[test]
    fn actual_ordinary_seed_open_side_option_preserves_real_material_and_identity(){
        use Species::*;
        let mut moves=0;
        for mode in 0..=10u8{
            let mut s=Scenario::new(5,7);s.u.seed_initial_simulation(319);
            s.set_with(2,2,if mode==6{TreeSeed}else{Seed},30,crate::botany::pack(1,1));
            s.set_with(2,3,if mode==5{Stone}else if mode==9{Empty}else{Seed},30,crate::botany::pack(2,1));
            for (x,y) in [(1,2),(1,3),(3,2),(3,3)]{s.set(x,y,Wall);}
            match mode{
                0=>{s.set(1,2,Empty);s.set(1,3,Empty);},1=>{s.set(3,2,Empty);s.set(3,3,Empty);},
                2|10=>{for (x,y) in [(1,2),(1,3),(3,2),(3,3)]{s.set(x,y,Empty);}},
                3=>{s.set(1,3,Empty);s.set(3,3,Empty);},4=>{s.set(1,2,Empty);s.set(1,3,Soil);},
                5|6=>{s.set(1,2,Empty);s.set(1,3,Empty);},
                7=>{s.set_with(1,2,Fungus,45,crate::botany::pack(2,2));s.set_with(1,3,Fungus,44,crate::botany::pack(1,3));},
                8=>{s.set(1,2,Empty);s.set(1,3,Water);},9=>{},_=>unreachable!(),
            }
            let src=s.idx(2,2);s.u.temperatures[src]=17;let left=s.idx(1,3);s.u.temperatures[left]=24;let right=s.idx(3,3);s.u.temperatures[right]=28;
            s.u.thermal_tick=if mode==10{1}else{0};Trial::start(&mut s.u,false);
            let id=s.u.life_trial.as_ref().unwrap().positions[src].unwrap();
            let old_cells=s.u.cells.clone();let old_heat=s.u.temperatures.clone();let old_birth=s.u.birth.clone();
            let old_life=s.u.life_trial.clone();let budget=s.u.ecology_stats()[25..=26].to_vec();let rng=s.u.simulation_random_state();
            update_seed(old_cells[src],SandApi{x:2,y:2,universe:&mut s.u});
            assert_eq!(&s.u.ecology_stats()[25..=26],budget.as_slice());assert_eq!(s.u.simulation_random_state(),rng);
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
            if matches!(mode,0|1|2|7|10){
                moves+=1;let dst=if mode==1||mode==10{right}else{left};let side=dst-1;
                let a=old_cells[src];let b=s.u.cells[dst];let prior=old_cells[dst];let left=s.u.cells[src];
                assert_eq!((b.species,b.ra,b.rb),(a.species,a.ra,a.rb));assert_eq!((left.species,left.ra,left.rb),(prior.species,prior.ra,prior.rb));
                assert_eq!(s.u.cells[side],old_cells[side]);assert_eq!(s.u.cells[src+1],old_cells[src+1]);
                assert_eq!((s.u.temperatures[dst],s.u.temperatures[src]),(old_heat[src],old_heat[dst]));
                assert_eq!(s.u.birth[dst],old_birth[src]);
                let tr=s.u.life_trial.as_ref().unwrap();assert_eq!(tr.positions[dst],Some(id));assert_eq!(tr.positions[src],old_life.as_ref().unwrap().positions[dst]);
                assert_eq!(tr.positions[src+1],old_life.as_ref().unwrap().positions[src+1]);
            }else if mode==9{
                assert_eq!(s.u.life_trial.as_ref().unwrap().positions[src+1],Some(id));
            }else{
                assert_eq!(s.u.cells,old_cells);assert_eq!(s.u.temperatures,old_heat);assert_eq!(s.u.birth,old_birth);assert_eq!(s.u.life_trial,old_life);
            }
        }
        assert_eq!(moves,5);println!("ACTUAL_SEED_OPEN_SIDE_OPTION cases=11 true_side_transfers=5 material_lineage_heat_rng_preserved=true");
    }
}

#[cfg(test)]
mod seed_canopy_open_side_clearance_tests {
    use super::*;
    use crate::{lifetime::Trial,scenarios::Scenario};
    #[test]
    fn actual_canopy_open_side_is_paid_physical_and_preserves_native_shared_bed(){
        use Species::*;
        let enabled=cfg!(feature="seed-canopy-open-side-clearance");
        let mut moves=0;
        for mode in 0..=10u8 {
            let mut s=Scenario::new(7,9);
            s.u.seed_initial_simulation(619);
            s.u.test_shared_bed=true;
            s.set_with(3,2,if mode==6{TreeSeed}else{Seed},30,crate::botany::pack(1,1));
            s.set_with(3,3,Plant,70,crate::botany::pack(1,1));
            if mode==9{s.set_with(3,4,Soil,5,3);}
            else{s.set_with(3,4,Plant,70,crate::botany::pack(1,1));s.set_with(3,5,Soil,5,3);}
            if mode==10{s.set_with(3,3,Soil,5,3);}
            for (x,y) in [(2,2),(2,3),(4,2),(4,3)]{s.set(x,y,Wall);}
            match mode{
                0=>{s.set(2,2,Empty);s.set(2,3,Empty);},
                1=>{s.set(4,2,Empty);s.set(4,3,Empty);},
                2|3|9=>{for (x,y) in [(2,2),(2,3),(4,2),(4,3)]{s.set(x,y,Empty);}},
                4=>{s.set(2,3,Empty);s.set(4,3,Empty);},
                5=>{s.set(2,2,Empty);s.set(2,3,Soil);},
                6|10=>{s.set(2,2,Empty);s.set(2,3,Empty);},
                7=>{s.set_with(2,2,Fungus,45,crate::botany::pack(2,2));s.set_with(2,3,Fungus,44,crate::botany::pack(1,3));},
                8=>{s.set(2,2,Empty);s.set(2,3,Water);},
                _=>unreachable!()
            }
            let src=s.idx(3,2);let left=s.idx(2,3);let right=s.idx(4,3);
            // This is an already-born real founder, not an unaged raw brush fixture.
            crate::lifecycle::born(&mut s.u,src);
            s.u.temperatures[src]=17;s.u.temperatures[left]=24;s.u.temperatures[right]=28;
            s.u.thermal_tick=if mode==3{1}else{0};
            Trial::start(&mut s.u,false);
            let id=s.u.life_trial.as_ref().unwrap().positions[src].unwrap();
            let cells=s.u.cells.clone();let heat=s.u.temperatures.clone();
            let birth=s.u.birth.clone();let life=s.u.life_trial.clone();
            let ledger=s.u.ecology_stats()[25..=26].to_vec();let rng=s.u.simulation_random_state();
            let germ=s.u.grass_germination_observation();
            let seeds=s.u.grass_seed_birth_observation();
            update_seed(cells[src],SandApi{x:3,y:2,universe:&mut s.u});
            assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());
            assert_eq!(s.u.simulation_random_state(),rng);
            assert_eq!(s.u.grass_germination_observation(),germ);
            assert_eq!(s.u.grass_seed_birth_observation(),seeds);
            if mode==9 {
                // Existing successful single-layer physical claim wins in
                // both arms, regardless of available side geometry.
                assert_eq!(s.u.cells[src].species,Empty);
                assert_eq!(s.u.cells[src+1],cells[src+1]);
                let claim=s.u.shared_bed.checkpoint();
                assert_eq!(claim.len(),3);assert_eq!(claim[0],(src+1) as u32);
                assert_eq!(claim[1]&255,Seed as u32);
                assert_eq!((claim[1]>>8)&255,cells[src].ra as u32);
                assert_eq!((claim[1]>>16)&255,cells[src].rb as u32);
                assert_eq!((claim[2]>>16) as u16,birth[src]);
                assert_eq!((claim[2] as u16) as i16,heat[src]);
            }else if enabled&&matches!(mode,0|1|2|3|7) {
                moves+=1;let dst=if mode==1||mode==3{right}else{left};let side=dst-1;
                let a=cells[src];let b=s.u.cells[dst];let d=cells[dst];let l=s.u.cells[src];
                assert_eq!((b.species,b.ra,b.rb),(a.species,a.ra,a.rb));
                assert_eq!((l.species,l.ra,l.rb),(d.species,d.ra,d.rb));
                assert_eq!(s.u.cells[side],cells[side]);assert_eq!(s.u.cells[src+1],cells[src+1]);
                assert_eq!((s.u.temperatures[dst],s.u.temperatures[src]),(heat[src],heat[dst]));
                assert_eq!(s.u.birth[dst],birth[src]);
                let tr=s.u.life_trial.as_ref().unwrap();
                assert_eq!(tr.positions[dst],Some(id));
                assert_eq!(tr.positions[src],life.as_ref().unwrap().positions[dst]);
                assert_eq!(tr.positions[src+1],life.as_ref().unwrap().positions[src+1]);
                assert!(s.u.shared_bed.checkpoint().is_empty());
            }else{
                assert_eq!(s.u.cells,cells);assert_eq!(s.u.temperatures,heat);
                assert_eq!(s.u.birth,birth);assert_eq!(s.u.life_trial,life);
                assert!(s.u.shared_bed.checkpoint().is_empty());
            }
            s.u.life_trial.as_ref().unwrap().audit(&s.u);
        }
        assert_eq!(moves,if enabled{5}else{0});
        println!("ACTUAL_CANOPY_OPEN_SIDE_OPTION cases=11 side_transfers={} native_single_claim_preserved=true material_lineage_heat_rng_preserved=true",moves);
    }

    #[test]
    fn actual_canopy_clearance_preserves_old_occupied_and_pending_claims(){
        use Species::*;
        // Old claim is genuinely created by the native Seed update.
        // A second separately placed real seed can leave an occupied
        // one-layer grass bed, but it may not alter the old hidden seed.
        let mut s=Scenario::new(7,9);
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(620);
        s.set_with(3,2,Seed,30,crate::botany::pack(1,1));
        s.set_with(3,3,Plant,70,crate::botany::pack(1,1));s.set_with(3,4,Soil,5,3);
        let src=s.idx(3,2);let dst=s.idx(2,3);
        s.set(2,2,Empty);s.set(2,3,Empty);s.set(4,2,Wall);s.set(4,3,Wall);
        let first=s.u.cells[src];update_seed(first,SandApi{x:3,y:2,universe:&mut s.u});
        let old_claim=s.u.shared_bed.checkpoint();assert_eq!(old_claim.len(),3);
        s.set_with(3,2,Seed,30,crate::botany::pack(2,1));
        crate::lifecycle::born(&mut s.u,src);
        let second=s.u.cells[src];let ledger=s.u.ecology_stats()[25..=26].to_vec();let rng=s.u.simulation_random_state();
        update_seed(second,SandApi{x:3,y:2,universe:&mut s.u});
        assert_eq!(s.u.shared_bed.checkpoint(),old_claim);
        assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());assert_eq!(s.u.simulation_random_state(),rng);
        let moved=if cfg!(feature="seed-canopy-open-side-clearance"){dst}else{src};
        assert_eq!((s.u.cells[moved].species,s.u.cells[moved].ra,s.u.cells[moved].rb),(second.species,second.ra,second.rb));

        // A stored claim still awaiting native detachment is not a safe
        // target just because its visible material has changed. Produce
        // the actual claim first, then exercise that transient boundary.
        let mut s=Scenario::new(7,9);
        s.u.test_shared_bed=true;s.u.seed_initial_simulation(621);
        s.set_with(2,2,Seed,30,crate::botany::pack(1,1));
        s.set_with(2,3,Plant,70,crate::botany::pack(1,1));s.set_with(2,4,Soil,5,3);
        s.set(2,1,Empty);
        let first_src=s.idx(2,2);
        let first=s.u.cells[first_src];update_seed(first,SandApi{x:2,y:2,universe:&mut s.u});
        let claim=s.u.shared_bed.checkpoint();assert_eq!(claim.len(),3);assert_eq!(claim[0],s.idx(2,3) as u32);
        s.set_with(2,3,Fungus,55,crate::botany::pack(2,2));
        s.set_with(3,2,Seed,30,crate::botany::pack(1,1));
        s.set_with(3,3,Plant,70,crate::botany::pack(1,1));
        s.set_with(3,4,Plant,70,crate::botany::pack(1,1));s.set_with(3,5,Soil,5,3);
        s.set(4,2,Wall);s.set(4,3,Wall);
        let src=s.idx(3,2);
        let cells=s.u.cells.clone();let heat=s.u.temperatures.clone();let birth=s.u.birth.clone();
        let ledger=s.u.ecology_stats()[25..=26].to_vec();let rng=s.u.simulation_random_state();
        update_seed(cells[src],SandApi{x:3,y:2,universe:&mut s.u});
        assert_eq!(s.u.cells,cells);assert_eq!(s.u.temperatures,heat);assert_eq!(s.u.birth,birth);
        assert_eq!(s.u.shared_bed.checkpoint(),claim);
        assert_eq!(&s.u.ecology_stats()[25..=26],ledger.as_slice());assert_eq!(s.u.simulation_random_state(),rng);
        println!("ACTUAL_CANOPY_OCCUPIED_AND_PENDING_CLAIMS native_old_claim_preserved=true");
    }
}
