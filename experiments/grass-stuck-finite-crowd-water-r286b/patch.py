"""Narrow R286 actual positive scope to final bed mineral payment or a two-body actual crowd. Draft only.
Apply after exact R286 official assembly and original outcome freeze.
"""
from pathlib import Path

def apply(kern:Path,guard:Path):
 def edit(p,a,b):
  s=p.read_text();assert s.count(a)==1,(p,a,s.count(a));p.write_text(s.replace(a,b))
 edit(kern,'r286_preserve:bool,r286_paid:Vec<[u64;15]>,','r286_preserve:bool,r286_last_or_two:bool,r286_paid:Vec<[u64;15]>,')
 edit(kern,'let preserve=self.r286_preserve&&g.w==1&&bed.rb==1;','''// If enabled, preserve the final real pore-water unit when
        // this same real structural payment exhausts the bed mineral or
        // only one actual sibling would remain to compete for that water.
        // Otherwise keep the original successful wet seed payment.
        let preserve=self.r286_preserve&&g.w==1&&bed.rb==1&&(!self.r286_last_or_two||bed.ra==1||present==2);''')
 edit(kern,'pub(crate) fn r286_begin(u:&mut Universe,m:&str){u.test_grains.r286_preserve=match m{"stuck"=>false,"preserve"=>true,_=>panic!("unknown R286 policy")};}','''pub(crate) fn r286_begin(u:&mut Universe,m:&str){
    let k=&mut u.test_grains;k.r286_preserve=match m{"stuck"=>false,"preserve"|"last-or-two"=>true,_=>panic!("unknown R286 policy")};
    k.r286_last_or_two=m=="last-or-two";
}''')
 with (kern.parent/'guards.rs').open('a')as f:f.write(guard.read_text())
