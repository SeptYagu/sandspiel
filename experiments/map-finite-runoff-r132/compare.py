from pathlib import Path
from hashlib import sha256
import json,os,sys
BASE="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES={"r300-s":(300,0),"r300-u":(300,10),"r450-a":(450,20),"r450-u":(450,10)}
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600
h=lambda b:sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def auth(d,lock):
 m={}
 for l in (d/"evidence.sha256").read_text().splitlines():
    sha,k=l.split("  ",1);f=d/k
    assert f.resolve().is_relative_to(d.resolve()) and not f.is_symlink() and ".." not in Path(k).parts and f not in m
    assert h(f.read_bytes())==sha;m[f]=sha
 assert set(m)=={p for p in d.rglob("*") if p.is_file() and p.name!="evidence.sha256"}
 src=(d/"source").read_text().splitlines();assert len(src)==3 and src[0]==os.environ["GITHUB_SHA"] and src[2]==BASE
 if lock:assert h((d/"Cargo.lock").read_bytes())==LOCK and (d/"rustc.txt").read_text().strip()=="rustc 1.100.1 (20ddd0171 2026-11-25)"
 return src,h((d/"evidence.sha256").read_bytes())
src,geom=auth(D/"r132-geometry",True)
geo=read(D/"r132-geometry"/"geometry.json")
assert geo["status"]=="R132_GEOMETRY_ADMITS_NATIVE_RUNOFF" and len(geo["rows"])==48 and len(geo["fresh"])==24
guard=read(D/"r132-geometry"/"guard.json")
assert guard["closed"]==[3,0] and guard["bothChannels"]==[[1,0],[0,1]] and guard["trappedInPlace"] is True
def parse(d,label,arm,n,day):
  s,receipt=auth(d,True);assert src==s
  r=read(d/"native.json");m=r["opening"];assert m==read(d/"open.json")
  assert r["arm"]==arm==m["arm"] and label==r["case"]==m["label"]
  assert m["n"]==n and m["openingTick"]==day*T
  budget=[m["W"],m["N"]]; start=m["openingTick"]; day=r["days"]; assert len(day)==15
  assert all(x["normalAges"] and x["budget"]==budget and [sum(x["water"]),sum(x["mineral"])]==budget
   and x["tick"]==start+i*T and x["day"]==i for i,x in enumerate(day))
  assert len(r["openingSeeds"])==m["Seed"]
  traced={a[0] for a in r["actualG1"]};assert len(traced)==len(r["actualG1"])
  assert set(r["sameRootEdible12"])<=set(r["actualRooted4"])<=traced
  e=r["early"];assert e["tick"]==start+2400 and len(e["passes"])==2
  passes=e["passes"]; net=[a-b for a,b in passes]
  assert all(a>=0 and b>=0 for a,b in passes)
  start7,tail=day[7],day[-1]
  end=lambda k:sum(x[k] for x in day[7:15])
  late=[x-y for x,y in zip(tail["meals"],start7["meals"])]
  first=[x-y for x,y in zip(start7["meals"],day[0]["meals"])]
  assert all(x>=0 for x in late+first) and day[0]["liquid"]==m["Water"]
  return m,receipt,dict(passes=passes,net=net,receiverDay7=start7["receiver"],receiverDay14=tail["receiver"],
    actualRoot4=len(r["actualRooted4"]),sameEdibleRoot12=len(r["sameRootEdible12"]),trueSeeds=tail["directSeeds"],
    lateActualMeals=late,firstActualMeals=first,lateLeaves=end("edibleLeaves"),lateFungi=end("fungi"),lateMites=end("mites"),
    trueMiteChildren=tail["actualMiteOffspring"],trueFungiChildren=tail["actualFungiOffspring"])
good=lambda b,c:c>=b-1 or 5*c>=4*b
assert {p.name for p in D.iterdir()}=={"r132-geometry"}|{f"r132-{c}-{a}" for c in CASES for a in ("stock","runoff")}
matched=[]
for label,(n,d) in CASES.items():
 base,pa,S=parse(D/f"r132-{label}-stock",label,"stock",n,d)
 cand,pb,R=parse(D/f"r132-{label}-runoff",label,"runoff",n,d)
 other={"arm","ShaCells"}
 assert {k:v for k,v in base.items() if k not in other}=={k:v for k,v in cand.items() if k not in other}
 assert base["ShaCells"]!=cand["ShaCells"]
 assert cand["candidateOpening"]["geom"]["water"]==cand["Water"]
 early=all(a>=8 and a-b>=4 for a,b in zip(R["net"],S["net"]))
 retained=10*R["receiverDay7"][1]>=cand["candidateOpening"]["geom"]["tailW"]
 measures=("actualRoot4","sameEdibleRoot12","trueSeeds","lateLeaves","lateFungi","lateMites","trueMiteChildren","trueFungiChildren")
 harms=[x for x in measures if not good(S[x],R[x])]
 for term in ("lateActualMeals","firstActualMeals"):
    harms += [term+"#"+str(i) for i,(a,b) in enumerate(zip(S[term],R[term])) if not good(a,b)]
 matched.append(dict(case=label,n=n,stock=S,candidate=R,downhill=early,retained=retained,harms=harms,
    day12gain=R["sameEdibleRoot12"]>S["sameEdibleRoot12"],openingSignature=cand["candidateOpening"],native=[pa,pb]))
flow=[x for x in matched if x["downhill"]]
wins=[x for x in matched if x["retained"] and x["downhill"] and x["day12gain"] and not x["harms"]]
ok=len(flow)>=3 and {x["n"] for x in flow}=={300,450} and {x["n"] for x in wins}=={300,450} and all(x["retained"] and not x["harms"] for x in matched)
status="R132_RUNOFF_ADMIT_INDEPENDENT_LONG_CONFIRMATION" if ok else "R132_RUNOFF_REJECTED_NO_QUALIFIED_FIELD_GAIN"
O.write_text(json.dumps(dict(status=status,geo=geom,source=src,matched=matched),sort_keys=True,indent=2)+"\n")
print(status);sys.exit(0 if ok else 2)

