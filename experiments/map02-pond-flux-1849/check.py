#!/usr/bin/env python3
"""Validate whole-board stock event counters; not attribution of pond origin."""
import hashlib
import json
from pathlib import Path
import re
import sys

CASES={"300-1":(300,"rw2-baseline-01",0),"300-4":(300,"terraced-twin-pools-ecology-20261220-holdout-02",10),
       "450-1":(450,"rw2-baseline-01",0),"450-4":(450,"terraced-twin-pools-ecology-20261220-holdout-02",10)}
TIMES=[0,1,2,4,8,16,32,64,96,128,192,256,384,512,640,1200,2400,4800,9600]
KINDS=("Soil_from_above","Soil_from_side","Soil_through_pore","surface_Water_to_vapor","falling_Water_to_vapor","Soil_storage_to_vapor")
ZONE=("first_opening_x_band","second_opening_x_band","other")
def many(text,tag):
    return [json.loads(l[len(tag)+1:]) for l in text.splitlines() if l.startswith(tag+" ")]
def once(text,tag):
    a=many(text,tag)
    assert len(a)==1,tag
    return a[0]
def hash_hex(s):
    assert re.fullmatch("[0-9a-f]{64}",s),s
def verifying(d,expected):
    file_set=set()
    for line in (d/"evidence.sha256").read_text().splitlines():
        h,n=line.split("  ")
        hash_hex(h)
        assert n in expected and n not in file_set
        assert hashlib.sha256((d/n).read_bytes()).hexdigest()==h
        file_set.add(n)
    assert expected==file_set
    return (d/"meta.txt").read_text().splitlines()

def main(raw,output,head,parent):
    assert {p.name for p in raw.iterdir()}=={"pond-flux-guard"}|{"pond-flux-"+c for c in CASES}
    gd=raw/"pond-flux-guard"
    m=verifying(gd,{"guard.log","meta.txt"})
    assert m[:2]==[head,parent]
    lock=next(l.split()[0] for l in m if l.endswith(" crate/Cargo.lock"))
    hash_hex(lock)
    guard=many((gd/"guard.log").read_text(),"POND_B_GUARD")
    rule={"ingress":0,"surface_evap":3,"falling_evap":4,"soil_evap":5,"sealed":None}
    assert len(guard)==5 and {r["case"] for r in guard}==set(rule)
    for r in guard:
        assert r["state_and_WN_exact"] is True
        k=rule[r["case"]]
        assert sum(map(sum,r["bins"]))==int(k is not None)
        if k is not None:assert r["bins"][0][k]==1 and r["actual_receipts"][0][k] is not None
    report={}
    for case in CASES:
        d=raw/("pond-flux-"+case)
        sk=verifying(d,{"run.log","meta.txt","layout.json","setup.log","state.txt"})
        assert sk[:3]==[head,parent,case]
        assert next(s.split()[0] for s in sk if s.endswith(" crate/Cargo.lock"))==lock
        state=(d/"state.txt").read_text().splitlines()
        assert len(state)==4 and state[2]==state[3]
        for h in state:hash_hex(h)
        layout=json.loads((d/"layout.json").read_text())
        lg=(d/"run.log").read_text()
        assert re.search(r"^test result: ok\. 1 passed; 0 failed;",lg,re.M)
        op=once(lg,"POND_B_INPUT");par=once(lg,"POND_B_PARITY")
        n,seed,start=CASES[case]
        assert (layout["n"],layout["seed"],layout["startDay"])==(n,seed,start)
        assert layout["label"]==case and layout["version"]=="map02-native-four-arm-v1"
        assert (layout["hashes"]["v2"],layout["heat"])==tuple(state[:2])
        co=op["layout"]
        assert (co["arm"],co["label"],co["seed"],co["positions"],co["pools"])==("v2",case,seed,layout["seedPositions"]["v2"],layout["pools"])
        assert (co["hash"],co["heat"],co["rngSeed"])==(state[0],state[1],layout["rngSeed"])
        assert (op["rng"],op["absolute_start"],op["steps"])==([co["rngSeed"],0x734f6b89,0],start*9600,9600)
        assert op["provenance"] is False and op["stock_fast"] is True
        assert (op["W"],op["N"])==tuple(layout["totals"][i] for i in ("actualWater","actualMineral"))
        assert par==dict(exact_steps=9600,observer_off_independent=True,whole_water=op["W"],whole_mineral=op["N"],labelled_particles=0)
        samples=many(lg,"POND_B_SAMPLE")
        assert [s["elapsed"] for s in samples]==TIMES
        assert samples[0]["water_parts"][0]==sum(z[3] for z in layout["pools"])
        assert sum(map(sum,samples[0]["counts"]))==0
        previous=[[0]*6 for _ in range(3)]
        seen={}
        side_previous=[[0,0] for _ in range(3)]
        for s in samples:
            assert (s["whole_W"],s["whole_N"],sum(s["water_parts"]))==(op["W"],op["N"],op["W"])
            assert len(s["counts"])==len(s["first"])==len(s["soil_source_left_right"])==3
            for z,row in enumerate(s["soil_source_left_right"]):
                assert len(row)==2 and all(v>=p for v,p in zip(row,side_previous[z]))
                assert sum(row)==s["counts"][z][1]
            side_previous=s["soil_source_left_right"]
            for z,(c,f) in enumerate(zip(s["counts"],s["first"])):
                assert len(c)==len(f)==6
                for k,(value,e) in enumerate(zip(c,f)):
                    assert isinstance(value,int) and value>=previous[z][k]
                    assert (e is not None)==(value>0)
                    if e is None:continue
                    assert len(e)==10 and op["absolute_start"]<=e[0]<=op["absolute_start"]+s["elapsed"]
                    a,x,y,pre,after,dst,r0,r1,mi,mj=e
                    assert 0<=x<n*n and 0<=y<n*n and mi==mj
                    col=x//n
                    expect=next((i for i,bb in enumerate(layout["pools"]) if bb[0]<=col<=bb[1]),2)
                    assert expect==z
                    if k<=2:
                        assert (pre,after,dst,r1-r0)==(3,0,22,1)
                        xa,xb=x//n,y//n;ya,yb=x%n,y%n
                        assert ((xa==xb and yb-ya==1) if k==0 else
                           (abs(xa-xb)==1 and ya==yb) if k==1 else (xa==xb and yb-ya>1))
                    elif k<=4:assert (x,pre,after,dst,r0,r1)==(y,3,20,20,1,0)
                    else:assert (pre,after,dst,r0-r1,x//n)==(22,22,20,1,y//n) and x%n>y%n
                    if (z,k) in seen:assert seen[z,k]==e
                    else:seen[z,k]=e
            previous=s["counts"]
        totals=[sum(c[k] for c in previous) for k in range(6)]
        report[case]={"seed":seed,"startDay":start,"assay_steps":9600,"W":op["W"],"N":op["N"],"terminal":state[-1],
             "types":KINDS,"regions":ZONE,"total_cumulative":dict(zip(KINDS,totals)),
             "whole_soil_source_left_right":list(map(sum,zip(*side_previous))),"samples":samples}
        print(case,"stock actual whole-map gross events",totals,"liquid stock",
              [s["water_parts"][0] for s in samples if s["elapsed"] in (0,64,256,640,2400,9600)])
    output.write_text(json.dumps({"class":"POND_B_VALID_GROSS_NOT_PROVENANCE","sha":head,"queries":report},sort_keys=True,indent=2)+"\n")
    print("RECEIPT_CLASS=POND_B_VALID_GROSS_NOT_PROVENANCE")

if __name__=="__main__":
    assert len(sys.argv)==5
    main(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3],sys.argv[4])

