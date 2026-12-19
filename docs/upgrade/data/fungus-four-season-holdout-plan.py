"""Outcome-blind deterministic sample; creates no simulation, not even a tick.
Python 3 stdlib. stdout is canonical manifest UTF-8 with one LF.
t0 uses symbolic raw (species,ra,rb); empty/floor and nonempty data assigned as specified.
"""
from collections import Counter
from hashlib import sha256
import json
A="bbc2915cba0352db5eca21be1ba0c001f3d6d919";B="34169fb5d793ed6dbf741dd193937aaeb153fe86"
prefix="SAND-FUNGUS-EXTERNAL-v1|"+A+"|"+B+"|"
def digest(*s):return sha256((prefix+"|".join(map(str,s))).encode("ascii")).digest()
def encode(x):return json.dumps(x,separators=(",",":"),sort_keys=True,ensure_ascii=True).encode("ascii")
def sig(x):return sha256(encode(x)).hexdigest()
def grid(hab,offsets):
    forest=hab=="woodland";w,h,top=(64,64,52) if forest else (40,26,19)
    empty=("E",0,0);wall=("W",110,0);base=("S",4,2) if forest else ("S",7,6)
    g=[[empty]*h for _ in range(w)]
    for x,d in enumerate(offsets):
        t=top+d
        g[x][h-1]=wall
        for y in range(t,h-1):g[x][y]=base
        if forest:
            if 1<=x<=62:g[x][t-1]=("O",64,0)
            if any(x in (6+k*7,7+k*7) for k in range(8)):
                for y in range(t-4,t-1):g[x][y]=("L",110,0)
            if x in (5,12,19,26):g[x][t-1]=("F",55,0)
        else:
            if 3<=x<=35:
                if x%4==0:g[x][t-1]=("L",110,0)
                else:g[x][t]=("S",5,4);g[x][t-1]=("P",82,18)
            if x in (13,19,25,31):g[x][t-2]=("M",65,0)
            if x==37:g[x][t-1]=("C",65,0)
            if x in (4,12,20,28):g[x][t-2]=("F",52,18)
    return g
def tally(g):
    c=Counter(p for col in g for p in col)
    w=n=0
    for (s,a,b),k in c.items():
        if s=="S":w+=b*k;n+=a*k
        elif s in ("F","P","M","C"):w+=(b%16)*k;n+=(1+b//16)*k
        elif s=="O":w+=(a%16)*k;n+=(a//16)*k
        elif s=="L":n+=4*k
    return c,[w,n]
used={*range(0,19),31,47,73,127,191,211,223,229,233,239,251,389,421,439,461,491,503,509,523,541,17040001,17040002}
seen={};rows=[]
for season in range(4):
 for slot in range(1,6):
    retry=0
    while True:
        seed=int.from_bytes(digest("game",season,slot,retry)[:4],"big") | 0x80000000
        if seed not in used:break
        retry+=1
    used.add(seed)
    for hab,width in [("woodland",64),("mixed",40)]:
        gr=0
        while True:
            b=digest("terrain",season,slot,hab,gr)
            shifts=[(1,2,-1,-2)[v%4] for v in b[:width//8]]
            offsets=tuple(v for k in shifts for v in [k]*4+[-k]*4)
            key=(hab,min(offsets,offsets[::-1]))
            if key not in seen:break
            gr+=1
        seen[key]=True;g=grid(hab,offsets);old=grid(hab,[0]*width)
        c,wm=tally(g);assert (c,wm)==tally(old)
        assert wm==([1408,3244] if hab=="woodland" else [1448,1725])
        coords=[(x,y) for x,col in enumerate(g) for y,p in enumerate(col) if p[0]=="F"]
        assert len(coords)==4 and sum(offsets)==0 and 0 not in offsets
        rows.append(dict(season=season,slot=slot,habitat=hab,gameSeed=seed,gameRetry=retry,terrainRetry=gr,
                         signedHalfBlocks=shifts,founderXY=coords,waterMinerals=wm,gridSHA256=sig(g),
                         dims=[width,len(g[0])]))
assert len(rows)==len(seen)==len({r["gridSHA256"] for r in rows})==40
assert len({r["gameSeed"] for r in rows})==20
print(encode(dict(protocol="SAND-FUNGUS-EXTERNAL-v1",sourceA=A,sourceB=B,rows=rows)).decode("ascii"))
