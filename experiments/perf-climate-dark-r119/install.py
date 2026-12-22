"""Apply compile-time test dispatch to exact stock. No shipping changes."""
from pathlib import Path
import sys
f=Path(sys.argv[1])
base=f.read_text()
start='''            match species {
                Species::Empty | Species::Gas => continue,'''
end='''            // Use the post-update material, including litter and changing
            // cloud droplets, just like the light field and spot probe.
            column.shade(u.cells[i].species,u);'''
if base.count(start)!=1 or base.count(end)!=1:
    raise ValueError('source is not the pinned stock climate pass')
part=base.split(start,1)[1].split(end,1)[0]
assert part.count('continue;')==2 and part.count('column.shade(')==1
part=part.replace('continue;', 'return false;')
wrapped='''#[inline(always)]
fn r119_cell<const DEPTH:bool>(u:&mut Universe,x:usize,y:usize,w:usize,h:usize,
        light:u8,sun:u8,season:Season,column:&mut Sunlight,species:Species)->bool {
    let i=x*h+y;
    match species {
        Species::Empty | Species::Gas => return false,''' + part + '''
    true
}
'''
out=f.parent/'climate'
out.mkdir(exist_ok=True)
assert not (out/'r119_kernel.rs').exists()
(out/'r119_kernel.rs').write_text(wrapped)
needle='''fn run<const DEPTH:bool>(u:&mut Universe) {
    u.marks.clear();'''
assert base.count(needle)==1
new=base.replace(needle,'''#[cfg(test)]
include!("climate/r119_kernel.rs");
#[cfg(test)]
mod r119_acceptance;

fn run<const DEPTH:bool>(u:&mut Universe) {
    #[cfg(test)]
    if r119_acceptance::enabled() {
        return r119_acceptance::fast::<DEPTH>(u);
    }
    u.marks.clear();''')
f.write_text(new)
# The reference must be exactly the old implementation, including both
# early-continues, and the original depth shortcut.
