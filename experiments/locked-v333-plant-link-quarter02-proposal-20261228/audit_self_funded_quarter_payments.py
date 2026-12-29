"""Exact active native self-funded quarter payments; no new simulation."""
from collections import Counter

def audit_payments(q,R,height,deadline,end,expected_packets,actual_side_count):
    ps=q['actualAllPacketFundingRows'];fin=q['actualAllQuarterFinishRows'];alive=q['actualFinalIndependentPhysicalOwnerSlots']
    assert len(ps)==expected_packets
    assert 'actualRealPaidNeedRefusals' not in q and 'actualReadyPlantRefusalRows' not in q
    ids={};fund={};low_saturated=[]
    dry_rows=q.get('actualDormantDryHeadPacketProofRows',[])
    dry_proof={tuple(v['children']):v for v in dry_rows};assert len(dry_proof)==len(dry_rows)
    dry_seen=set();dry_ids=set()
    for tick,site,parent,new,water,energy,residual,unused,W,N,E in ps:
        assert len(new)==len(water)==len(energy)==4 and len(set(new))==4
        key=tuple(new)
        if W==0:
            assert key in dry_proof and key not in dry_seen;v=dry_proof[key];dry_seen.add(key);dry_ids.update(new)
            assert (v['tick'],v['site'],v['parent'],v['children'])==(tick,site,parent,new)
            assert (v['actualPaidWater'],v['actualPaidReserveMineral'],v['actualPaidEnergy'],v['actualStructuralMineralQuarters'])==(0,0,E,4)
            assert v['actualWater']==water==[0]*4 and v['actualEnergy']==energy and residual==unused==0 and max(energy)-min(energy)<=1
            assert v['oldHeadBefore']['species']=='Plant'and v['oldHeadBefore']['rb']//16==0 and v['lowerBefore']==v['lowerAfter']and v['lowerBefore']['species']=='Plant'
            assert v['actualParentSurvivedSameTrueLower'] and v['rngBefore']==v['rngAfter'] and 3<=v['temperature']<=42
            assert bool(v['actualDirectMark'])!=bool(v['actualGraphPath'])
            h=v['headStamp'];jit=(((h*0x97f4a7c1)&0xffffffff)>>16)%32
            assert h>0 and 4<=(tick//1200+1-h)%65535<256+jit
            x,y=divmod(site,height);assert v['physicalSlots']==[[2*x,2*y],[2*x+1,2*y],[2*x,2*y+1],[2*x+1,2*y+1]]
            if v['actualGraphPath']:
                k,path=v['actualGraphPath'];assert k in (1,2,3) and path[0]==site and path[-1]==site+1 and len(path)==4
                if k==1:assert path==[site,site+1,site,site+1]
                assert all(abs(a//height-b//height)+abs(a%height-b%height)==1 for a,b in zip(path,path[1:]))
        else:
            assert W>=1 and key not in dry_proof
        assert N==0 and E>=48 and sum(water)+residual==W and sum(energy)+unused==E and unused==0
        assert all(v in (0,1) for v in water) and all(e>=12 for e in energy)
        if W>=2 and E<76:
            assert W>=4 and water==[1,1,1,1] and max(energy)-min(energy)<=1 and all(12<=v<=19 for v in energy)
            low_saturated.append((parent,tick,new))
        assert 0<=site<height*height and R[parent]['species']=='Plant' and R[parent]['birth']<=tick<=(R[parent]['finish']or[end])[0]
        assert tuple(new) not in fund
        fund[tuple(new)]=(tick,site,parent,water,energy,residual,unused,W,N,E)
        for i,w,e in zip(new,water,energy):
            r=R[i];assert i not in ids and r['species']=='Seed'and r['parent']==parent and r['birth']==tick and not r['arrival']
            ids[i]=(parent,tick,w,e)
    assert len(ids)==4*len(ps) and dry_seen==set(dry_proof) and len(dry_ids)==4*len(dry_proof)
    death={}
    for i,parent,tick,cause,pos,left in fin:
        assert i in ids and i not in death and ids[i][0]==parent and R[i]['finish']==[tick,cause]and 0<=left<=ids[i][2]and len(pos)==2
        death[i]=cause
    liveids={i for pos,i,parent in alive}
    assert len(liveids)==len(alive) and not(liveids&set(death)) and liveids|set(death)==set(ids)
    for pos,i,parent in alive:
        assert R[i]['finish'] is None and ids[i][0]==parent
    germ={}
    for i,child,tick,site,bed,b,a in q['actualAllRootedChildReceipts']:
        assert i not in germ and death[i]=='Germinated' and R[i]['finish']==[tick,'Germinated'] and R[child]['species']=='Plant'and R[child]['parent']==i and R[child]['birth']==tick
        assert bed==site+1 and b['species']==a['species']=='Soil' and b['ra']==a['ra']+1 and b['rb']==a['rb']+1
        germ[i]=child
    assert set(germ)=={i for i,c in death.items()if c=='Germinated'}
    meals=set()
    for i,tick,site,a,b,dw,eg in q['actualAllActualQuarterMealReceipts']:
        assert i not in meals and death[i]=='Eaten'and R[i]['finish']==[tick,'Eaten'] and a['species']==b['species']=='Mite'
        assert eg==ids[i][3] and 0<=dw<=ids[i][2] and a['rb']>>4==b['rb']>>4 and (a['rb']&15)+dw==b['rb']&15 and b['ra']==min(100,a['ra']+min(eg,7))
        meals.add(i)
    assert meals=={i for i,c in death.items()if c=='Eaten'}
    reserve=q['actualReserveBranchPacketFundingRows'];rp=q['actualRootedReserveBranchProofRows'];sf=q['actualSelfFundedReserveBranchProofRows']
    root_proofs={tuple(row[4]):row for row in rp};self_proofs={tuple(row[4]):row for row in sf}
    assert len(root_proofs)==len(rp) and len(self_proofs)==len(sf) and not(set(root_proofs)&set(self_proofs))
    attempts=q['actualReserveBranchNativeAttemptRows'];ak={tuple(row[:4]):row[4:]for row in attempts}
    assert len(ak)==len(attempts) and {k for k,v in ak.items()if v[-1]}=={tuple(row[:4])for row in reserve}
    assert actual_side_count==len(attempts)+3*len(reserve)
    def adjacent(s,t):
        return s!=t and ((s%height>0 and t==s-1)or(s%height==t%height and abs(s//height-t//height)==1))
    for (tick,source,target,parent),(wne,claims,linked,support,di,gr,paid) in ak.items():
        assert adjacent(source,target) and R[parent]['species']=='Plant'and R[parent]['birth']<=tick<=(R[parent]['finish']or[end])[0]
        if support:
            bed,cell,temp=support;assert cell['species']in('Soil','Organic')and temp>0 and (bed==source+1 or (source%height==bed%height and abs(source//height-bed//height)==1))
    res_ids=set();root_ids=set();self_ids=set();low_ids=set()
    for tick,source,target,parent,new,before,three,after,di,gr in reserve:
        W,N,E=three;assert before['species']==after['species']=='Plant'and W>=2 and N>0 and E>=77
        assert after['ra']==E-48 and after['rb']==((N-1)<<4)|(W-1)
        wne,claims,linked,support,actual_di,actual_gr,paid=ak[(tick,source,target,parent)]
        assert paid and claims and wne==three and (actual_di,actual_gr)==(di,gr)
        assert adjacent(source,target)
        key=tuple(new);assert key in fund
        packet=fund[key];assert packet[:3]==(tick,target,parent) and sum(packet[3])==1 and packet[4]==[12]*4 and packet[5:]==(0,0,1,0,48)
        if key in root_proofs:
            r=root_proofs[key];assert r[:5]==[tick,source,target,parent,new] and r[5:]==support and not(linked and(di or gr is not None));root_ids.update(new)
        elif key in self_proofs:
            r=self_proofs[key];assert r[:5]==[tick,source,target,parent,new] and r[5:]==[linked,di,gr] and support is None and not(linked and(di or gr is not None));self_ids.update(new)
        else:assert linked and(di or gr is not None)
        assert not(res_ids&set(new));res_ids.update(new)
        if E<85:low_ids.update(new)
    assert len(root_ids)==4*len(root_proofs) and len(self_ids)==4*len(self_proofs) and len(res_ids)==4*len(reserve)
    assert not(root_ids&self_ids) and root_ids|self_ids<=res_ids<=set(ids)
    qf0={i for i,(p,t,_,_)in ids.items()if p<100 and t<=deadline}
    seed_f0={i for i,v in enumerate(R)if v['species']=='Seed'and v['parent']in range(100)and not v['arrival']and v['birth']<=deadline}
    assert qf0<=seed_f0
    fate=lambda i:death.get(i,'AliveD42')
    dry_summary=dict(actualFullyPaidDryHeadPackets=len(dry_proof),actualFullyPaidDryGrains=len(dry_ids),actualDryF0NormalGrains=len(dry_ids&qf0),actualDryFates=dict(Counter(fate(i)for i in dry_ids)),actualDryGerminated=len(dry_ids&set(germ)),actualDryMeals=len(dry_ids&meals),actualDryFirstPaymentTick=min((v['tick']for v in dry_rows),default=None),actualDryPaidWater=0,actualDryPaidEnergy=sum(v['actualPaidEnergy']for v in dry_rows),actualDryStructuralMineralQuarters=sum(v['actualStructuralMineralQuarters']for v in dry_rows))
    return dict(actualDormantDryHeadProof=dry_summary,actualPaidQuarterPackets=len(ps),actualQuarterGrains=len(ids),actualQuarterF0NormalGrains=len(qf0),
                actualQuarterGerminations=len(germ),actualQuarterMiteMeals=len(meals),actualQuarterLiving=len(liveids),
                actualQuarterFates=dict(Counter(death.values())),actualRealF0DirectNormal=len(seed_f0),
                actualSaturatedLowEnergyPackets=len(low_saturated),actualReservePackets=len(reserve),actualReserveF0NormalGrains=len(res_ids&qf0),
                actualRootedReservePackets=len(root_proofs),actualRootedReserveF0NormalGrains=len(root_ids&qf0),
                actualNativeEnergyReservePackets=len(low_ids)//4,actualSelfFundedPackets=len(self_proofs),
                actualSelfFundedF0NormalGrains=len(self_ids&qf0),actualSelfFundedFates=dict(Counter(fate(i)for i in self_ids)),
                actualSelfFundedGerminated=len(self_ids&set(germ)),actualSelfFundedMiteMeals=len(self_ids&meals),
                actualNativeSideDecisions=len(attempts))
