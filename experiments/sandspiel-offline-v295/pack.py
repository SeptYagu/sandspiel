"""Pack only immutable files from the verified GitHub release tree."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo
from run_offline import SOURCE,DIST,TREE,VERSION,FILES,blob_id,safe_rel,verify

HERE = Path(__file__).resolve().parent

def git(src, *args):
    return subprocess.check_output(("git", "-C", str(src), *args))

def pack(src, work, archive):
    assert git(src, "rev-parse", "HEAD").decode().strip() == DIST
    assert git(src, "rev-parse", "HEAD^{tree}").decode().strip() == TREE
    assert git(src, "show", "-s", "--format=%s", "HEAD").decode().strip() == "Build " + SOURCE
    assert not work.exists() and not archive.exists()
    work.mkdir()
    entries = git(src, "ls-tree", "-r", "-z", "HEAD").split(b"\x00")
    assert entries.pop() == b"" and len(entries) == FILES
    manifest = {}
    for item in entries:
        head, path = item.split(b"\t", 1)
        mode, kind, git_oid = head.decode().split(" ")
        name = path.decode("utf-8")
        assert mode == "100644" and kind == "blob" and safe_rel(name) and name not in manifest
        src_file = src / name
        assert src_file.is_file() and not src_file.is_symlink()
        data = src_file.read_bytes()
        assert blob_id(data) == git_oid
        dst = work / "site" / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_bytes(data)
        manifest[name] = dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest(), git_blob=git_oid)
    for name in ("run_offline.py", "Start-Windows.cmd", "README.md"):
        shutil.copyfile(HERE / name, work / name)
    (work / "offline-manifest.json").write_text(json.dumps(dict(schema=1, version=VERSION, source=SOURCE,
        dist=DIST, tree=TREE, assets=manifest),sort_keys=True,indent=2)+"\n")
    assert len(verify(work)) == FILES
    with ZipFile(archive,"w",compression=ZIP_DEFLATED,compresslevel=9) as out:
        for p in sorted(work.rglob("*")):
            if not p.is_file(): continue
            info = ZipInfo("Sandspiel-v295-Offline/" + p.relative_to(work).as_posix(), (2026,12,22,0,0,0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            out.writestr(info,p.read_bytes(),compress_type=ZIP_DEFLATED,compresslevel=9)
    raw = archive.read_bytes()
    print("OFFLINE_PACKAGE " + json.dumps(dict(version=VERSION,source=SOURCE,dist=DIST,files=FILES,
         archive=archive.name,bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest()),sort_keys=True))

if __name__ == "__main__":
    p=argparse.ArgumentParser()
    p.add_argument("src",type=Path);p.add_argument("work",type=Path);p.add_argument("archive",type=Path)
    a=p.parse_args()
    pack(a.src.resolve(),a.work.resolve(),a.archive.resolve())
