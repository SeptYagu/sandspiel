#!/usr/bin/env python3
"""CPU schedule oracle only; arithmetic and transfers are not GPU timings."""
from hashlib import sha256
from itertools import product
from random import Random
from struct import pack, unpack
import json


def f32(value):
    return unpack('<f', pack('<f', value))[0]


def half(value):
    return unpack('<e', pack('<e', value))[0]


def step(left, right, bottom, top, divergence):
    # Match the released shader's grouping. Each completed iteration
    # returns half precision, including inside one temporal block.
    s = f32(left + right)
    s = f32(s + bottom)
    s = f32(s + top)
    s = f32(s - divergence)
    return half(f32(s * 0.25))


def global_pass(p, div, w, h):
    return [
        step(p[y*w+max(0,x-1)], p[y*w+min(w-1,x+1)],
             p[max(0,y-1)*w+x], p[min(h-1,y+1)*w+x], div[y*w+x])
        for y in range(h) for x in range(w)
    ]


def tiled_chunk(p, div, w, h, core, count, broken=None):
    out = [None] * (w*h)
    for ty, tx in product(range(0,h,core), range(0,w,core)):
        end_x, end_y = min(tx+core,w), min(ty+core,h)
        def region(k):
            return max(0,tx-k), min(w,end_x+k), max(0,ty-k), min(h,end_y+k)
        def cells(b):
            return product(range(b[2],b[3]),range(b[0],b[1]))
        old = {(y,x):p[y*w+x] for y,x in cells(region(count))}
        for t in range(1,count+1):
            new = {}
            for y,x in cells(region(count-t)):
                args = [
                    old[y,max(0,x-1)],old[y,min(w-1,x+1)],
                    old[max(0,y-1),x],old[min(h-1,y+1),x],div[y*w+x],
                ]
                if broken=='precision' and t<count:
                    l,r,b,u,d=args
                    new[y,x]=f32(f32(f32(f32(f32(l+r)+b)+u)-d)*0.25)
                elif broken=='edge' and (x==0 or x==w-1 or y==0 or y==h-1):
                    if x==0: args[0]=0.0
                    if x==w-1: args[1]=0.0
                    if y==0: args[2]=0.0
                    if y==h-1: args[3]=0.0
                    new[y,x]=step(*args)
                else:
                    new[y,x]=step(*args)
            old=new
        for (y,x),n in old.items():
            assert out[y*w+x] is None
            out[y*w+x]=n
    assert all(n is not None for n in out)
    return out


def bits(a):
    return pack('<'+'e'*len(a),*a)


def oracle():
    n=0
    results=sha256()
    for w,h in [(1,1),(2,19),(17,13),(31,29),(34,29),(49,47)]:
        for name in ['uniform','edge','dense','alternating']:
            rng=Random(w*1000+h)
            i=list(range(w*h))
            if name=='uniform':
                p=[half(0.3125)]*len(i); d=[half(0)]*len(i)
            elif name=='edge':
                p=[half(-0.0)]*len(i); d=p.copy()
                d[0]=half(.1796875); p[-1]=half(-.78125)
            elif name=='dense':
                p=[half(rng.uniform(-1.0,1.0)) for _ in i]
                d=[half(rng.uniform(-.2,.2)) for _ in i]
            else:
                p=[half((-1)**k * (2**(-(k%17+8)))) for k in i]
                d=[half((-1)**(k//w) * 2**(-22)) for k in i]
            ref=[p]
            for _ in range(25):
                ref.append(global_pass(ref[-1],d,w,h))
            for core in [8,16,24]:
                for q in [2,3,4,5,6]:
                    cur=p
                    for begin in range(0,25,q):
                        count=min(q,25-begin)
                        cur=tiled_chunk(cur,d,w,h,core,count)
                        b=bits(cur)
                        assert b==bits(ref[begin+count]),(w,h,name,core,q,begin)
                        n+=1
                        results.update(b)
            if name=='dense' and (w,h)==(34,29):
                for broken in ['edge','precision']:
                    assert bits(tiled_chunk(p,d,w,h,16,5,broken))!=bits(ref[5]),broken
    print(json.dumps({'kind':'schedule-oracle','checkpoints':n,'digest':results.hexdigest(),
                      'negative_controls':['zero outside wall','round only after final local pass']}))


def model():
    for w in [300,450]:
        for core in [8,16,24]:
            for q in [3,4,5]:
                dispatched=read_p=read_d=write=updates=0
                for start in range(0,25,q):
                    k=min(q,25-start)
                    dispatched+=1
                    for y,x in product(range(0,w,core),repeat=2):
                        ex,ey=min(w,x+core),min(w,y+core)
                        def area(j):
                            return ((min(w,ex+j)-max(0,x-j)) *
                                    (min(w,ey+j)-max(0,y-j)))
                        read_p+=area(k)
                        read_d+=area(k-1)
                        write+=area(0)
                        updates+=sum(area(j) for j in range(k))
                print(json.dumps({'kind':'clipped-geometric-counts','size':w,'core':core,'batch':q,
                                  'dispatches':dispatched,'pressure_loads':read_p,
                                  'divergence_loads':read_d,'pressure_stores':write,
                                  'lane_updates':updates,'plain_lane_updates':25*w*w,
                                  'padded_shape':core+2*q,
                                  'max_shared_bytes_even_packed_rows':
                                      3*(core+2*q)*((core+2*q+1)//2)*4}))
    # Counts are geometric, not transaction bytes, occupancy, or latency.
    # The released packed WebGL solver is itself vectorized and cached.


if __name__ == '__main__':
    oracle()
    model()
