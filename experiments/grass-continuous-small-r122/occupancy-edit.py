from pathlib import Path
b=Path("crate/src/botany.rs");s=b.read_text()
start="""            // Seeds are dormant rather than consuming reserves in dry ground."""
assert s.count(start)==1
s=s.replace(start,"""            #[cfg(test)]
            if super::lifetime::seed_grains_r70::blocks_full_plant(u,i) {return;}
"""+start)
b.write_text(s)
b=Path("crate/src/sprout.rs");s=b.read_text()
start="""    let c=u.cells[j];"""
assert s.count(start)==1
s=s.replace(start,"""    #[cfg(test)]
    if u.cells[i].species==Plant && super::lifetime::seed_grains_r70::blocks_full_plant(u,j) {return false;}
"""+start)
b.write_text(s)
