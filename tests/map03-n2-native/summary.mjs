import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,readdirSync} from 'node:fs';
const dirs=readdirSync('outputs');assert.equal(dirs.length,24);const rows=[],keys=new Set;
for(const d of dirs){
 const o=JSON.parse(readFileSync('outputs/'+d+'/outcome.json'));const key=[o.n,o.id,o.arm,o.mode].join('/');
 assert(!keys.has(key));keys.add(key);assert.equal(o.end,48000);assert.equal(o.cutoff,28800);assert.equal(o.initial_seed_count,18);assert.equal(o.founders.length,2);assert.equal(o.days.length,5);assert.equal(o.witness_ticks,128);
 const by={},contactBy={},birthBy={},rootSupport={};let contact=0,sprouts=0,est=0,positive=0,censored=0,unk=0;
 for(const f of o.f1){birthBy[f.source.region]=(birthBy[f.source.region]??0)+1;if(f.first_contact){contact++;const k=f.first_contact.region;contactBy[k]=(contactBy[k]??0)+1;}
 if(!f.germination)continue;const g=f.germination;sprouts++;const k=g.actual_emergence?.region??'unknown';const b=by[k]??={sprouts:0,est:0};b.sprouts++;if(g.proven_9600!=null){assert(g.proven_9600-g.actual_emergence.tick===9600);est++;b.est++;}if(g.right_censored_before_9600)censored++;if(!g.actual_emergence)unk++;
 if(f.primary){assert.equal(k,'matched-open');assert.notEqual(g.proven_9600,null);positive++;}rootSupport[g.root_support]=(rootSupport[g.root_support]??0)+1;}
 rows.push({n:o.n,id:o.id,arm:o.arm,mode:o.mode,f0:o.founders.filter(f=>f.f0_ongoing_at_end).length,
 retained:o.founders.filter(f=>f.f0_root_retained_end).length,emissions:o.f1.length,contact,sprouts,est,positive,censored,unk,birthBy,contactBy,by,rootSupport,
 initial:o.initial_water,meta:o.meta,founderByBank:o.founders.map(f=>[f.f0_ongoing_at_end,f.f0_root_retained_end])});
}
const gates=[];for(const n of [300,450])for(const mode of ['normal','ageoff']){
 const r=rows.filter(x=>x.n===n&&x.mode===mode);assert.equal(r.length,6);const counts={A:0,B:0,C:0};const regress=[];
 for(const id of [1,7]){const x=Object.fromEntries(r.filter(o=>o.id===id).map(a=>[a.arm,a]));for(const a of ['A','B','C']){assert.deepEqual(x[a].initial,x.A.initial);assert.deepEqual(x[a].meta,x.A.meta);counts[a]+=Number(x[a].positive>0);}
 for(const a of ['A','B'])for(let k=0;k<2;k++)if(x[a].founderByBank[k].some((v,j)=>v&&!x.C.founderByBank[k][j]))regress.push({id,vs:a,bank:k});}
 gates.push({n,mode,mapsPositive:counts,regress,pass:counts.C>counts.A&&counts.C>counts.B&&regress.length===0});}
const result={pilotOnly:true,holdoutOpened:false,release:false,materialDevelopmentGate:gates.every(x=>x.pass),gates,rows};console.log(JSON.stringify(result,null,2));writeFileSync('summary.json',JSON.stringify(result,null,2));
