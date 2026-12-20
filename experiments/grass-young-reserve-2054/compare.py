import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

P = "5e62d7b3daf299836c3140e0040eff2e1e09ad19"
D = 9600
CASES = ["f0-20", "f0-21", "m300-h1", "m300-n2", "m450-h1", "m450-n2"]
LOCK = json.loads(Path(__file__).with_name("archived-meadow.json").read_text())["reserve_inputs"]


def hash256(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def marker(path, key, size):
    all_rows = [
        json.loads(line[len(key) + 1:])
        for line in path.read_text().splitlines() if line.startswith(key + " ")
    ]
    assert len(all_rows) == size, (path.name, key, size, len(all_rows))
    return all_rows


def verify_archive(path, wanted):
    seen = set()
    for line in (path / "evidence.sha256").read_text().splitlines():
        digest, file = line.split("  ", 1)
        assert file in wanted and file not in seen and hash256(path / file) == digest
        seen.add(file)
    assert seen == wanted
    assert {p.name for p in path.iterdir()} == wanted | {"evidence.sha256"}


def run_case(base, case, head, lock):
    verify_archive(base, {"meta.txt", "setup.log", "stock-0.log", "stock-1.log", "end.sha256"})
    assert (base / "meta.txt").read_text().splitlines() == [head, P, case, lock]
    if case.startswith("m"):
        assert marker(base / "setup.log", "GRF_MAP_SETUP", 1) == [LOCK[case]["setup"]]
    else:
        assert (base / "setup.log").read_text() == f"frozen ordinary native founders {case}\n"
    d = (base / "end.sha256").read_text().splitlines()
    assert len(d) == 2 and re.fullmatch(r"[0-9a-f]{64}", d[0]) and d[0] == d[1]
    p0, p1 = (base / "stock-0.log", base / "stock-1.log")
    assert all("test result: ok. 1 passed; 0 failed;" in x.read_text() for x in (p0, p1))
    a, b = (marker(f, "R39_STATE", 15) for f in (p0, p1))
    assert a == b
    t0 = LOCK[case]["start"]
    W, N = LOCK[case]["water"], LOCK[case]["mineral"]
    assert a[0]["extra"]["resources"][11] == (100 if case.startswith("f0") else 0)
    for j, r in enumerate(a):
        assert r["day"] == j and r["tick"] == t0 + j * D
        assert (r["extra"]["rng"] is not None and r["extra"]["weather"] is not None)
        assert r["extra"]["resources"][25:27] == [W, N]
        assert sum(r["extra"]["compartments"]) == W
    off, on = (marker(f, "R39_CENSUS", 1)[0] for f in (p0, p1))
    assert off["horizontal_signed_events"] == [0, 0]
    assert len(on["horizontal_signed_events"]) == 2 and all(v >= 0 for v in on["horizontal_signed_events"])
    assert len(off["rows"]) == len(on["rows"])
    cases = []
    for x, y in zip(off["rows"], on["rows"]):
        main = {"id", "birth", "seed", "mother", "fate", "alive_at_age7"}
        assert {k: x[k] for k in main} == {k: y[k] for k in main}
        assert len({y["id"], y["seed"], y["mother"]}) == 3 and t0 <= y["birth"] <= t0+7*D
        assert y["alive_at_age7"] == (y["fate"] is None or y["fate"][0] > y["birth"]+7*D)
        assert [x[k] for k in ("first", "incoming", "outgoing", "in_events", "out_events", "other_ids", "parent_contact")] == [None,0,0,0,0,None,None]
        e, v = (y["incoming"], y["outgoing"])
        assert y["in_events"] <= e <= 25*y["in_events"]
        assert y["out_events"] <= v <= 25*y["out_events"]
        assert (y["first"] is None) == ((e+v)==0)
        if y["first"] is None:
            assert y["other_ids"] is None and y["parent_contact"] is None
        else:
            assert y["birth"] <= y["first"] < y["birth"]+D
            assert y["other_ids"] and y["id"] not in y["other_ids"]
            assert len(y["other_ids"]) == len(set(y["other_ids"]))
            assert set(y["parent_contact"]) <= {y["mother"]} & set(y["other_ids"])
        cases.append(y)
    assert len({y["id"] for y in cases}) == len(cases) == len({y["seed"] for y in cases})
    affected = [z for z in cases if z["outgoing"] >= 12 and z["outgoing"]-z["incoming"] >= 8]
    n = len(cases)
    return dict(case=case, exact_state=d[0], mature_neighbor_interaction=sum(z["first"] is not None for z in cases),
       all_horiz_signed=on["horizontal_signed_events"], cohort=n, materially_net_drained=len(affected),
       energy_in=sum(z["incoming"] for z in cases), energy_out=sum(z["outgoing"] for z in cases),
       in_events=sum(z["in_events"] for z in cases), out_events=sum(z["out_events"] for z in cases),
       recorded_mother_interaction=sum(bool(z["parent_contact"]) for z in cases),
       passed_exposure=n>=20 and len(affected)>=6 and 100*len(affected)>=15*n,
       conditioned_age7=dict(affected=sum(z["alive_at_age7"] for z in affected),
        not_affected=sum(z["alive_at_age7"] for z in cases if z not in affected)),
       settled_fates=dict(Counter(z["fate"][1] if z["fate"] else "living_at_end" for z in cases)),
       raw_rows=cases)


def main(path, out, sha):
    assert re.fullmatch(r"[0-9a-f]{40}", sha)
    assert {p.name for p in path.iterdir()} == {"young-reserve-guard"}|{"young-reserve-"+c for c in CASES}
    guard = path / "young-reserve-guard"
    verify_archive(guard, {"micro.log", "meta.txt"})
    m = (guard / "meta.txt").read_text().splitlines()
    assert m[:2] == [sha, P] and len(m) == 3 and re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock", m[2])
    assert marker(guard/"micro.log", "R39_MICRO", 1) == [dict(horizontal_signed=[8,-8],vertical=8,detected=[1,1],stock_WN_RNG=True,
       native_germinated_donor_out_in=[8,8],no_direct_bed_not_counted=True)]
    reports = [run_case(path/("young-reserve-"+c),c,sha,m[2]) for c in CASES]
    enough = {n:any(q["case"].startswith(f"m{n}") and q["passed_exposure"] for q in reports) for n in (300,450)}
    label = "VALID_STOCK_EXPOSURE_BOTH_SIZES_ONLY" if all(enough.values()) else "VALID_STOCK_EXPOSURE_GATE_NOT_MET"
    for q in reports:
        print(q["case"],"true progeny",q["cohort"],"actual affected",q["materially_net_drained"],
              "received/sent E",q["energy_in"],q["energy_out"],"day7 association",q["conditioned_age7"])
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(label=label, head=sha, enough=enough, rows=reports),sort_keys=True,indent=2)+"\n")
    return 0 if all(enough.values()) else 3

if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3]))
