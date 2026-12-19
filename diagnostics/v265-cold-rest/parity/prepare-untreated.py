"""Prospective isolated staged checkout only. No Cargo, CI, branch or release operations."""
from pathlib import Path
import hashlib, subprocess, sys
HERE=Path(__file__).resolve().parent
SRC="bbc2915cba0352db5eca21be1ba0c001f3d6d919"
DIST="977da68a762e15935acb3e629a51d58a0565fe45"
WASM="2c1ec97c1c0e43478c40.module.wasm"
def git(root,*args):
 return subprocess.check_output(["git","-C",str(root),*args])
def ensure(ok,txt):
 if not ok: raise ValueError(txt)
def main(source,archive):
 for root,pin in [(source,SRC),(archive,DIST)]:
  ensure(git(root,"rev-parse","HEAD").decode().strip()==pin,"wrong revision")
  ensure(not git(root,"status","--porcelain","--untracked-files=all"),"clean checkout required")
 ensure((archive/"build-commit.txt").read_bytes()==(SRC+"\n").encode(),"marker mismatch")
 binary=(archive/WASM).read_bytes()
 ensure(len(binary)==189844 and hashlib.sha256(binary).hexdigest()=="79acca5ce5b84a894a0b2be62cd347e2a70a232189c58fa573c4d62f34b16794","wrong official WASM")
 pins={"botany.rs":"bb293e426ad0bbffa2b033bff5d49746713572b2","lib.rs":"6ad48169876b7a088ea2c7faaf5ae4ef982e725e","lifetime.rs":"f6bb10d665cf01f97ac9849e79097a00622ee618","species.rs":"e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309","shared_bed.rs":"372edd2bc321adcaad1498e07c2be49c8f1d1bfc","grass_observation.rs":"e70a53c66c0fb932ff4c9fee543207ff8d12b54e","undo.rs":"a93b43cf1bee837af9099529758cb367965e2484"}
 for name,blob in pins.items():
  ensure(git(source,"hash-object",str((source/"crate/src"/name).resolve())).decode().strip()==blob,name)
 lifetime=source/"crate/src/lifetime.rs"
 inc=source/"crate/src/lifetime/fungal_founder.rs"
 ensure(not inc.exists() and "mod fungal_founder;" not in lifetime.read_text(),"test already attached")
 with inc.open("xb") as f:
  f.write((HERE/"fungi.inc.rs").read_bytes()+b"\n"+(HERE/"normal-fields.inc.rs").read_bytes())
 with lifetime.open("ab") as f: f.write(b'\n#[cfg(test)] mod fungal_founder;\n')
 ensure(git(source,"diff","--name-only").decode().splitlines()==["crate/src/lifetime.rs"],"unexpected source change")
if __name__=="__main__":main(Path(sys.argv[1]),Path(sys.argv[2]))
