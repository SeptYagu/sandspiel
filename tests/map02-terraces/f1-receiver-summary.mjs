import {readdirSync,readFileSync} from 'node:fs';import {join} from 'node:path';import assert from 'node:assert/strict';
const dir=process.argv[2], groups=readdirSync(dir).flatMap(d=>JSON.parse(readFileSync(join(dir,d,'outcome.json'),'utf8')));assert.equal(groups.length,56);
const tally={},rows=[],keys=new Set(),ageDiff=[];
for(const z of groups){assert.equal(z.length,3);const [nat,stone,wet]=z;const {n,id,mirror,mode}=nat,key=[n,id,+mirror,mode].join('/');
 assert.ok(!keys.has(key));keys.add(key);const family=[3,12].includes(id)?'additional-geographies':'prior-f1-screen';
 for(const r of z){for(const group of ['all',family,n]){const k=[mode,group,r.arm].join('/'),s=tally[k]??={worlds:0,first:0,paired:0,contact:0,stableLand:0,germ:0,established:0,uncertain:0,lateCensored:0,F0at5d:0};s.worlds++;s.first+=+!!r.first;s.paired+=+!!(r.choices?.good&&r.choices?.inert);s.contact+=+!!r.track?.near;s.stableLand+=+!!r.track?.land;s.germ+=+!!r.track?.germ;s.established+=+!!r.track?.established;s.uncertain+=+!!r.track?.ambiguity;s.lateCensored+=+r.censored;s.F0at5d+=+r.check[48000].founderSurvives;}}
 rows.push({key,n,id,mirror,mode,family,eligible:!!(nat.choices?.good&&nat.choices?.inert),first:nat.first?.tick,f0:z.map(r=>r.check[48000].founderSurvives),f1:z.map(r=>r.track?.established??null),newBottoms:z.map(r=>r.track?.near?.tick??null)});
}
const modes={};for(const m of ['normal','ageoff']){const subset=rows.filter(r=>r.mode===m);assert.equal(subset.length,28);
 const wins=[...new Set(subset.filter(r=>r.eligible&&r.f1[2]&&!r.f1[1]&&!r.f1[0]).map(r=>r.n+'/'+r.id))],regress=[...new Set(subset.filter(r=>r.f0[0]&&!r.f0[2]).map(r=>r.n+'/'+r.id))];
 modes[m]={independentClusterWins:wins,F0regressionClusters:regress,mechanismGate:wins.length>=2&&!regress.length};}
const map=new Map(groups.map(z=>[[z[0].n,z[0].id,+z[0].mirror,z[0].mode].join('/'),z]));
for(const [k,z] of map)if(k.endsWith('/normal')){const t=map.get(k.replace('/normal','/ageoff'));assert.ok(t);for(let i=0;i<3;i++)if(JSON.stringify(z[i].check)!==JSON.stringify(t[i].check)||JSON.stringify(z[i].track)!==JSON.stringify(t[i].track))ageDiff.push(k+'/'+z[i].arm);}
console.log(JSON.stringify({tally,modes,ageDiff,rows},null,2));