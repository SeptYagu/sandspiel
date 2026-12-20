"""Stock support causality screen, not a gameplay or release comparison."""
import json,re,runpy,sys
from collections import Counter
from pathlib import Path
L=Path(__file__).parent
A=runpy.run_path(str(L/"compare-first.py"))
C=A["C"]; ROOT={"Soil","Organic"}
CASES=[f"m{size}-{suffix}" for size in (300,450) for suffix in ("h1","f1","n1","n2")]
KNOWN={(300,"h1"):(45,15),(300,"f1"):(48,14),(450,"h1"):(78,36),(450,"f1"):(91,35)}
def here(pair,i):
    return next((p for p in pair if p is not None and p["at"]==i),None)
def kind_at(pair,i):
    x=here(pair,i)
    return x and x["kind"]
def owner_move(e,who):
    return e["op"]=="native_move" and any(a["owner"]==who and b["owner"]==who and a["at"]!=b["at"]
        for a in e["before"] if a for b in e["after"] if b)
def cause(b,w,death):
    o=b["bed"]["at"];under=b["lower"]["at"] if b["lower"] else None
    events=[e for e in w["events"] if e["tick"]<death or e["tick"]==death and e["phase"]!="ecology"]
    if any(owner_move(e,b["id"]) for e in events):return "same_owner_physically_moved"
    if b["route"]!="direct":return "parked_or_host_change_separate"
    s=next(p for p in b["passes"] if p["tick"]==death)
    if not any(x["at"]==b["child"]["at"] for x in s["tissues"]):return "owner_footprint_missing_unresolved"
    if s["original_bed"]["kind"] in ROOT:return "support_still_present_unresolved"
    if b["bed"]["kind"]!="Organic":return "non_litter_support_loss"
    relevant=[e for e in events if here(e["before"],o)]
    if not relevant:return "unobserved_support_loss"
    e=relevant[0]
    if e["op"]!="native_move":
        return "logged_in_place_support_rewrite" if kind_at(e["after"],o) not in ROOT else "prior_replacement_unresolved"
    (src,dst),(src2,dst2)=e["before"],e["after"]
    if src["at"]!=o:return "prior_incoming_move_unresolved"
    if src["kind"]!="Organic" or dst2["kind"]!="Organic" or (src["ra"],src["rb"])!=(dst2["ra"],dst2["rb"]):
        return "move_with_material_change"
    if dst["at"]!=under or e["phase"]!="particles" or dst["kind"] not in ("Empty","Fungus") or src2["kind"] in ROOT:
        return "other_supported_litter_movement"
    assert dst2["at"]==o+1 and e["swap"]
    openings=[p for p in events if p["seq"]<e["seq"] and here(p["before"],under)]
    if not openings:
        return "litter_falls_into_initial_opening" if b["lower"]["kind"] in ("Empty","Fungus") else "lower_opening_unresolved"
    p=openings[-1]
    if kind_at(p["before"],under) in ("Empty","Fungus") or kind_at(p["after"],under) not in ("Empty","Fungus"):
        return "lower_opening_unresolved"
    if p["op"]=="native_move" and p["before"][0]["at"]==under and p["before"][1]["at"] not in (o,b["child"]["at"]):
        return "true_lower_departure_then_litter_fall"
    return "logged_other_lower_opening_then_litter_fall"
def lane(root,k):
    v=A["load"](root,k); n=v["n"]; suf=k[5:]
    d=root/f"grass-full-fate-{k}"
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(d/"support-micro.log").read_text(),re.M)
    assert set(v["proof_states"])=={"on","off"}
    events_count,=C["items"](d/"on.log","GFS_SUPPORT_COUNT",1)
    allw=C["items"](d/"on.log","GFS_SUPPORT",events_count)
    assert C["items"](d/"off.log","GFS_SUPPORT_COUNT",1)==[0]
    by={x["id"]:x for x in allw};b0={x["id"]:x for x in v["observations"]}
    assert len(by)==events_count==v["germinated"] and set(by)==set(b0)
    if suf in ("h1","f1"): assert (len(by),len(v["witnesses"]))==KNOWN[n,suf]
    for i,w in by.items():
        b=b0[i]
        assert (w["birth"],w["child"],w["bed"],w["lower"],w["host"])==(
            b["tick"],b["child"]["at"],b["bed"]["at"],b["lower"]["at"] if b["lower"] else None,b["host"]["at"] if b["host"] else None)
        assert [t["at"] for t in w["end"]]==[t["tick"] for t in b["passes"]]
        for a,t in zip(w["end"],b["passes"]):
            assert (a["bed"]["at"],a["child"]["at"])==(w["bed"],w["child"])
            if not t["living"]:assert not a["living"] and a["outcome"]==t["prior_outcome"]
        seq=[e["seq"] for e in w["events"]];assert seq==sorted(set(seq))
        assert [e["tick"] for e in w["events"]]==sorted(e["tick"] for e in w["events"])
        for e in w["events"]:
            assert b["tick"]<=e["tick"]<=b["tick"]+16
            assert e["phase"] in ("wind","particles","ecology")
            assert e["op"] in ("native_move","particle_write","fungus_colonize_litter")
            assert all((a is None)==(d is None) and (a is None or a["at"]==d["at"]) for a,d in zip(e["before"],e["after"]))
    rows=[]
    for f in v["witnesses"]:
        i=f["id"];w=by[i]
        assert any(t["at"]==f["death"] and not t["living"] and t["outcome"]==[f["death"],"Detached"] for t in w["end"])
        rows.append(dict(f,id=i,mechanism=cause(b0[i],w,f["death"])))
    return {"case":k,"size":n,"fresh":suf.startswith("n"),"germinated":len(by),
        "early":len(rows),"bins":dict(Counter(r["mechanism"] for r in rows)),"witnesses":rows,
        "root_observations":v["observations"],"committed_events":allw}
def main():
    root,out=map(Path,sys.argv[1:]);worlds=[lane(root,k) for k in CASES]
    passed={}; SEEN=["true_lower_departure_then_litter_fall","logged_in_place_support_rewrite","same_owner_physically_moved"]
    for n in (300,450):
        valid=[]; grp=[w for w in worlds if w["size"]==n]
        for m in SEEN:
            total=sum(w["early"] for w in grp);count=sum(w["bins"].get(m,0) for w in grp)
            per=[w for w in grp if w["bins"].get(m,0)>=6 and 5*w["bins"].get(m,0)>=3*w["early"]]
            if total>=20 and 5*count>=3*total and len(per)>=2 and any(w["fresh"] for w in per):
                valid.append(m)
        passed[n]=valid
    common=sorted(set(passed[300])&set(passed[450]))
    label="VALID_REPEATED_ACTUAL_SUPPORT_MECHANISM_REVIEW_ONLY" if common else "VALID_NO_REPLICATED_PHYSICAL_SUPPORT_MECHANISM"
    print("RECEIPT_CLASS="+label,"size",passed,"common",common)
    for w in worlds:print(w["case"],"true G2",w["germinated"],"early",w["early"],"logged",w["bins"])
    out.write_text(json.dumps({"label":label,"scopes":passed,"both_sizes":common,"worlds":worlds},ensure_ascii=False,indent=2)+"\n")
    return 0 if common else 3
if __name__=="__main__":sys.exit(main())
