"""Diagnostic preparation for GitHub Actions only; not a golden rewrite."""
import hashlib, re, subprocess, sys
from pathlib import Path

BASE='bbc2915cba0352db5eca21be1ba0c001f3d6d919'
CANDIDATE='a2723a00b641559920b112a526bb9ebdea551fc8'
DIST='977da68a762e15935acb3e629a51d58a0565fe45'
BOTANY={'A':'bb293e426ad0bbffa2b033bff5d49746713572b2','B':'ce416da4a657f29d12f95a4fff48a02260f270d6'}
BINARY='2c1ec97c1c0e43478c40.module.wasm'
REPLAY='4f08bac2ea5c17f3c94851820ca963aecdfd71dc'
JS='a8b45d73f34339a691b5e870377c7e8861ee3f66'

def git(p,*a):
 return subprocess.check_output(['git','-C',str(p),*a],text=True).strip()

def check(ok,why):
 if not ok: raise ValueError(why)

def once(s,a,b):
 check(s.count(a)==1,'missing/nonunique anchor '+a)
 return s.replace(a,b)

def main(root):
 here=Path(__file__).resolve().parent
 cand=root/'candidate';base=root/'control';dist=root/'dist'
 for p,rev in ((base,BASE),(cand,CANDIDATE),(dist,DIST)):
  check(git(p,'rev-parse','HEAD')==rev and not git(p,'status','--porcelain','--untracked-files=all'),'wrong or unclean checkout')
 binary=(dist/BINARY).read_bytes()
 check((dist/'build-commit.txt').read_bytes()==(BASE+'\n').encode() and len(binary)==189844 and hashlib.sha256(binary).hexdigest()=='79acca5ce5b84a894a0b2be62cd347e2a70a232189c58fa573c4d62f34b16794','old public binary mismatch')
 for arm,p in (('A',base),('B',cand)):
  r='crate/src/replay.rs';bt='crate/src/botany.rs';js='tests/engine-replay.cjs'
  for f,blob in ((r,REPLAY),(bt,BOTANY[arm]),(js,JS)):
   check(git(p,'hash-object',str(p/f))==blob,'changed gameplay or fixture pin: '+f)
  core=(p/bt).read_text()
  marker='let mut e=c.ra.min(100).saturating_sub(maintenance);'
  extent=core.rindex(marker)
  check(extent>core.index('Species::Fungus=>{\n            lifecycle::ensure'), 'wrong organism')
  guarded=r'''#[cfg(test)]
            if u.width==300 && std::env::var_os("COLD_REPLAY_RECEIPT").is_some() &&
                !suitable && t<=TEMP_MIN && (phase+i)%64==32 {
                println!("COLD_REPLAY_DEBIT {} {} {} {} {} {} {}",
                    u.simulation_ticks,i,t,wt,c.ra,maintenance,e);
            }'''
  # Appended to the one fungus arm, never compiled into the release WASM.
  (p/bt).write_text(core[:extent]+marker+'\n            '+guarded+core[extent+len(marker):])
  (p/r).write_text((p/r).read_text()+(here/'receipt.inc.rs').read_text())
 js=(cand/'tests/engine-replay.cjs').read_text()
 node_tail=js.index('const drift=[];')
 check(js[node_tail:].count('const actual=replay(x,y,d,t);')==1 and js[node_tail:].endswith('assert.deepEqual(drift,[],"simulation drift; review all changed fixtures before updating a baseline");\n'),'changed golden tail')
 js=js[:node_tail]+'''for (const [x,y,d,t,expected] of cases) {
  const actual=replay(x,y,d,t);
  console.log('COLD_WASM_TERMINAL', x, t, expected, actual);
}
assert.equal(parity.length,0);
'''
 # Keep independent full native/wasm comparison and locked prefix and ledger.
 point='      w.universe_tick(u);\n      if(i%8===0)checkpoint(i);'
 guarded_js=r'''      const capture = label => {
        if (width!==300 || ![120,160].includes(i)) return;
        const ptr=w.universe_cells(u), tv=w.universe_temperatures(u);
        const cells=new Uint8Array(w.memory.buffer,ptr,count*4), temps=new Int16Array(w.memory.buffer,tv,count);
        const t=w.universe_simulation_ticks(u);
        for(const j of (i===120?[7342,7343]:[7082,7083]))console.log('COLD_WASM_CELL',label,i,t,j,...cells.subarray(4*j,4*j+4),temps[j]);
      };
      capture('before');
      w.universe_tick(u);
      capture('after');
      if(i%8===0)checkpoint(i);'''
 (root/'audit.cjs').write_text(once(js,point,guarded_js))
if __name__=='__main__':main(Path(sys.argv[1]).resolve())
