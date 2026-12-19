#!/usr/bin/env python3
"""Read-only geometry proof of the Riverbend initial layout; no engine or simulation."""
from collections import Counter
from pathlib import Path
import re
out=Path(__file__).with_name("riverbend-bed-ab.patch").read_text()
match=re.search(r'^\+const SLOTS:.*?=\[(.*?)\];$',out,re.M)
assert match, "missing candidate mapping"
slots=[tuple(map(int,t)) for t in re.findall(r'\((\d+),(\d+),(\d+),(\d+)\)',match[1])]
# Same distinct construction statements/order as driver.rs:55..74. Empty / Soil RA
# use true physical units; RA and RB for living cells preserved by whole-cell swap.
g={}
def put(x,y,s,ra=0,rb=0):
    assert 0<=x<300 and 0<=y<300 and (x,y) not in g
    g[x,y]=(s,ra,rb)
for x in range(300):
    top=264 if x<65 else 251-(x-190)//11 if x>=190 else 251
    moist=3 if 190<=x<240 else 1 if x>=240 else 6
    for y in range(298,300): put(x,y,'Wall')
    for y in range(top,298): put(x,y,'Soil',4,moist)
    if x<65:
        for y in range(251,264): put(x,y,'Water',110)
    elif x<226:
        for y in range(top-(5 if x%3==0 else 1),top): put(x,y,'Plant',60,51)
        if x%12==0: put(x,top-6,'Mite',70,34)
        if x%61==0: put(x,top-7,'Predator',80,34)
        if x%13==0: put(x,top-8,'Seed',30,34)
    else:
        if x%3: put(x,top-1,'Organic',114)
        if x%11==0: put(x,top-2,'Wood',110)
        if x%11==1: put(x,top-2,'Fungus',55,34)
        if x%17==0: put(x,top-3,'TreeSeed',30,34)
before=g.copy()
src={(x,y) for x,y,a,b in slots};dst={(a,b) for x,y,a,b in slots}
assert len(src)==len(dst)==len(slots)==13 and not src & dst
assert src=={i for i,c in before.items() if c[0]=='Seed'}
for x,y,a,b in slots:
    assert abs(x-a)<=1 and 65<=a<226 and 1<=b<=296
    assert (a,b) not in g and (a,b-1) not in g
    assert g[a,b+1][0]=='Plant' and g[a,b+2][0]=='Soil'
    assert g[a,b+2][1]>0 and g[a,b+2][2]>=3
    g[a,b]=g.pop((x,y))
assert Counter(g.values())==Counter(before.values())
nonseed=lambda grid:{p:c for p,c in grid.items() if c[0]!='Seed'}
assert nonseed(g)==nonseed(before)
assert len(set(g)^set(before))==26
assert sum(x==a for x,y,a,b in slots)==9
def ledger(grid):
    w=n=0
    for s,ra,rb in grid.values():
        if s=='Water':w+=1
        elif s=='Soil':w+=rb;n+=ra
        elif s in ('Plant','Seed','Mite','Predator','Fungus','TreeSeed'):w+=rb&15;n+=1+(rb>>4)
        elif s=='Organic':w+=ra&15;n+=ra>>4
        elif s=='Wood':n+=4
    return w,n
assert ledger(g)==ledger(before)
print('PASS 300x300; 13/13 original seeds; 9 unchanged columns, 4 adjacent; 26 distinct cells; all non-seed cells identical; all paired full cells and species totals conserved')
print('initial ledger',ledger(g),'species',dict(sorted(Counter(v[0] for v in g.values()).items())))
