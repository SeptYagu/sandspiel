"""Stock v267 evidence. Measured later edibility is association, not causation."""
from hashlib import sha256
from pathlib import Path
import json,os,re,sys
SHA=os.environ["GITHUB_SHA"]
PARENT="5e62d7b3daf299836c3140e0040eff2e1e09ad19"; DAY=9600
SEEDS={"h1":"world02-closed-shelves-holdout-01","h2":"world02-closed-shelves-holdout-02",
       "f1":"world02-fertile-fresh-01","f2":"world02-fertile-fresh-02"}
ARCH=json.loads(Path(__file__).with_name("archived-v1.json").read_text())
def items(p,tag,n):
    out=[json.loads(s[len(tag)+1:]) for s in p.read_text().splitlines() if s.startswith(tag+" ")]
    assert len(out)==n,(p,tag,len(out))
    return out
def digest(a):
    return sha256(json.dumps(a,sort_keys=True,separators=(",",":")).encode()).hexdigest()
def load(root,n,k):
    d=root/f"root-delivery-{n}-{k}"; seed=SEEDS[k]; ref=ARCH["rows"][f"{n}:{seed}"]
    m=(d/"meta.txt").read_text().splitlines()
    assert m[:4]==[SHA,PARENT,str(n),k] and len(m)==8
    assert re.fullmatch(r"[0-9a-f]{64}  crate/Cargo.lock",m[4])
    z,=items(d/"setup.log","ROOTDEL_SETUP",1)
    assert (z["size"],z["seed"],z["short"],z["cells"],z["heat"],z["rngSeed"])==(n,seed,k,ref["cells"],ref["heat"],ref["rngSeed"])
    assert re.search(r"^test result: ok\. 2 passed; 0 failed;",(d/"micro.log").read_text(),re.M)
    out={}; states={}
    for arm in (("on","off") if k=="h1" else ("on",)):
        p=d/f"{arm}.log"
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",p.read_text(),re.M)
        rows=items(p,"ROOTDEL_DAY",36)
        assert [v["day"] for v in rows]==list(range(36))
        assert all(v["tick"]==v["day"]*DAY and (v["water"],v["mineral"])==(z["water"],z["mineral"]) for v in rows)
        assert digest(rows)==ref["daily"],(n,k,arm,"archived stock ecological trajectory changed")
        obs,=items(p,"ROOTDEL_OUTCOMES",1)
        if arm=="on":out.update(daily=rows,owners=obs)
        else:assert obs==[]
        h=(d/f"{arm}.state-sha").read_text().split()
        assert len(h)==2 and h[1]=="-" and re.fullmatch("[0-9a-f]{64}",h[0])
        states[arm]=h[0]
    if k=="h1":assert states["on"]==states["off"],"observer final-state or RNG mismatch"
    O=out["owners"]
    assert len({r["owner"] for r in O})==len(O)
    for r in O:
        at=r["at"]; f=r["flow"]; end=r["outcome"]
        assert 0<=at<n*n and 0<=r["germinated"]<=r["tick"] and 15*DAY<=r["tick"]<=28*DAY
        assert r["tick"]%8==0 and r["due"]==r["tick"]+7*DAY==end["tick"]
        assert 35<=r["light"]<=100 and 3<=r["temperature"]<=42
        assert (not end["edible"] or end["rooted"]) and (not end["rooted"] or end["alive"])
        assert end["alive"]==(end["death"] is None)
        if f:
            assert at%n+3<n and (f["mid"],f["donor"])==(at+2,at+3)
            assert 2<=f["donor_before"]<=6 and f["donor_before"]==f["donor_after"]+1
            if f["take"]:assert f["take"]["after"]==f["take"]["before"]+1
        if r["fed"]:
            assert r["isolated"] and r["only_mid"] and r["path_retained"] and not r["no_source"]
            assert f and f["take"] and r["tissue_before_photo"]==1
            t=f["take"]
            assert (t["owner"],t["at"],t["via"],t["before"],t["after"])==(r["owner"],at,at+1,0,1)
            assert ((r["tissue_after_photo"]==0 and r["gain"]==24) or (r["tissue_after_photo"]==1 and 1<=r["gain"]<=8))
        if r["surplus_missed"]:
            assert not r["fed"] and r["isolated"] and r["no_source"] and r["path_retained"] and r["tissue_before_photo"]==0
            assert r["donor_remaining"]>=2 and f and f["donor_before"]>=3 and f["take"] and f["take"]["owner"]!=r["owner"]
    return dict(size=n,case=k,setup=z,states=states,tools=m[4:],**out)
def main():
    raw,out=map(Path,sys.argv[1:])
    worlds=[];scopes=[];tools=None
    for n in (300,450):
        group=[]
        for k in SEEDS:
            r=load(raw,n,k)
            if tools is None:tools=r["tools"]
            assert tools==r["tools"]
            group.append(r);worlds.append(r)
            a=r["owners"]
            print(n,k,"eligible",len(a),"traced",sum(q["flow"] is not None for q in a),"same-owner energy",sum(q["fed"] for q in a),
                  "same-owner edible +7",sum(q["fed"] and q["outcome"]["edible"] for q in a),
                  "unfed edible +7 association",sum(not q["fed"] and q["outcome"]["edible"] for q in a),
                  "surplus served another",sum(q["surplus_missed"] for q in a),"on/off",len(r["states"])==2)
        def spread(f):
            a=[sum(f(r) for r in q["owners"]) for q in group];return sum(a),sum(x>0 for x in a)
        total=sum(len(q["owners"]) for q in group)
        a,b=spread(lambda r:r["fed"])
        c,d=spread(lambda r:r["fed"] and r["outcome"]["edible"])
        e,f=spread(lambda r:r["surplus_missed"])
        scopes.append(dict(size=n,eligible=total,gain=a,gain_worlds=b,edible7=c,edible7_worlds=d,
            missed=e,missed_worlds=f,review_only=total>=20 and a>=5 and b>=2 and c>=2 and d>=2 and e>=5 and f>=2))
    sizes=[g["size"] for g in scopes if g["review_only"]]
    label="OBSERVED_STOCK_CHAIN_SCOPE_ONLY_REVIEW" if sizes else "VALID_NO_BROAD_UNMET_ROOT_DELIVERY_SIGNAL"
    print("RECEIPT_CLASS="+label)
    out.write_text(json.dumps(dict(label=label,review_sizes=sizes,scopes=scopes,worlds=worlds,tools=tools),indent=2)+"\n")
    return 0 if sizes else 3
if __name__=="__main__":sys.exit(main())

