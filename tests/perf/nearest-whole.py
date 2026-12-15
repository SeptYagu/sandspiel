import json,statistics,sys, pathlib
root=pathlib.Path(sys.argv[1])
data={}
rates={}
for pair in range(1,8):
    arms={}
    for arm in ("reference","candidate"):
        rows={}
        for line in (root/f"{pair}-{arm}.log").read_text().splitlines():
            _, marker, payload = line.partition("NEAREST_WHOLE ")
            if not marker: continue
            size,regime,n1,n2,n3,mi0,p0,mi1,p1,mask=payload.split()
            key=f"{size}-{regime}"
            assert key not in rows,(pair,arm,key)
            rows[key]=([int(n1),int(n2),int(n3)],[int(mi0),int(p0),int(mi1),int(p1)],mask.split(",")[:-1])
        assert len(rows)==6,(pair,arm,rows)
        arms[arm]=rows
    for key,(before,counts,hashes) in arms["reference"].items():
        after,other_counts,other_hashes=arms["candidate"][key]
        assert len(hashes)==3 and all(len(sig)==64 for sig in hashes)
        assert counts==other_counts and hashes==other_hashes,(pair,key)
        assert all(x>0 for x in before+after)
        if "heavy" in key:
            assert counts[0]>=100 and counts[1]>=10 and counts[2]>0 and counts[3]>0, (key,counts)
        delta=100*(statistics.median(after)/statistics.median(before)-1)
        rates.setdefault(key,[]).append(round(delta,3))
        data.setdefault(key,[]).append(dict(pair=pair,population=counts,baselineNs=before,candidateNs=after,deltaPercent=delta,checkpointSha256=hashes))
root.joinpath("summary.json").write_text(json.dumps(data,indent=2)+"\n")
for k,v in rates.items():
    print(k,"median %",round(statistics.median(v),2),"directions",sum(x<0 for x in v),"/ 7 faster","pairs",v,
        "absolute median milliseconds/tick",*[round(statistics.median(x[f"{a}Ns"][i] for x in data[k] for i in range(3))/192/1e6,4) for a in ["baseline","candidate"]])
print("Compared 126 full native state checkpoints exactly. No GPU or true-device assertion.")
