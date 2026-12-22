"""Read the immutable R103 inner archive. Never executes or fetches its contents."""
from pathlib import Path, PurePosixPath
import hashlib, io, json, stat, sys, zipfile

src,dst=map(Path,sys.argv[1:])
lock=json.loads(Path(__file__).with_name("lock.json").read_text())
raw=src.read_bytes()
assert len(raw)==2788019 and hashlib.sha256(raw).hexdigest()==lock["kitSha256"]
expected={"assets.json","DEVICE-ACCEPTANCE.md"}
for arm in lock["arms"].values():
    expected.update(arm["folder"]+"/"+p for p in arm["files"])
assert len(expected)==112
with zipfile.ZipFile(io.BytesIO(raw)) as z:
    entries=z.infolist()
    dirs=set()
    files=set()
    for i in entries:
        p=i.filename[:-1] if i.is_dir() else i.filename
        assert p and p==PurePosixPath(p).as_posix() and not p.startswith("/") and all(
          a not in (".","..") and not a.startswith(".") and ":" not in a and "\\" not in a for a in p.split("/"))
        mode=stat.S_IFMT(i.external_attr>>16)
        assert p not in dirs|files
        if i.is_dir():
            assert mode in (0,stat.S_IFDIR) and any(s.startswith(p+"/") for s in expected)
            dirs.add(p)
        else:
            assert mode in (0,stat.S_IFREG)
            files.add(p)
    assert files==expected and z.testzip() is None
    dst.mkdir()
    for p in sorted(files):
        out=dst / p
        out.parent.mkdir(parents=True,exist_ok=True)
        out.write_bytes(z.read(p))
