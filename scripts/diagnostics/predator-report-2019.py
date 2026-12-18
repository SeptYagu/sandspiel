import json,sys,pathlib,hashlib,collections
proof=pathlib.Path(sys.argv[1]);season=int(sys.argv[2]);panel=sys.argv[3];expected={"0:1:0":"8b5d88d247b378cb7e45f26f6fc60d491876966d640fcf5ff0301350791e7ea6","0:1:1":"9feb23ed49666f431d9a2a19e6ac86e54838469dc8422e30d5eca285741afb6d","1:1:0":"37df8ca6b38d427fdec1c2361bf4f4a37639259f7a89ae7c639dcd8897b0ccf4","1:1:1":"808239b6009bcb17a5a77663da7f5175eb59ef9bd3f7bd6a7a3270df55b77b21","0:0:0":"3ee59c30b7e8e2ab8de0dbb0030c84553295a17f07c43d2da32baa668cbb842b","0:0:1":"e60f93c670a7df401859c75533691dd6b4670980f1c5030ed064156fac6fcc93","2:1:0":"52ab3532773c0bd7dacc1be305e036e0dca2ba791c81349c7d8083d66bc8dda1","2:1:1":"cc16d33cd8d7e5054da3ef966b970807fb8fe31fd631d509fe14bc9bcbb7bc5e","3:1:0":"185a0366f11ef32e9f5567514fb2076dad3f58584ca3bc198c07aaf3313e3d0c","3:1:1":"15f9084f83d0b693ffd41f7916850012afa8627a1c9ba7a40f9ffe60eff0144c","1:0:0":"798bd69ea1c2a7784481744ac4818fdfe73a764c700c3e1c308ad6cdd527056e","1:0:1":"f40cf42d9dbc9da07c887303fab6fc8c60accb4ef418a5b5bae990a1d3ca13de","3:0:0":"4d9b7a89b16ddf05082f6c56668d10c9d0f0be748af9f529fef25fc27dbc3926","3:0:1":"dbcf66245ceb89754e8ab21549113ef1b65a5ec55503bcbf5d832522d30c022e","2:0:0":"485671aeec1f8ef42f896396552b074d2d1de0767440c77cb2645466651a1bdb","2:0:1":"9e377422483e065e196a626ebb05f3e8a66760584c67c3450a9c057759c92640"}
def read(p,prefix):
    return [json.loads(l[len(prefix)+1:]) for l in p.read_text().splitlines() if l.startswith(prefix+" ")]
for arm in ('stock','active','sham','fenced'):
    p=proof/f'{arm}.log'; main=sorted(read(p,'ORGANIC_FLOW'),key=lambda w:(w['seed'],w['scene']))
    assert len(main)==len({(w['seed'],w['scene'])for w in main})==18
    digest=hashlib.sha256(json.dumps(main,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    if panel=='replication' and arm in ('stock','active'):
        assert digest==expected[f'{season}:1:{int(arm=="active")}'],(arm,digest)
    data=read(p,'PRED_AUDIT');draws=read(p,'DRAW_AUDIT');assert len(draws)==len(data)==18
    audit={(w['scene'],w['seed']):w['v']for w in data}
    rng={(w['scene'],w['seed']):w['draws']for w in draws}
    retain=[]
    for sc in range(3):
        subset=[w for w in main if w['scene']==sc];v=[sum(audit[(sc,w['seed'])][j]for w in subset)for j in range(50)]
        life=[[sum(w['life'][k][j]for w in subset)for j in range(6)]for k in range(2)]
        assert v[25]==life[0][3]
        assert v[22]==v[23]+v[25]
        print("CAUSAL_SUMMARY "+json.dumps(dict(panel=panel,season=season,arm=arm,scene=sc,hash=digest,v=v,life=life,draws=sum(rng[(sc,w['seed'])]for w in subset)),separators=(',',':')))
        for w in subset:retain.append(dict(seed=w['seed'],scene=sc,season=season,arm=arm,v=audit[(sc,w['seed'])],draws=rng[(sc,w['seed'])],life=w['life'][:2],daily=w['daily']))
    (proof/f'{arm}-worlds.json').write_text(json.dumps(retain,separators=(',',':')))
