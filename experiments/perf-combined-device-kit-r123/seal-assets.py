from pathlib import Path
import hashlib, json, re, subprocess, sys
root=Path(sys.argv[1]);repo=Path(sys.argv[2]);proof=Path(sys.argv[3])
sha=lambda b:hashlib.sha256(b).hexdigest()
def rows(path):
    out={}
    for p in path.rglob("*"):
        ident=p.relative_to(path).as_posix()
        assert not p.is_symlink() and not any(k.startswith(".") for k in p.relative_to(path).parts)
        if p.is_file():
            b=p.read_bytes()
            out[ident]={"bytes":len(b),"sha256":sha(b)}
    return out
stock=rows(root/"v296-stock")
candidate=rows(root/"combined-engine-probe")
assert len(stock)==55 and len(candidate)==55
expected=subprocess.run(["git","-C",str(repo),"ls-tree","-r","--full-tree","HEAD"],capture_output=True,check=True).stdout.decode()
assert set(a.split("\t")[1] for a in expected.splitlines())==set(stock)
for x in expected.splitlines():
    hdr,name=x.split("\t")
    _,tag,oid=hdr.split()
    p=root/"v296-stock"/name
    assert tag=="blob" and subprocess.run(["git","hash-object",str(p)],check=True,capture_output=True).stdout.decode().strip()==oid
versions={"stock":"788618dc47eff10ae3ad34395cfde6d46741b5ac","candidate":"R123-HARDWARE-PREVIEW-NOT-RELEASE"}
assert (root/"v296-stock/build-commit.txt").read_text().strip()==versions["stock"]
assert re.fullmatch(r"R123-HARDWARE-PREVIEW-NOT-RELEASE [0-9a-f]{40}",(root/"combined-engine-probe/build-commit.txt").read_text().strip())
stock_wasm,=[p for p in stock if p.endswith(".module.wasm")]
new_wasm,=[p for p in candidate if p.endswith(".module.wasm")]
assert stock[stock_wasm]["sha256"]=="285e6e6eca46002e9aedc255a01440cca39a19775d4254cb5d9ce08dacfc684c"
assert candidate[new_wasm]["sha256"]=="cc7ce639338264a445126f5a75dc039d04448c943658fb05ca5ed1a25fb4d675"
assert all(not p.endswith(".map") for p in candidate)
r=dict(onlyPreparedForApprovedHardware=True,actualHardwareRan=False,publication=False,versions=versions,
    exactPriorPublishedSource="788618dc47eff10ae3ad34395cfde6d46741b5ac",exactPriorDistributedTree="0764cfaa4727a269f886bb5596ca53af269c63d0",
    exactPriorTestedR121b="b8780aabee3443fb0fc7d2bead3120ae08fc6d76",
    exactPriorWasmComparedRun=51143961323,permittedApprovalForOldKitDoesNotCoverCombined=True,candidateHardwareStatus="NOT RUN",
    stockWasm=stock_wasm,candidateWasm=new_wasm,stock=stock,candidate=candidate)
out=json.dumps(r,indent=2,sort_keys=True)+"\n"
(root/"assets.json").write_text(out)
(proof/"assets.json").write_text(out)
print(json.dumps({"stockPaths":len(stock),"candidatePaths":len(candidate),"stockWasm":stock[stock_wasm]["sha256"],
                  "candidateWasm":candidate[new_wasm]["sha256"],"hardware":"NOT RUN"},sort_keys=True))

