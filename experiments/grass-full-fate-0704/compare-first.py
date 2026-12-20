"""Exact R22b stock replay and first 2 ecology pass footprint join; no gameplay candidate."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json,os,re,runpy,sys
ROOT=Path(__file__).parent
C=runpy.run_path(str(ROOT/"classify.py"))
R=json.loads((ROOT/"archived-r22-meadow.json").read_text())
SOIL={"Soil","Organic"}
PLANT="Plant"
def read_state(p):
    x=p.read_text().split()
    assert len(x)==2 and x[1]=="-" and re.fullmatch(r"[a-f0-9]{64}",x[0])
    return x[0]
def source_release(r):
    # Native R22 wrapper validates exact recorded family/daily appearance.
    return {x["child"]["owner"]:x for x in r["rows"] if x["generation"]==2 and x["child"]}
def classify(b,s):
    at=b["child"]["at"]
    true_p=next((x for x in s["tissues"] if x["at"]==at),None)
    if true_p is None:return "offspring_moved_or_already_absent"
    if b["route"]=="parked":
        h=s["original_host"]
        if h["kind"]!=PLANT or h["owner"]!=b["host"]["owner"]:return "parked_original_host_missing_or_replaced"
        if s["host_rooted"] is False:
            if s["original_bed"]["kind"] not in SOIL:return "parked_host_present_bed_no_longer_root_material"
            return "parked_host_present_but_no_root_unresolved"
        return "parked_other_support_unresolved"
    if s["original_bed"]["kind"] not in SOIL:
        if b["bed_movable_at_commit"]:return "direct_bed_lost_movable_at_commit"
        return "direct_bed_lost_not_movable_at_commit"
    return "direct_original_bed_cell_still_root_material"
def load(root,k):
    r=C["load"](root,k); d=root/f"grass-full-fate-{k}"; n=int(k[1:4])
    arc=R["worlds"].get(k)
    if arc:
        assert C["dg"](r["rows"])==arc["fates"]
        assert all(v==arc["state"] for v in r["states"].values())
        assert all(x==arc["expected"] for x in r["expected_direct_emissions"].values())
    assert re.search(r"^test result: ok\. 1 passed; 0 failed;",(d/"first-micro.log").read_text(),re.M)
    log=d/"on.log"
    count,=C["items"](log,"GFR_FIRST_COUNT",1)
    facts=C["items"](log,"GFR_FIRST",count)
    actual=source_release(r)
    assert len(facts)==len({b["id"] for b in facts})==len(actual)
    assert {b["id"] for b in facts}==set(actual)
    if "off" in r["states"]:assert C["items"](d/"off.log","GFR_FIRST_COUNT",1)==[0]
    causes=Counter();routes=Counter();early=Counter();med=[]
    end=r["headers"]["on"]["end"]
    for b in facts:
        g=actual[b["id"]];ch=g["child"];die=ch["end"]
        assert (g["seed"],g["mother"],ch["birth"])==(b["seed"],b["mother"],b["tick"])
        assert b["child"]["kind"]==PLANT and b["child"]["owner"]==b["id"]
        assert b["bed"]["kind"] in SOIL and b["bed"]["at"]==b["child"]["at"]+(2 if b["route"]=="parked" else 1)
        assert b["route"] in ("parked","direct")
        if b["route"]=="parked":assert b["host"]["kind"]==PLANT and b["host"]["owner"] is not None
        else:assert b["host"] is None
        routes[b["route"]]+=1
        offsets=[x for x in (8,16) if b["tick"]+x<=end]
        assert [s["tick_offset"] for s in b["passes"]]==offsets
        for s in b["passes"]:
            assert s["tick"]==b["tick"]+s["tick_offset"] and s["expected_parts"]==len(s["tissues"])
            assert s["living"]==bool(s["tissues"])
            if s["skipped_empty_pass"]:assert not s["living"]
            if not s["living"]:assert s["prior_outcome"]==die
        if die and die[1]=="Detached" and die[0]-b["tick"] in (8,16):
            s=next(x for x in b["passes"] if x["tick"]==die[0])
            assert s["living"] and s["tissues"] and not any(v["rooted"] for v in s["tissues"])
            bucket=classify(b,s)
            assert bucket!="direct_original_bed_cell_still_root_material", (k,b["id"],"stock graph contradicts physical immediate contact")
            causes[bucket]+=1;early[f"{b['route']}_{s['tick_offset']}"]+=1
            med.append(dict(id=b["id"],birth=b["tick"],death=die[0],cause=bucket))
    return dict(label=k,n=n,germinated=len(facts),routes=routes,early=early,buckets=causes,
        witnesses=med,source_r22=arc,proof_states=r["states"],observations=facts)
def main():
    root,output=map(Path,sys.argv[1:])
    worlds=[load(root,k) for k in ("m300-h1","m300-f1","m450-h1","m450-f1")]
    scopes={}
    solid={"parked_original_host_missing_or_replaced","parked_host_present_bed_no_longer_root_material",
           "direct_bed_lost_movable_at_commit","direct_bed_lost_not_movable_at_commit"}
    for n in (300,450):
        pairs=[w for w in worlds if w["n"]==n]
        total=sum(sum(w["buckets"].values()) for w in pairs)
        choices=sorted(b for b in solid if total>=20 and all(
            w["buckets"][b]>=6 and 5*w["buckets"][b]>=3*sum(w["buckets"].values()) for w in pairs))
        scopes[n]=dict(total=total,review_only=choices)
    for w in worlds:print(w["label"],"real G2",w["germinated"],"routes",dict(w["routes"]),
                          "loss at next 8/16",dict(w["early"]),"footprint transitions",dict(w["buckets"]))
    print("SCOPE_REVIEW",scopes)
    label="VALID_STOCK_IMMEDIATE_SUPPORT_TRANSITION_REPEAT_REVIEW_ONLY" if any(v["review_only"] for v in scopes.values()) else "VALID_STOCK_NO_REPLICATED_SINGLE_IMMEDIATE_SUPPORT_TRANSITION"
    print("RECEIPT_CLASS="+label)
    output.write_text(json.dumps(dict(label=label,scopes=scopes,worlds=worlds),indent=2)+"\n")
    return 0 if any(v["review_only"] for v in scopes.values()) else 3
if __name__=="__main__":sys.exit(main())

