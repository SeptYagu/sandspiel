#!/usr/bin/env python3
"""Native software WebGPU verification, not browser or real-device timing."""
import hashlib, json, pathlib, random, struct
import wgpu
from pressure_tile_oracle import bits, global_pass, half

path=pathlib.Path(__file__).parent
adapter=wgpu.gpu.request_adapter_sync(force_fallback_adapter=True)
assert adapter is not None, 'no software WebGPU adapter'
dev=adapter.request_device_sync()
shader=dev.create_shader_module(code=(path/'pressure-tile-5.wgsl').read_text())
pipeline=dev.create_compute_pipeline(layout='auto',compute={'module':shader,'entry_point':'solve'})

def padded(p,w,h):
    return b''.join(bits(p[y*w:(y+1)*w]+([0.0] if w&1 else [])) for y in range(h))

def compare():
    count=0
    digest=hashlib.sha256()
    for w,h in [(1,1),(2,19),(17,13),(31,29),(34,29),(49,47),(300,300),(450,450)]:
        for name in (['uniform','edge','dense','alternating'] if w<=49 else ['dense']):
            rng=random.Random(w*1000+h)
            if name=='uniform':
                p,d=[half(.3125)]*(w*h),[half(0)]*(w*h)
            elif name=='edge':
                p,d=[half(-0.0)]*(w*h),[half(-0.0)]*(w*h)
                p[-1]=half(-.78125);d[0]=half(.1796875)
            elif name=='dense':
                p=[half(rng.uniform(-1,1)) for _ in range(w*h)]
                d=[half(rng.uniform(-.2,.2)) for _ in range(w*h)]
            else:
                p=[half((-1)**k * 2**(-(k%17+8))) for k in range(w*h)]
                d=[half((-1)**(k//w) * 2**(-22)) for k in range(w*h)]
            storage=wgpu.BufferUsage.STORAGE|wgpu.BufferUsage.COPY_SRC
            uniform=dev.create_buffer_with_data(data=struct.pack('<4I',w,h,(w+1)//2,0),usage=wgpu.BufferUsage.UNIFORM)
            a=dev.create_buffer_with_data(data=padded(p,w,h),usage=storage)
            b=dev.create_buffer(size=a.size,usage=storage)
            div=dev.create_buffer_with_data(data=padded(d,w,h),usage=wgpu.BufferUsage.STORAGE)
            for batch in range(5):
                group=dev.create_bind_group(layout=pipeline.get_bind_group_layout(0),
                    entries=[{'binding':i,'resource':{'buffer':buf,'offset':0,'size':buf.size}}
                             for i,buf in enumerate([uniform,a,div,b])])
                enc=dev.create_command_encoder()
                run=enc.begin_compute_pass()
                run.set_pipeline(pipeline);run.set_bind_group(0,group)
                run.dispatch_workgroups((w+15)//16,(h+15)//16)
                run.end();dev.queue.submit([enc.finish()])
                actual=bytes(dev.queue.read_buffer(b))
                for _ in range(5):p=global_pass(p,d,w,h)
                want=padded(p,w,h)
                if actual!=want:
                    idx=next(i for i in range(0,len(want),2) if actual[i:i+2]!=want[i:i+2])
                    raise AssertionError((w,h,name,batch+1,idx//2,actual[idx:idx+2].hex(),want[idx:idx+2].hex()))
                digest.update(actual);count+=1
                a,b=b,a
            for buf in [a,b,div,uniform]:buf.destroy()
    dev.destroy()
    print(json.dumps({'kind':'software-wgsl-half-word-parity','adapter':dict(adapter.info),
                      'checkpoints':count,'digest':digest.hexdigest()}))

compare()
