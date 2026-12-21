"""Opening morphology and native independent material/lineage witness comparator."""
import json,re,sys
from hashlib import sha256
from pathlib import Path
root=Path(sys.argv[1]);dest=Path(sys.argv[2]);geom=Path(sys.argv[3])
arms=("legacy","ridge","legacyMatched","ridgeMatched")
H=lambda b:sha256(b).hexdigest()
def marker(rows,name):return [json.loads(q.split(' ',1)[1]) for q in rows if q.startswith(name+" ")]
def read(c,arm):
 d=root/f"ridge-native-{c}-{arm}";rows=(d/"run.log").read_text().splitlines()
 f=json.loads((d/"layout/meta.json").read_bytes())
 assert H((d/"layout/cells.bin").read_bytes())==f["cells"] and H((d/"layout/heat.bin").read_bytes())==f["temperature"]
 o,=marker(rows,"RIDGE_NATIVE_OPEN")
 last,=marker(rows,"RIDGE_NATIVE_CLOSED")
 v=marker(rows,"RIDGE_NATIVE_DAY")
 assert (o["caseNumber"],o["arm"],last["caseNumber"],last["arm"])==(c,arm,c,arm)
 assert o["meta"]==f and o["nativeBudget"]==[f["stock"]["water"],f["stock"]["mineral"]]
 assert v[0]["budget"]==o["nativeBudget"] and len(v)==29
 assert f["season"]==("spring" if c<2 else "summer") and f["size"]==(300 if c%2==0 else 450)
 assert f["seed"]==f"wooded-ridge-heldout-20261221-0{c}"
 assert o["start"]==f["start"] and f["start"]==(0 if c<2 else 96000)
 assert last["end"]==f["start"]+28*9600 and re.fullmatch(r"[a-f0-9]{64}",last["finalState"])
 assert len(o["fundedSeeds"])==f["stock"]["grass"]+f["stock"]["tree"]
 assert len(o["fundedSeeds"])==len(set(o["fundedSeeds"]))
 prev=[0]*6
 for day,z in enumerate(v):
  assert (z["caseNumber"],z["arm"],z["day"],z["time"],z["budget"])==(c,arm,day,o["start"]+day*9600,o["nativeBudget"])
  assert sum(z["waterPhases"])==o["nativeBudget"][0]
  assert len(z["meals"])==6 and all(a<=b for a,b in zip(prev,z["meals"]))
  assert 0<=z["openingLivingRootedGrass"]<=z["openingGrassGerminated"]<=f["stock"]["grass"]
  assert 0<=z["openingLivingRootedTreesWithLeaves"]<=z["openingTreeGerminated"]<=f["stock"]["tree"]
  prev=z["meals"]
 return f,v
def lost(a,b,unit,pc):return a-b>=unit and (a-b)*100>pc*a
def harms(a,b):
 reasons=[]
 for week in range(4):
  lo=week*7;hi=lo+7
  if lost(sum(d["rootedFood"][1] for d in a[lo+1:hi+1]),sum(d["rootedFood"][1] for d in b[lo+1:hi+1]),10,25):
   reasons.append(["roof-rooted grass samples",week+1])
  for i,k in enumerate(("grass tissue","grass seed","tree leaf","tree seed","fungus","prey mites")):
   if lost(a[hi]["meals"][i]-a[lo]["meals"][i],b[hi]["meals"][i]-b[lo]["meals"][i],4,25):
    reasons.append(["consumer ate "+k,week+1])
 for k,u,pc in (("totalTrueGrassSeeds",3,20),("trueGrassG2Age7",2,20),
                 ("openingLivingRootedGrass",3,25)):
  if lost(a[-1][k],b[-1][k],u,pc):reasons.append([k,28])
 return reasons

g=json.loads(geom.read_bytes())
assert g["status"]=="MAP03_OPENING_PHYSICS_ONLY_NO_BIOLOGICAL_PASS" and g["total"]==len(g["opening"])==48
reports=[];accepted=[];bad=[]
for i in range(4):
 r={q:read(i,q) for q in arms}
 rr=r["ridge"][0]
 frozen,=[v for v in g["opening"] if (v["seed"],v["size"])==(rr["seed"],rr["size"])]
 assert (frozen["ridgeMap"],frozen["oldMap"])==(rr["cells"],r["legacy"][0]["cells"])
 sameA,sameB=(r[k][0] for k in ("legacyMatched","ridgeMatched"))
 assert sameA["common"]==sameB["common"]
 assert all(sameA["stock"][k]==sameB["stock"][k] for k in ("grass","tree","litter","litterWater","litterMineral"))
 assert {m["rngSeed"] for m,_ in r.values()}=={rr["rngSeed"]}
 assert {m["start"] for m,_ in r.values()}=={rr["start"]}
 stock,a=r["legacy"];candidate,b=r["ridge"];_,c=r["legacyMatched"];_,d=r["ridgeMatched"]
 issues={"wholeRecipe":harms(a,b),"matchedPlanting":harms(c,d)}
 if issues["wholeRecipe"] or issues["matchedPlanting"]:bad.append(i)
 newWood=b[-1]["openingLivingRootedTreesWithLeaves"]>0 and b[-1]["age7OpeningSupportedTrees"]>0
 earlyGood=all(b[day]["openingLivingRootedGrass"]>=a[day]["openingLivingRootedGrass"] for day in (4,12))
 keepsMatched=d[-1]["openingLivingRootedGrass"]>=c[-1]["openingLivingRootedGrass"] and d[-1]["openingLivingRootedTreesWithLeaves"]>=c[-1]["openingLivingRootedTreesWithLeaves"]
 if newWood and earlyGood and keepsMatched and not any(issues.values()):accepted.append(i)
 stats={}
 for key,(m,v) in r.items():
  stats[key]={"opening":m["stock"],"early":[{k:v[day][k] for k in ("openingLivingRootedGrass","openingLivingRootedTreesWithLeaves","openingGrassGerminated","openingTreeGerminated")} for day in (4,12)],
    "day28":{k:v[-1][k] for k in ("openingLivingRootedGrass","openingLivingRootedTreesWithLeaves","age7OpeningEdibleGrass","age7OpeningSupportedTrees","trueGrassG2Age7","trueTreeG2Age7","actualOpeningGrassDaughterSeeds","totalTrueGrassSeeds","meals","natural","liveGuild")}}
 reports.append({"case":i,"size":rr["size"],"season":rr["season"],"materialGuards":issues,"arms":stats})
status=("VALID_BOUNDED_OPTIONAL_RECIPE_PILOT_ONLY" if not bad and
        any(c in accepted for c in (0,2)) and any(c in accepted for c in (1,3))
        else ("VALID_ECOSYSTEM_MATERIAL_REGRESSION" if bad else "VALID_INITIAL_WOODLAND_OR_FOOD_PILOT_GATE_NOT_MET"))
obj={"status":status,"geometricStartCases":48,"nativeCaseCount":4,"arms":list(arms),"eligibleCases":accepted,
     "materialRegressions":bad,"receipts":reports,"publicQualification":False,"grassRepro10Qualified":False}
dest.write_text(json.dumps(obj,indent=2,sort_keys=True)+"\n")
print(json.dumps({k:v for k,v in obj.items() if k!="receipts"},sort_keys=True))
sys.exit(0 if status=="VALID_BOUNDED_OPTIONAL_RECIPE_PILOT_ONLY" else 3)
