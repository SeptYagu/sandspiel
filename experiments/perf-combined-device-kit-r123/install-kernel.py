"""Route only the isolated release-profile build through the exact native-tested kernel."""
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
assert not (out/'r120_kernel.rs').exists()
(out/'r120_kernel.rs').write_text(wrapped)
target='fn run<const DEPTH:bool>(u:&mut Universe) {'
assert base.count(target)==1
core=Path(sys.argv[2]).read_text()
assert core.startswith('pub(super) fn fast<const DEPTH:bool>')
assert 'while y<h && column.0!=0' in core
before=base.split(target,1)[0]
after=base.split(target,1)[1]
prefix='include!("climate/r120_kernel.rs");\n'+core
stock_cfg='#[cfg(test)]\n'+target
production_cfg='#[cfg(not(test))]\n'+target+' fast::<DEPTH>(u) }\n\n'
f.write_text(before+prefix+production_cfg+stock_cfg+after)
