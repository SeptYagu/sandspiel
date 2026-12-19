import fs from 'node:fs';import assert from 'node:assert/strict';import {stock} from '../map03-zones-z1/generate.mjs';import {dump,ids,folder} from './record.mjs';
import {execFileSync} from 'node:child_process';
const read=p=>JSON.parse(fs.readFileSync(p)), z1=read('z1.json').rows;
for(const a of z1.filter(r=>r.arm==='A')){let w=stock(a.N,a.seed);dump(w,a.N,a.seed,'stock',w.terrain.simulationSeed,a.hash,a.counts);}
for(const [path,letter,refs,raw] of [['map03-z3l-refuge','L',['z1.json','z2c.json'],'z3l.json'],['map03-z4n-companion','N',['z1.json','z2c.json','z3l.json'],'z4n.json']]){
  let src=fs.readFileSync('experiments/'+path+'/probe.mjs','utf8'), needle=' rows.push({N,arm,seed,';
  assert.equal(src.split(needle).length,2);let probe='experiments/'+path+'/native-export.mjs';
  // Preserve original final rows and verify unchanged full report. Export exact native input bytes without rerunning an approximate constructor.
  src="import {dump} from '../map03-z4n-native/record.mjs';\n"+src.replace(needle," dump(z,N,seed,'"+letter+"'+arm,stock(N,seed).terrain.simulationSeed,digest(z),a.counts);\n"+needle);
  fs.writeFileSync(probe,src);execFileSync('node',[probe,...refs,'repro-'+raw]);assert(fs.readFileSync(raw).equals(fs.readFileSync('repro-'+raw)));
  fs.unlinkSync(probe);
}
const [L,N4]=['z3l.json','z4n.json'].map(p=>read(p).rows);let summary=[];
for(const n of [300,450])for(const id of ids){const seed='rw2-baseline-'+String(id).padStart(2,'0'),get=arm=>read(folder(n,seed,arm)+'/meta.json');const v=get('stock');for(const a of ['B','C']){
 const l=get('L'+a),z=get('N'+a), inRow=arr=>arr.find(r=>r.N===n&&r.arm===a&&r.seed===seed);
 assert.equal(l.triple,inRow(L).finalHash);assert.equal(z.triple,inRow(N4).finalHash);
 assert.deepEqual(l.counts,z.counts);assert.deepEqual(l.ledger,z.ledger);assert.deepEqual(v.ledger,z.ledger);assert.equal(l.sim,z.sim);assert.equal(z.sim,v.sim);
 assert.equal(l.heat,z.heat);assert.equal(l.height,z.height);summary.push({n,id,a,stock:v,L:l,N:z});
}}assert.equal(summary.length,16);assert.equal(fs.readdirSync('native-cases').length,40);
fs.writeFileSync('case-manifest.json',JSON.stringify(summary,null,2));
