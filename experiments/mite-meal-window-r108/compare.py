import hashlib,json,os,re,statistics,sys
from pathlib import Path
DAY=9600; END=28
CASES=["mites100-spring","mites100-summer","mites100-autumn","mites100-winter","wild300-grass","wild450-wet"]
ARMS=("off","on")
HEX=re.compile(r"[0-9a-f]{64}")
def event(a,w,h):
    i,j,k=a["position"],a["eaten_from"],a["room"]
    assert all(type(p) is int and 0<=p<w*h for p in (i,j,k)) and len({i,j})==len({i,k})==2
    for p in [j,k]:
       assert 0<max(abs(i//h-p//h),abs(i%h-p%h))<=1
    assert a["after_e"]>=72 and 0<a["after_e"]-a["before_e"]<=30
    assert 1<=a["after_w"]<=6 and 1<=a["after_n"]<=14 and 0<=a["before_w"]<=6 and 0<=a["before_n"]<=14
    key=a["stamp"];phase=DAY//8
    assert (a["tick"]%phase)==((key-1)*37*8)%phase
    assert key==((a["birth_tick"]//phase)%(2**16-1))+1
    assert a["birth_tick"]<=a["tick"] and (a["tick"]//phase-a["birth_tick"]//phase)>=2
def note(log,key):
    assert log.count("test result: ok. 1 passed; 0 failed;")==1
    s,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?"+key+r" (\{[^\n]+\})$",log)
    return json.loads(s)
def out(d,path):
    text=json.dumps(d,sort_keys=True,indent=2)+"\n"
    Path(path).write_text(text);print(json.dumps(d,sort_keys=True))
if sys.argv[1]=="guard":
    g=note(Path(sys.argv[2]).read_text(),"R108_GUARD")
    assert g["stockOnly"] is True and g["newBiologicalRule"] is False
    names=["normal","offphase","young","hungry","dry","no_cell"]
    assert [q["case"] for q in g["cases"]]==names
    for i,c in enumerate(g["cases"]):
      a=c["measurement"]
      assert c["parity"] is True and c["stockRealBroods"]==0
      assert a["lines"]==[[1,1,1,1,1],[1,1,0,0,0],[1,0,0,0,0],[1,1,1,0,0],[1,1,1,0,0],[1,1,1,1,0]][i],c
      if i==0:
         row,=a["rows"];assert row==a["first"]
         event(row,a["width"],a["height"])
      else: assert not a["rows"] and a["first"] is None
    out(g,sys.argv[3]);sys.exit(0)

w=Path(sys.argv[1]); head=os.environ["GITHUB_SHA"]
sha=lambda b:hashlib.sha256(b).hexdigest()
pairs={f"r108-{c}-{a}" for c in CASES for a in ARMS}
assert {p.name for p in w.iterdir()}==pairs|{"r108-guard"}
def validate(d):
   m={}
   for line in (d/"evidence.sha256").read_text().splitlines():
      h,k=line.split("  ./",1)
      assert "/" not in k and k not in m and h==sha((d/k).read_bytes())
      m[k]=h
   assert set(m)=={p.name for p in d.iterdir() if p.is_file()}-{"evidence.sha256"}
   src=(d/"source").read_text().splitlines()
   assert src[0]==head and src[2]=="0127a0eb063280737daaf1e87a01fd62d4c0063a"
   return src[:3]
anchor=validate(w/"r108-guard")
g=json.loads((w/"r108-guard/guard.json").read_text())
assert g["cases"][0]["measurement"]["lines"]==[1,1,1,1,1]
def view(case,arm):
    folder=w/f"r108-{case}-{arm}"
    assert validate(folder)==anchor
    b=note((folder/"native.log").read_text(),"R108_CASE")
    o=json.loads((folder/"events.json").read_text())
    assert (b["case"],b["arm"],b["originalNormal"],o["enabled"])==(case,arm,True,arm=="on")
    assert [v["d"] for v in b["days"]]==list(range(END+1))
    assert all(r["wn"]==b["initialWN"] and HEX.fullmatch(r["state"]) for r in b["days"])
    roster=b["roster"]; rows=o["rows"]
    if case.startswith("mites100-"):
        assert len({r["owner"] for r in roster})==len(roster)==100
        assert all(r["trueBirthTick"]==b["start"] and b["start"]<=r["end"][0]<=b["start"]+8*DAY for r in roster)
        kids=set()
        for r in roster:
          for child,t in r["realDirectChildren"]:
             assert child not in kids and child>r["owner"] and r["trueBirthTick"]<=t<=r["end"][0]
             kids.add(child)
        assert len(kids)<=b["days"][-1]["newMite"]
        assert (o["width"],o["height"])==(501,19)
    else:
        assert not roster
        m=json.loads((folder/"layout.json").read_text());b["layout"]=m
        season="spring" if case=="wild300-grass" else "autumn"
        assert m["startSeason"]==season and m["openingTicks"]==b["start"]
        assert m["label"]==case and m["size"]==o["width"]==o["height"]
        assert [m["W"],m["N"]]==b["initialWN"] and m["S"]>0 and HEX.fullmatch(m["cells"]) and HEX.fullmatch(m["heat"])
    counts=o["lines"]
    assert len(counts)==5 and min(counts)>=0 and counts==sorted(counts,reverse=True)
    assert counts[4]==len(rows)
    if arm=="off":assert not any(counts) and not rows
    assert o["first"]==(rows[0] if rows else None)
    assert sorted({q["owner"] for q in rows})==o["distinctOwners"]
    assert sorted({q["owner"] for q in rows if q["founder"]})==o["distinctOriginalOwners"]
    if roster:
       auth={r["owner"] for r in roster}
       assert {q["owner"] for q in rows if q["founder"]}<=auth
    else: assert not o["distinctOriginalOwners"]
    previous=b["start"]
    for q in rows:
       assert previous<=q["tick"]<=b["start"]+END*DAY; previous=q["tick"]
       event(q,o["width"],o["height"])
    return b,o
rows=[]
for c in CASES:
   (a,k),(b,o)=[view(c,arm) for arm in ARMS]
   # Only the trace arm name is removed; exact raw digests, parents, births, resource stock and daily snapshots must coincide.
   a.pop("arm");b.pop("arm");assert a==b
   ff=b["roster"]; direct=sum(len(r["realDirectChildren"]) for r in ff)
   late=b["days"][-1]
   e=[r["end"][0]-r["trueBirthTick"] for r in ff]
   hit=o["lines"][-1]
   rows.append(dict(case=c,stockPhysicalAndLineageParity=True,originalNormalFounders=len(ff),
       lifetimeTrueDirectOriginalMiteOffspring=direct if ff else None,
       medianOriginalMiteLifespan=statistics.median(e)/DAY if ff else None,
       actualAllProgenyMite=late["newMite"],actualPlantSeedBirths=late["newGrassSeed"],
       legitimateButStockDiscardedMealWindows=hit,observedRealFoodStages=o["lines"],
       distinctAdultOwners=len(o["distinctOwners"]),distinctOriginalMiteOwners=len(o["distinctOriginalOwners"]),
       stockWildRepeatedEnoughToTest=(hit>=max(5,(late["newMite"]+9)//10)) if not ff else None))
both_wild=all(q["stockWildRepeatedEnoughToTest"] is True for q in rows if q["case"].startswith("wild"))
many_originals=sum(q["distinctOriginalMiteOwners"]>=5 for q in rows if q["originalNormalFounders"]==100)>=2
out(dict(classification="R108_COMMON_ACTUAL_MEAL_WINDOW_FEASIBILITY" if both_wild and many_originals else "R108_NO_REPEATABLE_WINDOW_SCOPE",
   stockModelUnchanged=True,neverObservedCounterfactualBirths=True,notEcologicalGainOrRelease=True,
   noNewSpeciesOrInitialMiteReplacement=True,allSixObserverParity=True,rows=rows),sys.argv[2])
