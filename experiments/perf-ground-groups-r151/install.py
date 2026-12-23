from hashlib import sha256
import subprocess
from pathlib import Path
c=Path("crate/src/ecology_work.rs")
assert subprocess.check_output(["git","hash-object",str(c)],text=True).strip()=="c0e9439b2484a103384d6a1d847536b23a211f5f"
s=c.read_text()
old='''    fn scan(&mut self,u:&Universe) {'''
assert s.count(old)==1
s=s.replace(old,'''    fn scan(&mut self,u:&Universe) {
        #[cfg(test)]
        if ground_r151::enabled(){self.scan_grouped(u);return;}
        self.scan_scalar(u);
    }

    fn scan_scalar(&mut self,u:&Universe) {''')
old='''}

pub(super) fn step(u:&mut Universe) {'''
extra='''    #[cfg(test)]
    fn scan_grouped(&mut self,u:&Universe){
        self.plants.clear();
        self.trees.clear();
        let h=u.height as usize;
        self.ground=h..h;self.animals=h..h;
        if h==0{return;}
        for (x,column) in u.cells.chunks_exact(h).enumerate(){
            let mut ys=column.chunks_exact(8);
            let mut y=0;
            for cells in ys.by_ref(){
                if all_ground(cells) {
                    self.ground.start=self.ground.start.min(y);
                    self.ground.end=if self.ground.end==h && self.ground.start==y {y+8}
                        else {self.ground.end.max(y+8)};
                } else {
                    for (dy,c) in cells.iter().enumerate(){self.record_one(c.species,x,y+dy,h);}
                }
                y+=8;
            }
            for (dy,c) in ys.remainder().iter().enumerate(){self.record_one(c.species,x,y+dy,h);}
        }
    }

    #[cfg(test)]
    #[inline(always)]
    fn record_one(&mut self,s:Species,x:usize,y:usize,h:usize){
        let span=match s {
            Species::Plant=>{self.plants.push(x*h+y);return;}
            Species::TreeRoot|Species::TreeStem|Species::TreeLeaf=>{self.trees.push(x*h+y);return;}
            Species::Soil|Species::Organic=>&mut self.ground,
            Species::Mite|Species::Predator=>&mut self.animals,
            _=>return,
        };
        if span.start==h{span.end=y+1;}
        span.start=span.start.min(y);
        span.end=span.end.max(y+1);
    }
}

#[cfg(test)]
#[inline(always)]
fn all_ground(c:&[super::Cell])->bool{
    const G:u8=Species::Soil as u8;
    const _:()=assert!((Species::Organic as u8)==(G^1) && G%2==0);
    let end=(c[0].species as u8 ^ G)|(c[7].species as u8 ^ G);
    (end & 254)==0 && (((c[1].species as u8 ^ G)|(c[2].species as u8 ^ G)
      |(c[3].species as u8 ^ G)|(c[4].species as u8 ^ G)|(c[5].species as u8 ^ G)
      |(c[6].species as u8 ^ G)) & 254)==0
}

#[cfg(test)]
mod ground_r151;

pub(super) fn step(u:&mut Universe) {'''
assert s.count(old)==1
s=s.replace(old,extra)
# The first group must use the old sentinel test, before updating start.
s=s.replace('''                    self.ground.start=self.ground.start.min(y);
                    self.ground.end=if self.ground.end==h && self.ground.start==y {y+8}
                        else {self.ground.end.max(y+8)};''','''                    if self.ground.start==h {self.ground.end=y+8;}
                    self.ground.start=self.ground.start.min(y);
                    self.ground.end=self.ground.end.max(y+8);''')
c.write_text(s)
print("exact patched test source",sha256(c.read_bytes()).hexdigest())
