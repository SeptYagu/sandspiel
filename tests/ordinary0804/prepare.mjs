import {generateWorld,VERSION} from '../../js/worldgen.mjs';
import fs from 'node:fs';import {createHash} from 'node:crypto';import assert from 'node:assert/strict';
assert.equal(VERSION,1); const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22}, out=[];
for(const [e,env] of ['grassland','wetland','mountain','desert'].entries())for(const n of [300,450]){
 const seed='ordinary-buffer-0804/'+env+'/'+n;
 const w=generateWorld(n,seed,env,S), dir='cases/'+env+'-'+n;fs.mkdirSync(dir,{recursive:true});
 const raw=Buffer.from(w.cells),heat=Buffer.from(w.heat.buffer);
 fs.writeFileSync(dir+'/cells',raw);fs.writeFileSync(dir+'/heat',heat);
 const sha=x=>createHash('sha256').update(x).digest('hex');
 const m={env,n,seed,sim:w.terrain.simulationSeed,cells:sha(raw),heat:sha(heat),ledger:w.ledger};
 fs.writeFileSync(dir+'/meta.json',JSON.stringify(m));out.push(m);
}fs.writeFileSync('boards.json',JSON.stringify(out,null,2));
